// SPDX-License-Identifier: MIT OR Apache-2.0
//! Trait [`Host`] — **chủ nhà** cho các hàm ngữ nghĩa cần tác dụng phụ (ST-27, ST-60, ST-292).

use vis_syntax::Span;

pub(crate) use vis_core::host::{DbHost, EnvHost, FsHost, IoHost, KetQua, NetHost, RandHost};
use vis_core::value::Value;

/// **Chủ nhà** cho các hàm ngữ nghĩa cần tác dụng phụ.
/// **Chương trình ngoài** (ST-27): `vis-interp` **không** biết OS — chỉ biết trait này.
///
/// `vis-cli` cài bằng `std::process::Command`; test/không host ⇒ `None` ⇒ `VS0604`.
pub trait Host {
    /// Bộ đệm `stdout` của chương trình.
    fn out(&mut self) -> &mut String;

    /// **ST-731a (VD-765)** — `proc.exit(code)`: xả bộ đệm stdout + stderr rồi kết thúc tiến trình.
    /// Host nhúng/LSP có thể override để không giết tiến trình chủ.
    fn exit_now(&mut self, code: i32) {
        let s = std::mem::take(self.out());
        print!("{s}");
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().flush();
        std::process::exit(code);
    }
    /// Gọi một giá trị hàm (closure/builtin) với đối số đã đánh giá.
    fn call(&mut self, f: &Value, args: Vec<Value>, span: Span) -> vis_core::trap::R<Value>;
    /// **ST-1296 (VD-950)** — mốc bắt đầu một yêu cầu HTTP mới trong `http.serve`/`http.serve_once`.
    /// Engine VM đặt lại **fuel an toàn** theo từng request để server dài hạn không chết oan khi
    /// tổng 100M lệnh tích lũy; ngân sách ngữ nghĩa (`--max-budget`/`--unlimited-budget`) không đổi.
    /// Host khác mặc định no-op.
    fn reset_request_fuel(&mut self) {}
    /// **ST-419a (VD-501)**: gọi hàm 1 đối số không cấp phát `Vec` trên đường nóng (`stream`/`sort_by`).
    fn call_1(&mut self, f: &Value, arg: Value, span: Span) -> vis_core::trap::R<Value> {
        self.call(f, vec![arg], span)
    }
    /// **ST-1450 (0.16-4A/VD-1044)** — gọi callback 2 đối số (vd `stream.fold`) không bắt buộc
    /// cấp `Vec`; mặc định gọi [`Host::call`], VM phủ đường `TinyLambda` 2 tham số khi trúng.
    fn call_2(&mut self, f: &Value, a: Value, b: Value, span: Span) -> vis_core::trap::R<Value> {
        self.call(f, vec![a, b], span)
    }
    /// Hệ thống tệp (ST-33). Mặc định: `None` ⇒ môi trường không có host ⇒ `VS0604`.
    fn fs(&mut self) -> Option<&mut dyn FsHost> {
        None
    }

    /// **ST-63 (VD-105)**: host mạng (TCP). Mặc định: `None` ⇒ `VS0604`.
    fn net(&mut self) -> Option<&mut dyn NetHost> {
        None
    }

    /// **VD-241 (Gate 1)**: host cơ sở dữ liệu (SQLite bundled ở `vis-cli`). Mặc định: `None` ⇒
    /// `VS0604` (host không có SQLite vẫn báo lỗi rõ, không panic, không hỏng tính năng khác).
    fn db(&mut self) -> Option<&mut dyn DbHost> {
        None
    }

    /// **Sóng 118 (VD-515)**: host môi trường (`std.env.*`). Mặc định `None` ⇒ `VS0604`.
    fn env(&mut self) -> Option<&mut dyn EnvHost> {
        None
    }

    /// **Sóng 118 (VD-515)**: host I/O phụ (`std.io.*`). Mặc định `None` ⇒ `VS0604`.
    fn io(&mut self) -> Option<&mut dyn IoHost> {
        None
    }

    /// **ST-1387 (ADR-039 / 0.13-5c)** — kiểm `cap[Env]` trước khi đọc biến môi trường `ten`.
    /// Mặc định cho qua (host test/mock); `EnvGuard` của CLI trả `Err` mang `DAU_QUYEN` ⇒ tầng
    /// dispatch đổi thành trap `VS0604`.
    fn kiem_cap_env(&mut self, ten: &str) -> Result<(), String> {
        let _ = ten;
        Ok(())
    }

    /// **ST-1387** — kiểm `cap[Env]` cho `env.vars`; guard lọc danh sách theo allowlist.
    fn kiem_cap_env_vars(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// **ST-1387** — kiểm `cap[Env]` cho metadata môi trường (`os`/`arch`/`home_dir`/
    /// `temp_dir`); `loai` là tên hàm không tiền tố.
    fn kiem_cap_env_meta(&mut self, loai: &str) -> Result<(), String> {
        let _ = loai;
        Ok(())
    }

    /// **ST-1387** — kiểm `cap[Term]` cho `std/term.*` và `io.is_tty`/`io.read_line`/
    /// `io.read_stdin`. Mặc định cho qua; `EnvGuard`/`IoGuard` của CLI cưỡng chế.
    fn kiem_cap_term(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// **Sóng 120 (VD-517)**: host ngẫu nhiên (`std.rand.*`). Mặc định `None` ⇒ `VS0604`.
    fn rand(&mut self) -> Option<&mut dyn RandHost> {
        None
    }

    /// Chương trình **ngoài** (ST-27). Mặc định: `None` ⇒ môi trường không có host ⇒ `VS0604`.
    fn ngoai(
        &mut self,
        _ten: &str,
        _args: &[String],
        _raw: bool,
        _stdin: &str,
        _span: Span,
    ) -> Option<vis_core::trap::R<Value>> {
        None
    }

    /// **ST-60 (VD-95)**: hàng đợi **tác vụ** của môi trường (`$tac_vu`/`$spawn`/`$await` dùng).
    /// Một `RefCell` để hai lời gọi lồng nhau (`await` trong thân tác vụ) **không** mượn chồng.
    fn sched(&self) -> &std::cell::RefCell<crate::rt::Scheduler>;

    /// **ST-60**: chạy **thân** tác vụ theo **handle của host** — interp: `sym` của `HFn`; VM: chỉ
    /// số hàm bytecode. Handle **không** bao giờ lộ ra chương trình.
    fn goi_than(&mut self, fi: u32, args: Vec<Value>, span: Span) -> vis_core::trap::R<Value>;

    /// **ST-60**: tên hàm theo handle (cho thông điệp `VS0506`); mặc định rỗng.
    fn ten_than(&self, _fi: u32) -> String {
        String::new()
    }

    /// **ST-412c (ADR-014 Pha 3B)**: dispatch động method cho `dyn Trait`.
    /// Mặc định: không hỗ trợ (engine override).
    fn call_dyn_method(
        &mut self,
        recv: Value,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> vis_core::trap::R<Value> {
        let _ = (recv, method, args);
        Err(crate::builtin::trap(
            crate::codes::RT,
            "dispatch động dyn Trait chưa được engine hỗ trợ",
            span,
        ))
    }

    /// **VS3-3b/W5 (P3)** — spawn task qua host (interp: scheduler cũ; VM: pool ở mode Parallel).
    fn spawn_task(
        &mut self,
        than: u32,
        args: Vec<Value>,
        ten: String,
        span: Span,
    ) -> vis_core::trap::R<Value>;

    /// **ST-845b (ADR-023 §5)** — `spawn d.m(args)` trên `dyn Trait`/method động: host phân giải
    /// `(kiểu runtime của recv, method)` sang handle task rồi xếp hàng sẵn sàng. Mặc định báo
    /// trap rõ cho host không hỗ trợ.
    fn spawn_dyn_method(
        &mut self,
        recv: Value,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> vis_core::trap::R<Value> {
        let _ = (recv, method, args);
        Err(crate::builtin::trap(
            crate::codes::RT,
            "`spawn` phương thức động chưa được host hỗ trợ",
            span,
        ))
    }

    /// **VS3-3b/W5 (P3)** — await tác vụ qua host (mặc định Off: `rt::await_task`).
    fn await_task(
        &mut self,
        t: &std::rc::Rc<crate::rt::Task>,
        span: Span,
    ) -> vis_core::trap::R<Value>;

    /// **VS3-3b/W5 (P3)** — join cuối qua host (mặc định Off: `rt::join_all`).
    fn join_tasks(&mut self) -> vis_core::trap::R<()>;

    /// Như [`Host::ngoai`] nhưng trả **đủ** `stdout/stderr/code` (ST-34, cho `| complete`).
    fn ngoai_day_du(
        &mut self,
        _ten: &str,
        _args: &[String],
        _stdin: &str,
        _span: Span,
    ) -> Option<Result<KetQua, vis_core::trap::Abort>> {
        None
    }

    /// **Sóng 143 (VD-541)** — `proc.run_with` (cwd + env); host cũ mặc định `None`.
    fn ngoai_day_du_with(
        &mut self,
        _ten: &str,
        _args: &[String],
        _stdin: &str,
        _cwd: Option<&str>,
        _env: &[(String, String)],
        _span: Span,
    ) -> Option<Result<KetQua, vis_core::trap::Abort>> {
        None
    }

    /// **ST-877 (VD-901)** — `proc.spawn` streaming stdout theo dòng; host cũ mặc định `None`.
    fn ngoai_dong(
        &mut self,
        _ten: &str,
        _args: &[String],
        _stdin: &str,
        _span: Span,
    ) -> Option<Result<Box<dyn vis_core::host::LineReader>, vis_core::trap::Abort>> {
        None
    }

    /// **ST-950b** (VD-927) — `proc.spawn_with` (hạn tổng/idle + stderr); host cũ `None`.
    fn ngoai_dong_voi(
        &mut self,
        _ten: &str,
        _args: &[String],
        _stdin: &str,
        _opts: &vis_core::host::SpawnOpts,
        _span: Span,
    ) -> Option<Result<Box<dyn vis_core::host::LineReader>, vis_core::trap::Abort>> {
        None
    }

    // -----------------------------------------------------------------------
    // **ST-292 (VD-275/VD-280/VD-281/VD-282)** — hook evaluator worker cho frame driver.
    // Mặc định no-op ⇒ `Off`/`Local`/non-frame P1..P3 giữ nguyên hành vi. Interp và VM
    // override để pump outcome/cancel/final join mà driver không cần biết `Scheduler.exec`.
    // -----------------------------------------------------------------------

    /// `true` nếu `id` là task evaluator **worker** (đang chờ/gửi pool), không phải frame local.
    fn worker_is_task(&self, _id: u32) -> bool {
        false
    }

    /// `true` nếu còn job/task worker chưa có outcome (pool đang in-flight).
    fn worker_in_flight(&self) -> bool {
        false
    }

    /// Rút outcome đã sẵn sàng; `block` ⇒ chờ tối đa ~50 ms rồi trả. Trả số task vừa đánh thức.
    fn worker_pump(&mut self, _block: bool) -> vis_core::trap::R<usize> {
        Ok(0)
    }

    /// Final join worker: chờ pool, cache mọi task, flush output chưa flush theo spawn order.
    fn worker_final_join(&mut self) -> vis_core::trap::R<()> {
        Ok(())
    }

    /// Huỷ hợp tác task worker (idempotent); không preempt task đang chờ host/chan.
    fn worker_cancel(&mut self, _id: u32) {}

    /// **ST-844c (ADR-022 §4)** — engine đang chạy `--workers > 1` (closure không Sendable).
    /// Interp đọc `exec.mode`, VM đọc worker mode riêng.
    fn worker_parallel(&self) -> bool {
        false
    }

    /// Đẩy mọi worker job đang chờ lô xuống pool trước khi khoá trên `SharedChan` (VD-489).
    fn flush_pending_workers(&mut self) -> vis_core::trap::R<()> {
        Ok(())
    }
}
