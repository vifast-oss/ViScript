// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-323b** — tách nguyên văn từ `lib.rs`: URL/authority/Basic auth (R1 headroom).

use std::net::IpAddr;

/// Giao thức của URL — quyết định cổng mặc định + đường nối (`connect` hay `connect_tls`).
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GiaoThuc {
    Http,
    Https,
}

impl GiaoThuc {
    #[doc(hidden)]
    pub fn ten(self) -> &'static str {
        match self {
            GiaoThuc::Http => "http",
            GiaoThuc::Https => "https",
        }
    }

    fn cong_mac_dinh(self) -> u16 {
        match self {
            GiaoThuc::Http => 80,
            GiaoThuc::Https => 443,
        }
    }
}

/// URL đã tách: `scheme://[user:pass@]host[:port][/path][?query]`.
#[doc(hidden)]
#[derive(Debug)]
pub struct UrlHttp {
    pub giao_thuc: GiaoThuc,
    /// `user:pass` (chưa base64) nếu URL có userinfo; không bao giờ đưa vào log/`Host`.
    pub userinfo: Option<(String, String)>,
    /// Host **không** kèm `[]` của IPv6 (dùng làm `ServerName` cho TLS).
    pub host: String,
    pub cong: u16,
    pub target: String,
}

impl UrlHttp {
    /// `host[:port]` cho `Host:` và `cap[Net]`; bỏ cổng mặc định, IPv6 bọc `[]`.
    #[doc(hidden)]
    pub fn authority(&self) -> String {
        let host = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        if self.cong == self.giao_thuc.cong_mac_dinh() {
            host
        } else {
            format!("{host}:{}", self.cong)
        }
    }

    /// `host:port` **luôn có cổng** — dạng `connect`/`connect_tls` cần để phân giải.
    #[doc(hidden)]
    pub fn dia_chi(&self) -> String {
        let host = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        format!("{host}:{}", self.cong)
    }

    /// Ghép URL với target cho trước, giữ userinfo nếu có (redirect tương đối cùng origin).
    pub(crate) fn url_voi_target(&self, target: &str) -> String {
        let auth = self
            .userinfo
            .as_ref()
            .map(|(u, p)| format!("{u}:{p}@"))
            .unwrap_or_default();
        format!(
            "{}://{auth}{}{target}",
            self.giao_thuc.ten(),
            self.authority()
        )
    }

    /// Header `Authorization: Basic …` nếu URL có `user:pass@`.
    #[doc(hidden)]
    pub fn authorization(&self) -> Option<String> {
        let (u, p) = self.userinfo.as_ref()?;
        Some(format!("Basic {}", ma_b64(format!("{u}:{p}").as_bytes())))
    }

    #[cfg(test)]
    pub(crate) fn url(&self) -> String {
        self.url_voi_target(&self.target)
    }
}

/// Base64 chuẩn (RFC 4648) cho Basic auth — cố định, không cần crate.
fn ma_b64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        out.push(A[(b[0] >> 2) as usize] as char);
        out.push(A[(((b[0] & 0b11) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if c.len() > 1 {
            A[(((b[1] & 0b1111) << 2) | (b[2] >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 {
            A[(b[2] & 0b111111) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// URL an toàn để đưa vào thông điệp lỗi: thay userinfo bằng `***`.
fn an_toan(url: &str) -> String {
    let Some((truoc, sau)) = url.rsplit_once('@') else {
        return url.to_string();
    };
    match truoc.split_once("://") {
        Some((scheme, _)) => format!("{scheme}://***@{sau}"),
        None => "***".to_string(),
    }
}

/// Tách authority `host[:port]`, hỗ trợ IPv6 `[::1]:443`; cổng thiếu ⇒ `mac_dinh`.
fn tach_authority(authority: &str, mac_dinh: u16) -> Result<(String, u16), String> {
    let (host, cong) = if let Some(rest) = authority.strip_prefix('[') {
        let (h, sau) = rest
            .split_once(']')
            .ok_or_else(|| format!("authority IPv6 thiếu `]`: `{authority}`"))?;
        let c = if sau.is_empty() {
            None
        } else {
            Some(
                sau.strip_prefix(':')
                    .ok_or_else(|| format!("authority IPv6 sai dạng: `{authority}`"))?,
            )
        };
        (h, c)
    } else {
        let n = authority.matches(':').count();
        if n == 1 {
            let (h, c) = authority.rsplit_once(':').expect("đã kiểm một dấu `:`");
            (h, Some(c))
        } else if n > 1 {
            // **ST-1103**: host nhiều `:` không bọc `[]` là authority không hợp lệ theo RFC 3986.
            return Err(format!(
                "authority chứa `:` phải bọc `[]` (IPv6): `{authority}`"
            ));
        } else {
            (authority, None)
        }
    };
    if host.is_empty() {
        return Err(format!("URL thiếu host: `{authority}`"));
    }
    let cong = match cong {
        Some(c) => {
            // **ST-1131**: cổng chỉ gồm chữ số thập phân (chặn `+443` mà parse::<u16> nhận).
            if c.is_empty() || !c.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("cổng `{c}` không hợp lệ (0..65535)"));
            }
            c.parse::<u16>()
                .map_err(|_| format!("cổng `{c}` không hợp lệ (0..65535)"))?
        }
        None => mac_dinh,
    };
    Ok((host.to_string(), cong))
}

/// **ST-1118** — chuẩn hoá `request-target` dạng absolute-form cho HTTP server:
/// scheme `http`/`https` không phân biệt hoa/thường; authority kết thúc ở `/` hoặc `?`;
/// thiếu path mà có query ⇒ `/?query` (giữ query); thiếu cả hai ⇒ `/`.
/// Trả `None` nếu không phải absolute-form (giữ nguyên origin-form cho caller).
pub(crate) fn target_absolute(target: &str) -> Option<String> {
    let rest = if target
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("http://"))
    {
        &target[7..]
    } else if target
        .get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("https://"))
    {
        &target[8..]
    } else {
        return None;
    };
    let i = rest.find(['/', '?']).unwrap_or(rest.len());
    let sau = &rest[i..];
    Some(if sau.is_empty() {
        "/".to_string()
    } else if sau.starts_with('/') {
        sau.to_string()
    } else {
        format!("/{sau}")
    })
}

/// Host có phải loopback cho `http://`: `localhost`, `127.0.0.0/8`, `::1`.
fn la_host_loopback(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host
            .parse::<IpAddr>()
            .map(|ip| ip.is_loopback())
            .unwrap_or(false)
}

/// Tách `http|https://host[:port][/path][?query]`.
///
/// `http://` **chỉ loopback** (`localhost`/`127.0.0.0/8`/`::1`, giữ nguyên VD-100/105); `https://`
/// cho host bất kỳ (TLS + `cap[Net]`).
#[doc(hidden)]
pub fn tach_url(url: &str) -> Result<UrlHttp, String> {
    // **ST-314a (W3 H1)**: URL chứa CR/LF/CTL từng chèn được header/request thứ hai vào
    // `request-target` (CRLF injection / request smuggling). Từ chối sớm toàn bộ CTL và
    // khoảng trắng (space lọt vào request-line / authority).
    if url.bytes().any(|b| b <= b' ' || b == 0x7f) {
        return Err("URL chứa ký tự điều khiển hoặc khoảng trắng — từ chối".to_string());
    }
    // **ST-883**: fragment không bao giờ gửi lên wire; cắt trước khi tách authority/path để
    // `http://host#frag` không biến host thành `host#frag`.
    let url = url.split('#').next().unwrap_or("");
    let (giao_thuc, rest) = if url
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("http://"))
    {
        (GiaoThuc::Http, &url[7..])
    } else if url
        .get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("https://"))
    {
        (GiaoThuc::Https, &url[8..])
    } else {
        return Err(format!(
            "chỉ hỗ trợ `http://` hoặc `https://`, được `{}`",
            an_toan(url)
        ));
    };
    let i = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, duong) = (&rest[..i], &rest[i..]);
    let (userinfo, authority) = match authority.rsplit_once('@') {
        Some((u, host)) => (Some(u), host),
        None => (None, authority),
    };
    if authority.is_empty() {
        return Err(format!("URL thiếu host: `{}`", an_toan(url)));
    }
    let userinfo = match userinfo {
        Some(u) => {
            let Some((ten, mat_khau)) = u.split_once(':') else {
                return Err("URL userinfo phải dạng `user:pass@host` (Basic auth)".to_string());
            };
            if ten.bytes().any(|b| b < 0x20 || b == 0x7f)
                || mat_khau.bytes().any(|b| b < 0x20 || b == 0x7f)
            {
                return Err("URL userinfo chứa ký tự điều khiển".to_string());
            }
            Some((ten.to_string(), mat_khau.to_string()))
        }
        None => None,
    };
    let (host, cong) = tach_authority(authority, giao_thuc.cong_mac_dinh())?;
    if giao_thuc == GiaoThuc::Http && !la_host_loopback(&host) {
        return Err(format!(
            "`http://` chỉ cho phép loopback (`localhost`/`127.0.0.0/8`/`::1`), được `{host}`; dùng `https://` cho host ngoài"
        ));
    }
    let target = if duong.is_empty() {
        "/".to_string()
    } else if duong.starts_with('/') {
        duong.to_string()
    } else {
        format!("/{duong}")
    };
    Ok(UrlHttp {
        giao_thuc,
        userinfo,
        host,
        cong,
        target,
    })
}

#[cfg(test)]
mod tests {
    use super::{tach_url, target_absolute, GiaoThuc};

    #[test]
    fn st1049_tach_url_scheme_hoa_thuong_va_localhost_hoa() {
        let u = tach_url("HTTP://127.0.0.1:8080/x").expect("HTTP hoa");
        assert_eq!(u.giao_thuc, GiaoThuc::Http);
        assert_eq!(u.host, "127.0.0.1");
        assert_eq!(u.target, "/x");
        let u = tach_url("HtTpS://example.com/").expect("HtTpS");
        assert_eq!(u.giao_thuc, GiaoThuc::Https);
        assert_eq!(u.host, "example.com");
        assert!(tach_url("http://LOCALHOST:8080/x").is_ok());
        assert!(tach_url("http://LocalHost").is_ok());
        let e = tach_url("HTTP://example.com/").unwrap_err();
        assert!(e.contains("loopback"), "{e}");
        assert!(tach_url("ftp://127.0.0.1/").is_err());
        assert!(tach_url("https://127.0.0.1:443:extra/").is_err());
        assert!(tach_url("https://::1:8080/").is_err());
        assert!(tach_url("https://[::1]:8443/x").is_ok());
        assert!(tach_url("https://example.com:+443/x").is_err());
        assert!(tach_url("https://example.com:443/x").is_ok());
    }

    #[test]
    fn st1118_target_absolute_scheme_hoa_thuong_va_query_khong_path() {
        assert_eq!(
            target_absolute("HtTp://example.com/p?q=1").as_deref(),
            Some("/p?q=1")
        );
        assert_eq!(
            target_absolute("HTTPS://example.com?q=/x").as_deref(),
            Some("/?q=/x")
        );
        assert_eq!(target_absolute("http://host:8080").as_deref(), Some("/"));
        assert_eq!(target_absolute("/origin?x=1"), None);
        assert_eq!(target_absolute("no-slash"), None);
    }
}
