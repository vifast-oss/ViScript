// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-323b** — tách nguyên văn từ `lib.rs`: request/redirect/error helpers (R1 headroom).

use crate::header::DauHttp;
use crate::url::{tach_url, GiaoThuc, UrlHttp};

/// **ST-883** — method an toàn để thử lại khi kết nối idle chết (idempotent).
#[doc(hidden)]
pub fn la_idempotent(method: &str) -> bool {
    matches!(
        method,
        "GET" | "HEAD" | "PUT" | "DELETE" | "OPTIONS" | "TRACE"
    )
}

/// Chuẩn hoá path+query: bỏ `.`/`..`, giữ `/` đầu, segment rỗng giữa và query; `..` vượt gốc bị kẹp.
pub(crate) fn chuan_hoa_target(target: &str) -> String {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    // **ST-1065**: `.`/`..` cuối path cần `/` cuối như RFC 3986 §5.2.4; `/` cuối đã sinh segment rỗng.
    let trailing = matches!(path.rsplit('/').next(), Some("." | ".."));
    let mut seg: Vec<&str> = Vec::new();
    for (i, p) in path.split('/').enumerate() {
        match p {
            "" if i == 0 => {}
            "." => {}
            ".." => {
                seg.pop();
            }
            x => seg.push(x),
        }
    }
    let mut out = format!("/{}", seg.join("/"));
    if trailing && out != "/" {
        out.push('/');
    }
    if !query.is_empty() {
        out.push('?');
        out.push_str(query);
    }
    out
}

/// Ghép `Location` với URL hiện tại (RFC 3986 mức đơn giản). `None` = **không theo** (rỗng/fragment
/// thuần, hoặc URL sau khi chuẩn hoá **trùng** URL cũ ⇒ tránh vòng). `Err` = `Location` không hỗ trợ,
/// hoặc **hạ cấp** HTTPS → HTTP (VS3-4a, Q2 (3)).
#[doc(hidden)]
pub fn noi_location(u: &UrlHttp, location: &str) -> Result<Option<String>, String> {
    // **ST-997** — scheme không phân biệt hoa/thường (RFC 3986 §3.1), chuẩn hoá tiền tố về
    // chữ thường trước khi `tach_url`; giữ nguyên rào chặn hạ cấp HTTPS → HTTP cho mọi biến thể.
    let la_http = location
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("http://"));
    let la_https = location
        .get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("https://"));
    if la_http || la_https {
        if u.giao_thuc == GiaoThuc::Https && la_http {
            return Err("không cho phép chuyển hướng HTTPS → HTTP".to_string());
        }
        let chuan = if la_http {
            format!("http://{}", &location[7..])
        } else {
            format!("https://{}", &location[8..])
        };
        let moi = tach_url(&chuan)?;
        return Ok(Some(moi.url_voi_target(&chuan_hoa_target(&moi.target))));
    }
    // Fragment không gửi lên server; `#f` một mình ⇒ cùng URL ⇒ không theo.
    let loc = location.split('#').next().unwrap_or("");
    if loc.is_empty() {
        return Ok(None);
    }
    // **ST-997** — network-path reference `//authority/path` (RFC 3986 §4.2): giữ scheme
    // của base, thay authority; `//` rỗng/`///` giữ hành vi path cũ.
    if let Some(rest) = loc.strip_prefix("//") {
        if !rest.is_empty() && !rest.starts_with(['/', '?']) {
            let moi = tach_url(&format!("{}:{loc}", u.giao_thuc.ten()))?;
            return Ok(Some(moi.url_voi_target(&chuan_hoa_target(&moi.target))));
        }
    }
    let moi = if loc.starts_with('?') {
        // Query-only: giữ **path cũ**, thay query.
        let path = u.target.split('?').next().unwrap_or("/");
        format!("{path}{loc}")
    } else if loc.starts_with('/') {
        chuan_hoa_target(loc)
    } else {
        // Tương đối theo **thư mục** của target hiện tại.
        let path = u.target.split('?').next().unwrap_or("/");
        let thu_muc = path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        chuan_hoa_target(&format!("{thu_muc}/{loc}"))
    };
    Ok(Some(u.url_voi_target(&moi)))
}

/// Lỗi tầng HTTP kèm cờ **có nên thử lại một lần** trên kết nối mới (chỉ khi lỗi đến từ kết nối
/// idle đã bị server đóng, không phải lỗi cú pháp/timeout).
pub(crate) struct LoiHttp {
    pub(crate) thong_diep: String,
    pub(crate) retry_duoc: bool,
}

impl LoiHttp {
    pub(crate) fn khong_thu_lai(s: impl Into<String>) -> Self {
        Self {
            thong_diep: s.into(),
            retry_duoc: false,
        }
    }

    pub(crate) fn ket_noi(s: impl Into<String>) -> Self {
        Self {
            thong_diep: s.into(),
            retry_duoc: true,
        }
    }
}

impl From<String> for LoiHttp {
    fn from(s: String) -> Self {
        Self::khong_thu_lai(s)
    }
}

/// Lỗi `read` do hết giờ **không** thử lại (đã dùng hết hạn); lỗi kết nối khác thì thử lại được.
pub(crate) fn loi_doc(e: String) -> LoiHttp {
    if e.contains("quá thời gian") {
        LoiHttp::khong_thu_lai(e)
    } else {
        LoiHttp::ket_noi(e)
    }
}

/// Kết quả một response GET: `(status, Location, headers, body, giữ_kết_nối, set-cookie)`.
pub(crate) type KetQuaGet = (
    u16,
    Option<String>,
    Vec<(String, String)>,
    Vec<u8>,
    bool,
    Vec<String>,
);
/// Kết quả một response HEAD: `(status, headers, giữ_kết_nối)`.
pub(crate) type KetQuaHead = (u16, Vec<(String, String)>, bool);

/// Header phụ của request (không log): Basic auth + Cookie.
#[derive(Clone, Copy, Default)]
pub(crate) struct HeaderThem<'a> {
    pub(crate) auth: Option<&'a str>,
    pub(crate) cookie: Option<&'a str>,
}

/// Ghép request HTTP/1.1; `auth`/`cookie` chỉ là giá trị header (không log).
pub(crate) fn yeu_cau_http(
    method: &str,
    target: &str,
    authority: &str,
    them: HeaderThem<'_>,
) -> String {
    let mut req =
        format!("{method} {target} HTTP/1.1\r\nHost: {authority}\r\nConnection: keep-alive\r\n");
    if method == "GET" {
        req.push_str("Accept-Encoding: gzip\r\n");
    }
    if let Some(a) = them.auth {
        req.push_str("Authorization: ");
        req.push_str(a);
        req.push_str("\r\n");
    }
    if let Some(c) = them.cookie {
        req.push_str("Cookie: ");
        req.push_str(c);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    req
}

/// **Sóng 119 (VD-516)** — ghép request HTTP/1.1 có **thân** và header người dùng.
///
/// `headers` bị lọc: tên phải là token ASCII không chứa `:`/CR/LF; giá trị không chứa CR/LF;
/// các header khung (`host`, `content-length`, `connection`, `transfer-encoding`) do client
/// tự sinh nên **bỏ qua** mục người dùng trùng tên (không cho ghi đè). Trả `Err` cho header
/// không hợp lệ (chống header injection), không panic.
/// **Sóng 119 (VD-516)** — kiểm header người dùng **trước** khi mở kết nối (chống header
/// injection ngay cả khi host không tới được). Tên là token ASCII; giá trị không CR/LF; header
/// khung (`host`/`content-length`/`connection`/`transfer-encoding`) được phép xuất hiện nhưng
/// builder sẽ **bỏ qua**.
pub(crate) fn kiem_header_nguoi_dung(headers: &[(String, String)]) -> Result<(), String> {
    for (k, v) in headers {
        if !la_token_header(k) {
            return Err(format!("header tên không hợp lệ: `{k}`"));
        }
        if v.contains('\r') || v.contains('\n') {
            return Err(format!("header `{k}` chứa CR/LF (bị từ chối)"));
        }
        // **ST-1139/ST-1164**: field-value RFC 9110 không chứa CTL trừ HTAB.
        if co_ctl_header(v) {
            return Err(format!("header `{k}` chứa ký tự điều khiển (bị từ chối)"));
        }
    }
    Ok(())
}

/// **ST-1164** — giá trị header chứa CTL ngoài HTAB (0x00..=0x1F trừ 0x09, và 0x7F)?
/// Dùng chung request/response/client/server để chặn cả ba đường.
pub(crate) fn co_ctl_header(v: &str) -> bool {
    v.bytes().any(|b| (b < 0x20 && b != b'\t') || b == 0x7f)
}

/// **ST-1128** — quy tắc method dùng chung client/async/server/builder:
/// không rỗng, ký tự ASCII hoa hoặc `-` (RFC token rút gọn khớp server hiện hữu).
pub(crate) fn la_method_hop_le(m: &str) -> bool {
    !m.is_empty() && m.bytes().all(|b| b.is_ascii_uppercase() || b == b'-')
}

pub(crate) fn yeu_cau_http_than(
    method: &str,
    target: &str,
    authority: &str,
    them: HeaderThem<'_>,
    headers: &[(String, String)],
    body: &[u8],
) -> Result<String, String> {
    if !la_method_hop_le(method) {
        return Err(format!("HTTP method không hợp lệ: `{method}`"));
    }
    kiem_header_nguoi_dung(headers)?;
    let mut req =
        format!("{method} {target} HTTP/1.1\r\nHost: {authority}\r\nConnection: keep-alive\r\n");
    // Giải nén phản hồi cho mọi method có thân trả về.
    req.push_str("Accept-Encoding: gzip\r\n");
    if let Some(a) = them.auth {
        req.push_str("Authorization: ");
        req.push_str(a);
        req.push_str("\r\n");
    }
    if let Some(c) = them.cookie {
        req.push_str("Cookie: ");
        req.push_str(c);
        req.push_str("\r\n");
    }
    for (k, v) in headers {
        let kl = k.to_ascii_lowercase();
        // **ST-1139**: không phát trùng `Authorization`/`Cookie` khi builder đã tự sinh từ
        // userinfo URL / cookie jar.
        let trung = matches!(
            kl.as_str(),
            "host" | "content-length" | "connection" | "transfer-encoding"
        ) || (them.auth.is_some() && kl == "authorization")
            || (them.cookie.is_some() && kl == "cookie");
        if trung {
            continue;
        }
        req.push_str(k);
        req.push_str(": ");
        req.push_str(v);
        req.push_str("\r\n");
    }
    if !body.is_empty() {
        req.push_str("Content-Length: ");
        req.push_str(&body.len().to_string());
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    // Thân đi sau header; `String` là UTF-8 nên nối trực tiếp an toàn theo byte.
    req.push_str(
        std::str::from_utf8(body).map_err(|_| "thân request không phải UTF-8".to_string())?,
    );
    Ok(req)
}

/// Token header hợp lệ theo RFC 9110 (tập ASCII đơn giản, không `:`/khoảng trắng/CR/LF).
pub(crate) fn la_token_header(s: &str) -> bool {
    !s.is_empty()
        && s.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'!' | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'-'
                        | b'.'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'|'
                        | b'~'
                )
        })
}

pub(crate) fn set_cookie_cua(d: &DauHttp) -> Vec<String> {
    d.headers
        .iter()
        .filter(|(k, _)| k == "set-cookie")
        .map(|(_, v)| v.clone())
        .collect()
}

/// Header `(tên, giá trị)` gửi kèm h2 (đã hạ tên; giá trị không log).
#[doc(hidden)]
pub fn header_h2(auth: Option<&str>, cookie: Option<&str>) -> Vec<(String, String)> {
    let mut hs = Vec::new();
    if let Some(a) = auth {
        hs.push(("authorization".to_string(), a.to_string()));
    }
    if let Some(c) = cookie {
        hs.push(("cookie".to_string(), c.to_string()));
    }
    hs
}

/// **ST-1150** — ghép header H2 người dùng + auth/cookie tự sinh: bỏ header khung và bỏ
/// `authorization`/`cookie` người dùng khi builder đã tự sinh (đồng bộ H1 ST-1139).
pub(crate) fn header_h2_nguoi_dung(
    nguoi: &[(String, String)],
    auth: Option<&str>,
    cookie: Option<&str>,
) -> Vec<(String, String)> {
    let mut hs = Vec::with_capacity(nguoi.len() + 2);
    for (k, v) in nguoi {
        let kl = k.to_ascii_lowercase();
        let trung = matches!(
            kl.as_str(),
            "host" | "content-length" | "connection" | "transfer-encoding"
        ) || (auth.is_some() && kl == "authorization")
            || (cookie.is_some() && kl == "cookie");
        if !trung {
            hs.push((kl, v.clone()));
        }
    }
    hs.extend(header_h2(auth, cookie));
    hs
}

/// **ST-1021** — giá trị header duy nhất theo RFC (Location/Content-Encoding trên h2):
/// lặp cùng giá trị ⇒ Ok, lặp khác giá trị ⇒ Err thay vì lặng lẽ lấy dòng đầu.
pub(crate) fn header_gia_tri_duy_nhat(
    headers: &[(String, String)],
    ten: &str,
) -> Result<Option<String>, String> {
    let mut it = headers
        .iter()
        .filter(|(k, _)| k.eq_ignore_ascii_case(ten))
        .map(|(_, v)| v.trim().to_string());
    let Some(first) = it.next() else {
        return Ok(None);
    };
    if it.any(|v| v != first) {
        return Err(format!("{ten} lặp khác giá trị"));
    }
    Ok(Some(first))
}

/// **ST-1025** — như `header_gia_tri_duy_nhat` nhưng so không phân biệt hoa/thường
/// (Content-Encoding là token không phân biệt hoa/thường; đồng bộ với h1 đã lowercase).
pub(crate) fn header_gia_tri_ce(headers: &[(String, String)]) -> Result<Option<String>, String> {
    let mut it = headers
        .iter()
        .filter(|(k, _)| k.eq_ignore_ascii_case("content-encoding"))
        .map(|(_, v)| v.trim().to_ascii_lowercase());
    let Some(first) = it.next() else {
        return Ok(None);
    };
    if it.any(|v| v != first) {
        return Err("content-encoding lặp khác giá trị".to_string());
    }
    Ok(Some(first))
}

#[cfg(test)]
mod tests_1128 {
    use super::*;

    #[test]
    fn st1139_chan_ctl_va_khong_phat_trung_auth_cookie() {
        for bad in ["a\x01b", "a\x7fb", "a\x00b", "a\x1fb"] {
            let hs = vec![("X-Test".to_string(), bad.to_string())];
            assert!(kiem_header_nguoi_dung(&hs).is_err(), "{bad:?}");
            assert!(
                yeu_cau_http_than("GET", "/", "x", HeaderThem::default(), &hs, b"").is_err(),
                "{bad:?}"
            );
        }
        let ok = vec![("X-Test".to_string(), "a\tb".to_string())];
        assert!(kiem_header_nguoi_dung(&ok).is_ok());
        assert!(kiem_header_nguoi_dung(&[("X-Test".into(), "giá trị".into())]).is_ok());

        let hs = vec![
            ("Authorization".into(), "Bearer USER".into()),
            ("cookie".into(), "u=2".into()),
            ("X-Ok".into(), "1".into()),
        ];
        let them = HeaderThem {
            auth: Some("Bearer JAR"),
            cookie: Some("sid=1"),
        };
        let req = yeu_cau_http_than("POST", "/", "x", them, &hs, b"").unwrap();
        assert_eq!(req.matches("Authorization:").count(), 1, "{req}");
        assert!(req.contains("Authorization: Bearer JAR\r\n"), "{req}");
        assert!(!req.contains("Bearer USER"), "{req}");
        assert_eq!(req.matches("Cookie:").count(), 1, "{req}");
        assert!(req.contains("Cookie: sid=1\r\n"), "{req}");
        assert!(!req.contains("u=2"), "{req}");
        assert!(req.contains("X-Ok: 1\r\n"), "{req}");

        // Không có userinfo/jar thì header người dùng Authorization/Cookie vẫn được giữ.
        let req = yeu_cau_http_than(
            "POST",
            "/",
            "x",
            HeaderThem::default(),
            &[("Authorization".into(), "Bearer USER".into())],
            b"",
        )
        .unwrap();
        assert!(req.contains("Authorization: Bearer USER\r\n"), "{req}");

        // **ST-1150**: H2 cũng lọc trùng auth/cookie và header khung.
        let hs = header_h2_nguoi_dung(
            &[
                ("Authorization".into(), "Bearer USER".into()),
                ("Cookie".into(), "u=2".into()),
                ("Host".into(), "evil".into()),
                ("X-Ok".into(), "1".into()),
            ],
            Some("Bearer JAR"),
            Some("sid=1"),
        );
        assert_eq!(
            hs.iter().filter(|(k, _)| k == "authorization").count(),
            1,
            "{hs:?}"
        );
        assert!(hs.contains(&("authorization".into(), "Bearer JAR".into())));
        assert_eq!(
            hs.iter().filter(|(k, _)| k == "cookie").count(),
            1,
            "{hs:?}"
        );
        assert!(hs.contains(&("cookie".into(), "sid=1".into())));
        assert!(!hs.iter().any(|(k, _)| k == "host"), "{hs:?}");
        assert!(hs.contains(&("x-ok".into(), "1".into())));
    }

    #[test]
    fn st1128_method_hop_le_dong_bo_va_builder() {
        for ok in ["GET", "POST", "M-SEARCH", "X-CUSTOM"] {
            assert!(la_method_hop_le(ok), "{ok}");
            assert!(
                yeu_cau_http_than(ok, "/", "x", HeaderThem::default(), &[], b"").is_ok(),
                "{ok}"
            );
        }
        for bad in ["", "get", "GET POST", "G/T", "X-CUSTOM1", "M-SEARCH\r\n"] {
            assert!(!la_method_hop_le(bad), "{bad:?}");
            assert!(
                yeu_cau_http_than(bad, "/", "x", HeaderThem::default(), &[], b"").is_err(),
                "{bad:?}"
            );
        }
    }
}
