// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-60**: `impl Host for Interp` — tách khỏi `interp.rs` cho luật **R1** (≤1.500 dòng/tệp).
//!
//! Host là **ranh giới duy nhất** giữa interp và môi trường (ST-27/ST-33): `out`, gọi hàm,
//! chương trình ngoài, hệ thống tệp, và từ ST-60 là **hàng đợi tác vụ** `async`.

use vis_syntax::Span;

use crate::interp::{Abort, Interp, Trap, R, RT};
use crate::value::Value;

impl crate::builtin::Host for Interp<'_> {
    fn out(&mut self) -> &mut String {
        &mut self.out
    }

    fn call(&mut self, f: &Value, args: Vec<Value>, span: Span) -> R<Value> {
        self.call_value(f.clone(), args, Vec::new(), span)
    }

    fn sched(&self) -> &std::cell::RefCell<crate::rt::Scheduler> {
        &self.sched
    }

    /// **ST-60**: handle của interp là **`sym`** của `HFn`.
    fn goi_than(&mut self, fi: u32, args: Vec<Value>, span: Span) -> R<Value> {
        let Some(f) = self.fns.get(&fi).copied() else {
            return Err(Abort::Trap(Trap::mau(RT, "t0571", span, &[])));
        };
        self.call_hfn(f, args, Vec::new(), span)
    }

    fn ten_than(&self, fi: u32) -> String {
        self.fns
            .get(&fi)
            .map(|f| f.name.clone())
            .unwrap_or_default()
    }

    fn call_dyn_method(
        &mut self,
        recv: Value,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> R<Value> {
        let tn = ten_kieu_value(&recv);
        if let Some(sym) = self.mret.sym_theo_ten(&tn, method) {
            let mut all = Vec::with_capacity(args.len() + 1);
            all.push(recv);
            all.extend(args);
            // **ST-845 (ADR-023)**: trait/impl method `async` ⇒ tạo `Task`, không chạy thân.
            if self.fns.get(&sym).map(|f| f.is_async).unwrap_or(false) {
                let ten = self.ten_than(sym);
                let t = self.sched.borrow_mut().tao(sym, all, ten, span);
                return Ok(Value::Task(t));
            }
            return self.goi_than(sym, all, span);
        }
        if method == "show" && args.is_empty() {
            return Ok(Value::Str(recv.show()));
        }
        let tn = ten_kieu_value(&recv);
        Err(Abort::Trap(
            vis_core::trap::Trap::new(
                crate::interp::RT,
                format!("`{}` không có phương thức `{method}`", recv.show()),
                span,
            )
            .dich(
                vis_diag::MsgId::NoMethod,
                [tn.to_string(), method.to_string()],
            ),
        ))
    }

    fn worker_parallel(&self) -> bool {
        matches!(
            self.sched.borrow().exec.mode,
            crate::rt::exec::WorkerMode::Parallel(_)
        )
    }

    fn spawn_task(&mut self, than: u32, args: Vec<Value>, ten: String, span: Span) -> R<Value> {
        let t = self.sched.borrow_mut().spawn(than, args, ten, span);
        Ok(Value::Task(t))
    }
    fn spawn_dyn_method(
        &mut self,
        recv: Value,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> R<Value> {
        let tn = ten_kieu_value(&recv);
        let Some(sym) = self.mret.sym_theo_ten(&tn, method) else {
            return Err(Abort::Trap(
                Trap::new(RT, format!("`{tn}` không có phương thức `{method}`"), span).dich(
                    vis_diag::MsgId::NoMethod,
                    [tn.to_string(), method.to_string()],
                ),
            ));
        };
        if !self.fns.get(&sym).map(|f| f.is_async).unwrap_or(false) {
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0572",
                span,
                &[(tn).to_string(), (method).to_string()],
            )));
        }
        let Some(f) = self.fns.get(&sym).copied() else {
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0573",
                span,
                &[(tn).to_string(), (method).to_string()],
            )));
        };
        let mut all = Vec::with_capacity(args.len() + 1);
        all.push(recv);
        all.extend(args);
        all = crate::interp::goi::gop_tham_so(&f.params, all, Vec::new());
        // Cùng chọn đường như `spawn` tĩnh: Off/Local/Parallel.
        let mode = self.sched.borrow().exec.mode;
        match mode {
            crate::rt::exec::WorkerMode::Off => self.spawn_task(sym, all, f.name.clone(), span),
            crate::rt::exec::WorkerMode::Local => {
                crate::rt::exec::spawn_local(self, sym, all, f.name.clone(), span)
            }
            crate::rt::exec::WorkerMode::Parallel(_) => {
                crate::rt::exec::spawn_parallel(self, sym, all, f.name.clone(), span)
            }
        }
    }

    fn await_task(&mut self, t: &std::rc::Rc<crate::rt::Task>, span: Span) -> R<Value> {
        crate::rt::await_task(self, t, span)
    }

    fn join_tasks(&mut self) -> R<()> {
        crate::rt::join_all(self)
    }

    fn fs(&mut self) -> Option<&mut dyn vis_core::host::FsHost> {
        self.fs
            .as_mut()
            .map(|f| &mut **f as &mut dyn vis_core::host::FsHost)
    }

    /// **ST-63 (VD-105)**: host mạng (TCP) của CLI; `None` ⇒ `std.net.*` ⇒ `VS0604`.
    fn net(&mut self) -> Option<&mut dyn vis_core::host::NetHost> {
        self.net
            .as_mut()
            .map(|n| &mut **n as &mut dyn vis_core::host::NetHost)
    }

    /// **VD-241 (Gate 1)**: host cơ sở dữ liệu của CLI; `None` ⇒ `std.sqlite.*` ⇒ `VS0604`.
    fn db(&mut self) -> Option<&mut dyn vis_core::host::DbHost> {
        self.db
            .as_mut()
            .map(|d| &mut **d as &mut dyn vis_core::host::DbHost)
    }

    /// **Sóng 118 (VD-515)**: host môi trường; `None` ⇒ `std.env.*` ⇒ `VS0604`.
    fn env(&mut self) -> Option<&mut dyn vis_core::host::EnvHost> {
        self.env_host
            .as_mut()
            .map(|e| &mut **e as &mut dyn vis_core::host::EnvHost)
    }

    /// **Sóng 118 (VD-515)**: host I/O phụ; `None` ⇒ `std.io.*` ⇒ `VS0604`.
    fn io(&mut self) -> Option<&mut dyn vis_core::host::IoHost> {
        self.io_host
            .as_mut()
            .map(|io| &mut **io as &mut dyn vis_core::host::IoHost)
    }

    /// **ST-1387 (ADR-039 / 0.13-5c)**: chuyển kiểm `cap[Env]` xuống host môi trường đã bọc
    /// `EnvGuard`; host môi trường mất/không có quyền ⇒ tầng dispatch báo `VS0604` như cũ.
    fn kiem_cap_env(&mut self, ten: &str) -> Result<(), String> {
        match self.env_host.as_mut() {
            Some(e) => e.kiem_quyen_env(ten),
            None => Ok(()),
        }
    }

    fn kiem_cap_env_vars(&mut self) -> Result<(), String> {
        match self.env_host.as_mut() {
            Some(e) => e.kiem_quyen_env_vars(),
            None => Ok(()),
        }
    }

    fn kiem_cap_env_meta(&mut self, loai: &str) -> Result<(), String> {
        match self.env_host.as_mut() {
            Some(e) => e.kiem_quyen_env_meta(loai),
            None => Ok(()),
        }
    }

    /// **ST-1387**: `cap[Term]` kiểm qua host I/O và host môi trường (nếu có) — cả hai đều được
    /// CLI bọc guard cùng `Quyen`.
    fn kiem_cap_term(&mut self) -> Result<(), String> {
        if let Some(io) = self.io_host.as_mut() {
            io.kiem_quyen_term()?;
        }
        if let Some(e) = self.env_host.as_mut() {
            e.kiem_quyen_term()?;
        }
        Ok(())
    }

    /// **Sóng 120 (VD-517)**: host ngẫu nhiên; `None` ⇒ `std.rand.*` ⇒ `VS0604`.
    fn rand(&mut self) -> Option<&mut dyn vis_core::host::RandHost> {
        self.rand_host
            .as_mut()
            .map(|r| &mut **r as &mut dyn vis_core::host::RandHost)
    }

    fn ngoai(
        &mut self,
        ten: &str,
        args: &[String],
        raw: bool,
        stdin: &str,
        span: Span,
    ) -> Option<R<Value>> {
        let n = self.ngoai.as_mut()?;
        Some(n.chay(ten, args, raw, stdin, span))
    }

    fn ngoai_day_du(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Option<Result<vis_core::host::KetQua, Abort>> {
        let n = self.ngoai.as_mut()?;
        Some(n.chay_day_du(ten, args, stdin, span))
    }

    fn ngoai_day_du_with(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        cwd: Option<&str>,
        env: &[(String, String)],
        span: Span,
    ) -> Option<Result<vis_core::host::KetQua, Abort>> {
        let n = self.ngoai.as_mut()?;
        Some(n.chay_day_du_with(ten, args, stdin, cwd, env, span))
    }

    fn ngoai_dong(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Option<Result<Box<dyn vis_core::host::LineReader>, Abort>> {
        let n = self.ngoai.as_mut()?;
        Some(n.chay_dong(ten, args, stdin, span))
    }

    fn ngoai_dong_voi(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        opts: &vis_core::host::SpawnOpts,
        span: Span,
    ) -> Option<Result<Box<dyn vis_core::host::LineReader>, Abort>> {
        let n = self.ngoai.as_mut()?;
        Some(n.chay_dong_voi(ten, args, stdin, opts, span))
    }

    // **ST-292 (P4)** — hook frame driver ↔ evaluator worker (default no-op ở trait).
    fn worker_is_task(&self, id: u32) -> bool {
        crate::rt::exec::is_worker_task(&self.sched.borrow(), id)
    }

    fn worker_in_flight(&self) -> bool {
        crate::rt::exec::in_flight(&self.sched.borrow())
    }

    fn worker_pump(&mut self, block: bool) -> R<usize> {
        crate::rt::exec::pump(self, block)
    }

    fn worker_final_join(&mut self) -> R<()> {
        crate::rt::exec::final_join(self)
    }

    fn worker_cancel(&mut self, id: u32) {
        crate::rt::exec::cancel_worker(&mut self.sched.borrow_mut(), id);
    }

    fn flush_pending_workers(&mut self) -> R<()> {
        crate::rt::exec::flush_jobs(self)
    }
}

/// **ST-845b**: tên kiểu runtime của `Value` — một nguồn cho `call_dyn_method` và
/// `spawn_dyn_method` (impl người dùng tra theo tên kiểu).
fn ten_kieu_value(v: &Value) -> String {
    match v {
        Value::Record(r) => r.name.to_string(),
        Value::Enum(e) => e.enum_name.to_string(),
        Value::Int(_) => "int".into(),
        Value::Float(_) => "float".into(),
        Value::Bool(_) => "bool".into(),
        Value::Str(_) => "str".into(),
        Value::List(_) => "list".into(),
        Value::Map(_) => "map".into(),
        Value::Set(_) => "set".into(),
        Value::Bytes(_) => "bytes".into(),
        Value::Char(_) => "char".into(),
        Value::Path(_) => "path".into(),
        Value::Time(t) => match &**t {
            vis_core::value::TimeValue::Instant(_) => "Instant".into(),
            vis_core::value::TimeValue::DateTime(_) => "DateTime".into(),
            vis_core::value::TimeValue::TimeZone(_) => "TimeZone".into(),
            vis_core::value::TimeValue::ZonedDateTime(_) => "ZonedDateTime".into(),
            vis_core::value::TimeValue::PlainDate(_) => "PlainDate".into(),
            vis_core::value::TimeValue::PlainTime(_) => "PlainTime".into(),
            vis_core::value::TimeValue::PlainDateTime(_) => "PlainDateTime".into(),
        },
        Value::Unit => "()".into(),
        Value::Stream(_) => "stream".into(),
        // **ST-1369**: danh tính kiểu cho dispatch động/trait.
        Value::Ref(_) => "ref".into(),
        Value::Weak(_) => "weak".into(),
        Value::Size(_) => "size".into(),
        Value::Duration(_) => "duration".into(),
        Value::Percent(_) => "percent".into(),
        _ => "<unknown>".into(),
    }
}
