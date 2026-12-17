// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-323b** — tách nguyên văn từ `lib.rs`: URL/authority/Basic auth (R1 headroom).

use std::net::IpAddr;

/// Giao thức của URL — dùng chung `vis_core::parse::url::GiaoThuc` (ST-1236); quyết định
/// cổng mặc định + đường nối (`connect` hay `connect_tls`).
#[doc(hidden)]
pub use vis_core::parse::url::GiaoThuc;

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
    // **ST-1272**: authority không rỗng; fragment bị cấm trong request-target.
    if i == 0 || rest[i..].contains('#') {
        return None;
    }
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
    use vis_core::parse::url::LoiUrl;
    // **ST-314a (W3 H1)**: URL chứa CR/LF/CTL từng chèn được header/request thứ hai vào
    // `request-target` (CRLF injection / request smuggling). Từ chối sớm toàn bộ CTL và
    // khoảng trắng (space lọt vào request-line / authority).
    if url.bytes().any(|b| b <= b' ' || b == 0x7f) {
        return Err("URL chứa ký tự điều khiển hoặc khoảng trắng — từ chối".to_string());
    }
    // **ST-883/ST-1236**: fragment không lên wire; tách scheme/userinfo/authority/target qua
    // `vis_core::parse::url`, ánh xạ lỗi về thông điệp công khai của `vis-http`.
    let url = url.split('#').next().unwrap_or("");
    let phan = vis_core::parse::url::tach_url(url).map_err(|e| match e {
        LoiUrl::SchemeKhongHoTro => format!(
            "chỉ hỗ trợ `http://` hoặc `https://`, được `{}`",
            an_toan(url)
        ),
        LoiUrl::ThieuHostRong => format!("URL thiếu host: `{}`", an_toan(url)),
        LoiUrl::UserinfoSaiDang => {
            "URL userinfo phải dạng `user:pass@host` (Basic auth)".to_string()
        }
        LoiUrl::UserinfoCtl => "URL userinfo chứa ký tự điều khiển".to_string(),
        LoiUrl::Ipv6ThieuDong { authority } => {
            format!("authority IPv6 thiếu `]`: `{authority}`")
        }
        LoiUrl::Ipv6SaiDang { authority } => format!("authority IPv6 sai dạng: `{authority}`"),
        LoiUrl::NhieuHaiCham { authority } => {
            format!("authority chứa `:` phải bọc `[]` (IPv6): `{authority}`")
        }
        LoiUrl::ThieuHost { authority } => format!("URL thiếu host: `{authority}`"),
        LoiUrl::CongKhongHopLe { cong } => {
            format!("cổng `{cong}` không hợp lệ (0..65535)")
        }
        LoiUrl::UserinfoKhongHoTro => {
            unreachable!("vis-http cho phép userinfo (chỉ chuỗi `user:pass` hợp lệ)")
        }
    })?;
    let giao_thuc = phan.giao_thuc;
    if giao_thuc == GiaoThuc::Http && !la_host_loopback(&phan.host) {
        return Err(format!(
            "`http://` chỉ cho phép loopback (`localhost`/`127.0.0.0/8`/`::1`), được `{}`; dùng `https://` cho host ngoài",
            phan.host
        ));
    }
    Ok(UrlHttp {
        giao_thuc,
        userinfo: phan.userinfo,
        host: phan.host,
        cong: phan.cong,
        target: phan.target,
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
        // **ST-1272**: authority rỗng / fragment bị từ chối.
        assert_eq!(target_absolute("http:///x"), None);
        assert_eq!(target_absolute("http://?q=1"), None);
        assert_eq!(target_absolute("http://host/x#f"), None);
    }
}
