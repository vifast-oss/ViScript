// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-323b** — tách nguyên văn từ `lib.rs`: HTTP/1.1 + h2 client (R1 headroom).

use std::time::{Duration, Instant};

use vis_core::host::NetHost;

use crate::header::{con_lai_ms, doc_header_day_du, ghep_chunked, tim_header, DauHttp};
use crate::request::{
    header_gia_tri_ce, header_gia_tri_duy_nhat, header_h2, la_idempotent, loi_doc, noi_location,
    set_cookie_cua, yeu_cau_http, yeu_cau_http_than_bytes, HeaderThem, KetQuaGet, KetQuaHead,
    LoiHttp,
};
use crate::url::{tach_url, GiaoThuc, UrlHttp};
use crate::{MAX_HEADER, MAX_HTTP};

/// Xử lý một response HTTP/2 (status/Location/body) theo đúng luật redirect của HTTP/1.1.
fn xu_ly_h2(
    net: &mut dyn NetHost,
    u: &UrlHttp,
    path: &str,
    kq: vis_core::host::KetQuaHttp2,
    so: &mut u8,
    hien_tai: &mut String,
    da_thu_lai: &mut bool,
) -> Result<Option<String>, String> {
    let set_cookie: Vec<String> = kq
        .headers
        .iter()
        .filter(|(k, _)| k.eq_ignore_ascii_case("set-cookie"))
        .map(|(_, v)| v.clone())
        .collect();
    if let Some(j) = net.cookie_jar() {
        j.nhan_set_cookie(&u.host, path, &set_cookie);
    }
    if (300..400).contains(&kq.status) && kq.status != 304 {
        let Some(loc) = header_gia_tri_duy_nhat(&kq.headers, "location")? else {
            return Err(format!("HTTP {}", kq.status));
        };
        let Some(url) = noi_location(u, &loc)? else {
            return Err(format!("HTTP {}", kq.status));
        };
        *so += 1;
        if *so > 5 {
            return Err("quá 5 lần chuyển hướng HTTP (tối đa 5)".to_string());
        }
        *hien_tai = url;
        *da_thu_lai = false;
        return Ok(None);
    }
    if !(200..300).contains(&kq.status) {
        return Err(format!("HTTP {}", kq.status));
    }
    let ce = header_gia_tri_ce(&kq.headers)?;
    let body = crate::header::giai_nen_than(&kq.body, ce.as_deref())?;
    Ok(Some(String::from_utf8_lossy(&body).into_owned()))
}

pub(crate) fn than_byte(status: u16, raw: &[u8], ce: Option<&str>) -> Result<Vec<u8>, LoiHttp> {
    if (200..300).contains(&status) {
        crate::header::giai_nen_than(raw, ce).map_err(LoiHttp::khong_thu_lai)
    } else {
        Ok(raw.to_vec())
    }
}

/// Gửi GET + đọc **một** phản hồi (đã nối). Trả `(status, Location, body, giữ_kết_nối, set-cookie)`.
///
/// `han` là deadline **chung của cả lời gọi** (do `http_get` tạo một lần); `timeout` chỉ dùng để
/// giữ nguyên thông điệp lỗi lịch sử. Mỗi lần đọc chỉ dùng phần thời gian **còn lại** tới `han`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn doc_http_mot(
    net: &mut dyn NetHost,
    tay: &str,
    authority: &str,
    target: &str,
    han: Instant,
    timeout: u64,
    method: &str,
    user_headers: &[(String, String)],
    body: &[u8],
    them: HeaderThem<'_>,
) -> Result<KetQuaGet, LoiHttp> {
    let req = yeu_cau_http_than_bytes(method, target, authority, them, user_headers, body)
        .map_err(LoiHttp::khong_thu_lai)?;
    net.write(tay, &req).map_err(LoiHttp::ket_noi)?;
    let mut du: Vec<u8> = Vec::new();
    let mut info: Option<DauHttp> = None;
    let mut h = 0usize;
    let mut so_tam: u8 = 0;
    loop {
        if let Some(d) = &info {
            if d.chunked {
                if let Some((body, dung)) = ghep_chunked(&du[h..])? {
                    // Còn byte lạ sau chunk cuối ⇒ không tái dùng (tránh lệch frame).
                    let giu = d.giu_ket_noi && h + dung == du.len();
                    let body_b = than_byte(d.status, &body, d.content_encoding.as_deref())?;
                    return Ok((
                        d.status,
                        d.location.clone(),
                        d.headers.clone(),
                        body_b,
                        giu,
                        set_cookie_cua(d),
                    ));
                }
            } else if let Some(n) = d.cl {
                if du.len() >= h + n {
                    let cuoi = (h + n).min(du.len());
                    let giu = d.giu_ket_noi && cuoi == du.len();
                    let raw = &du[h..cuoi];
                    let body_b = than_byte(d.status, raw, d.content_encoding.as_deref())?;
                    return Ok((
                        d.status,
                        d.location.clone(),
                        d.headers.clone(),
                        body_b,
                        giu,
                        set_cookie_cua(d),
                    ));
                }
            }
        }
        let con = con_lai_ms(han).ok_or_else(|| {
            LoiHttp::khong_thu_lai(format!(
                "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
                timeout.max(1)
            ))
        })?;
        // Giữ nguyên clamp 2 000 ms **mỗi lần đọc** (VD-183) — không nới, không bỏ.
        let doc = net.read(tay, 16 * 1024, con.clamp(1, 2_000)).map_err(|e| {
            let l = loi_doc(e);
            if du.is_empty() && info.is_none() && so_tam == 0 {
                l
            } else {
                // Đã nhận một phần phản hồi ⇒ không retry (tránh xử lý trùng).
                LoiHttp::khong_thu_lai(l.thong_diep)
            }
        })?;
        if doc.is_empty() {
            let d = match info {
                Some(d) => d,
                None if du.is_empty() && so_tam == 0 => {
                    return Err(LoiHttp::ket_noi(
                        "phản hồi HTTP không đủ header (kết nối đóng sớm)",
                    ));
                }
                None => {
                    // Đã nhận byte/đáp tạm 1xx ⇒ không retry.
                    return Err(LoiHttp::khong_thu_lai(
                        "phản hồi HTTP không đủ header (kết nối đóng sớm)",
                    ));
                }
            };
            let set = set_cookie_cua(&d);
            if d.chunked {
                return match ghep_chunked(&du[h..])? {
                    Some((body, _)) => {
                        let body_b = than_byte(d.status, &body, d.content_encoding.as_deref())?;
                        Ok((d.status, d.location, d.headers.clone(), body_b, false, set))
                    }
                    None => Err(LoiHttp::khong_thu_lai(
                        "chunked: kết nối đóng khi chưa đủ chunk",
                    )),
                };
            }
            return match d.cl {
                Some(n) if du.len() < h + n => Err(LoiHttp::khong_thu_lai(format!(
                    "Content-Length {n} nhưng mới đọc {} byte (kết nối đóng sớm)",
                    du.len() - h
                ))),
                Some(n) => {
                    let raw = &du[h..h + n];
                    let body_b = than_byte(d.status, raw, d.content_encoding.as_deref())?;
                    Ok((
                        d.status,
                        d.location,
                        d.headers.clone(),
                        body_b,
                        false,
                        set.clone(),
                    ))
                }
                None => {
                    let raw = &du[h..];
                    let body_b = than_byte(d.status, raw, d.content_encoding.as_deref())?;
                    Ok((
                        d.status,
                        d.location,
                        d.headers.clone(),
                        body_b,
                        false,
                        set.clone(),
                    ))
                }
            };
        }
        du.extend_from_slice(&doc);
        if info.is_none() {
            // **ST-998**: đáp tạm 1xx không có thân — bỏ đúng khối header rồi parse lại
            // **ngay trên buffer hiện có** (đáp cuối có thể đã nằm cùng lần đọc).
            // Trần `MAX_HEADER` giữ nguyên cho từng khối (ST-345a): mỗi đáp tạm tự nó
            // không vượt trần, phần còn lại chưa đủ dấu kết vẫn bị chặn ở kiểm dưới.
            while let Some(i) = tim_header(&du) {
                // **ST-345a (VD-351, #25)**: dấu kết có thể nằm ở lần đọc sau 64 KiB — cap phải
                // chặn cả ở nhánh **đã thấy** `\r\n\r\n`, không chỉ nhánh chưa thấy (dải lọt
                // ~65 537–80 000 byte với read 16 KiB). HTTP/2 (`h2_core.rs`) đã làm đúng.
                if i > MAX_HEADER {
                    return Err(LoiHttp::khong_thu_lai(format!(
                        "phản hồi HTTP header quá lớn (> {MAX_HEADER} byte)"
                    )));
                }
                h = i + 4;
                let d = doc_header_day_du(&du[..i])?;
                if crate::header::la_dap_tam_1xx(d.status) {
                    so_tam += 1;
                    if so_tam > crate::header::MAX_DAP_TAM_1XX {
                        return Err(LoiHttp::khong_thu_lai(format!(
                            "quá {} đáp tạm HTTP 1xx",
                            crate::header::MAX_DAP_TAM_1XX
                        )));
                    }
                    du.drain(..h);
                    h = 0;
                    continue;
                }
                info = Some(d);
                break;
            }
            if info.is_none() && du.len() > MAX_HEADER {
                return Err(LoiHttp::khong_thu_lai(format!(
                    "phản hồi HTTP header quá lớn (> {MAX_HEADER} byte)"
                )));
            }
            // **ST-953 (H4)**: 204/304/101 cuối không có thân — trả ngay thay vì chờ CL
            // (1xx tạm đã bị bỏ ở vòng trên, không tới được đây).
            // **ST-984/ST-993**: HEAD cũng không có thân dù server gửi `Content-Length`
            // của GET (kể cả giá trị > trần 8 MiB) — trả ngay với thân rỗng, chỉ tái dùng
            // khi sạch byte dư sau header. Trần CL chỉ áp cho đáp thực sự có thân.
            if let Some(d0) = &info {
                if crate::header::khong_co_than(d0.status) || method.eq_ignore_ascii_case("HEAD") {
                    let giu = d0.giu_ket_noi && du.len() == h;
                    return Ok((
                        d0.status,
                        d0.location.clone(),
                        d0.headers.clone(),
                        Vec::new(),
                        giu,
                        set_cookie_cua(d0),
                    ));
                }
                if let Some(n) = d0.cl {
                    if n > MAX_HTTP {
                        return Err(LoiHttp::khong_thu_lai(format!(
                            "phản hồi vượt giới hạn {MAX_HTTP} byte (8 MiB)"
                        )));
                    }
                }
            }
        }
        if info.is_some() && du.len().saturating_sub(h) > MAX_HTTP {
            return Err(LoiHttp::khong_thu_lai(format!(
                "phản hồi vượt giới hạn {MAX_HTTP} byte (8 MiB)"
            )));
        }
    }
}

/// `http.get`/`get_timeout` — nối qua `NetHost`, chạy giao thức, **trả kết nối về pool** khi response
/// cho phép keep-alive; lỗi/hết giờ đóng ngay. Vẫn one-shot với host không có pool.
///
/// **ST-265 (VD-250, #148)**: một deadline monotonic duy nhất cho **toàn bộ** lời gọi — tính ở đây
/// một lần, truyền xuống connect và từng hop `doc_http_mot`; **không** đặt lại khi chuyển hướng.
/// **VS3-4b**: kết nối idle lấy từ pool có thể đã bị server đóng ⇒ thử lại **một lần** trên kết nối
/// mới (GET idempotent), không tính là redirect.
pub fn http_get(net: &mut dyn NetHost, url: &str, timeout_ms: u64) -> Result<String, String> {
    let timeout = timeout_ms.max(1);
    let han = Instant::now() + Duration::from_millis(timeout);
    let mut hien_tai = url.to_string();
    let mut so = 0u8;
    let mut da_thu_lai = false;
    loop {
        let u = tach_url(&hien_tai)?;
        let authority = u.authority();
        let la_https = u.giao_thuc == GiaoThuc::Https;
        let path = u.target.split('?').next().unwrap_or("/");
        let auth = u.authorization();
        let cookie = net
            .cookie_jar()
            .and_then(|j| j.header(&u.host, path, la_https));
        // Connect chỉ được dùng phần thời gian còn lại; hết hạn ⇒ lỗi, không mở kết nối mới.
        let con = con_lai_ms(han).ok_or_else(|| {
            format!(
                "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
                timeout.max(1)
            )
        })?;
        // **VS3-4b2**: thử HTTP/2 (ALPN) trước; `None` ⇒ fallback HTTP/1.1 trên cùng kết nối TLS.
        if la_https {
            let hs = header_h2(auth.as_deref(), cookie.as_deref());
            if let Some(kq) = net.http2_get(&u.dia_chi(), &u.target, "GET", &hs, con)? {
                net.ghi_nhat_ky(&format!(
                    "NET {} GET {authority}{}",
                    u.giao_thuc.ten(),
                    u.target
                ));
                if let Some(body) =
                    xu_ly_h2(net, &u, path, kq, &mut so, &mut hien_tai, &mut da_thu_lai)?
                {
                    return Ok(body);
                }
                continue;
            }
        }
        // **VS3-4a**: `https://` đi qua TLS của host; **VS3-4b**: dùng lại kết nối idle nếu có.
        let (tay, tai_su_dung) = net.connect_http(&u.dia_chi(), la_https, !da_thu_lai, con)?;
        net.ghi_nhat_ky(&format!(
            "NET {} GET {authority}{}",
            u.giao_thuc.ten(),
            u.target
        ));
        let kq = doc_http_mot(
            net,
            &tay,
            &authority,
            &u.target,
            han,
            timeout,
            "GET",
            &[],
            b"",
            HeaderThem {
                auth: auth.as_deref(),
                cookie: cookie.as_deref(),
            },
        );
        match kq {
            Ok((status, location, _headers, body, giu_lai, set_cookie)) => {
                if let Some(j) = net.cookie_jar() {
                    j.nhan_set_cookie(&u.host, path, &set_cookie);
                }
                let _ = net.tra_http(&tay, giu_lai);
                // **ST-997**: 304 không phải redirect (RFC 9110 §15.4) ⇒ Err("HTTP 304").
                if (300..400).contains(&status) && status != 304 {
                    let Some(loc) = location else {
                        return Err(format!("HTTP {status}"));
                    };
                    let Some(url) = noi_location(&u, &loc)? else {
                        // `Location` rỗng/fragment cùng URL ⇒ **trả mã gốc**, không lỗi, không theo.
                        return Err(format!("HTTP {status}"));
                    };
                    so += 1;
                    if so > 5 {
                        return Err("quá 5 lần chuyển hướng HTTP (tối đa 5)".to_string());
                    }
                    hien_tai = url;
                    da_thu_lai = false;
                    continue;
                }
                if !(200..300).contains(&status) {
                    return Err(format!("HTTP {status}"));
                }
                return Ok(String::from_utf8_lossy(&body).into_owned());
            }
            Err(e) => {
                let _ = net.tra_http(&tay, false);
                if tai_su_dung && !da_thu_lai && e.retry_duoc {
                    da_thu_lai = true;
                    continue;
                }
                return Err(e.thong_diep);
            }
        }
    }
}

/// `HEAD` — gửi `HEAD`, chỉ đọc **header**, trả `(status, headers, giữ_kết_nối)`. **Không** đọc thân
/// (kể cả khi server gửi `Content-Length`/chunked); **không** theo redirect (trả mã gốc + `Location`),
/// khớp tài liệu “redirect chỉ GET”.
fn head_mot(
    net: &mut dyn NetHost,
    tay: &str,
    authority: &str,
    target: &str,
    han: Instant,
    timeout: u64,
    them: HeaderThem<'_>,
) -> Result<KetQuaHead, LoiHttp> {
    let req = yeu_cau_http("HEAD", target, authority, them);
    net.write(tay, req.as_bytes()).map_err(LoiHttp::ket_noi)?;
    let mut du: Vec<u8> = Vec::new();
    let mut so_tam: u8 = 0;
    loop {
        let con = con_lai_ms(han).ok_or_else(|| {
            LoiHttp::khong_thu_lai(format!(
                "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
                timeout.max(1)
            ))
        })?;
        // Giữ nguyên clamp 2 000 ms **mỗi lần đọc** (VD-183) — không nới, không bỏ.
        let doc = net.read(tay, 16 * 1024, con.clamp(1, 2_000)).map_err(|e| {
            let l = loi_doc(e);
            if du.is_empty() && so_tam == 0 {
                l
            } else {
                // Đã nhận một phần phản hồi/1xx ⇒ không retry.
                LoiHttp::khong_thu_lai(l.thong_diep)
            }
        })?;
        if doc.is_empty() {
            let Some(i) = tim_header(&du) else {
                let msg = "phản hồi HTTP không đủ header (kết nối đóng sớm)";
                return Err(if du.is_empty() && so_tam == 0 {
                    LoiHttp::ket_noi(msg)
                } else {
                    LoiHttp::khong_thu_lai(msg)
                });
            };
            let d = doc_header_day_du(&du[..i])?;
            return Ok((d.status, d.headers, false));
        }
        du.extend_from_slice(&doc);
        // **ST-998**: như `doc_http_mot` — bỏ đáp tạm 1xx, parse lại ngay trên buffer.
        while let Some(i) = tim_header(&du) {
            // **ST-345a (VD-351, #25)**: cùng cap với GET — dấu kết có thể nằm sau 64 KiB.
            if i > MAX_HEADER {
                return Err(LoiHttp::khong_thu_lai(format!(
                    "phản hồi HTTP header quá lớn (> {MAX_HEADER} byte)"
                )));
            }
            let d = doc_header_day_du(&du[..i])?;
            if crate::header::la_dap_tam_1xx(d.status) {
                so_tam += 1;
                if so_tam > crate::header::MAX_DAP_TAM_1XX {
                    return Err(LoiHttp::khong_thu_lai(format!(
                        "quá {} đáp tạm HTTP 1xx",
                        crate::header::MAX_DAP_TAM_1XX
                    )));
                }
                du.drain(..i + 4);
                continue;
            }
            // Byte sau header (server gửi thân cho HEAD) ⇒ không tái dùng để tránh lệch frame.
            let giu = d.giu_ket_noi && du.len() == i + 4;
            return Ok((d.status, d.headers, giu));
        }
        if du.len() > MAX_HEADER {
            return Err(LoiHttp::khong_thu_lai(format!(
                "phản hồi HTTP header quá lớn (> {MAX_HEADER} byte)"
            )));
        }
    }
}

/// `http.head` — một request, không đọc thân, không theo redirect.
///
/// **ST-265 (VD-250, #148)**: deadline monotonic tính một lần ở đầu lời gọi, dùng chung cho
/// connect + đọc header (dù HEAD không có redirect, vẫn nhất quán với `http_get`).
/// **VS3-4b**: dùng pool như GET; kết nối idle chết được thử lại một lần.
pub fn http_head(
    net: &mut dyn NetHost,
    url: &str,
    timeout_ms: u64,
) -> Result<(u16, Vec<(String, String)>), String> {
    let timeout = timeout_ms.max(1);
    let han = Instant::now() + Duration::from_millis(timeout);
    let u = tach_url(url)?;
    let authority = u.authority();
    let la_https = u.giao_thuc == GiaoThuc::Https;
    let path = u.target.split('?').next().unwrap_or("/");
    let auth = u.authorization();
    let mut da_thu_lai = false;
    loop {
        let cookie = net
            .cookie_jar()
            .and_then(|j| j.header(&u.host, path, la_https));
        let con = con_lai_ms(han).ok_or_else(|| {
            format!(
                "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
                timeout.max(1)
            )
        })?;
        if la_https {
            let hs = header_h2(auth.as_deref(), cookie.as_deref());
            if let Some(kq) = net.http2_get(&u.dia_chi(), &u.target, "HEAD", &hs, con)? {
                net.ghi_nhat_ky(&format!(
                    "NET {} HEAD {authority}{}",
                    u.giao_thuc.ten(),
                    u.target
                ));
                let set_cookie: Vec<String> = kq
                    .headers
                    .iter()
                    .filter(|(k, _)| k.eq_ignore_ascii_case("set-cookie"))
                    .map(|(_, v)| v.clone())
                    .collect();
                if let Some(j) = net.cookie_jar() {
                    j.nhan_set_cookie(&u.host, path, &set_cookie);
                }
                return Ok((kq.status, kq.headers));
            }
        }
        let (tay, tai_su_dung) = net.connect_http(&u.dia_chi(), la_https, !da_thu_lai, con)?;
        net.ghi_nhat_ky(&format!(
            "NET {} HEAD {authority}{}",
            u.giao_thuc.ten(),
            u.target
        ));
        match head_mot(
            net,
            &tay,
            &authority,
            &u.target,
            han,
            timeout,
            HeaderThem {
                auth: auth.as_deref(),
                cookie: cookie.as_deref(),
            },
        ) {
            Ok((status, headers, giu_lai)) => {
                let set_cookie: Vec<String> = headers
                    .iter()
                    .filter(|(k, _)| k == "set-cookie")
                    .map(|(_, v)| v.clone())
                    .collect();
                if let Some(j) = net.cookie_jar() {
                    j.nhan_set_cookie(&u.host, path, &set_cookie);
                }
                let _ = net.tra_http(&tay, giu_lai);
                return Ok((status, headers));
            }
            Err(e) => {
                let _ = net.tra_http(&tay, false);
                if tai_su_dung && !da_thu_lai && e.retry_duoc {
                    da_thu_lai = true;
                    continue;
                }
                return Err(e.thong_diep);
            }
        }
    }
}

/// **Sóng 119 (VD-516)** — phản hồi đầy đủ cho `std.http.request` và các hàm tiện dụng.
///
/// `status` giữ **mã gốc** (kể cả 3xx/4xx/5xx — không tự đổi thành `Err`); `headers` đã hạ
/// chữ thường, giữ thứ tự; `body` là UTF-8 **lossy** (thân nhị phân cần API bytes ở sóng sau).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhanHoiHttp {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

/// **Sóng 119 (VD-516)** — gửi **một** request HTTP/1.1 (không tự theo redirect) và trả đủ
/// status/headers/body. Khác `http.get`:
/// - trả `Ok` cho **mọi** mã HTTP (3xx/4xx/5xx vẫn là phản hồi hợp lệ);
/// - không tự theo redirect (người dùng đọc `Location` và tự quyết định);
/// - nhận `method`, header người dùng và thân request.
///
/// `https://` vẫn đi qua TLS của host; riêng đường này dùng HTTP/1.1 (không thử ALPN h2 vì
/// `NetHost::http2_get` chưa nhận thân request). `http://` vẫn chỉ loopback theo `tach_url`.
#[allow(clippy::too_many_arguments)]
pub fn http_request(
    net: &mut dyn NetHost,
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &str,
    timeout_ms: u64,
) -> Result<PhanHoiHttp, String> {
    let method = method.trim().to_ascii_uppercase();
    if !crate::request::la_method_hop_le(&method) {
        return Err(format!("HTTP method không hợp lệ: `{method}`"));
    }
    crate::request::kiem_header_nguoi_dung(headers)?;
    if body.len() > crate::MAX_HTTP {
        return Err(format!(
            "thân request vượt giới hạn {MAX_HTTP} byte (8 MiB)"
        ));
    }
    let timeout = timeout_ms.max(1);
    let han = Instant::now() + Duration::from_millis(timeout);
    let u = tach_url(url)?;
    let authority = u.authority();
    let la_https = u.giao_thuc == GiaoThuc::Https;
    let path = u.target.split('?').next().unwrap_or("/");
    let auth = u.authorization();
    let mut da_thu_lai = false;
    loop {
        let cookie = net
            .cookie_jar()
            .and_then(|j| j.header(&u.host, path, la_https));
        let con = con_lai_ms(han).ok_or_else(|| {
            format!(
                "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
                timeout.max(1)
            )
        })?;
        let (tay, tai_su_dung) = net.connect_http(&u.dia_chi(), la_https, !da_thu_lai, con)?;
        net.ghi_nhat_ky(&format!(
            "NET {} {method} {authority}{}",
            u.giao_thuc.ten(),
            u.target
        ));
        let kq = doc_http_mot(
            net,
            &tay,
            &authority,
            &u.target,
            han,
            timeout,
            &method,
            headers,
            body.as_bytes(),
            HeaderThem {
                auth: auth.as_deref(),
                cookie: cookie.as_deref(),
            },
        );
        match kq {
            Ok((status, _location, hs, body, giu_lai, set_cookie)) => {
                if let Some(j) = net.cookie_jar() {
                    j.nhan_set_cookie(&u.host, path, &set_cookie);
                }
                let _ = net.tra_http(&tay, giu_lai);
                return Ok(PhanHoiHttp {
                    status,
                    headers: hs,
                    body: String::from_utf8_lossy(&body).into_owned(),
                });
            }
            Err(e) => {
                let _ = net.tra_http(&tay, false);
                if la_idempotent(&method) && tai_su_dung && !da_thu_lai && e.retry_duoc {
                    da_thu_lai = true;
                    continue;
                }
                return Err(e.thong_diep);
            }
        }
    }
}

/// **ST-1482 (0.17-1/VD-1058)** — gửi **một** request với thân nhị phân `bytes` (trần 8 MiB),
/// trả `Ok(PhanHoiBytes)` cho **mọi mã HTTP** (không tự theo redirect), `body` giữ nguyên byte
/// (giải nén gzip cho 2xx). Thử HTTP/2 trên `https://` khi host hỗ trợ
/// (`NetHost::http2_request`); không hỗ trợ ⇒ HTTP/1.1. Header/method validate như `http_request`;
/// cookie jar; retry một lần trên kết nối idle chết với method idempotent.
#[allow(clippy::too_many_arguments)]
pub fn http_request_bytes(
    net: &mut dyn NetHost,
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &[u8],
    timeout_ms: u64,
) -> Result<PhanHoiBytes, String> {
    let method = method.trim().to_ascii_uppercase();
    if !crate::request::la_method_hop_le(&method) {
        return Err(format!("HTTP method không hợp lệ: `{method}`"));
    }
    crate::request::kiem_header_nguoi_dung(headers)?;
    if body.len() > MAX_HTTP {
        return Err(format!(
            "thân request vượt giới hạn {MAX_HTTP} byte (8 MiB)"
        ));
    }
    let timeout = timeout_ms.max(1);
    let han = Instant::now() + Duration::from_millis(timeout);
    let u = tach_url(url)?;
    let authority = u.authority();
    let la_https = u.giao_thuc == GiaoThuc::Https;
    let path = u.target.split('?').next().unwrap_or("/");
    let auth = u.authorization();
    let mut da_thu_lai = false;
    loop {
        let cookie = net
            .cookie_jar()
            .and_then(|j| j.header(&u.host, path, la_https));
        let con = con_lai_ms(han).ok_or_else(|| {
            format!(
                "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
                timeout.max(1)
            )
        })?;
        if la_https {
            let mut hs =
                crate::request::header_h2_nguoi_dung(headers, auth.as_deref(), cookie.as_deref());
            if !body.is_empty() {
                hs.push(("content-length".to_string(), body.len().to_string()));
            }
            if let Some(kq) = net.http2_request(&u.dia_chi(), &u.target, &method, &hs, body, con)? {
                net.ghi_nhat_ky(&format!(
                    "NET {} {method} {authority}{}",
                    u.giao_thuc.ten(),
                    u.target
                ));
                if let Some(j) = net.cookie_jar() {
                    let set: Vec<String> = kq
                        .headers
                        .iter()
                        .filter(|(k, _)| k.eq_ignore_ascii_case("set-cookie"))
                        .map(|(_, v)| v.clone())
                        .collect();
                    j.nhan_set_cookie(&u.host, path, &set);
                }
                let ce = header_gia_tri_ce(&kq.headers)?;
                let body_b =
                    than_byte(kq.status, &kq.body, ce.as_deref()).map_err(|e| e.thong_diep)?;
                return Ok(PhanHoiBytes {
                    status: kq.status,
                    headers: kq.headers,
                    body: body_b,
                });
            }
        }
        let (tay, tai_su_dung) = net.connect_http(&u.dia_chi(), la_https, !da_thu_lai, con)?;
        net.ghi_nhat_ky(&format!(
            "NET {} {method} {authority}{}",
            u.giao_thuc.ten(),
            u.target
        ));
        let kq = doc_http_mot(
            net,
            &tay,
            &authority,
            &u.target,
            han,
            timeout,
            &method,
            headers,
            body,
            HeaderThem {
                auth: auth.as_deref(),
                cookie: cookie.as_deref(),
            },
        );
        match kq {
            Ok((status, _location, hs, body_b, giu_lai, set_cookie)) => {
                if let Some(j) = net.cookie_jar() {
                    j.nhan_set_cookie(&u.host, path, &set_cookie);
                }
                let _ = net.tra_http(&tay, giu_lai);
                return Ok(PhanHoiBytes {
                    status,
                    headers: hs,
                    body: body_b,
                });
            }
            Err(e) => {
                let _ = net.tra_http(&tay, false);
                if la_idempotent(&method) && tai_su_dung && !da_thu_lai && e.retry_duoc {
                    da_thu_lai = true;
                    continue;
                }
                return Err(e.thong_diep);
            }
        }
    }
}

pub(crate) fn khac_origin(a: &UrlHttp, b: &UrlHttp) -> bool {
    a.giao_thuc != b.giao_thuc || !a.host.eq_ignore_ascii_case(&b.host) || a.cong != b.cong
}

pub(crate) fn chuyen_huong_headers(
    u: &UrlHttp,
    url_moi: &str,
    headers: &mut Vec<(String, String)>,
) -> Result<(), String> {
    let moi = tach_url(url_moi)?;
    if khac_origin(u, &moi) {
        headers.retain(|(k, _)| {
            !matches!(
                k.to_ascii_lowercase().as_str(),
                "authorization" | "cookie" | "proxy-authorization"
            )
        });
    }
    Ok(())
}

/// Phản hồi HTTP nhị phân cho registry/package tải `.tar.gz`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhanHoiBytes {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// **ST-880b (ADR-026 §2.4)** — GET nhị phân có theo redirect (tối đa 5), hỗ trợ header
/// người dùng (vd `If-None-Match`) và trả nguyên status/headers/body kể cả `304`.
pub fn http_get_bytes(
    net: &mut dyn NetHost,
    url: &str,
    headers: &[(String, String)],
    timeout_ms: u64,
) -> Result<PhanHoiBytes, String> {
    crate::request::kiem_header_nguoi_dung(headers)?;
    let timeout = timeout_ms.max(1);
    let han = Instant::now() + Duration::from_millis(timeout);
    let mut hien_tai = url.to_string();
    let mut hien_headers = headers.to_vec();
    let mut so = 0u8;
    let mut da_thu_lai = false;
    loop {
        let u = tach_url(&hien_tai)?;
        let authority = u.authority();
        let la_https = u.giao_thuc == GiaoThuc::Https;
        let path = u.target.split('?').next().unwrap_or("/");
        let auth = u.authorization();
        let cookie = net
            .cookie_jar()
            .and_then(|j| j.header(&u.host, path, la_https));
        let con = con_lai_ms(han).ok_or_else(|| {
            format!(
                "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
                timeout.max(1)
            )
        })?;
        if la_https {
            let hs = crate::request::header_h2_nguoi_dung(
                &hien_headers,
                auth.as_deref(),
                cookie.as_deref(),
            );
            if let Some(kq) = net.http2_get(&u.dia_chi(), &u.target, "GET", &hs, con)? {
                net.ghi_nhat_ky(&format!(
                    "NET {} GET {authority}{}",
                    u.giao_thuc.ten(),
                    u.target
                ));
                if let Some(j) = net.cookie_jar() {
                    let set: Vec<String> = kq
                        .headers
                        .iter()
                        .filter(|(k, _)| k.eq_ignore_ascii_case("set-cookie"))
                        .map(|(_, v)| v.clone())
                        .collect();
                    j.nhan_set_cookie(&u.host, path, &set);
                }
                if kq.status == 304 {
                    return Ok(PhanHoiBytes {
                        status: kq.status,
                        headers: kq.headers,
                        body: kq.body,
                    });
                }
                if (300..400).contains(&kq.status) {
                    let Some(loc) = header_gia_tri_duy_nhat(&kq.headers, "location")? else {
                        return Err(format!("HTTP {}", kq.status));
                    };
                    let Some(url2) = noi_location(&u, &loc)? else {
                        return Err(format!("HTTP {}", kq.status));
                    };
                    so += 1;
                    if so > 5 {
                        return Err("quá 5 lần chuyển hướng HTTP (tối đa 5)".to_string());
                    }
                    chuyen_huong_headers(&u, &url2, &mut hien_headers)?;
                    hien_tai = url2;
                    da_thu_lai = false;
                    continue;
                }
                let ce = header_gia_tri_ce(&kq.headers)?;
                let body =
                    than_byte(kq.status, &kq.body, ce.as_deref()).map_err(|e| e.thong_diep)?;
                if !(200..300).contains(&kq.status) {
                    return Err(format!("HTTP {}", kq.status));
                }
                return Ok(PhanHoiBytes {
                    status: kq.status,
                    headers: kq.headers,
                    body,
                });
            }
        }
        let (tay, tai_su_dung) = net.connect_http(&u.dia_chi(), la_https, !da_thu_lai, con)?;
        net.ghi_nhat_ky(&format!(
            "NET {} GET {authority}{}",
            u.giao_thuc.ten(),
            u.target
        ));
        let kq = doc_http_mot(
            net,
            &tay,
            &authority,
            &u.target,
            han,
            timeout,
            "GET",
            &hien_headers,
            b"",
            HeaderThem {
                auth: auth.as_deref(),
                cookie: cookie.as_deref(),
            },
        );
        match kq {
            Ok((status, location, hs, body, giu_lai, set_cookie)) => {
                if let Some(j) = net.cookie_jar() {
                    j.nhan_set_cookie(&u.host, path, &set_cookie);
                }
                let _ = net.tra_http(&tay, giu_lai);
                if status == 304 {
                    return Ok(PhanHoiBytes {
                        status,
                        headers: hs,
                        body,
                    });
                }
                if (300..400).contains(&status) {
                    let Some(loc) = location else {
                        return Err(format!("HTTP {status}"));
                    };
                    let Some(url2) = noi_location(&u, &loc)? else {
                        return Err(format!("HTTP {status}"));
                    };
                    so += 1;
                    if so > 5 {
                        return Err("quá 5 lần chuyển hướng HTTP (tối đa 5)".to_string());
                    }
                    chuyen_huong_headers(&u, &url2, &mut hien_headers)?;
                    hien_tai = url2;
                    da_thu_lai = false;
                    continue;
                }
                if !(200..300).contains(&status) {
                    return Err(format!("HTTP {status}"));
                }
                return Ok(PhanHoiBytes {
                    status,
                    headers: hs,
                    body,
                });
            }
            Err(e) => {
                let _ = net.tra_http(&tay, false);
                if tai_su_dung && !da_thu_lai && e.retry_duoc {
                    da_thu_lai = true;
                    continue;
                }
                return Err(e.thong_diep);
            }
        }
    }
}
