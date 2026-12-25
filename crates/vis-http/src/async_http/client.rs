// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — vòng điều khiển HTTP async (HTTP/1.1 + HTTP/2) tách cơ cấu từ `async_http.rs`.
use super::server::{het_gio, ket_qua_than, ket_thuc_eof, kiem_quyen};
use super::*;

pub(super) fn drive(
    host: &mut dyn AsyncHttpEnv,
    st: &mut HttpAsync,
    span: Span,
) -> R<Option<Value>> {
    'ngoai: loop {
        if st.handle.is_none() {
            let u = match tach_url(&st.url) {
                Ok(u) => u,
                Err(e) => return Ok(Some(loi_http(e))),
            };
            kiem_quyen(host, &u.dia_chi(), span)?;
            // **ST-397b**: thử tái dùng kết nối idle từ pool trước khi mở mới.
            if host.http1_pool_ho_tro() && !st.da_thu_lai {
                let tls = u.giao_thuc == GiaoThuc::Https;
                if let Some(h) = host.http1_pool_lay(tls, &u.dia_chi()) {
                    st.dat_lai_sau_chuyen_huong();
                    st.handle = Some(h.clone());
                    st.tai_su_dung = true;
                    st.giu_ket_noi = false;
                    st.pool_key = Some((tls, u.dia_chi()));
                    host.note_handle(&h);
                    continue 'ngoai;
                }
            }
            let Some(con) = con_lai_ms(st.han) else {
                return Ok(Some(het_gio(st)));
            };
            let key = if u.giao_thuc == GiaoThuc::Https {
                format!("{FRAME_TLS_CONNECT}{}|{}", u.dia_chi(), st.khoa)
            } else {
                format!("{FRAME_NET_CONNECT}{}|{}", u.dia_chi(), st.khoa)
            };
            st.dang_noi = Some(key.clone());
            host.note_handle(&key);
            let v = host.poll_io(ReactorOp::Read, &key, 0, con as i64, span)?;
            let Some(h) = nhan_ok(&v) else {
                if la_het_gio(&v) {
                    return Ok(Some(het_gio(st)));
                }
                return Ok(Some(v));
            };
            st.dat_lai_sau_chuyen_huong();
            st.dang_noi = None;
            st.handle = Some(h.to_string());
            host.note_handle(h);
            let tls = u.giao_thuc == GiaoThuc::Https;
            st.tai_su_dung = false;
            st.pool_key = Some((tls, u.dia_chi()));
            st.giu_ket_noi = false;
        }
        let handle = st.handle.clone().expect("handle vừa có");
        if handle.starts_with('H') {
            match drive_h2(host, st, span)? {
                H2Buoc::Xong(v) => return Ok(Some(v)),
                H2Buoc::ChuyenHuong => continue 'ngoai,
            }
        }
        if !st.da_gui {
            let u = match tach_url(&st.url) {
                Ok(u) => u,
                Err(e) => return Ok(Some(loi_http(e))),
            };
            let (auth, cookie) = thong_tin(host, &u);
            ghi_log(host, st.ten_method(), &u);
            let req: Vec<u8> = if matches!(st.hinh, HinhDang::DayDu | HinhDang::DayDuBytes) {
                match yeu_cau_http_than_bytes(
                    &st.method,
                    &u.target,
                    &u.authority(),
                    HeaderThem {
                        auth: auth.as_deref(),
                        cookie: cookie.as_deref(),
                    },
                    &st.headers_nguoi_dung,
                    &st.than,
                ) {
                    Ok(r) => r,
                    Err(e) => return Ok(Some(loi_http(e))),
                }
            } else {
                let keep_alive = host.http1_pool_ho_tro();
                yeu_cau(
                    st.phuong_thuc,
                    &u.target,
                    &u.authority(),
                    auth,
                    cookie,
                    keep_alive,
                )
                .into_bytes()
            };
            let wk = format!("{FRAME_NET_WRITE}{handle}");
            frame_net_set_write(&wk, &req);
            let Some(con) = con_lai_ms(st.han) else {
                frame_net_take_write(&wk);
                return Ok(Some(het_gio(st)));
            };
            let r = host.poll_io(ReactorOp::Read, &wk, req.len(), con as i64, span);
            frame_net_take_write(&wk);
            let v = r?;
            if nhan_ok(&v).is_none() {
                if la_het_gio(&v) {
                    return Ok(Some(het_gio(st)));
                }
                if st.tai_su_dung
                    && !st.da_thu_lai
                    && st.du.is_empty()
                    && crate::request::la_idempotent(st.ten_method())
                {
                    st.giu_ket_noi = false;
                    st.dong(host);
                    st.da_thu_lai = true;
                    st.tai_su_dung = false;
                    st.dat_lai_sau_chuyen_huong();
                    continue 'ngoai;
                }
                return Ok(Some(v));
            }
            st.da_gui = true;
        }
        loop {
            match kiem_tra(st, host) {
                Ok(Buoc::Xong(v)) => return Ok(Some(v)),
                Ok(Buoc::ChuyenHuong) => continue 'ngoai,
                Ok(Buoc::Cho) => {}
                Err(e) => return Ok(Some(loi_http(e))),
            }
            let Some(con) = con_lai_ms(st.han) else {
                return Ok(Some(het_gio(st)));
            };
            match host.poll_bytes(&handle, 16 * 1024, con.clamp(1, 2_000) as i64, span) {
                Ok(Ok(bytes)) => {
                    if bytes.is_empty() {
                        if st.tai_su_dung
                            && !st.da_thu_lai
                            && st.du.is_empty()
                            && st.so_dap_tam == 0
                            && crate::request::la_idempotent(st.ten_method())
                        {
                            st.giu_ket_noi = false;
                            st.dong(host);
                            st.da_thu_lai = true;
                            st.tai_su_dung = false;
                            st.dat_lai_sau_chuyen_huong();
                            continue 'ngoai;
                        }
                        return Ok(Some(ket_thuc_eof(st)));
                    }
                    st.du.extend_from_slice(&bytes);
                }
                Ok(Err(e)) if e.contains("quá thời gian") => return Ok(Some(het_gio(st))),
                Ok(Err(e)) => {
                    if st.tai_su_dung
                        && !st.da_thu_lai
                        && st.du.is_empty()
                        && st.so_dap_tam == 0
                        && crate::request::la_idempotent(st.ten_method())
                    {
                        st.giu_ket_noi = false;
                        st.dong(host);
                        st.da_thu_lai = true;
                        st.tai_su_dung = false;
                        st.dat_lai_sau_chuyen_huong();
                        continue 'ngoai;
                    }
                    return Ok(Some(loi_http(e)));
                }
                Err(p) => return Err(p),
            }
        }
    }
}

enum H2Buoc {
    Xong(Value),
    ChuyenHuong,
}

/// **VS3-W2** — lái request h2 trên handle `H<n>` bằng meta có cấu trúc.
fn drive_h2(host: &mut dyn AsyncHttpEnv, st: &mut HttpAsync, span: Span) -> R<H2Buoc> {
    let handle = st.handle.clone().expect("handle h2");
    if st.h2_id.is_none() {
        if con_lai_ms(st.han).is_none() {
            return Ok(H2Buoc::Xong(het_gio(st)));
        }
        let u = match tach_url(&st.url) {
            Ok(u) => u,
            Err(e) => return Ok(H2Buoc::Xong(loi_http(e))),
        };
        // **ST-843b (ADR-021)**: h2 async nhận thân request (DATA frame) qua backend.
        let (auth, cookie) = thong_tin(host, &u);
        ghi_log(host, st.ten_method(), &u);
        let mut hs = crate::request::header_h2_nguoi_dung(
            &st.headers_nguoi_dung,
            auth.as_deref(),
            cookie.as_deref(),
        );
        if !st.than.is_empty() {
            hs.push(("content-length".to_string(), st.than.len().to_string()));
        }
        let id = match host.h2_send(&handle, st.ten_method(), &u.target, &hs, &st.than) {
            Ok(id) => id,
            Err(e) => return Ok(H2Buoc::Xong(loi_http(e))),
        };
        st.h2_id = Some(id);
        st.da_gui = true;
    }
    let id = st.h2_id.expect("vừa gửi");
    let Some(con) = con_lai_ms(st.han) else {
        host.h2_cancel(&handle, id);
        return Ok(H2Buoc::Xong(het_gio(st)));
    };
    // Một lần poll h2 bao cả response (nhiều frame), không phải một chunk như h1;
    // dùng trọn thời gian còn lại để không cắt body lớn giữa chừng.
    let kq = host.h2_poll(&handle, id, con.max(1) as i64, span)?;
    let resp = match kq {
        Ok(r) => r,
        Err(e) if e.contains("thời gian") => {
            host.h2_cancel(&handle, id);
            return Ok(H2Buoc::Xong(het_gio(st)));
        }
        Err(e) => {
            return Ok(H2Buoc::Xong(loi_http(e)));
        }
    };
    if let Ok(u) = tach_url(&st.url) {
        luu_set_cookie(host, &u, &resp.headers);
    }
    if st.la_head() {
        return Ok(H2Buoc::Xong(if st.hinh == HinhDang::DayDu {
            phan_hoi_map(resp.status, &resp.headers, &[])
        } else if st.hinh == HinhDang::DayDuBytes {
            phan_hoi_bytes_map(resp.status, &resp.headers, &[])
        } else {
            ket_qua_head_meta(resp.status, &resp.headers)
        }));
    }
    if !matches!(st.hinh, HinhDang::DayDu | HinhDang::DayDuBytes)
        && (300..400).contains(&resp.status)
        && resp.status != 304
    {
        let loc = match crate::request::header_gia_tri_duy_nhat(&resp.headers, "location") {
            Ok(Some(loc)) => loc,
            Ok(None) => return Ok(H2Buoc::Xong(loi_http(format!("HTTP {}", resp.status)))),
            Err(e) => return Ok(H2Buoc::Xong(loi_http(e))),
        };
        let u = match tach_url(&st.url) {
            Ok(u) => u,
            Err(e) => return Ok(H2Buoc::Xong(loi_http(e))),
        };
        let url = match noi_location(&u, &loc) {
            Ok(Some(u)) => u,
            Ok(None) => return Ok(H2Buoc::Xong(loi_http(format!("HTTP {}", resp.status)))),
            Err(e) => return Ok(H2Buoc::Xong(loi_http(e))),
        };
        st.so_chuyen += 1;
        if st.so_chuyen > 5 {
            return Ok(H2Buoc::Xong(loi_http(
                "quá 5 lần chuyển hướng HTTP (tối đa 5)".to_string(),
            )));
        }
        st.dong(host);
        st.url = url;
        st.dat_lai_sau_chuyen_huong();
        return Ok(H2Buoc::ChuyenHuong);
    }
    if !matches!(st.hinh, HinhDang::DayDu | HinhDang::DayDuBytes)
        && !(200..300).contains(&resp.status)
    {
        return Ok(H2Buoc::Xong(loi_http(format!("HTTP {}", resp.status))));
    }
    let day_du = matches!(st.hinh, HinhDang::DayDu | HinhDang::DayDuBytes);
    let body = if day_du && !(200..300).contains(&resp.status) {
        resp.body.clone()
    } else {
        let ce = match crate::request::header_gia_tri_ce(&resp.headers) {
            Ok(v) => v,
            Err(e) => return Ok(H2Buoc::Xong(loi_http(e))),
        };
        match crate::header::giai_nen_than(&resp.body, ce.as_deref()) {
            Ok(b) => b,
            Err(e) => return Ok(H2Buoc::Xong(loi_http(e))),
        }
    };
    Ok(H2Buoc::Xong(if st.hinh == HinhDang::DayDu {
        phan_hoi_map(resp.status, &resp.headers, &body)
    } else if st.hinh == HinhDang::DayDuBytes {
        phan_hoi_bytes_map(resp.status, &resp.headers, &body)
    } else if st.hinh == HinhDang::ThanBytes {
        ok_bytes(&body)
    } else {
        ok_body(&body)
    }))
}

fn kiem_tra(st: &mut HttpAsync, host: &mut dyn AsyncHttpEnv) -> Result<Buoc, String> {
    if st.dau.is_none() {
        // **ST-998**: bỏ đáp tạm 1xx ngay trong vòng parse (đáp cuối có thể đã đủ
        // trong buffer — trả `Cho` ở đây sẽ thừa một lần `poll_bytes`).
        // `than_bat_dau` luôn là tọa độ trong `st.du` hiện tại: rút tạm xong đặt 0,
        // parse đáp cuối tính lại.
        loop {
            let Some(i) = tim_header(&st.du) else {
                if st.du.len() > MAX_HEADER {
                    return Err(format!(
                        "phản hồi HTTP header quá lớn (> {MAX_HEADER} byte)"
                    ));
                }
                return Ok(Buoc::Cho);
            };
            // **ST-345a (VD-351, #25)**: dấu kết có thể nằm ở lần đọc sau 64 KiB (đường sync đã
            // chặn ở `client.rs`) — chặn cả ở đây để interp ≡ VM byte-bằng. HTTP/2 đã đúng.
            if i > MAX_HEADER {
                return Err(format!(
                    "phản hồi HTTP header quá lớn (> {MAX_HEADER} byte)"
                ));
            }
            let d = doc_header_day_du(&st.du[..i])?;
            if crate::header::la_dap_tam_1xx(d.status) {
                st.so_dap_tam += 1;
                if st.so_dap_tam > crate::header::MAX_DAP_TAM_1XX {
                    return Err(format!(
                        "quá {} đáp tạm HTTP 1xx",
                        crate::header::MAX_DAP_TAM_1XX
                    ));
                }
                st.du.drain(..i + 4);
                st.than_bat_dau = 0;
                continue;
            }
            // Chỉ đáp cuối mới vào cookie jar (đáp tạm bị bỏ ở trên không dính).
            if let Ok(u) = tach_url(&st.url) {
                luu_set_cookie(host, &u, &d.headers);
            }
            st.than_bat_dau = i + 4;
            st.dau = Some(d);
            break;
        }
    }
    let d = st.dau.as_ref().expect("vừa parse");
    let status = d.status;
    let location = d.location.clone();
    let chunked = d.chunked;
    let cl = d.cl;
    let headers = d.headers.clone();
    let ce = d.content_encoding.clone();
    let giu = d.giu_ket_noi;
    if st.la_head() {
        if giu && st.du.len() == st.than_bat_dau {
            st.giu_ket_noi = true;
        }
        if st.hinh == HinhDang::DayDu {
            return Ok(Buoc::Xong(phan_hoi_map(status, &headers, &[])));
        }
        if st.hinh == HinhDang::DayDuBytes {
            return Ok(Buoc::Xong(phan_hoi_bytes_map(status, &headers, &[])));
        }
        return Ok(Buoc::Xong(ket_qua_head(d)));
    }
    if crate::header::khong_co_than(status) {
        // **ST-997**: `http.get` async (ThanStr) gặp 304 ⇒ Err("HTTP 304") như sync
        // (VD-920); DayDu vẫn trả map, 204/101 cuối vẫn Ok(""). Đáp tạm 1xx đã bị
        // bỏ ở vòng parse phía trên nên không tới được đây.
        if (status == 304 || status == 101)
            && matches!(st.hinh, HinhDang::ThanStr | HinhDang::ThanBytes)
        {
            if giu && st.du.len() == st.than_bat_dau {
                st.giu_ket_noi = true;
            }
            return Ok(Buoc::Xong(loi_http(format!("HTTP {status}"))));
        }
        if giu && st.du.len() == st.than_bat_dau {
            st.giu_ket_noi = true;
        }
        return Ok(Buoc::Xong(ket_qua_than(st, status, &headers, &[], None)?));
    }
    if cl.map(|n| n > MAX_HTTP).unwrap_or(false) {
        return Err(format!("phản hồi vượt giới hạn {MAX_HTTP} byte (8 MiB)"));
    }
    // `DayDu`/`DayDuBytes` không theo redirect (khớp sync `http_request`/`http_request_bytes`);
    // trả mã gốc cho người dùng.
    if !matches!(st.hinh, HinhDang::DayDu | HinhDang::DayDuBytes) && (300..400).contains(&status) {
        let Some(loc) = location else {
            return Ok(Buoc::Xong(loi_http(format!("HTTP {status}"))));
        };
        let u = tach_url(&st.url)?;
        let Some(url) = noi_location(&u, &loc)? else {
            return Ok(Buoc::Xong(loi_http(format!("HTTP {status}"))));
        };
        st.so_chuyen += 1;
        if st.so_chuyen > 5 {
            return Err("quá 5 lần chuyển hướng HTTP (tối đa 5)".to_string());
        }
        st.dong(host);
        st.url = url;
        st.dat_lai_sau_chuyen_huong();
        return Ok(Buoc::ChuyenHuong);
    }
    let day_du = matches!(st.hinh, HinhDang::DayDu | HinhDang::DayDuBytes);
    if !day_du && !(200..300).contains(&status) {
        return Ok(Buoc::Xong(loi_http(format!("HTTP {status}"))));
    }
    let h = st.than_bat_dau;
    let keep = |clean: bool| clean && giu && (day_du || (200..300).contains(&status));
    if chunked {
        if let Some((body, dung)) = ghep_chunked(&st.du[h..])? {
            let clean = h + dung == st.du.len();
            if keep(clean) {
                st.giu_ket_noi = true;
            }
            return Ok(Buoc::Xong(ket_qua_than(
                st,
                status,
                &headers,
                &body,
                ce.as_deref(),
            )?));
        }
        if st.du.len().saturating_sub(h) > MAX_HTTP {
            return Err(format!("phản hồi vượt giới hạn {MAX_HTTP} byte (8 MiB)"));
        }
    } else if let Some(n) = cl {
        if st.du.len() >= h + n {
            let clean = h + n == st.du.len();
            if keep(clean) {
                st.giu_ket_noi = true;
            }
            let raw = &st.du[h..h + n];
            return Ok(Buoc::Xong(ket_qua_than(
                st,
                status,
                &headers,
                raw,
                ce.as_deref(),
            )?));
        }
        if st.du.len().saturating_sub(h) > MAX_HTTP {
            return Err(format!("phản hồi vượt giới hạn {MAX_HTTP} byte (8 MiB)"));
        }
    } else if st.du.len().saturating_sub(h) > MAX_HTTP {
        return Err(format!("phản hồi vượt giới hạn {MAX_HTTP} byte (8 MiB)"));
    }
    Ok(Buoc::Cho)
}
