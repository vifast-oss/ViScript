// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1708 (v0.91.0, VD-1208)** — GET nhị phân **theo redirect** trả đủ trạng thái/header/thân.
//!
//! Khác `http.get_bytes` (chỉ 2xx ⇒ `Ok(bytes)`) và `http.get_resp_bytes` (không theo redirect):
//! hàm này theo tối đa 5 redirect (301/302/303/307/308, GET idempotent) rồi trả **phản hồi cuối**
//! dù mã nào (kể cả 4xx/5xx/304), thân giữ nguyên byte; gzip chỉ giải nén cho 2xx như
//! `http.request_bytes`.

use std::time::{Duration, Instant};

use vis_core::host::NetHost;

use crate::client::{doc_http_mot, than_byte};
use crate::header::con_lai_ms;
use crate::request::{
    header_gia_tri_ce, header_gia_tri_duy_nhat, header_h2_nguoi_dung, kiem_header_nguoi_dung,
    noi_location, HeaderThem,
};
use crate::url::{tach_url, GiaoThuc};
use crate::PhanHoiBytes;

/// GET nhị phân theo redirect tối đa 5; trả `PhanHoiBytes` cho **mọi** mã cuối.
pub fn http_get_resp_bytes_follow(
    net: &mut dyn NetHost,
    url: &str,
    timeout_ms: u64,
) -> Result<PhanHoiBytes, String> {
    kiem_header_nguoi_dung(&[])?;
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
        let con = con_lai_ms(han).ok_or_else(|| {
            format!(
                "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
                timeout.max(1)
            )
        })?;
        if la_https {
            let hs = header_h2_nguoi_dung(&[], auth.as_deref(), cookie.as_deref());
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
                if kq.status != 304 && (300..400).contains(&kq.status) {
                    if let Some(loc) = header_gia_tri_duy_nhat(&kq.headers, "location")? {
                        if let Some(url2) = noi_location(&u, &loc)? {
                            so += 1;
                            if so > 5 {
                                return Err("quá 5 lần chuyển hướng HTTP (tối đa 5)".to_string());
                            }
                            hien_tai = url2;
                            da_thu_lai = false;
                            continue;
                        }
                    }
                }
                let ce = header_gia_tri_ce(&kq.headers)?;
                let body =
                    than_byte(kq.status, &kq.body, ce.as_deref()).map_err(|e| e.thong_diep)?;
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
            &[],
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
                if status != 304 && (300..400).contains(&status) {
                    if let Some(loc) = location {
                        if let Some(url2) = noi_location(&u, &loc)? {
                            so += 1;
                            if so > 5 {
                                return Err("quá 5 lần chuyển hướng HTTP (tối đa 5)".to_string());
                            }
                            hien_tai = url2;
                            da_thu_lai = false;
                            continue;
                        }
                    }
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
