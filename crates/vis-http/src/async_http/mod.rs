// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VS3-1d/W1f-HTTP** — `http.get/head` **hợp tác** trên frame scheduler.
//!
//! Mỗi lời gọi là một state machine lưu theo `frame.current`; mỗi bước I/O đi qua
//! `Scheduler::frame_reactor_poll_io`/`Scheduler::frame_reactor_poll_bytes` (tầng trên cài qua
//! [`FrameReactorBackend`]) nên khi kernel chưa sẵn sàng thì frame trả `Abort::Pending` và
//! scheduler chạy tác vụ khác. Không gọi `NetHost::connect/read/write` blocking giữa request.
//! TLS dùng handle `T:<addr>` do `AsyncNet` (CLI) cài; HTTP/1.1 trước, HTTP/2 async còn mở.
//!
//! Phần parser/redirect dùng **chung** helper của [`super`] với đường sync; chỉ khác nguồn byte
//! (reactor thay vì host blocking). Lỗi mạng/HTTP vẫn là `Result.Err(Error)`; `cap[Net]` được
//! kiểm qua `NetHost::check_net` trước mỗi lần connect.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;

use vis_diag::COMMAND_CODES;
use vis_syntax::Span;

use vis_core::host::{NetHost, DAU_QUYEN};
use vis_core::reactor::{
    frame_net_set_write, frame_net_take_write, ReactorH2Response, ReactorOp, FRAME_NET_CONNECT,
    FRAME_NET_WRITE, FRAME_TLS_CONNECT,
};
use vis_core::trap::{Abort, Trap, R};
use vis_core::value::Value;

use crate::request::{kiem_header_nguoi_dung, yeu_cau_http_than_bytes, HeaderThem};
use crate::{
    con_lai_ms, doc_header_day_du, ghep_chunked, noi_location, tach_url, tim_header, DauHttp,
    FrameReactorBackend, GiaoThuc, MAX_HEADER, MAX_HTTP,
};

/// **ST-312d (VD-289)** — môi trường scheduler + host mạng cho HTTP async.
///
/// `vis-http` không biết `vis-interp`/`vis-vm`; tầng trên cài trait này để state machine
/// vẫn dùng reactor frame (`Pending` khi kernel chưa sẵn sàng) mà không kéo theo engine.
pub trait AsyncHttpEnv {
    fn frame_current(&self) -> u32;
    fn frame_backend(&self) -> Option<std::rc::Rc<std::cell::RefCell<dyn FrameReactorBackend>>>;
    fn note_handle(&mut self, handle: &str);
    fn cancel_handle(&mut self, handle: &str);
    fn poll_io(
        &mut self,
        op: ReactorOp,
        handle: &str,
        max: usize,
        timeout_ms: i64,
        span: Span,
    ) -> R<Value>;
    fn poll_bytes(
        &mut self,
        handle: &str,
        max: usize,
        timeout_ms: i64,
        span: Span,
    ) -> R<Result<Vec<u8>, String>>;
    fn h2_send(
        &mut self,
        handle: &str,
        method: &str,
        target: &str,
        headers: &[(String, String)],
        body: &[u8],
    ) -> Result<u64, String>;
    fn h2_poll(
        &mut self,
        handle: &str,
        id: u64,
        timeout_ms: i64,
        span: Span,
    ) -> R<Result<ReactorH2Response, String>>;
    fn h2_cancel(&mut self, handle: &str, id: u64);
    fn net(&mut self) -> Option<&mut dyn NetHost>;
    fn http1_pool_ho_tro(&self) -> bool {
        self.frame_backend()
            .map(|b| b.borrow().http1_pool_ho_tro())
            .unwrap_or(false)
    }
    fn http1_pool_lay(&mut self, tls: bool, dia_chi: &str) -> Option<String> {
        self.frame_backend()
            .and_then(|b| b.borrow_mut().http1_pool_lay(tls, dia_chi))
    }
    fn http1_pool_tra(&mut self, tls: bool, dia_chi: &str, handle: &str) -> bool {
        self.frame_backend()
            .map(|b| b.borrow_mut().http1_pool_tra(tls, dia_chi, handle))
            .unwrap_or(false)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PhuongThuc {
    Get,
    Head,
}

/// **ST-843 (ADR-021)** — hình kết quả/lời gọi của state machine.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HinhDang {
    /// `http.get*`: trả thân `str`, theo redirect.
    ThanStr,
    /// **ST-1453 (0.16-2/VD-1046)**: `http.get_bytes*` — trả thân `bytes` nguyên vẹn, theo redirect.
    ThanBytes,
    /// `http.head*`: trả `{status, headers}`, không theo redirect.
    DauHead,
    /// `http.get_resp`/`request`/`post`/`put`/`patch`/`delete`: trả
    /// `{status, headers, body}` cho mọi mã, không theo redirect.
    DayDu,
    /// **ST-1482 (0.17-1/VD-1058)**: `http.request_bytes*` — thân request `bytes`, trả map
    /// `{status, headers, body: bytes}` cho mọi mã, không theo redirect.
    DayDuBytes,
}

impl PhuongThuc {
    fn ten(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Head => "HEAD",
        }
    }
}

struct HttpAsync {
    phuong_thuc: PhuongThuc,
    /// **ST-843**: hình kết quả; `ThanStr`/`DauHead` tái dùng `phuong_thuc` cũ.
    hinh: HinhDang,
    /// **ST-843**: method hiệu dụng cho `DayDu` (chữ hoa); GET/HEAD cũ để chuỗi tĩnh.
    method: String,
    /// **ST-843**: header người dùng (đã validate) và thân request cho `DayDu`.
    headers_nguoi_dung: Vec<(String, String)>,
    than: Vec<u8>,
    /// Frame đang sở hữu — hậu tố khoá connect để hai task cùng host không chung state.
    khoa: u32,
    /// URL ban đầu — dùng nhận diện state còn đúng lời gọi khi Redispatch.
    url_goc: String,
    /// URL hiện tại (đổi khi redirect).
    url: String,
    timeout_ms: u64,
    han: Instant,
    so_chuyen: u8,
    /// Handle kết nối đã sẵn sàng (`C<n>`).
    handle: Option<String>,
    /// Khoá connect đang treo (`N:…`/`T:…`) — cần đóng nếu lỗi trước khi có handle.
    dang_noi: Option<String>,
    da_gui: bool,
    du: Vec<u8>,
    dau: Option<DauHttp>,
    than_bat_dau: usize,
    /// **ST-998** — số đáp tạm 1xx đã bỏ trên kết nối/hop hiện tại (trần ở `kiem_tra`).
    so_dap_tam: u8,
    /// **VS3-W2** — id stream h2 khi handle là `H<n>`; `None` ở đường HTTP/1.1.
    h2_id: Option<u64>,
    /// **ST-397b (ADR-004 #83)** — có tái dùng kết nối idle từ pool?
    tai_su_dung: bool,
    /// **ST-397b** — đã thử retry một lần trên kết nối mới?
    da_thu_lai: bool,
    /// **ST-397b** — giữ kết nối về pool khi kết thúc sạch?
    giu_ket_noi: bool,
    /// **ST-397b** — khoá pool (tls, dia_chi).
    pool_key: Option<(bool, String)>,
    /// **ST-1708 (v0.91.0, VD-1208)** — `DayDuBytes` theo redirect (chỉ API
    /// `http.get_resp_bytes_redirect*`); GET idempotent nên không đổi method/thân khi chuyển hướng.
    theo_huong: bool,
}

#[path = "../async_http_ket_qua.rs"]
mod ket_qua;
use ket_qua::{
    ghi_log, ket_qua_head, ket_qua_head_meta, la_het_gio, loi_http, luu_set_cookie, nhan_ok,
    ok_body, ok_bytes, phan_hoi_bytes_map, phan_hoi_map, thong_tin, yeu_cau,
};

thread_local! {
    /// `frame.current` → state HTTP đang treo. Chỉ một lời gọi HTTP mỗi frame tại một thời điểm.
    static DANG_CHAY: RefCell<HashMap<u32, HttpAsync>> = RefCell::new(HashMap::new());
}

/// **ST-287 (VD-273)** — bỏ state `http.get/head` đang treo của frame tại safe point huỷ.
///
/// Backend đã đóng tay (`cancel_task_handles`) trước khi gọi hàm này; ở đây chỉ quên state để
/// frame id tái dùng không `dong()` lần hai (h2 đếm user/`RST_STREAM` đúng một lần). Không đóng
/// tay, không đổi policy language handle.
pub fn xoa_trang_thai_frame(id: u32) {
    DANG_CHAY.with(|m| {
        m.borrow_mut().remove(&id);
    });
}

enum Buoc {
    Cho,
    Xong(Value),
    ChuyenHuong,
}

pub fn http_get_async(
    host: &mut dyn AsyncHttpEnv,
    url: &str,
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    chay(
        host,
        PhuongThuc::Get,
        HinhDang::ThanStr,
        url,
        timeout_ms,
        span,
    )
}

/// **ST-1453** — GET nhị phân trên frame async: cùng state machine `http.get` nhưng trả
/// `Value::Bytes` (không lossy UTF-8).
pub fn http_get_bytes_async(
    host: &mut dyn AsyncHttpEnv,
    url: &str,
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    chay(
        host,
        PhuongThuc::Get,
        HinhDang::ThanBytes,
        url,
        timeout_ms,
        span,
    )
}

/// **ST-1708 (v0.91.0, VD-1208)** — `http.get_resp_bytes_redirect*`: GET nhị phân theo redirect
/// tối đa 5 trên frame async; trả map `{status, headers, body: bytes}` cho mã **cuối**.
pub fn http_get_resp_bytes_redirect_async(
    host: &mut dyn AsyncHttpEnv,
    url: &str,
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    chay_day_du_theo(
        host,
        HinhDang::DayDuBytes,
        "GET",
        url,
        &[],
        &[],
        timeout_ms,
        span,
        true,
    )
}

pub fn http_head_async(
    host: &mut dyn AsyncHttpEnv,
    url: &str,
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    chay(
        host,
        PhuongThuc::Head,
        HinhDang::DauHead,
        url,
        timeout_ms,
        span,
    )
}

/// **ST-843 (ADR-021)** — `http.get_resp`/`request`/`post`/`put`/`patch`/`delete` trên frame
/// async: trả map `{status, headers, body}` cho **mọi** mã, không theo redirect (khớp sync
/// `vis_http::http_request`). Validate trước mọi `poll_io` với cùng thông điệp sync.
pub fn http_request_async(
    host: &mut dyn AsyncHttpEnv,
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &str,
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    let method = method.trim().to_ascii_uppercase();
    if !crate::request::la_method_hop_le(&method) {
        return Ok(loi_http(format!("HTTP method không hợp lệ: `{method}`")));
    }
    if let Err(e) = kiem_header_nguoi_dung(headers) {
        return Ok(loi_http(e));
    }
    if body.len() > MAX_HTTP {
        return Ok(loi_http(format!(
            "thân request vượt giới hạn {MAX_HTTP} byte (8 MiB)"
        )));
    }
    chay_day_du(
        host,
        HinhDang::DayDu,
        &method,
        url,
        headers,
        body.as_bytes(),
        timeout_ms,
        span,
    )
}

/// **ST-1482 (0.17-1/VD-1058)** — `http.request_bytes`/`http.request_bytes_timeout` trên frame
/// async: thân request nhị phân `bytes`, trả map `{status, headers, body: bytes}` cho mọi mã,
/// không theo redirect; validate trước mọi `poll_io` với cùng thông điệp sync.
pub fn http_request_bytes_async(
    host: &mut dyn AsyncHttpEnv,
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &[u8],
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    let method = method.trim().to_ascii_uppercase();
    if !crate::request::la_method_hop_le(&method) {
        return Ok(loi_http(format!("HTTP method không hợp lệ: `{method}`")));
    }
    if let Err(e) = kiem_header_nguoi_dung(headers) {
        return Ok(loi_http(e));
    }
    if body.len() > MAX_HTTP {
        return Ok(loi_http(format!(
            "thân request vượt giới hạn {MAX_HTTP} byte (8 MiB)"
        )));
    }
    chay_day_du(
        host,
        HinhDang::DayDuBytes,
        &method,
        url,
        headers,
        body,
        timeout_ms,
        span,
    )
}

#[allow(clippy::too_many_arguments)]
fn chay_day_du(
    host: &mut dyn AsyncHttpEnv,
    hinh: HinhDang,
    method: &str,
    url: &str,
    headers: &[(String, String)],
    than: &[u8],
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    chay_day_du_theo(
        host, hinh, method, url, headers, than, timeout_ms, span, false,
    )
}

#[allow(clippy::too_many_arguments)]
fn chay_day_du_theo(
    host: &mut dyn AsyncHttpEnv,
    hinh: HinhDang,
    method: &str,
    url: &str,
    headers: &[(String, String)],
    than: &[u8],
    timeout_ms: u64,
    span: Span,
    theo_huong: bool,
) -> R<Value> {
    let id = host.frame_current();
    let cu = DANG_CHAY.with(|m| m.borrow_mut().remove(&id));
    let mut st = match cu {
        Some(s)
            if s.hinh == hinh
                && s.method == method
                && s.url_goc == url
                && s.headers_nguoi_dung == headers
                && s.than == than
                && s.theo_huong == theo_huong =>
        {
            s
        }
        Some(mut s) => {
            s.dong(host);
            HttpAsync::moi_day_du(hinh, method, url, headers, than, timeout_ms, id, theo_huong)
        }
        None => HttpAsync::moi_day_du(hinh, method, url, headers, than, timeout_ms, id, theo_huong),
    };
    match drive(host, &mut st, span) {
        Ok(Some(v)) => {
            st.dong(host);
            Ok(v)
        }
        Err(Abort::Pending(p)) => {
            DANG_CHAY.with(|m| m.borrow_mut().insert(id, st));
            Err(Abort::Pending(p))
        }
        Err(e) => {
            st.dong(host);
            Err(e)
        }
        Ok(None) => unreachable!("drive chỉ trả Xong/Pending"),
    }
}

fn chay(
    host: &mut dyn AsyncHttpEnv,
    phuong_thuc: PhuongThuc,
    hinh: HinhDang,
    url: &str,
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    let id = host.frame_current();
    let cu = DANG_CHAY.with(|m| m.borrow_mut().remove(&id));
    let mut st = match cu {
        Some(s)
            if s.phuong_thuc == phuong_thuc
                && s.hinh == hinh
                && s.url_goc == url
                && s.headers_nguoi_dung.is_empty()
                && s.than.is_empty() =>
        {
            // State đang treo đúng lời gọi này: tiếp tục.
            s
        }
        Some(mut s) => {
            // State cũ bị bỏ (vd task bị huỷ rồi frame id tái dùng): đóng tài nguyên.
            s.dong(host);
            HttpAsync::moi(phuong_thuc, hinh, url, timeout_ms, id)
        }
        None => HttpAsync::moi(phuong_thuc, hinh, url, timeout_ms, id),
    };
    match drive(host, &mut st, span) {
        Ok(Some(v)) => {
            st.dong(host);
            Ok(v)
        }
        Err(Abort::Pending(p)) => {
            DANG_CHAY.with(|m| m.borrow_mut().insert(id, st));
            Err(Abort::Pending(p))
        }
        Err(e) => {
            st.dong(host);
            Err(e)
        }
        Ok(None) => unreachable!("drive chỉ trả Xong/Pending"),
    }
}

impl HttpAsync {
    #[allow(clippy::too_many_arguments)]
    fn moi_day_du(
        hinh: HinhDang,
        method: &str,
        url: &str,
        headers: &[(String, String)],
        than: &[u8],
        timeout_ms: u64,
        khoa: u32,
        theo_huong: bool,
    ) -> Self {
        let timeout_ms = timeout_ms.max(1);
        Self {
            phuong_thuc: PhuongThuc::Get,
            hinh,
            method: method.to_string(),
            headers_nguoi_dung: headers.to_vec(),
            than: than.to_vec(),
            khoa,
            url_goc: url.to_string(),
            url: url.to_string(),
            timeout_ms,
            han: Instant::now() + std::time::Duration::from_millis(timeout_ms),
            so_chuyen: 0,
            handle: None,
            dang_noi: None,
            da_gui: false,
            du: Vec::new(),
            dau: None,
            than_bat_dau: 0,
            so_dap_tam: 0,
            h2_id: None,
            tai_su_dung: false,
            da_thu_lai: false,
            giu_ket_noi: false,
            pool_key: None,
            theo_huong,
        }
    }

    fn moi(phuong_thuc: PhuongThuc, hinh: HinhDang, url: &str, timeout_ms: u64, khoa: u32) -> Self {
        let timeout_ms = timeout_ms.max(1);
        Self {
            phuong_thuc,
            hinh,
            method: phuong_thuc.ten().to_string(),
            headers_nguoi_dung: Vec::new(),
            than: Vec::new(),
            khoa,
            url_goc: url.to_string(),
            url: url.to_string(),
            timeout_ms,
            han: Instant::now() + std::time::Duration::from_millis(timeout_ms),
            so_chuyen: 0,
            handle: None,
            dang_noi: None,
            da_gui: false,
            du: Vec::new(),
            dau: None,
            than_bat_dau: 0,
            so_dap_tam: 0,
            h2_id: None,
            tai_su_dung: false,
            da_thu_lai: false,
            giu_ket_noi: false,
            pool_key: None,
            theo_huong: false,
        }
    }

    /// Có theo redirect 3xx không: `ThanStr`/`ThanBytes` có; `Head`/`DayDu` không; `DayDuBytes`
    /// chỉ khi bật `theo_huong` (API `get_resp_bytes_redirect*`).
    fn co_theo_huong(&self) -> bool {
        match self.hinh {
            HinhDang::ThanStr | HinhDang::ThanBytes => true,
            HinhDang::DauHead | HinhDang::DayDu => false,
            HinhDang::DayDuBytes => self.theo_huong,
        }
    }

    /// Method hiệu dụng (GET/HEAD giữ enum cũ; `DayDu`/`DayDuBytes` dùng chuỗi đã chuẩn hoá).
    fn ten_method(&self) -> &str {
        if matches!(self.hinh, HinhDang::DayDu | HinhDang::DayDuBytes) {
            &self.method
        } else {
            self.phuong_thuc.ten()
        }
    }

    /// HEAD: `DauHead` cũ hoặc `DayDu`/`DayDuBytes` method `HEAD` (không có thân).
    fn la_head(&self) -> bool {
        self.hinh == HinhDang::DauHead
            || (matches!(self.hinh, HinhDang::DayDu | HinhDang::DayDuBytes)
                && self.method == "HEAD")
    }

    fn dat_lai_sau_chuyen_huong(&mut self) {
        self.da_gui = false;
        self.du.clear();
        self.dau = None;
        self.than_bat_dau = 0;
        self.so_dap_tam = 0;
        self.h2_id = None;
        self.giu_ket_noi = false;
    }

    /// Đóng handle/kết nối đang treo; huỷ mọi đăng ký reactor còn lại (timeout/lỗi).
    fn dong(&mut self, host: &mut dyn AsyncHttpEnv) {
        let backend = host.frame_backend();
        let Some(b) = backend else {
            self.handle = None;
            self.dang_noi = None;
            return;
        };
        if let Some(h) = self.handle.take() {
            if h.starts_with('H') {
                if let Some(id) = self.h2_id.take() {
                    host.h2_cancel(&h, id);
                }
            }
            let wk = format!("{FRAME_NET_WRITE}{h}");
            host.cancel_handle(&h);
            host.cancel_handle(&wk);
            let mut tra_pool = false;
            if self.giu_ket_noi && !h.starts_with('H') {
                if let Some((tls, addr)) = self.pool_key.take() {
                    tra_pool = b.borrow_mut().http1_pool_tra(tls, &addr, &h);
                }
            }
            if !tra_pool {
                let _ = b.borrow_mut().close(&h);
            }
        }
        if let Some(k) = self.dang_noi.take() {
            host.cancel_handle(&k);
            let _ = b.borrow_mut().close(&k);
        }
    }
}

mod client;
mod server;
use client::drive;

#[cfg(test)]
#[path = "../async_http_tests.rs"]
mod tests;
