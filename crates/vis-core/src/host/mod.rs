// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310a (VD-285)** — trait **host** dùng chung: chương trình ngoài, hệ tệp, mạng, cơ sở dữ
//! liệu. `vis-core` **không** biết OS; host thật cài các trait này (native/CLI/test).
//!
//! Nguồn gốc lịch sử: `vis-interp/src/builtin.rs`, `builtin_fs.rs`, `builtin_db.rs` (đã tách).
//! Trait `Host` của engine (có `Scheduler`) nay ở `vis-runtime/src/builtin/mod.rs`; `impl Host`
//! cho interp ở `vis-interp/src/host.rs`. `vis-core` chỉ giữ **bề mặt host** (FS/net/db/proc).

use vis_syntax::Span;

use crate::trap::{Abort, Trap, R};
use crate::value::Value;

pub mod db;
pub mod env;
pub mod fs;
pub mod fsio;
pub mod io;
pub mod rand;
pub mod temp;

pub use db::DbHost;
pub use env::EnvHost;
pub use fs::{
    chia_dong, goi_metadata, DocQuaHandle, DuongDanHandle, FsHost, LineReader, MetadataOp, MucFs,
    VecLines,
};
pub use io::IoHost;
pub use rand::RandHost;
pub use temp::{tao_tep_tam_rieng, tao_thu_muc_tam_rieng};

/// **ST-72b (VD-103/VD-106)**: dấu **cưỡng chế quyền** trong `Err` của host — `hop_nhat_fs` đổi
/// thành trap `VS0604` (không bắt được), thay vì `Err(str)` dữ liệu (vượt quyền là lỗi **môi
/// trường**, không phải dữ liệu chương trình).
pub const DAU_QUYEN: &str = "\u{1}VS0604:";

/// Kết quả **đầy đủ** của một chương trình ngoài (ST-34, cho `| complete`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KetQua {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

/// **ST-950b** (VD-927) — chế độ `stderr` của `proc.spawn_with`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StderrMode {
    Inherit,
    Pipe,
    Discard,
}

/// **ST-950b** (VD-927) — tuỳ chọn cho `proc.spawn_with`: hạn tổng, hạn idle mỗi lần kéo
/// (`0` = không hạn) và chế độ `stderr`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpawnOpts {
    pub timeout_ms: u64,
    pub idle_timeout_ms: u64,
    pub stderr: StderrMode,
}

impl Default for SpawnOpts {
    fn default() -> Self {
        Self {
            timeout_ms: 0,
            idle_timeout_ms: 0,
            stderr: StderrMode::Inherit,
        }
    }
}

pub trait Ngoai {
    /// Chạy `ten` với `args`; `stdin` (ST-34) ghi vào stdin rồi **đóng**;
    /// `raw` ⇒ trả `str` (nguyên văn) thay vì `list[str]`.
    fn chay(&mut self, ten: &str, args: &[String], raw: bool, stdin: &str, span: Span) -> R<Value>;

    /// Chạy và trả **đủ** `stdout/stderr/code` (ST-34) — cho stage `| complete`; exit≠0 **không** là lỗi.
    /// Mặc định: chưa hỗ trợ (host tự cài).
    fn chay_day_du(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Result<KetQua, Abort> {
        let _ = (ten, args, stdin);
        Err(Abort::Trap(Trap::mau(
            &vis_diag::COMMAND_CODES[3],
            "t0622",
            span,
            &[],
        )))
    }

    /// **Sóng 143 (VD-541)** — như `chay_day_du` nhưng đặt thêm **cwd** và biến môi trường
    /// `env` cho tiến trình con. Mặc định: host cũ chưa hỗ trợ ⇒ trap rõ (không bỏ qua âm thầm).
    fn chay_day_du_with(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        cwd: Option<&str>,
        env: &[(String, String)],
        span: Span,
    ) -> Result<KetQua, Abort> {
        let _ = (ten, args, stdin, cwd, env);
        Err(Abort::Trap(Trap::mau(
            &vis_diag::COMMAND_CODES[3],
            "t0623",
            span,
            &[],
        )))
    }

    /// **ST-877 (VD-901)** — `proc.spawn` streaming stdout theo dòng; host trả reader sở hữu
    /// tiến trình con (tự kill/reap khi drop). Mặc định: chưa hỗ trợ.
    fn chay_dong(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Result<Box<dyn LineReader>, Abort> {
        let _ = (ten, args, stdin);
        Err(Abort::Trap(Trap::mau(
            &vis_diag::COMMAND_CODES[3],
            "t0624",
            span,
            &[],
        )))
    }

    /// **ST-950b** (VD-927) — như [`Ngoai::chay_dong`] nhưng có hạn tổng/idle và chế độ stderr.
    /// Host cũ mặc định trap `VS0604` (`spawn_with` chưa hỗ trợ).
    fn chay_dong_voi(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        opts: &SpawnOpts,
        span: Span,
    ) -> Result<Box<dyn LineReader>, Abort> {
        let _ = (ten, args, stdin, opts);
        Err(Abort::Trap(Trap::mau(
            &vis_diag::COMMAND_CODES[3],
            "t0625",
            span,
            &[],
        )))
    }
}

/// **VS3-4b2 (VD-271)**: kết quả một request HTTP/2 (không phải API ngôn ngữ).
pub struct KetQuaHttp2 {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// **ST-842 (ADR-020/VD-875)** — kết quả một lần thử đọc **không chờ** của [`NetHost::thu_doc`].
pub enum KetQuaThuDoc {
    /// Có byte (có thể ngắn hơn `toi_da`).
    DuLieu(Vec<u8>),
    /// Chưa có byte nào — kết nối còn sống, thử lại turn sau.
    ChuaCo,
    /// EOF: peer đã đóng chiều ghi.
    Eof,
    /// Lỗi thật (không phải "chưa có dữ liệu").
    Loi(String),
}

/// **Host mạng** (ST-63, VD-100/VD-105) — `vis-interp`/`vis-vm` **không** biết `std::net`; `vis-cli`
/// cài TCP thật. Thiếu host ⇒ `VS0604` (cùng mẫu [`FsHost`], VD-60 (2)). Handle là **chuỗi mờ** —
/// chương trình không thấy địa chỉ/socket; body **nhị phân** (`Vec<u8>`) để không cắt sai UTF-8.
pub trait NetHost {
    /// Nối TCP tới `dia_chi` (`host:port`), chờ tối đa `timeout_ms`. Trả **handle mờ**.
    fn connect(&mut self, dia_chi: &str, timeout_ms: u64) -> Result<String, String>;
    /// **VS3-4a (VD-271)**: nối **TLS** tới `dia_chi` (`host:port`), xác thực chứng chỉ theo kho
    /// gốc của host, chờ tối đa `timeout_ms` cho cả TCP + handshake. Trả **handle mờ** dùng chung
    /// `read`/`write`/`close` với [`connect`](Self::connect).
    ///
    /// Mặc định **từ chối** (host không có TLS) — lỗi dữ liệu rõ ràng, không panic; host nào hỗ trợ
    /// thì cài đặt. `vis-cli` bật TLS mặc định trên nền không phải wasm32.
    fn connect_tls(&mut self, dia_chi: &str, timeout_ms: u64) -> Result<String, String> {
        let _ = (dia_chi, timeout_ms);
        Err("HTTPS không được hỗ trợ bởi host mạng này".to_string())
    }

    /// **VS3-1d/W1f-HTTP** — kiểm quyền `cap[Net]` **không mở kết nối**. Đường async tự
    /// đăng ký reactor nên phải gọi hook này trước khi connect; host không có policy trả `Ok`.
    fn check_net(&mut self, _dia_chi: &str) -> Result<(), String> {
        Ok(())
    }

    /// **VS3-4b (VD-271)**: nối cho **HTTP** — `tls` chọn `connect_tls`/`connect`,
    /// `cho_phep_pool` cho phép host tái dùng kết nối idle. Trả `(handle, tái_sử_dụng)`; host
    /// không có pool (mặc định) luôn trả `false` và hoạt động one-shot như cũ.
    fn connect_http(
        &mut self,
        dia_chi: &str,
        tls: bool,
        cho_phep_pool: bool,
        timeout_ms: u64,
    ) -> Result<(String, bool), String> {
        let _ = cho_phep_pool;
        let tay = if tls {
            self.connect_tls(dia_chi, timeout_ms)?
        } else {
            self.connect(dia_chi, timeout_ms)?
        };
        Ok((tay, false))
    }

    /// **VS3-4b (VD-271)**: kết thúc một request HTTP. `giu_lai = true` ⇒ host **có thể** đưa kết
    /// nối về pool idle (chỉ khi response cho phép keep-alive); mặc định **đóng** như one-shot cũ.
    fn tra_http(&mut self, tay: &str, giu_lai: bool) -> Result<(), String> {
        let _ = giu_lai;
        self.close(tay)
    }

    /// **VS3-4b (VD-271)**: cookie jar của host (nếu có). Mặc định `None` ⇒ `http.get/head` không
    /// gửi/lưu cookie; host hỗ trợ trả jar để tầng HTTP đọc/ghi. Không phải API ngôn ngữ.
    fn cookie_jar(&mut self) -> Option<&mut crate::cookie::CookieJar> {
        None
    }

    /// **VS3-4b2**: thử một request qua **HTTP/2** nếu host/feature hỗ trợ. `Ok(None)` = host không
    /// dùng h2 (feature tắt, hoặc server không chọn ALPN `h2`) ⇒ tầng HTTP fallback HTTP/1.1.
    /// Mặc định `None`; `vis-cli` cài khi bật feature `http2`.
    fn http2_get(
        &mut self,
        _dia_chi: &str,
        _target: &str,
        _method: &str,
        _headers: &[(String, String)],
        _timeout_ms: u64,
    ) -> Result<Option<KetQuaHttp2>, String> {
        Ok(None)
    }

    /// **ST-1482 (0.17-1/VD-1058)** — như [`Self::http2_get`] nhưng nhận **thân request**
    /// `bytes` (DATA frame h2). Mặc định `Ok(None)` ⇒ tầng HTTP fallback HTTP/1.1.
    fn http2_request(
        &mut self,
        _dia_chi: &str,
        _target: &str,
        _method: &str,
        _headers: &[(String, String)],
        _body: &[u8],
        _timeout_ms: u64,
    ) -> Result<Option<KetQuaHttp2>, String> {
        Ok(None)
    }
    /// **ST-65**: lắng nghe trên `dia_chi`. Trả **handle mờ**.
    fn listen(&mut self, dia_chi: &str) -> Result<String, String>;
    /// **ST-65**: địa chỉ local của tay.
    fn local_addr(&mut self, tay: &str) -> Result<String, String>;
    /// **ST-65**: nhận một kết nối, chờ tối đa `timeout_ms`. Trả **handle mờ**.
    fn accept(&mut self, tay: &str, timeout_ms: u64) -> Result<String, String>;
    /// Đọc tối đa `toi_da` **byte**; `Ok(vec![])` = **EOF** (không phải lỗi). Hết giờ ⇒ `Err`.
    fn read(&mut self, tay: &str, toi_da: usize, timeout_ms: u64) -> Result<Vec<u8>, String>;
    /// Ghi cả `du_lieu` (body nhị phân).
    fn write(&mut self, tay: &str, du_lieu: &[u8]) -> Result<(), String>;

    /// **ST-842 (ADR-020)** — thử `accept` **không chờ**: `Ok(Some(tay))` khi có kết nối,
    /// `Ok(None)` khi chưa có, `Err` khi listener hỏng. Host không override dùng fallback
    /// `accept(·, 1)` + nhận diện chuỗi timeout (chỉ đúng cho host cũ/mock).
    fn thu_accept(&mut self, tay: &str) -> Result<Option<String>, String> {
        match self.accept(tay, 1) {
            Ok(h) => Ok(Some(h)),
            Err(e) if e.contains("quá thời gian") || e.contains("timeout") => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// **ST-842 (ADR-020)** — thử đọc **không chờ** một lát. Host native override bằng
    /// `O_NONBLOCK`; fallback dùng `read(·,·,1)` và nhận diện chuỗi timeout.
    fn thu_doc(&mut self, tay: &str, toi_da: usize) -> KetQuaThuDoc {
        match self.read(tay, toi_da, 1) {
            Ok(v) if v.is_empty() => KetQuaThuDoc::Eof,
            Ok(v) => KetQuaThuDoc::DuLieu(v),
            Err(e) if e.contains("quá thời gian") || e.contains("timeout") => {
                KetQuaThuDoc::ChuaCo
            }
            Err(e) => KetQuaThuDoc::Loi(e),
        }
    }

    /// **ST-842 (ADR-020)** — thử ghi **không chờ**, trả số byte đã ghi (`Ok(0)` = thử lại).
    /// Fallback ghi cả khối như `write` cũ (host mock/cũ không đổi hành vi).
    fn thu_ghi(&mut self, tay: &str, du_lieu: &[u8]) -> Result<usize, String> {
        self.write(tay, du_lieu)?;
        Ok(du_lieu.len())
    }

    /// Đóng tay; tay lạ ⇒ `Err`.
    fn close(&mut self, tay: &str) -> Result<(), String>;

    /// **ST-1379 (ADR-039, 0.13-5b)** — bind một socket **UDP** trên `dia_chi` (`host:port`, cổng
    /// `0` lấy cổng tạm). Trả **handle mờ** `"U<n>"`; host không hỗ trợ ⇒ `Err` dữ liệu rõ ràng.
    fn udp_bind(&mut self, dia_chi: &str) -> Result<String, String> {
        let _ = dia_chi;
        Err("UDP không được hỗ trợ bởi host mạng này".to_string())
    }

    /// **ST-1379** — địa chỉ local thực tế của handle UDP (`ip:port`).
    fn udp_local_addr(&mut self, tay: &str) -> Result<String, String> {
        let _ = tay;
        Err("UDP không được hỗ trợ bởi host mạng này".to_string())
    }

    /// **ST-1379** — gửi một datagram tới `dia_chi`; trả **số byte đã gửi**. Host phải kiểm
    /// `cap[Net]` cho đích trước khi gửi (ở `NetGuard`).
    fn udp_send_to(&mut self, tay: &str, dia_chi: &str, du_lieu: &[u8]) -> Result<usize, String> {
        let _ = (tay, dia_chi, du_lieu);
        Err("UDP không được hỗ trợ bởi host mạng này".to_string())
    }

    /// **ST-1379** — nhận một datagram tối đa `toi_da` byte, chờ tối đa `timeout_ms` (`0` = chặn).
    /// Trả `(bytes, "ip:port nguồn")`; hết giờ ⇒ `Err` chứa "quá thời gian".
    fn udp_recv_from(
        &mut self,
        tay: &str,
        toi_da: usize,
        timeout_ms: u64,
    ) -> Result<(Vec<u8>, String), String> {
        let _ = (tay, toi_da, timeout_ms);
        Err("UDP không được hỗ trợ bởi host mạng này".to_string())
    }

    /// **ST-1379** — đóng handle UDP; tay lạ ⇒ `Err`.
    fn udp_close(&mut self, tay: &str) -> Result<(), String> {
        let _ = tay;
        Err("UDP không được hỗ trợ bởi host mạng này".to_string())
    }

    /// **ST-1379 (ADR-039, 0.13-5b)** — phân giải tên miền/IP literal sang danh sách địa chỉ IP
    /// dạng chuỗi (đã lọc trùng, sắp ổn định). Host phải kiểm `cap[Net]` cho `host` ở `NetGuard`;
    /// host không hỗ trợ ⇒ `Err` dữ liệu rõ ràng.
    fn resolve(&mut self, host: &str) -> Result<Vec<String>, String> {
        let _ = host;
        Err("DNS không được hỗ trợ bởi host mạng này".to_string())
    }

    /// **ST-64**: nhật ký cho **tầng giao thức** (HTTP) khi `--explain-perms`; mặc định **không in**.
    /// CLI cài để in `NET http GET …` ra stderr; interp/VM không biết stderr.
    fn ghi_nhat_ky(&mut self, _dong: &str) {}
}
