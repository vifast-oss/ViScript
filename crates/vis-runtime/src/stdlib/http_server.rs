// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-732a (ADR-018/VD-765)** — `std.http.serve` + `std.http.serve_once`.
//! **ST-842 (ADR-020/VD-875)** — phục vụ **nhiều kết nối** bằng event loop hợp tác một luồng;
//! `http.resp_bytes` gửi thân nhị phân trực tiếp, bỏ base64.
//!
//! Vòng lặp: accept không chờ (`NetHost::thu_accept`) + mỗi kết nối một lát đọc/ghi
//! (`thu_doc`/`thu_ghi`) theo máy trạng thái `DocDau -> DocThan -> GhiDap`. Handler vẫn gọi
//! **tuần tự** khi request đủ — handler CPU-heavy chặn mọi kết nối, đúng giới hạn ADR-020 §3.3.
//! Hạn tuyệt đối: 5 s header, 5 s thân, 30 s ghi; trần header 64 KiB/100 header, thân 8 MiB,
//! không chunked/keep-alive/TLS. Thiếu host ⇒ trap `VS0604`; lỗi bind ⇒ `Err`.

use std::time::{Duration, Instant};

use super::*;
use vis_core::host::KetQuaThuDoc;
use vis_http::server::{
    doc_dau, dung_dap, dung_dap_bytes_co_than, dung_dap_co_than, dung_yeu_cau, tim_header,
    DauYeuCau, YeuCau,
};

/// Thân đáp: chuỗi UTF-8 thông thường, hoặc byte thô (ảnh/font/wasm).
enum ThanDap {
    Chuoi(String),
    NhiPhan(Vec<u8>),
}

/// Hạn tuyệt đối cho từng pha (ADR-020 §3.3).
const HAN_DAU: Duration = Duration::from_secs(5);
const HAN_THAN: Duration = Duration::from_secs(5);
const HAN_GHI: Duration = Duration::from_secs(30);
/// Trần kết nối mở đồng thời; đầy thì ngừng accept, backlog của listener giữ phần còn lại.
const MAX_CONN: usize = 64;
/// Nhịp nghỉ khi một turn không có tiến triển (chống quay nóng).
const NHIP_IDLE: Duration = Duration::from_millis(1);
/// Lát đọc tối đa mỗi lần.
const LAT_DOC: usize = 8 * 1024;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    // **ST-745a (VD-779)**: `http.json(status, value)` — đáp JSON **compact** (không khoảng
    // trắng, khoá sắp theo encoder) + `Content-Type: application/json`; giá trị không mã hoá
    // được (NaN/vô cực, map khoá không phải chuỗi) ⇒ trap như `json.encode`.
    if id == StdId::HttpJson {
        let status = so(name, &args[0], 0, span)?;
        let body = match vis_core::json::json_strict(&args[1], false) {
            Ok(s) => s,
            Err(msg) => return Err(loi(format!("`{name}`: {msg}"), span)),
        };
        return Ok(Value::map(vec![
            (Value::Str("status".to_string()), Value::Int(status)),
            (
                Value::Str("headers".to_string()),
                Value::map(vec![(
                    Value::Str("Content-Type".to_string()),
                    Value::Str("application/json".to_string()),
                )]),
            ),
            (Value::Str("body".to_string()), Value::Str(body)),
        ]));
    }
    if id == StdId::HttpResp || id == StdId::HttpRespBytes {
        let status = so(name, &args[0], 0, span)?;
        let headers = ban_do(name, &args[1], 1, span)?;
        let mut hs = Vec::with_capacity(headers.len());
        for (k, v) in headers.iter() {
            let (Value::Str(k), Value::Str(v)) = (k, v) else {
                return Err(loi(
                    format!("`{name}`: header phải là `map[str, str]`"),
                    span,
                ));
            };
            hs.push((Value::Str(k.clone()), Value::Str(v.clone())));
        }
        let body = if id == StdId::HttpRespBytes {
            match &args[2] {
                Value::Bytes(b) => Value::Bytes(b.clone()),
                other => {
                    return Err(loi(
                        format!("`{name}`: thân phải là `bytes`, được `{}`", ten_kieu(other)),
                        span,
                    ))
                }
            }
        } else {
            Value::Str(chuoi(name, &args[2], 2, span)?.to_string())
        };
        return Ok(Value::map(vec![
            (Value::Str("status".to_string()), Value::Int(status)),
            (Value::Str("headers".to_string()), Value::map(hs)),
            (Value::Str("body".to_string()), body),
        ]));
    }
    let dia_chi = chuoi(name, &args[0], 0, span)?;
    if !matches!(args[1], Value::Fn(_) | Value::Vm(_) | Value::Builtin(_)) {
        return Err(loi(
            format!("`{name}`: đối số 2 phải là hàm `fn(HttpReq) -> HttpResp`"),
            span,
        ));
    }
    if host.net().is_none() {
        return Err(khong_host(name, span));
    }
    let mot = matches!(id, StdId::HttpServeOnce);
    match phuc_vu(host, dia_chi, &args[1], mot, span) {
        Ok(()) => Ok(Value::ok(Value::Unit)),
        // Cùng quy ước `std.fs`/`std.net`: lỗi `[quyền] …` ⇒ trap `VS0604`; lỗi khác ⇒ `Err`.
        Err(e) => hop_nhat_fs(Err(e), span),
    }
}

fn phuc_vu(
    host: &mut dyn Host,
    dia_chi: &str,
    handler: &Value,
    mot: bool,
    span: Span,
) -> Result<(), String> {
    let listener = host
        .net()
        .ok_or_else(|| "không có host mạng".to_string())?
        .listen(dia_chi)?;
    let kq = vong(host, &listener, handler, mot, span);
    if let Some(net) = host.net() {
        let _ = net.close(&listener);
    }
    kq
}

/// Trạng thái một kết nối trong event loop.
enum TrangThai {
    DocDau {
        buf: Vec<u8>,
        han: Instant,
    },
    DocThan {
        dau: DauYeuCau,
        body: Vec<u8>,
        can: usize,
        han: Instant,
    },
    GhiDap {
        bytes: Vec<u8>,
        off: usize,
        han: Instant,
    },
}

struct Conn {
    tay: String,
    trang_thai: Option<TrangThai>,
}

fn vong(
    host: &mut dyn Host,
    listener: &str,
    handler: &Value,
    mot: bool,
    span: Span,
) -> Result<(), String> {
    let mut conns: Vec<Conn> = Vec::new();
    let mut da_nhan = 0usize;
    loop {
        let mut tien_tri = false;
        // 1) Accept không chờ, tới trần MAX_CONN (serve_once chỉ nhận đúng một).
        if !mot || da_nhan == 0 {
            while conns.len() < MAX_CONN {
                match host
                    .net()
                    .ok_or_else(|| "không có host mạng".to_string())?
                    .thu_accept(listener)
                {
                    Ok(Some(tay)) => {
                        da_nhan += 1;
                        conns.push(Conn {
                            tay,
                            trang_thai: Some(TrangThai::DocDau {
                                buf: Vec::new(),
                                han: Instant::now() + HAN_DAU,
                            }),
                        });
                        tien_tri = true;
                        if mot {
                            break;
                        }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        for c in &conns {
                            if let Some(net) = host.net() {
                                let _ = net.close(&c.tay);
                            }
                        }
                        return Err(e);
                    }
                }
            }
        }
        // 2) Mỗi kết nối một lát, round-robin theo thứ tự accept.
        let mut i = 0;
        while i < conns.len() {
            let mut c = conns.remove(i);
            let Some(tt) = c.trang_thai.take() else {
                if let Some(net) = host.net() {
                    let _ = net.close(&c.tay);
                }
                tien_tri = true;
                continue;
            };
            match xu_ly_lat(host, &c.tay, tt, handler, span) {
                Some(next) => {
                    c.trang_thai = Some(next);
                    conns.insert(i, c);
                    i += 1;
                }
                None => {
                    if let Some(net) = host.net() {
                        let _ = net.close(&c.tay);
                    }
                    tien_tri = true;
                }
            }
        }
        // 3) serve_once: đã nhận đúng một kết nối và kết nối đó đóng ⇒ xong.
        if mot && da_nhan >= 1 && conns.is_empty() {
            return Ok(());
        }
        // 4) Không accept/đọc/ghi/handler nào xong ⇒ nghỉ 1 ms (không quay nóng).
        if !tien_tri {
            std::thread::sleep(NHIP_IDLE);
        }
    }
}

/// Chạy một lát cho một kết nối. Trả trạng thái kế tiếp; `None` = đóng.
fn xu_ly_lat(
    host: &mut dyn Host,
    tay: &str,
    tt: TrangThai,
    handler: &Value,
    span: Span,
) -> Option<TrangThai> {
    let now = Instant::now();
    match tt {
        TrangThai::DocDau { mut buf, han } => {
            if now >= han {
                return Some(dap_loi(408, "hết thời gian đọc header"));
            }
            let doc = {
                let net = host.net()?;
                net.thu_doc(tay, LAT_DOC)
            };
            match doc {
                KetQuaThuDoc::ChuaCo => Some(TrangThai::DocDau { buf, han }),
                KetQuaThuDoc::Eof => None,
                KetQuaThuDoc::Loi(_) => {
                    if buf.is_empty() {
                        None
                    } else {
                        Some(dap_loi(408, "hết thời gian đọc header"))
                    }
                }
                KetQuaThuDoc::DuLieu(v) => {
                    buf.extend_from_slice(&v);
                    if buf.len() > vis_http::MAX_HEADER + 4 && tim_header(&buf).is_none() {
                        return Some(dap_loi(431, "header yêu cầu quá lớn (> 64 KiB)"));
                    }
                    let Some(i) = tim_header(&buf) else {
                        return Some(TrangThai::DocDau { buf, han });
                    };
                    if i > vis_http::MAX_HEADER {
                        return Some(dap_loi(431, "header yêu cầu quá lớn (> 64 KiB)"));
                    }
                    let dau = match doc_dau(&buf[..i]) {
                        Ok(d) => d,
                        Err((status, msg)) => return Some(dap_loi(status, &msg)),
                    };
                    let can = dau.content_length.unwrap_or(0);
                    let mut body = buf[i + 4..].to_vec();
                    if body.len() > can {
                        body.truncate(can);
                    }
                    if body.len() < can {
                        return Some(TrangThai::DocThan {
                            dau,
                            body,
                            can,
                            han: Instant::now() + HAN_THAN,
                        });
                    }
                    Some(goi_handler(host, dau, body, handler, span))
                }
            }
        }
        TrangThai::DocThan {
            dau,
            mut body,
            can,
            han,
        } => {
            if now >= han {
                return Some(dap_loi(408, "hết thời gian đọc thân yêu cầu"));
            }
            let con = (can - body.len()).min(64 * 1024);
            let doc = {
                let net = host.net()?;
                net.thu_doc(tay, con.max(1))
            };
            match doc {
                KetQuaThuDoc::ChuaCo => Some(TrangThai::DocThan {
                    dau,
                    body,
                    can,
                    han,
                }),
                KetQuaThuDoc::Eof => Some(dap_loi(400, "thân yêu cầu ngắn hơn Content-Length")),
                KetQuaThuDoc::Loi(_) => Some(dap_loi(408, "hết thời gian đọc thân yêu cầu")),
                KetQuaThuDoc::DuLieu(v) => {
                    body.extend_from_slice(&v);
                    if body.len() >= can {
                        body.truncate(can);
                        Some(goi_handler(host, dau, body, handler, span))
                    } else {
                        Some(TrangThai::DocThan {
                            dau,
                            body,
                            can,
                            han,
                        })
                    }
                }
            }
        }
        TrangThai::GhiDap {
            bytes,
            mut off,
            han,
        } => {
            if now >= han || off >= bytes.len() {
                return None;
            }
            match host.net() {
                Some(net) => match net.thu_ghi(tay, &bytes[off..]) {
                    Ok(0) => Some(TrangThai::GhiDap { bytes, off, han }),
                    Ok(n) => {
                        off += n;
                        if off >= bytes.len() {
                            None
                        } else {
                            Some(TrangThai::GhiDap { bytes, off, han })
                        }
                    }
                    Err(_) => None,
                },
                None => None,
            }
        }
    }
}

/// Gọi handler, dựng đáp; trap ⇒ 500 + log stderr, server vẫn sống.
fn goi_handler(
    host: &mut dyn Host,
    dau: DauYeuCau,
    body: Vec<u8>,
    handler: &Value,
    span: Span,
) -> TrangThai {
    let la_head = dau.method == "HEAD";
    let req = dung_yeu_cau(dau, body);
    let kq = host.call(handler, vec![theo_map(&req)], span);
    let (status, headers, body) = match kq {
        Ok(v) => doc_dap(&v),
        Err(_) => {
            if let Some(io) = host.io() {
                let _ = io.eprintln("[http.serve] handler trap ⇒ đáp 500");
            }
            (
                500,
                vec![(
                    "Content-Type".to_string(),
                    "text/plain; charset=utf-8".to_string(),
                )],
                ThanDap::Chuoi("internal server error".to_string()),
            )
        }
    };
    let bytes = match &body {
        ThanDap::Chuoi(s) => dung_dap_co_than(status, &headers, s, la_head, false),
        ThanDap::NhiPhan(b) => dung_dap_bytes_co_than(status, &headers, b, la_head, false),
    };
    TrangThai::GhiDap {
        bytes,
        off: 0,
        han: Instant::now() + HAN_GHI,
    }
}

/// Đáp lỗi giao thức ngắn (408/431/400…), luôn đóng sau khi ghi.
fn dap_loi(status: u16, msg: &str) -> TrangThai {
    TrangThai::GhiDap {
        bytes: dung_dap(status, &[], msg),
        off: 0,
        han: Instant::now() + HAN_GHI,
    }
}

/// Yêu cầu → map `{method, path, query, headers, body}` (body UTF-8 lossy).
fn theo_map(req: &YeuCau) -> Value {
    let query = req
        .query
        .iter()
        .map(|(k, v)| (Value::Str(k.clone()), Value::Str(v.clone())))
        .collect();
    let headers = req
        .headers
        .iter()
        .map(|(k, v)| (Value::Str(k.clone()), Value::Str(v.clone())))
        .collect();
    Value::map(vec![
        (
            Value::Str("method".to_string()),
            Value::Str(req.method.clone()),
        ),
        (Value::Str("path".to_string()), Value::Str(req.path.clone())),
        (Value::Str("query".to_string()), Value::map(query)),
        (Value::Str("headers".to_string()), Value::map(headers)),
        (
            Value::Str("body".to_string()),
            Value::Str(String::from_utf8_lossy(&req.body).into_owned()),
        ),
    ])
}

/// Handler trả `HttpResp` → `(status, headers, body)`; sai hình dạng ⇒ 500.
///
/// `body` nhận `str` **hoặc** `bytes` (ST-842 `http.resp_bytes`).
/// `X-Vis-Body-Encoding: base64` là **legacy**: chỉ áp cho thân `str`; thân `bytes` dùng trực
/// tiếp và header bị bỏ trước khi gửi.
fn doc_dap(v: &Value) -> (u16, Vec<(String, String)>, ThanDap) {
    let Value::Map(m) = v else {
        return (
            500,
            vec![],
            ThanDap::Chuoi("handler không trả HttpResp (map)".to_string()),
        );
    };
    let mut status = 200i64;
    let mut headers = Vec::new();
    let mut body: Option<ThanDap> = None;
    let mut b64 = false;
    for (k, val) in m.iter() {
        let Value::Str(k) = k else { continue };
        match k.as_str() {
            "status" => {
                if let Value::Int(n) = val {
                    status = *n;
                }
            }
            "headers" => {
                if let Value::Map(h) = val {
                    for (hk, hv) in h.iter() {
                        if let (Value::Str(hk), Value::Str(hv)) = (hk, hv) {
                            if hk.eq_ignore_ascii_case("x-vis-body-encoding") {
                                b64 = hv.eq_ignore_ascii_case("base64");
                                continue;
                            }
                            headers.push((hk.clone(), hv.clone()));
                        }
                    }
                }
            }
            "body" => match val {
                Value::Str(s) => body = Some(ThanDap::Chuoi(s.clone())),
                Value::Bytes(b) => body = Some(ThanDap::NhiPhan(b.clone())),
                _ => {}
            },
            _ => {}
        }
    }
    let status = if (100..=599).contains(&status) {
        status as u16
    } else {
        500
    };
    let body = body.unwrap_or_else(|| ThanDap::Chuoi(String::new()));
    if b64 {
        if let ThanDap::Chuoi(s) = &body {
            return match super::dispatch::base64::giai_ma_chuan(s) {
                Ok(b) => (status, headers, ThanDap::NhiPhan(b)),
                Err(e) => (
                    500,
                    vec![(
                        "Content-Type".to_string(),
                        "text/plain; charset=utf-8".to_string(),
                    )],
                    ThanDap::Chuoi(format!("lỗi giải mã thân base64: {e}")),
                ),
            };
        }
    }
    (status, headers, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dap(status: i64, headers: Vec<(&str, &str)>, body: &str) -> Value {
        Value::map(vec![
            (Value::Str("status".to_string()), Value::Int(status)),
            (
                Value::Str("headers".to_string()),
                Value::map(
                    headers
                        .into_iter()
                        .map(|(k, v)| (Value::Str(k.to_string()), Value::Str(v.to_string())))
                        .collect(),
                ),
            ),
            (Value::Str("body".to_string()), Value::Str(body.to_string())),
        ])
    }

    fn dap_bytes(status: i64, headers: Vec<(&str, &str)>, body: &[u8]) -> Value {
        Value::map(vec![
            (Value::Str("status".to_string()), Value::Int(status)),
            (
                Value::Str("headers".to_string()),
                Value::map(
                    headers
                        .into_iter()
                        .map(|(k, v)| (Value::Str(k.to_string()), Value::Str(v.to_string())))
                        .collect(),
                ),
            ),
            (Value::Str("body".to_string()), Value::Bytes(body.to_vec())),
        ])
    }

    #[test]
    fn dap_base64_giai_ma_thanh_byte_va_bo_header() {
        let v = dap(
            200,
            vec![
                ("Content-Type", "image/png"),
                ("X-Vis-Body-Encoding", "base64"),
            ],
            "iVBORw==",
        );
        let (status, headers, body) = doc_dap(&v);
        assert_eq!(status, 200);
        assert!(
            !headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("x-vis-body-encoding")),
            "{headers:?}"
        );
        match body {
            ThanDap::NhiPhan(b) => assert_eq!(b, b"\x89PNG"),
            ThanDap::Chuoi(_) => panic!("phải là byte thô"),
        }
    }

    #[test]
    fn dap_base64_hong_thanh_500() {
        let v = dap(
            200,
            vec![("X-Vis-Body-Encoding", "base64")],
            "không-phải-base64!",
        );
        let (status, _, body) = doc_dap(&v);
        assert_eq!(status, 500);
        assert!(matches!(body, ThanDap::Chuoi(_)));
    }

    #[test]
    fn dap_bytes_dung_truc_tiep_va_bo_header_legacy() {
        let v = dap_bytes(
            200,
            vec![
                ("Content-Type", "image/png"),
                ("X-Vis-Body-Encoding", "base64"),
            ],
            b"\x89PNG\x00\xff",
        );
        let (status, headers, body) = doc_dap(&v);
        assert_eq!(status, 200);
        assert!(
            !headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("x-vis-body-encoding")),
            "{headers:?}"
        );
        match body {
            ThanDap::NhiPhan(b) => assert_eq!(b, b"\x89PNG\x00\xff"),
            ThanDap::Chuoi(_) => panic!("phải là byte thô"),
        }
    }
}
