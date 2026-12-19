// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-732a (ADR-018/VD-765)** — `std.http.serve` + `std.http.serve_once`.
//! **ST-842 (ADR-020/VD-875)** — phục vụ **nhiều kết nối** bằng event loop hợp tác một luồng;
//! `http.resp_bytes` gửi thân nhị phân trực tiếp, bỏ base64.
//! **ST-1433 (0.15-3A/VD-1029)** — `http.sse(stream[str])`: đáp `text/event-stream` dạng chunked,
//! kéo lười từng sự kiện (`data: …\n\n`) và ghi dần; kết thúc stream ⇒ chunk `0` rồi đóng kết nối.
//! **ST-1434 (0.15-3A/VD-1030)** — graceful drain: handler đặt header `X-Vis-Shutdown: 1` (bị bỏ
//! khỏi đáp) ⇒ ngừng accept, đóng kết nối nhàn rỗi, để request đang xử lý/ghi hoàn tất tối đa
//! `HAN_DRAIN` rồi trả `Ok(())` (`http.serve`).
//!
//! Vòng lặp: accept không chờ (`NetHost::thu_accept`) + mỗi kết nối một lát đọc/ghi
//! (`thu_doc`/`thu_ghi`) theo máy trạng thái `DocDau -> DocThan -> GhiDap`. Handler vẫn gọi
//! **tuần tự** khi request đủ — handler CPU-heavy chặn mọi kết nối, đúng giới hạn ADR-020 §3.3.
//! Hạn tuyệt đối: 5 s header, 5 s thân, 20 s idle giữa các yêu cầu (keep-alive), 30 s ghi;
//! trần header 64 KiB/100 header, thân 8 MiB, 1000 yêu cầu/kết nối; chunked chỉ nhận
//! `Transfer-Encoding: chunked` đứng một mình; không TLS (đứng sau reverse proxy).
//! Thiếu host ⇒ trap `VS0604`; lỗi bind ⇒ `Err`.

use std::time::{Duration, Instant};

use super::*;
use vis_core::host::KetQuaThuDoc;
use vis_http::server::{
    doc_dau, dung_dap, dung_dap_bytes_co_than, dung_dap_co_than, dung_yeu_cau, tim_header,
    DauYeuCau, DocChunked, KetQuaChunked, YeuCau,
};

/// Thân đáp: chuỗi UTF-8 thông thường, hoặc byte thô (ảnh/font/wasm).
enum ThanDap {
    Chuoi(String),
    NhiPhan(Vec<u8>),
    /// **ST-1433** — thân là `stream[str]` của `http.sse`; máy chủ ghi từng sự kiện thành chunk SSE.
    Sse(Value),
}

/// Hạn tuyệt đối cho từng pha (ADR-020 §3.3) — lấy từ `vis_core::limits`.
const HAN_DAU: Duration = Duration::from_secs(vis_core::limits::HTTP_HEADER_TIMEOUT_SECS);
const HAN_THAN: Duration = Duration::from_secs(vis_core::limits::HTTP_BODY_TIMEOUT_SECS);
const HAN_GHI: Duration = Duration::from_secs(vis_core::limits::HTTP_WRITE_TIMEOUT_SECS);
/// Hạn chờ byte đầu của yêu cầu kế tiếp trên kết nối keep-alive (ST-972, > POOL_IDLE 15 s).
const HAN_IDLE: Duration = Duration::from_secs(vis_core::limits::HTTP_IDLE_TIMEOUT_SECS);
/// Trần số yêu cầu phục vụ trên một kết nối (mốc nginx `keepalive_requests`).
const MAX_REQ_CONN: usize = vis_core::limits::HTTP_MAX_REQ_CONN;
/// Trần kết nối mở đồng thời; đầy thì ngừng accept, backlog của listener giữ phần còn lại.
const MAX_CONN: usize = vis_core::limits::HTTP_MAX_CONN;
/// Nhịp nghỉ khi một turn không có tiến triển (chống quay nóng).
const NHIP_IDLE: Duration = Duration::from_millis(1);
/// **ST-1434** — hạn drain tối đa sau khi handler yêu cầu dừng (`X-Vis-Shutdown: 1`).
const HAN_DRAIN: Duration = Duration::from_secs(5);
/// Lát đọc tối đa mỗi lần.
const LAT_DOC: usize = 8 * 1024;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    // **ST-1433 (0.15-3A/VD-1029)**: `http.sse(events: stream[str]) -> HttpResp` — dựng đáp
    // `text/event-stream`; thân là chính stream để `http_server` kéo/ghi từng sự kiện.
    if id == StdId::HttpSse {
        if !matches!(args.first(), Some(Value::Stream(_))) {
            let got = args
                .first()
                .map(Value::show)
                .unwrap_or_else(|| "?".to_string());
            return Err(loi_dich(
                format!("`{name}`: đối số 1 phải là `stream[str]`, được `{got}`"),
                span,
                vis_diag::MsgId::ArgTypeMismatch,
                [
                    name.to_string(),
                    "1".to_string(),
                    "stream[str]".to_string(),
                    got,
                ],
            ));
        }
        let events = args[0].clone();
        return Ok(Value::map(vec![
            (Value::Str("status".to_string()), Value::Int(200)),
            (
                Value::Str("headers".to_string()),
                Value::map(vec![
                    (
                        Value::Str("Content-Type".to_string()),
                        Value::Str("text/event-stream; charset=utf-8".to_string()),
                    ),
                    (
                        Value::Str("Cache-Control".to_string()),
                        Value::Str("no-cache".to_string()),
                    ),
                    (
                        Value::Str("X-Accel-Buffering".to_string()),
                        Value::Str("no".to_string()),
                    ),
                ]),
            ),
            (Value::Str("body".to_string()), events),
        ]));
    }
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
                return Err(loi_dich(
                    format!("`{name}`: header phải là `map[str, str]`"),
                    span,
                    vis_diag::MsgId::ArgTypeMismatch,
                    [
                        name.to_string(),
                        "2".to_string(),
                        "map[str, str]".to_string(),
                        format!("{}: {}", k.show(), v.show()),
                    ],
                ));
            };
            hs.push((Value::Str(k.clone()), Value::Str(v.clone())));
        }
        let body = if id == StdId::HttpRespBytes {
            match &args[2] {
                Value::Bytes(b) => Value::Bytes(b.clone()),
                other => {
                    return Err(loi_dich(
                        format!("`{name}`: thân phải là `bytes`, được `{}`", ten_kieu(other)),
                        span,
                        vis_diag::MsgId::ArgTypeMismatch,
                        [
                            name.to_string(),
                            "3".to_string(),
                            "bytes".to_string(),
                            ten_kieu(other).to_string(),
                        ],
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
        return Err(loi_dich(
            format!("`{name}`: đối số 2 phải là hàm `fn(HttpReq) -> HttpResp`"),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                "2".to_string(),
                "fn(HttpReq) -> HttpResp".to_string(),
                args[1].show(),
            ],
        ));
    }
    if host.net().is_none() {
        return Err(khong_host(name, span));
    }
    let mot = matches!(id, StdId::HttpServeOnce);
    match phuc_vu(host, dia_chi, &args[1], mot, span) {
        Ok(()) => Ok(Value::ok(Value::Unit)),
        // Cùng quy ước `std.fs`/`std.net`: lỗi `[quyền] …` ⇒ trap `VS0604`; lỗi khác ⇒ `Err`.
        Err(e) => hop_nhat_fs_ten(name, Err(e), span),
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
        dem: usize,
    },
    DocThan {
        dau: DauYeuCau,
        body: Vec<u8>,
        can: usize,
        han: Instant,
        dem: usize,
        du_lai: Vec<u8>,
    },
    DocThanChunked {
        dau: DauYeuCau,
        may: DocChunked,
        han: Instant,
        dem: usize,
    },
    GhiDap {
        bytes: Vec<u8>,
        off: usize,
        han: Instant,
        giu: bool,
        du_lai: Vec<u8>,
        dem: usize,
    },
    /// **ST-1433** — đáp SSE streaming: trạng thái + bước ghi nằm ở `http_sse`.
    GhiSse(super::http_sse::TienSse),
}

struct Conn {
    tay: String,
    trang_thai: Option<TrangThai>,
}

/// Tham số bất biến dùng chung trong một lần `phuc_vu` (gói gọn đối số handler).
struct BoiCanh<'a> {
    handler: &'a Value,
    mot: bool,
    span: Span,
    /// **ST-1434** — handler đã yêu cầu graceful shutdown (`X-Vis-Shutdown: 1`).
    dung: std::cell::Cell<bool>,
    /// Hạn drain tuyệt đối; `None` khi chưa yêu cầu dừng.
    han_drain: std::cell::Cell<Option<Instant>>,
}

fn vong(
    host: &mut dyn Host,
    listener: &str,
    handler: &Value,
    mot: bool,
    span: Span,
) -> Result<(), String> {
    let cx = BoiCanh {
        handler,
        mot,
        span,
        dung: std::cell::Cell::new(false),
        han_drain: std::cell::Cell::new(None),
    };
    let mut conns: Vec<Conn> = Vec::new();
    let mut da_nhan = 0usize;
    loop {
        let mut tien_tri = false;
        // 1) Accept không chờ, tới trần MAX_CONN (serve_once chỉ nhận đúng một).
        //    **ST-1434**: đã yêu cầu dừng ⇒ không nhận kết nối mới, chỉ drain kết nối hiện có.
        if !cx.dung.get() && (!mot || da_nhan == 0) {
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
                                dem: 0,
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
            match xu_ly_lat(host, &c.tay, tt, &cx) {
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
        // 3b) **ST-1434** — graceful drain: xong khi mọi kết nối đang phục vụ đóng; quá hạn
        //     `HAN_DRAIN` thì đóng cưỡng bức phần còn lại rồi trả Ok (không treo vô hạn).
        if cx.dung.get() {
            if conns.is_empty() {
                return Ok(());
            }
            if cx.han_drain.get().is_some_and(|han| Instant::now() >= han) {
                for c in &conns {
                    if let Some(net) = host.net() {
                        let _ = net.close(&c.tay);
                    }
                }
                return Ok(());
            }
        }
        // 4) Không accept/đọc/ghi/handler nào xong ⇒ nghỉ 1 ms (không quay nóng).
        if !tien_tri {
            std::thread::sleep(NHIP_IDLE);
        }
    }
}

/// Chạy một lát cho một kết nối. Trả trạng thái kế tiếp; `None` = đóng.
fn xu_ly_lat(host: &mut dyn Host, tay: &str, tt: TrangThai, cx: &BoiCanh<'_>) -> Option<TrangThai> {
    let now = Instant::now();
    match tt {
        TrangThai::DocDau { mut buf, han, dem } => {
            // **ST-1434**: đang drain mà kết nối nhàn rỗi (không có byte chờ) ⇒ đóng ngay, không
            // giữ tới hạn idle 20 s.
            if cx.dung.get() && buf.is_empty() {
                return None;
            }
            if now >= han {
                return if buf.is_empty() {
                    None
                } else {
                    Some(dap_loi(408, "hết thời gian đọc header"))
                };
            }
            // Xét buffer trước khi đọc: byte pipelining còn dư phải được xử lý ngay,
            // không chờ thêm byte/socket mới (ST-972).
            if let Some(i) = tim_header(&buf) {
                return xu_ly_dau(host, &buf, i, dem, cx);
            }
            if buf.len() > vis_http::MAX_HEADER + 4 {
                return Some(dap_loi(431, "header yêu cầu quá lớn (> 64 KiB)"));
            }
            let doc = {
                let net = host.net()?;
                net.thu_doc(tay, LAT_DOC)
            };
            match doc {
                KetQuaThuDoc::ChuaCo => Some(TrangThai::DocDau { buf, han, dem }),
                KetQuaThuDoc::Eof => None,
                KetQuaThuDoc::Loi(_) => {
                    if buf.is_empty() {
                        None
                    } else {
                        Some(dap_loi(408, "hết thời gian đọc header"))
                    }
                }
                KetQuaThuDoc::DuLieu(v) => {
                    let trong = buf.is_empty();
                    buf.extend_from_slice(&v);
                    if buf.len() > vis_http::MAX_HEADER + 4 && tim_header(&buf).is_none() {
                        return Some(dap_loi(431, "header yêu cầu quá lớn (> 64 KiB)"));
                    }
                    let Some(i) = tim_header(&buf) else {
                        // Byte đầu tới trên conn tái dùng: kẹp hạn header, chặn cửa sổ idle tràn sang.
                        let han = if trong {
                            han.min(Instant::now() + HAN_DAU)
                        } else {
                            han
                        };
                        return Some(TrangThai::DocDau { buf, han, dem });
                    };
                    xu_ly_dau(host, &buf, i, dem, cx)
                }
            }
        }
        TrangThai::DocThan {
            dau,
            mut body,
            can,
            han,
            dem,
            du_lai,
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
                    dem,
                    du_lai,
                }),
                KetQuaThuDoc::Eof => Some(dap_loi(400, "thân yêu cầu ngắn hơn Content-Length")),
                KetQuaThuDoc::Loi(_) => Some(dap_loi(408, "hết thời gian đọc thân yêu cầu")),
                KetQuaThuDoc::DuLieu(v) => {
                    body.extend_from_slice(&v);
                    if body.len() >= can {
                        body.truncate(can);
                        Some(goi_handler(host, dau, body, du_lai, dem, cx))
                    } else {
                        Some(TrangThai::DocThan {
                            dau,
                            body,
                            can,
                            han,
                            dem,
                            du_lai,
                        })
                    }
                }
            }
        }
        TrangThai::DocThanChunked {
            dau,
            mut may,
            han,
            dem,
        } => {
            if now >= han {
                return Some(dap_loi(408, "hết thời gian đọc thân yêu cầu"));
            }
            let doc = {
                let net = host.net()?;
                net.thu_doc(tay, LAT_DOC)
            };
            match doc {
                KetQuaThuDoc::ChuaCo => Some(TrangThai::DocThanChunked { dau, may, han, dem }),
                KetQuaThuDoc::Eof => Some(dap_loi(400, "thân chunked kết thúc sớm")),
                KetQuaThuDoc::Loi(_) => Some(dap_loi(408, "hết thời gian đọc thân yêu cầu")),
                KetQuaThuDoc::DuLieu(v) => match may.doc(&v) {
                    Ok(KetQuaChunked::CanThem) => {
                        Some(TrangThai::DocThanChunked { dau, may, han, dem })
                    }
                    Ok(KetQuaChunked::Xong(du)) => {
                        Some(goi_handler(host, dau, may.than().to_vec(), du, dem, cx))
                    }
                    Err((status, msg)) => Some(dap_loi(status, &msg)),
                },
            }
        }
        TrangThai::GhiDap {
            bytes,
            mut off,
            han,
            giu,
            du_lai,
            dem,
        } => {
            if now >= han {
                return None;
            }
            if off >= bytes.len() {
                return sau_ghi(giu, du_lai, dem);
            }
            match host.net() {
                Some(net) => match net.thu_ghi(tay, &bytes[off..]) {
                    Ok(0) => Some(TrangThai::GhiDap {
                        bytes,
                        off,
                        han,
                        giu,
                        du_lai,
                        dem,
                    }),
                    Ok(n) => {
                        off += n;
                        if off >= bytes.len() {
                            sau_ghi(giu, du_lai, dem)
                        } else {
                            Some(TrangThai::GhiDap {
                                bytes,
                                off,
                                han,
                                giu,
                                du_lai,
                                dem,
                            })
                        }
                    }
                    Err(_) => None,
                },
                None => None,
            }
        }
        TrangThai::GhiSse(st) => match super::http_sse::buoc(host, tay, st, cx.span, now) {
            super::http_sse::Buoc::Tiep(st) => Some(TrangThai::GhiSse(st)),
            super::http_sse::Buoc::Dong => None,
        },
    }
}

/// Xử lý header hoàn chỉnh tại `i` trong `buf`: parse, chia thân CL hoặc đưa cho máy
/// giải chunked; byte dư sau request thuộc request kế tiếp (`du_lai`).
fn xu_ly_dau(
    host: &mut dyn Host,
    buf: &[u8],
    i: usize,
    dem: usize,
    cx: &BoiCanh<'_>,
) -> Option<TrangThai> {
    if i > vis_http::MAX_HEADER {
        return Some(dap_loi(431, "header yêu cầu quá lớn (> 64 KiB)"));
    }
    let dau = match doc_dau(&buf[..i]) {
        Ok(d) => d,
        Err((status, msg)) => return Some(dap_loi(status, &msg)),
    };
    let rest: Vec<u8> = buf[i + 4..].to_vec();
    if dau.chunked {
        let mut may = DocChunked::moi();
        return match may.doc(&rest) {
            Ok(KetQuaChunked::Xong(du)) => {
                Some(goi_handler(host, dau, may.than().to_vec(), du, dem, cx))
            }
            Ok(KetQuaChunked::CanThem) => Some(TrangThai::DocThanChunked {
                dau,
                may,
                han: Instant::now() + HAN_THAN,
                dem,
            }),
            Err((status, msg)) => Some(dap_loi(status, &msg)),
        };
    }
    let can = dau.content_length.unwrap_or(0);
    let lay = can.min(rest.len());
    let body = rest[..lay].to_vec();
    let du_lai = rest[lay..].to_vec();
    if body.len() < can {
        return Some(TrangThai::DocThan {
            dau,
            body,
            can,
            han: Instant::now() + HAN_THAN,
            dem,
            du_lai,
        });
    }
    Some(goi_handler(host, dau, body, du_lai, dem, cx))
}

/// Giữ kết nối hiệu lực: client cho phép && không phải `serve_once` && chưa chạm trần request.
fn giu_hieu_luc(giu_yc: bool, mot: bool, dem: usize) -> bool {
    giu_yc && !mot && dem + 1 < MAX_REQ_CONN
}

/// Sau khi ghi xong đáp: giữ ⇒ chờ request kế tiếp (`HAN_IDLE` nếu chưa có byte dư);
/// đóng/trần ⇒ `None`.
fn sau_ghi(giu: bool, du_lai: Vec<u8>, dem: usize) -> Option<TrangThai> {
    if !giu || dem >= MAX_REQ_CONN {
        return None;
    }
    let han = Instant::now() + if du_lai.is_empty() { HAN_IDLE } else { HAN_DAU };
    Some(TrangThai::DocDau {
        buf: du_lai,
        han,
        dem,
    })
}

/// Gọi handler, dựng đáp; trap ⇒ 500 + log stderr, server vẫn sống.
fn goi_handler(
    host: &mut dyn Host,
    dau: DauYeuCau,
    body: Vec<u8>,
    du_lai: Vec<u8>,
    dem: usize,
    cx: &BoiCanh<'_>,
) -> TrangThai {
    let la_head = dau.method == "HEAD";
    let http11 = dau.http11;
    let mut giu = giu_hieu_luc(dau.giu_ket_noi, cx.mot, dem);
    let req = dung_yeu_cau(dau, body);
    // **ST-1296 (VD-950)** — mỗi request là một đơn vị an toàn mới của VM (`safety_fuel` không
    // tích lũy qua các request); ngân sách ngữ nghĩa vẫn theo phiên như cũ.
    host.reset_request_fuel();
    let kq = host.call(cx.handler, vec![theo_map(&req)], cx.span);
    let (status, mut headers, body) = match kq {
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
    // **ST-1434** — header nội bộ `X-Vis-Shutdown: 1` yêu cầu drain rồi dừng `http.serve`; luôn
    // bị bỏ khỏi đáp (không rò chi tiết điều khiển ra client). Khi đang drain, mọi đáp đều đóng
    // kết nối sau khi ghi xong để vòng lặp thoát sạch.
    let mut yeu_cau_dung = false;
    headers.retain(|(k, v)| {
        if k.eq_ignore_ascii_case("x-vis-shutdown") {
            if v.trim() == "1" {
                yeu_cau_dung = true;
            }
            false
        } else {
            true
        }
    });
    if yeu_cau_dung {
        cx.dung.set(true);
        if cx.han_drain.get().is_none() {
            cx.han_drain.set(Some(Instant::now() + HAN_DRAIN));
        }
        giu = false;
    }
    if cx.dung.get() {
        giu = false;
    }
    // **ST-972** (review): 1xx (101/103…) không bao giờ được tái dùng kết nối.
    if (100..=199).contains(&status) {
        giu = false;
    }
    if let ThanDap::Sse(stream) = body {
        // HEAD: chỉ gửi phần đầu (không kéo stream, tránh tác dụng phụ), đóng sau đó.
        if la_head {
            let bytes = dung_dap_bytes_co_than(status, &headers, &[], true, false);
            return TrangThai::GhiDap {
                bytes,
                off: 0,
                han: Instant::now() + HAN_GHI,
                giu: false,
                du_lai,
                dem: dem + 1,
            };
        }
        let mut bytes = vis_http::server::dung_dau_sse(status, &headers, http11);
        if bytes.is_empty() {
            bytes.extend_from_slice(b"HTTP/1.1 500 Internal Server Error\r\n\r\n");
        }
        return TrangThai::GhiSse(super::http_sse::moi(stream, bytes, http11));
    }
    let bytes = match &body {
        ThanDap::Chuoi(s) => dung_dap_co_than(status, &headers, s, la_head, giu),
        ThanDap::NhiPhan(b) => dung_dap_bytes_co_than(status, &headers, b, la_head, giu),
        ThanDap::Sse(_) => unreachable!("đã xử lý ở trên"),
    };
    TrangThai::GhiDap {
        bytes,
        off: 0,
        han: Instant::now() + HAN_GHI,
        giu,
        du_lai,
        dem: dem + 1,
    }
}

/// Đáp lỗi giao thức ngắn (408/431/400…), luôn đóng sau khi ghi.
fn dap_loi(status: u16, msg: &str) -> TrangThai {
    TrangThai::GhiDap {
        bytes: dung_dap(status, &[], msg),
        off: 0,
        han: Instant::now() + HAN_GHI,
        giu: false,
        du_lai: Vec::new(),
        dem: 0,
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
                Value::Stream(_) => body = Some(ThanDap::Sse(val.clone())),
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
    fn st972_giu_hieu_luc_va_sau_ghi() {
        assert!(giu_hieu_luc(true, false, 0));
        assert!(!giu_hieu_luc(true, true, 0));
        assert!(!giu_hieu_luc(false, false, 0));
        assert!(!giu_hieu_luc(true, false, MAX_REQ_CONN - 1));
        assert!(sau_ghi(false, vec![1], 0).is_none());
        assert!(sau_ghi(true, Vec::new(), MAX_REQ_CONN).is_none());
        match sau_ghi(true, Vec::new(), 0) {
            Some(TrangThai::DocDau { buf, dem, .. }) => {
                assert!(buf.is_empty());
                assert_eq!(dem, 0);
            }
            _ => panic!("phải DocDau"),
        }
        match sau_ghi(true, b"GET".to_vec(), 3) {
            Some(TrangThai::DocDau { buf, dem, .. }) => {
                assert_eq!(buf, b"GET");
                assert_eq!(dem, 3);
            }
            _ => panic!("phải DocDau"),
        }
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
            ThanDap::Sse(_) => panic!("không phải SSE"),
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
            ThanDap::Sse(_) => panic!("không phải SSE"),
        }
    }
}
