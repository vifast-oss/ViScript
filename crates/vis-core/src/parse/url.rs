// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1236 (VD-929 0.9-A A2)** — tách URL `http`/`https` dùng chung cho `vis-http` và
//! `vis-up`: scheme hoa/thường, bỏ fragment, userinfo tuỳ chọn, authority `host[:port]` /
//! IPv6 `[...]`, từ chối nhiều `:` trần hoặc `[` thiếu `]`, cổng thập phân chặt, và chuẩn
//! hoá target (query-only `?q` ⇒ `/?q`). Chính sách loopback/Basic auth/ngoặc lạc ở caller.

use super::so;

/// Giao thức URL — quyết định cổng mặc định và tên scheme chuẩn hoá.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GiaoThuc {
    Http,
    Https,
}

impl GiaoThuc {
    /// Tên scheme chữ thường (`"http"`/`"https"`).
    pub fn ten(self) -> &'static str {
        match self {
            GiaoThuc::Http => "http",
            GiaoThuc::Https => "https",
        }
    }

    /// Cổng mặc định của giao thức (`80`/`443`).
    pub fn cong_mac_dinh(self) -> u16 {
        match self {
            GiaoThuc::Http => 80,
            GiaoThuc::Https => 443,
        }
    }

    /// Nhận diện tiền tố `http://`/`https://` không phân biệt hoa/thường; trả phần sau scheme.
    pub fn tu_tien_to(url: &str) -> Option<(Self, &str)> {
        if url
            .get(..7)
            .is_some_and(|p| p.eq_ignore_ascii_case("http://"))
        {
            Some((GiaoThuc::Http, &url[7..]))
        } else if url
            .get(..8)
            .is_some_and(|p| p.eq_ignore_ascii_case("https://"))
        {
            Some((GiaoThuc::Https, &url[8..]))
        } else {
            None
        }
    }
}

/// URL đã tách theo cú pháp chung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlTach {
    pub giao_thuc: GiaoThuc,
    /// `user:pass` đã tách (chỉ có khi caller cho phép userinfo và đúng dạng `user:pass`).
    pub userinfo: Option<(String, String)>,
    /// Đoạn authority sau khi bỏ userinfo (giữ nguyên chữ, kể cả `[...]`/`:port`).
    pub authority: String,
    /// Host **không** kèm `[]` của IPv6.
    pub host: String,
    /// Host có phải dạng ngoặc vuông `[...]`?
    pub ipv6: bool,
    /// Cổng đã phân giải (mặc định 80/443 theo scheme).
    pub cong: u16,
    /// Target đã chuẩn hoá, luôn bắt đầu `/` (query-only `?q` ⇒ `/?q`).
    pub target: String,
}

/// Lỗi cú pháp URL; caller ánh xạ sang thông điệp công khai riêng của mình.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoiUrl {
    SchemeKhongHoTro,
    UserinfoKhongHoTro,
    UserinfoSaiDang,
    UserinfoCtl,
    Ipv6ThieuDong { authority: String },
    Ipv6SaiDang { authority: String },
    NhieuHaiCham { authority: String },
    ThieuHostRong,
    ThieuHost { authority: String },
    CongKhongHopLe { cong: String },
}

/// Chuẩn hoá `path[?query]`: rỗng ⇒ `/`; bắt đầu `/` giữ nguyên; query-only `?q` ⇒ `/?q`.
pub fn chuan_hoa_target(duong: &str) -> String {
    if duong.is_empty() {
        "/".to_string()
    } else if duong.starts_with('/') {
        duong.to_string()
    } else {
        format!("/{duong}")
    }
}

/// Tách URL `http`/`https` **có** phân tích userinfo `user:pass@` (dùng cho `vis-http`).
pub fn tach_url(url: &str) -> Result<UrlTach, LoiUrl> {
    tach(url, true)
}

/// Tách URL `http`/`https` **từ chối** mọi userinfo `@` (dùng cho `vis-up`).
pub fn tach_url_khong_userinfo(url: &str) -> Result<UrlTach, LoiUrl> {
    tach(url, false)
}

fn tach(url: &str, cho_phep_userinfo: bool) -> Result<UrlTach, LoiUrl> {
    // Bỏ fragment trước khi tách authority/path/query (`#` không lên wire).
    let khong_frag = url.split('#').next().unwrap_or("");
    let Some((giao_thuc, rest)) = GiaoThuc::tu_tien_to(khong_frag) else {
        return Err(LoiUrl::SchemeKhongHoTro);
    };
    let i = rest.find(['/', '?']).unwrap_or(rest.len());
    let (auth_goc, duong) = (&rest[..i], &rest[i..]);
    let (userinfo_raw, authority) = match auth_goc.rsplit_once('@') {
        Some((u, h)) => (Some(u), h),
        None => (None, auth_goc),
    };
    if !cho_phep_userinfo {
        if userinfo_raw.is_some() {
            return Err(LoiUrl::UserinfoKhongHoTro);
        }
    } else {
        // Giữ thứ tự cũ của `vis-http`: authority rỗng báo thiếu host trước khi kiểm userinfo.
        if authority.is_empty() {
            return Err(LoiUrl::ThieuHostRong);
        }
    }
    let userinfo = match userinfo_raw {
        Some(u) => {
            let Some((ten, mat_khau)) = u.split_once(':') else {
                return Err(LoiUrl::UserinfoSaiDang);
            };
            if ten.bytes().any(|b| b < 0x20 || b == 0x7f)
                || mat_khau.bytes().any(|b| b < 0x20 || b == 0x7f)
            {
                return Err(LoiUrl::UserinfoCtl);
            }
            Some((ten.to_string(), mat_khau.to_string()))
        }
        None => None,
    };
    if authority.is_empty() {
        return Err(LoiUrl::ThieuHostRong);
    }
    let (host, ipv6, cong_raw) = if let Some(sau) = authority.strip_prefix('[') {
        let Some((h, sau_dong)) = sau.split_once(']') else {
            return Err(LoiUrl::Ipv6ThieuDong {
                authority: authority.to_string(),
            });
        };
        let c = if sau_dong.is_empty() {
            None
        } else {
            Some(
                sau_dong
                    .strip_prefix(':')
                    .ok_or_else(|| LoiUrl::Ipv6SaiDang {
                        authority: authority.to_string(),
                    })?,
            )
        };
        (h, true, c)
    } else {
        let n = authority.matches(':').count();
        if n == 1 {
            let (h, c) = authority.rsplit_once(':').expect("đã kiểm một dấu `:`");
            (h, false, Some(c))
        } else if n > 1 {
            return Err(LoiUrl::NhieuHaiCham {
                authority: authority.to_string(),
            });
        } else {
            (authority, false, None)
        }
    };
    if host.is_empty() {
        return Err(LoiUrl::ThieuHost {
            authority: authority.to_string(),
        });
    }
    let cong = match cong_raw {
        Some(c) => so::parse_u16(c).ok_or_else(|| LoiUrl::CongKhongHopLe {
            cong: c.to_string(),
        })?,
        None => giao_thuc.cong_mac_dinh(),
    };
    Ok(UrlTach {
        giao_thuc,
        userinfo,
        authority: authority.to_string(),
        host: host.to_string(),
        ipv6,
        cong,
        target: chuan_hoa_target(duong),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tach_url_day_du_scheme_userinfo_ipv6_fragment_query() {
        let u = tach_url("HTTPS://user:pass@example.com:8443/a?b=1#frag").unwrap();
        assert_eq!(u.giao_thuc, GiaoThuc::Https);
        assert_eq!(u.userinfo, Some(("user".to_string(), "pass".to_string())));
        assert_eq!(u.authority, "example.com:8443");
        assert_eq!(u.host, "example.com");
        assert!(!u.ipv6);
        assert_eq!(u.cong, 8443);
        assert_eq!(u.target, "/a?b=1");

        let u = tach_url("http://[::1]:8080/x").unwrap();
        assert!(u.ipv6);
        assert_eq!(u.host, "::1");
        assert_eq!(u.cong, 8080);
        let u = tach_url("https://example.com?x=1#f").unwrap();
        assert_eq!(
            (u.host.as_str(), u.target.as_str()),
            ("example.com", "/?x=1")
        );
        assert_eq!(u.cong, 443);

        let u = tach_url_khong_userinfo("https://example.com?x=1").unwrap();
        assert!(u.userinfo.is_none());
        assert_eq!(u.target, "/?x=1");
    }

    #[test]
    fn tach_url_tu_choi_scheme_userinfo_ipv6_va_cong() {
        assert_eq!(tach_url("ftp://x/"), Err(LoiUrl::SchemeKhongHoTro));
        assert_eq!(
            tach_url_khong_userinfo("https://u:p@x/"),
            Err(LoiUrl::UserinfoKhongHoTro)
        );
        assert_eq!(
            tach_url("http://user@127.0.0.1/"),
            Err(LoiUrl::UserinfoSaiDang)
        );
        assert_eq!(
            tach_url("http://user:pa\r\nss@127.0.0.1/"),
            Err(LoiUrl::UserinfoCtl)
        );
        assert!(matches!(
            tach_url("https://[::1/x"),
            Err(LoiUrl::Ipv6ThieuDong { .. })
        ));
        assert!(matches!(
            tach_url("https://[::1]extra/x"),
            Err(LoiUrl::Ipv6SaiDang { .. })
        ));
        assert!(matches!(
            tach_url("https://::1/x"),
            Err(LoiUrl::NhieuHaiCham { .. })
        ));
        assert_eq!(tach_url("https:///x"), Err(LoiUrl::ThieuHostRong));
        assert!(matches!(
            tach_url("https://:443/x"),
            Err(LoiUrl::ThieuHost { .. })
        ));
        assert!(matches!(
            tach_url("https://example.com:+443/x"),
            Err(LoiUrl::CongKhongHopLe { .. })
        ));
        assert!(matches!(
            tach_url("https://example.com:99999/x"),
            Err(LoiUrl::CongKhongHopLe { .. })
        ));
    }

    #[test]
    fn chuan_hoa_target_query_only_va_rong() {
        assert_eq!(chuan_hoa_target(""), "/");
        assert_eq!(chuan_hoa_target("?q=1"), "/?q=1");
        assert_eq!(chuan_hoa_target("/a?q=1"), "/a?q=1");
    }
}
