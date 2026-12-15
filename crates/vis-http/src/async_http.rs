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

use crate::request::{kiem_header_nguoi_dung, yeu_cau_http_than, HeaderThem};
use crate::{
    con_lai_ms, doc_header_day_du, ghep_chunked, header_h2, noi_location, tach_url, tim_header,
    DauHttp, FrameReactorBackend, GiaoThuc, MAX_HEADER, MAX_HTTP,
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
    /// `http.head*`: trả `{status, headers}`, không theo redirect.
    DauHead,
    /// `http.get_resp`/`request`/`post`/`put`/`patch`/`delete`: trả
    /// `{status, headers, body}` cho mọi mã, không theo redirect.
    DayDu,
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
}

#[path = "async_http_ket_qua.rs"]
mod ket_qua;
use ket_qua::{
    ghi_log, ket_qua_head, ket_qua_head_meta, la_het_gio, loi_http, luu_set_cookie, nhan_ok,
    ok_body, phan_hoi_map, thong_tin, yeu_cau,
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
    chay(host, PhuongThuc::Get, url, timeout_ms, span)
}

pub fn http_head_async(
    host: &mut dyn AsyncHttpEnv,
    url: &str,
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    chay(host, PhuongThuc::Head, url, timeout_ms, span)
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
    if method.is_empty() || !method.bytes().all(|b| b.is_ascii_uppercase()) {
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
        &method,
        url,
        headers,
        body.as_bytes(),
        timeout_ms,
        span,
    )
}

fn chay_day_du(
    host: &mut dyn AsyncHttpEnv,
    method: &str,
    url: &str,
    headers: &[(String, String)],
    than: &[u8],
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    let id = host.frame_current();
    let cu = DANG_CHAY.with(|m| m.borrow_mut().remove(&id));
    let mut st = match cu {
        Some(s)
            if s.hinh == HinhDang::DayDu
                && s.method == method
                && s.url_goc == url
                && s.headers_nguoi_dung == headers
                && s.than == than =>
        {
            s
        }
        Some(mut s) => {
            s.dong(host);
            HttpAsync::moi_day_du(method, url, headers, than, timeout_ms, id)
        }
        None => HttpAsync::moi_day_du(method, url, headers, than, timeout_ms, id),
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
    url: &str,
    timeout_ms: u64,
    span: Span,
) -> R<Value> {
    let id = host.frame_current();
    let cu = DANG_CHAY.with(|m| m.borrow_mut().remove(&id));
    let mut st = match cu {
        Some(s)
            if s.phuong_thuc == phuong_thuc
                && s.hinh
                    == match phuong_thuc {
                        PhuongThuc::Get => HinhDang::ThanStr,
                        PhuongThuc::Head => HinhDang::DauHead,
                    }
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
            HttpAsync::moi(phuong_thuc, url, timeout_ms, id)
        }
        None => HttpAsync::moi(phuong_thuc, url, timeout_ms, id),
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
    fn moi_day_du(
        method: &str,
        url: &str,
        headers: &[(String, String)],
        than: &[u8],
        timeout_ms: u64,
        khoa: u32,
    ) -> Self {
        let timeout_ms = timeout_ms.max(1);
        Self {
            phuong_thuc: PhuongThuc::Get,
            hinh: HinhDang::DayDu,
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
        }
    }

    fn moi(phuong_thuc: PhuongThuc, url: &str, timeout_ms: u64, khoa: u32) -> Self {
        let hinh = match phuong_thuc {
            PhuongThuc::Get => HinhDang::ThanStr,
            PhuongThuc::Head => HinhDang::DauHead,
        };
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
        }
    }

    /// Method hiệu dụng (GET/HEAD giữ enum cũ; `DayDu` dùng chuỗi đã chuẩn hoá).
    fn ten_method(&self) -> &str {
        if self.hinh == HinhDang::DayDu {
            &self.method
        } else {
            self.phuong_thuc.ten()
        }
    }

    /// HEAD: `DauHead` cũ hoặc `DayDu` method `HEAD` (không có thân).
    fn la_head(&self) -> bool {
        self.hinh == HinhDang::DauHead || (self.hinh == HinhDang::DayDu && self.method == "HEAD")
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

fn drive(host: &mut dyn AsyncHttpEnv, st: &mut HttpAsync, span: Span) -> R<Option<Value>> {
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
            let req = if st.hinh == HinhDang::DayDu {
                match yeu_cau_http_than(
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
            };
            let wk = format!("{FRAME_NET_WRITE}{handle}");
            frame_net_set_write(&wk, req.as_bytes());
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
        let mut hs = header_h2(auth.as_deref(), cookie.as_deref());
        for (k, v) in &st.headers_nguoi_dung {
            let thap = k.to_ascii_lowercase();
            if matches!(
                thap.as_str(),
                "host" | "content-length" | "connection" | "transfer-encoding"
            ) {
                continue;
            }
            hs.push((thap, v.clone()));
        }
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
        } else {
            ket_qua_head_meta(resp.status, &resp.headers)
        }));
    }
    if st.hinh != HinhDang::DayDu && (300..400).contains(&resp.status) && resp.status != 304 {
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
    if st.hinh != HinhDang::DayDu && !(200..300).contains(&resp.status) {
        return Ok(H2Buoc::Xong(loi_http(format!("HTTP {}", resp.status))));
    }
    let body = if st.hinh == HinhDang::DayDu && !(200..300).contains(&resp.status) {
        resp.body.clone()
    } else {
        let ce = match crate::request::header_gia_tri_duy_nhat(&resp.headers, "content-encoding") {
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
        return Ok(Buoc::Xong(ket_qua_head(d)));
    }
    if crate::header::khong_co_than(status) {
        // **ST-997**: `http.get` async (ThanStr) gặp 304 ⇒ Err("HTTP 304") như sync
        // (VD-920); DayDu vẫn trả map, 204/101 cuối vẫn Ok(""). Đáp tạm 1xx đã bị
        // bỏ ở vòng parse phía trên nên không tới được đây.
        if (status == 304 || status == 101) && st.hinh == HinhDang::ThanStr {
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
    // `DayDu` không theo redirect (khớp sync `http_request`); trả mã gốc cho người dùng.
    if st.hinh != HinhDang::DayDu && (300..400).contains(&status) {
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
    if st.hinh != HinhDang::DayDu && !(200..300).contains(&status) {
        return Ok(Buoc::Xong(loi_http(format!("HTTP {status}"))));
    }
    let h = st.than_bat_dau;
    let keep =
        |clean: bool| clean && giu && (st.hinh == HinhDang::DayDu || (200..300).contains(&status));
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

fn ket_thuc_eof(st: &HttpAsync) -> Value {
    let Some(d) = st.dau.as_ref() else {
        return loi_http("phản hồi HTTP không đủ header (kết nối đóng sớm)");
    };
    if st.la_head() {
        return if st.hinh == HinhDang::DayDu {
            phan_hoi_map(d.status, &d.headers, &[])
        } else {
            ket_qua_head(d)
        };
    }
    let h = st.than_bat_dau;
    let status = d.status;
    if d.chunked {
        return match ghep_chunked(&st.du[h..]) {
            Ok(Some((body, _))) => {
                match ket_qua_than(st, status, &d.headers, &body, d.content_encoding.as_deref()) {
                    Ok(v) => v,
                    Err(e) => loi_http(e),
                }
            }
            _ => loi_http("chunked: kết nối đóng khi chưa đủ chunk"),
        };
    }
    if let Some(n) = d.cl {
        if st.du.len() < h + n {
            return loi_http(format!(
                "Content-Length {n} nhưng mới đọc {} byte (kết nối đóng sớm)",
                st.du.len().saturating_sub(h)
            ));
        }
        return match ket_qua_than(
            st,
            status,
            &d.headers,
            &st.du[h..h + n],
            d.content_encoding.as_deref(),
        ) {
            Ok(v) => v,
            Err(e) => loi_http(e),
        };
    }
    match ket_qua_than(
        st,
        status,
        &d.headers,
        &st.du[h..],
        d.content_encoding.as_deref(),
    ) {
        Ok(v) => v,
        Err(e) => loi_http(e),
    }
}

/// **ST-843** — ráp kết quả theo hình: `DayDu` map `{status, headers, body}` cho mọi mã;
/// `ThanStr` chỉ thân. Giải nén chỉ khi 2xx (khớp sync).
fn ket_qua_than(
    st: &HttpAsync,
    status: u16,
    headers: &[(String, String)],
    raw: &[u8],
    ce: Option<&str>,
) -> Result<Value, String> {
    let body = if (200..300).contains(&status) {
        crate::header::giai_nen_than(raw, ce)?
    } else {
        raw.to_vec()
    };
    Ok(if st.hinh == HinhDang::DayDu {
        phan_hoi_map(status, headers, &body)
    } else {
        ok_body(&body)
    })
}

fn het_gio(st: &HttpAsync) -> Value {
    if let Some(k) = st.dang_noi.as_deref() {
        if let Some(dia_chi) = k.strip_prefix(FRAME_TLS_CONNECT) {
            let dia_chi = dia_chi.split_once('|').map(|(a, _)| a).unwrap_or(dia_chi);
            return loi_http(format!(
                "quá thời gian TLS handshake tới `{dia_chi}` sau {} ms",
                st.timeout_ms
            ));
        }
    }
    let authority = tach_url(&st.url)
        .map(|u| u.authority())
        .unwrap_or_else(|_| st.url.clone());
    loi_http(format!(
        "quá thời gian chờ HTTP từ `{authority}` sau {} ms",
        st.timeout_ms
    ))
}
fn kiem_quyen(host: &mut dyn AsyncHttpEnv, dia_chi: &str, span: Span) -> R<()> {
    let r = host.net().map(|n| n.check_net(dia_chi)).unwrap_or(Ok(()));
    match r {
        Ok(()) => Ok(()),
        Err(e) => {
            let msg = e.strip_prefix(DAU_QUYEN).unwrap_or(&e).to_string();
            Err(Abort::Trap(Trap::new(&COMMAND_CODES[3], msg, span)))
        }
    }
}

#[cfg(test)]
#[path = "async_http_tests.rs"]
mod tests;
