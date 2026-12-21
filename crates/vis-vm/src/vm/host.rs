// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-284 (VD-272)** — mặt **host** của VM: cửa vào `run_with_*`, gắn host và `impl Host for Vm`.
//!
//! Tách nguyên văn khỏi `vm.rs` (R0 refactor, 0 đổi hành vi/ABI): tệp lõi chỉ còn máy ảo +
//! `Th::exec`; mọi cầu nối host nằm ở đây.

use std::rc::Rc;

use vis_bytecode::Module;
use vis_core::trap::{Abort, Trap, R};
use vis_core::value::{Value, VmFunc};
use vis_core::RunOutput;
use vis_runtime::builtin::{self, Host};
use vis_runtime::codes::RT;
use vis_syntax::Span;

use super::Vm;

/// Như [`crate::run`] nhưng gắn **host hệ thống tệp** (ST-33). `None` ⇒ `std.fs.*` ⇒ `VS0604`.
pub fn run_with_fs<'a>(
    m: &'a Module,
    text: &'a str,
    args: &[String],
    fs: Option<&'a mut dyn vis_core::host::FsHost>,
) -> RunOutput {
    run_with_hosts(m, text, args, fs, None)
}

/// **ST-63 (VD-105)**: như [`run_with_fs`] nhưng gắn **cả host mạng** (`std.net.*`); `None` ở host
/// nào ⇒ `VS0604`. Đây là cửa CLI dùng để hai đường (interp/VM) nhận **cùng** host.
pub fn run_with_hosts<'a>(
    m: &'a Module,
    text: &'a str,
    args: &[String],
    fs: Option<&'a mut dyn vis_core::host::FsHost>,
    net: Option<&'a mut dyn vis_core::host::NetHost>,
) -> RunOutput {
    run_with_hosts_caps(m, text, args, fs, net, &[])
}

/// **ST-72b (VD-103/VD-106)**: như [`run_with_hosts`] nhưng gắn giá trị quyền `cap` cho `main`.
/// **ST-89**: giữ **nguyên chữ ký cũ** — không có host `Ngoai` (wrapper của
/// [`run_with_full_hosts_caps`]).
pub fn run_with_hosts_caps<'a>(
    m: &'a Module,
    text: &'a str,
    args: &[String],
    fs: Option<&'a mut dyn vis_core::host::FsHost>,
    net: Option<&'a mut dyn vis_core::host::NetHost>,
    caps: &[(u32, Value)],
) -> RunOutput {
    run_with_full_hosts_caps(m, text, args, None, fs, net, None, caps)
}

/// **ST-89 (VD-110)**: như [`run_with_hosts_caps`] nhưng nhận **cả** host chương trình ngoài — cùng
/// trait `vis_core::host::Ngoai` mà interp dùng; VM **không** gọi `std::process`.
/// **VD-241 (Gate 1)**: nhận thêm **host cơ sở dữ liệu** (`None` ⇒ `std.sqlite.*` ⇒ `VS0604`).
#[allow(clippy::too_many_arguments)]
pub fn run_with_full_hosts_caps<'a>(
    m: &'a Module,
    text: &'a str,
    args: &[String],
    ngoai: Option<&'a mut dyn vis_core::host::Ngoai>,
    fs: Option<&'a mut dyn vis_core::host::FsHost>,
    net: Option<&'a mut dyn vis_core::host::NetHost>,
    db: Option<&'a mut dyn vis_core::host::DbHost>,
    caps: &[(u32, Value)],
) -> RunOutput {
    run_with_full_hosts_caps_sys(m, text, args, ngoai, fs, net, db, None, None, None, caps)
}

/// **Sóng 118 (VD-515)** — như [`run_with_full_hosts_caps`] nhưng nhận thêm host `EnvHost`/`IoHost`
/// (`None` ⇒ `std.env.*`/`std.io.*` ⇒ `VS0604`). Hàm cũ giữ nguyên chữ ký làm wrapper.
#[allow(clippy::too_many_arguments)]
pub fn run_with_full_hosts_caps_sys<'a>(
    m: &'a Module,
    text: &'a str,
    args: &[String],
    ngoai: Option<&'a mut dyn vis_core::host::Ngoai>,
    fs: Option<&'a mut dyn vis_core::host::FsHost>,
    net: Option<&'a mut dyn vis_core::host::NetHost>,
    db: Option<&'a mut dyn vis_core::host::DbHost>,
    env: Option<&'a mut dyn vis_core::host::EnvHost>,
    io: Option<&'a mut dyn vis_core::host::IoHost>,
    rand: Option<&'a mut dyn vis_core::host::RandHost>,
    caps: &[(u32, Value)],
) -> RunOutput {
    let mut vm = Vm::new(m, text);
    if let Some(n) = ngoai {
        vm.set_ngoai(n);
    }
    if let Some(f) = fs {
        vm.set_fs(f);
    }
    if let Some(g) = net {
        vm.set_net(g);
    }
    if let Some(d) = db {
        vm.set_db(d);
    }
    if let Some(e) = env {
        vm.set_env(e);
    }
    if let Some(i) = io {
        vm.set_io(i);
    }
    if let Some(r) = rand {
        vm.set_rand(r);
    }
    if !caps.is_empty() {
        vm.caps = caps.to_vec();
    }
    vm.run(args)
}

impl<'a> Vm<'a> {
    /// Gắn host hệ thống tệp (ST-33) — chỉ dùng qua [`crate::run_with_fs`].
    pub fn set_fs(&mut self, f: &'a mut dyn vis_core::host::FsHost) {
        self.fs = Some(f);
    }

    /// **ST-63 (VD-105)**: gắn host mạng — chỉ dùng qua [`crate::run_with_hosts`].
    pub fn set_net(&mut self, n: &'a mut dyn vis_core::host::NetHost) {
        self.net = Some(n);
    }

    /// **VD-241 (Gate 1)**: gắn host cơ sở dữ liệu — VM chỉ gọi qua trait, không biết native.
    pub fn set_db(&mut self, d: &'a mut dyn vis_core::host::DbHost) {
        self.db = Some(d);
    }

    /// **Sóng 118 (VD-515)**: gắn host môi trường — VM chỉ gọi qua trait.
    pub fn set_env(&mut self, e: &'a mut dyn vis_core::host::EnvHost) {
        self.env_host = Some(e);
    }

    /// **Sóng 118 (VD-515)**: gắn host I/O phụ — VM chỉ gọi qua trait.
    pub fn set_io(&mut self, io: &'a mut dyn vis_core::host::IoHost) {
        self.io_host = Some(io);
    }

    /// **Sóng 120 (VD-517)**: gắn host ngẫu nhiên — VM chỉ gọi qua trait.
    pub fn set_rand(&mut self, r: &'a mut dyn vis_core::host::RandHost) {
        self.rand_host = Some(r);
    }

    /// **ST-89 (VD-110)**: gắn host chương trình ngoài — VM chỉ gọi qua trait, không chạm OS.
    pub fn set_ngoai(&mut self, n: &'a mut dyn vis_core::host::Ngoai) {
        self.ngoai = Some(n);
    }

    /// **ST-419a (VD-501)**: chuẩn bị `(CapturedEnv, writeback)` cho một lần gọi closure.
    /// Closure chỉ đọc (`closure_mirrors` rỗng) dùng `CapturedEnv::Shared(Rc::clone(f))` —
    /// 0 alloc `Vec`, 0 `HashMap` `closure_cells`, vẫn đầy đủ dữ liệu nếu fallback chạy `LoadCaptured`.
    pub(crate) fn prepare_closure_env(
        &mut self,
        f: &Rc<VmFunc>,
    ) -> (
        super::CapturedEnv,
        Option<(super::ClosureCells, super::CapturedMirror)>,
    ) {
        let fi = f.idx as usize;
        let uses_cap = self.func_uses_captured.get(fi).copied().unwrap_or(true);
        let has_mirror = self.closure_mirrors.get(fi).is_some_and(|v| !v.is_empty());
        if !uses_cap && !has_mirror {
            return (super::CapturedEnv::Empty, None);
        }
        if !has_mirror {
            return (
                if f.captured.is_empty() {
                    super::CapturedEnv::Empty
                } else {
                    super::CapturedEnv::Shared(Rc::clone(f))
                },
                None,
            );
        }
        let mirror = self.closure_mirrors.get(fi).cloned().unwrap_or_default();
        let ptr = Rc::as_ptr(f) as usize;
        let cells = match self.closure_cells.get(&ptr) {
            Some(c) => c.clone(),
            None => {
                let c = Rc::new(std::cell::RefCell::new(f.captured.clone()));
                self.closure_cells.insert(ptr, c.clone());
                c
            }
        };
        let captured = super::CapturedEnv::Owned(cells.borrow().clone());
        (captured, Some((cells, mirror)))
    }

    pub(crate) fn goi_ham_bytecode(
        &mut self,
        f: &Rc<VmFunc>,
        args: Vec<Value>,
        span: Span,
    ) -> R<Value> {
        if self.depth + 1 >= super::MAX_FRAMES {
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0602",
                span,
                std::slice::from_ref(&(super::MAX_FRAMES).to_string()),
            )));
        }
        let m = self.m;
        let fc = m
            .funcs
            .get(f.idx as usize)
            .ok_or_else(|| self.hong(super::VmError::BadIdx(f.idx), span))?;
        if self.profile_on {
            vis_core::profile::ghi_nhan_goi(&fc.name);
        }
        let nlocals = fc.nlocals.max(1) as usize;
        let (captured, writeback) = self.prepare_closure_env(f);
        let mut th = match self.reusable_th.pop() {
            Some(mut t) => {
                t.reset(f.idx, nlocals, args, captured, writeback);
                t
            }
            None => {
                let mut locals = Vec::with_capacity(nlocals.max(8));
                let copy_n = args.len().min(nlocals);
                locals.extend(args.into_iter().take(copy_n));
                if nlocals > copy_n {
                    locals.resize(nlocals, Value::Unit);
                }
                let mut t = super::Th::new(m, f.idx, locals, captured);
                if let Some(fr) = t.frames.first_mut() {
                    if let Some(slot) = fr.writeback_mut() {
                        *slot = writeback;
                    }
                }
                t
            }
        };
        // **ST-844b2**: hàm gọi lồng trong cùng owner phải giữ **scope của caller** —
        // `return` chỉ huỷ scope mở *bên trong* hàm, không huỷ scope đang mở của caller.
        {
            let sb = {
                let s = self.sched.borrow();
                s.scope_depth(s.scope_owner())
            };
            if let Some(fr) = th.frames.first_mut() {
                fr.scope_base = sb;
            }
        }
        self.depth += 1;
        let v = th.exec(self);
        self.depth -= 1;
        if self.reusable_th.len() < 8 {
            th.clear_for_reuse();
            self.reusable_th.push(th);
        }
        v
    }

    /// **ST-419a (VD-501)**: gọi hàm bytecode 1 đối số không cấp phát `Vec` đối số (`stream`/`sort_by`).
    pub(crate) fn goi_ham_bytecode_1(
        &mut self,
        f: &Rc<VmFunc>,
        arg: Value,
        span: Span,
    ) -> R<Value> {
        if self.depth + 1 >= super::MAX_FRAMES {
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0602",
                span,
                std::slice::from_ref(&(super::MAX_FRAMES).to_string()),
            )));
        }
        let m = self.m;
        let fc = m
            .funcs
            .get(f.idx as usize)
            .ok_or_else(|| self.hong(super::VmError::BadIdx(f.idx), span))?;
        if self.profile_on {
            vis_core::profile::ghi_nhan_goi(&fc.name);
        }
        let nlocals = fc.nlocals.max(1) as usize;
        let (captured, writeback) = self.prepare_closure_env(f);
        let mut th = match self.reusable_th.pop() {
            Some(mut t) => {
                t.reset_1(f.idx, nlocals, arg, captured, writeback);
                t
            }
            None => {
                let mut locals = Vec::with_capacity(nlocals.max(8));
                locals.push(arg);
                if nlocals > 1 {
                    locals.resize(nlocals, Value::Unit);
                }
                let mut t = super::Th::new(m, f.idx, locals, captured);
                if let Some(fr) = t.frames.first_mut() {
                    if let Some(slot) = fr.writeback_mut() {
                        *slot = writeback;
                    }
                }
                t
            }
        };
        // **ST-844b2**: hàm gọi lồng trong cùng owner phải giữ **scope của caller** —
        // `return` chỉ huỷ scope mở *bên trong* hàm, không huỷ scope đang mở của caller.
        {
            let sb = {
                let s = self.sched.borrow();
                s.scope_depth(s.scope_owner())
            };
            if let Some(fr) = th.frames.first_mut() {
                fr.scope_base = sb;
            }
        }
        self.depth += 1;
        let v = th.exec(self);
        self.depth -= 1;
        if self.reusable_th.len() < 8 {
            th.clear_for_reuse();
            self.reusable_th.push(th);
        }
        v
    }

    /// **ST-423 (VD-505)** — chạy "lambda tí hon" (`TinyLambda`) **trực tiếp**: 0 `Th`, 0 khung,
    /// 0 `Box<FrameExtras>`, 0 `Vec` locals. Charge `steps`/`budget`/`dinh` **y hệt** đường bytecode
    /// (tổng trọng số trên lát lệnh, kiểm `safety_fuel` trước, rơi về chuẩn khi chạm ranh giới 1024
    /// bước của `budget_charge`); mọi ca sai kiểu/tràn/thiếu ngân sách trả `None` để đường chuẩn
    /// sinh trap/`Span` byte-exact.
    fn eval_tiny(
        &mut self,
        fi: u32,
        t: super::fast_code::TinyLambda,
        arg: &Value,
    ) -> Option<Value> {
        let len = t.len();
        if self.steps + len > self.safety_fuel {
            return None;
        }
        let mut w = 0i64;
        if self.budget_fast_ok {
            // **ST-860**: trọng số tính sẵn (`tiny_w`) — một phép đọc thay vòng cộng mỗi call.
            w = self.tiny_w.get(fi as usize).copied().flatten()? as i64;
            if w > self.budget_remaining {
                return None;
            }
        } else if self.budget_fee.is_some() || (self.steps..self.steps + len).any(|s| s & 1023 == 0)
        {
            return None;
        }
        let v = match t {
            super::fast_code::TinyLambda::Mul { .. } => match arg {
                Value::Int(x) => Value::Int(x.checked_mul(*x)?),
                _ => return None,
            },
            super::fast_code::TinyLambda::RemEq { mod_c, eq_c, .. } => match arg {
                Value::Int(x) if *x >= 0 => Value::Bool(x % mod_c == eq_c),
                _ => return None,
            },
            super::fast_code::TinyLambda::Field { field_const, .. } => {
                let Value::Record(rec) = arg else {
                    return None;
                };
                let c = self.m.consts.get(field_const as usize)?;
                let ten = if c.kind == 5 {
                    c.text.trim_matches('"')
                } else {
                    c.text.as_str()
                };
                let (_, val) = rec.fields.iter().find(|(k, _)| k == ten)?;
                val.clone()
            }
            // Callback 2 tham số không gọi qua `call_1`; trượt xuống kiểm arity chuẩn.
            super::fast_code::TinyLambda::Add2 { .. }
            | super::fast_code::TinyLambda::Sub2 { .. }
            | super::fast_code::TinyLambda::Mul2 { .. } => return None,
        };
        if self.profile_on {
            if let Some(fc) = self.m.funcs.get(fi as usize) {
                vis_core::profile::ghi_nhan_goi(&fc.name);
            }
        }
        self.steps += len;
        if self.budget_fast_ok {
            self.budget_remaining -= w;
            self.budget_used += w;
        }
        let d = t.dinh();
        if d > self.dinh {
            self.dinh = d;
        }
        Some(v)
    }

    /// **ST-1450 (0.16-4A/VD-1044)** — `TinyLambda` 2 tham số cho `stream.fold`: cùng hợp đồng
    /// charge `steps`/`budget`/`dinh` như [`Self::eval_tiny`], tràn/sai kiểu ⇒ `None` để đường
    /// chuẩn sinh trap byte-exact.
    fn eval_tiny_2(
        &mut self,
        fi: u32,
        t: super::fast_code::TinyLambda,
        a: &Value,
        b: &Value,
    ) -> Option<Value> {
        let len = t.len();
        if self.steps + len > self.safety_fuel {
            return None;
        }
        let mut w = 0i64;
        if self.budget_fast_ok {
            w = self.tiny_w.get(fi as usize).copied().flatten()? as i64;
            if w > self.budget_remaining {
                return None;
            }
        } else if self.budget_fee.is_some() || (self.steps..self.steps + len).any(|s| s & 1023 == 0)
        {
            return None;
        }
        let v = match t {
            super::fast_code::TinyLambda::Add2 { .. } => match (a, b) {
                (Value::Int(x), Value::Int(y)) => Value::Int(x.checked_add(*y)?),
                _ => return None,
            },
            super::fast_code::TinyLambda::Sub2 { .. } => match (a, b) {
                (Value::Int(x), Value::Int(y)) => Value::Int(x.checked_sub(*y)?),
                _ => return None,
            },
            super::fast_code::TinyLambda::Mul2 { .. } => match (a, b) {
                (Value::Int(x), Value::Int(y)) => Value::Int(x.checked_mul(*y)?),
                _ => return None,
            },
            super::fast_code::TinyLambda::Mul { .. }
            | super::fast_code::TinyLambda::RemEq { .. }
            | super::fast_code::TinyLambda::Field { .. } => return None,
        };
        if self.profile_on {
            if let Some(fc) = self.m.funcs.get(fi as usize) {
                vis_core::profile::ghi_nhan_goi(&fc.name);
            }
        }
        self.steps += len;
        if self.budget_fast_ok {
            self.budget_remaining -= w;
            self.budget_used += w;
        }
        let d = t.dinh();
        if d > self.dinh {
            self.dinh = d;
        }
        Some(v)
    }
}

impl Host for Vm<'_> {
    /// **ST-1296 (VD-950)** — `http.serve`/`serve_once` gọi trước mỗi handler: đặt lại `steps`
    /// của fuel an toàn VM cho request mới; `safety_fuel`/deadline/ngân sách ngữ nghĩa giữ nguyên.
    fn reset_request_fuel(&mut self) {
        self.steps = 0;
    }

    fn out(&mut self) -> &mut String {
        &mut self.out
    }

    fn fs(&mut self) -> Option<&mut dyn vis_core::host::FsHost> {
        self.fs
            .as_mut()
            .map(|f| &mut **f as &mut dyn vis_core::host::FsHost)
    }

    /// **ST-63 (VD-105)**: host mạng; `None` ⇒ `std.net.*` ⇒ `VS0604`.
    fn net(&mut self) -> Option<&mut dyn vis_core::host::NetHost> {
        self.net
            .as_mut()
            .map(|n| &mut **n as &mut dyn vis_core::host::NetHost)
    }

    /// **VD-241 (Gate 1)**: host cơ sở dữ liệu; `None` ⇒ `std.sqlite.*` ⇒ `VS0604`.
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

    /// **ST-89 (VD-110)**: chương trình ngoài; `None` ⇒ `VS0604`.
    fn ngoai(
        &mut self,
        ten: &str,
        args: &[String],
        raw: bool,
        stdin: &str,
        span: Span,
    ) -> Option<R<Value>> {
        self.ngoai
            .as_mut()
            .map(|n| (**n).chay(ten, args, raw, stdin, span))
    }

    /// **ST-89 (VD-110)**: `| complete` — đủ `stdout/stderr/code` từ host.
    fn ngoai_day_du(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Option<Result<vis_core::host::KetQua, vis_core::trap::Abort>> {
        self.ngoai
            .as_mut()
            .map(|n| (**n).chay_day_du(ten, args, stdin, span))
    }

    fn ngoai_day_du_with(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        cwd: Option<&str>,
        env: &[(String, String)],
        span: Span,
    ) -> Option<Result<vis_core::host::KetQua, vis_core::trap::Abort>> {
        self.ngoai
            .as_mut()
            .map(|n| (**n).chay_day_du_with(ten, args, stdin, cwd, env, span))
    }

    fn ngoai_dong(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Option<Result<Box<dyn vis_core::host::LineReader>, vis_core::trap::Abort>> {
        self.ngoai
            .as_mut()
            .map(|n| (**n).chay_dong(ten, args, stdin, span))
    }

    fn ngoai_dong_voi(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        opts: &vis_core::host::SpawnOpts,
        span: Span,
    ) -> Option<Result<Box<dyn vis_core::host::LineReader>, vis_core::trap::Abort>> {
        self.ngoai
            .as_mut()
            .map(|n| (**n).chay_dong_voi(ten, args, stdin, opts, span))
    }

    fn sched(&self) -> &std::cell::RefCell<vis_runtime::Scheduler> {
        &self.sched
    }

    /// **ST-60**: handle của VM là **chỉ số hàm bytecode** — chạy bằng `goi_ham_bytecode`.
    fn goi_than(&mut self, fi: u32, args: Vec<Value>, span: Span) -> R<Value> {
        let f = Rc::new(VmFunc {
            idx: fi,
            captured: Vec::new(),
        });
        self.goi_ham_bytecode(&f, args, span)
    }

    fn ten_than(&self, fi: u32) -> String {
        self.m
            .funcs
            .get(fi as usize)
            .map(|f| {
                f.name
                    .rsplit("::")
                    .next()
                    .unwrap_or(&f.name)
                    .trim_end_matches("$async")
                    .to_string()
            })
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
        if let Some(&fi) = self.dyn_methods.get(&(tn.clone(), method.to_string())) {
            let mut all = Vec::with_capacity(args.len() + 1);
            all.push(recv);
            all.extend(args);
            // **ST-845 (ADR-023)**: method async ⇒ tạo `Task`, không chạy thân đồng bộ.
            if self.dyn_async.contains(&(tn, method.to_string())) {
                let ten = self.ten_than(fi);
                let t = self.sched.borrow_mut().tao(fi, all, ten, span);
                return Ok(Value::Task(t));
            }
            return self.goi_than(fi, all, span);
        }
        if method == "show" && args.is_empty() {
            return Ok(Value::Str(recv.show()));
        }
        let tn = ten_kieu_value(&recv);
        Err(Abort::Trap(
            vis_core::trap::Trap::new(
                vis_runtime::codes::RT,
                format!("`{}` không có phương thức `{method}`", recv.show()),
                span,
            )
            .dich(
                vis_diag::MsgId::NoMethod,
                [tn.to_string(), method.to_string()],
            ),
        ))
    }

    fn call(&mut self, f: &Value, args: Vec<Value>, span: Span) -> R<Value> {
        match f {
            Value::Vm(v) => {
                // **ST-335a**: callback HOF (`sort_by`/`where`/`each`/`map`/`filter`, qua
                // `Host::call`) luôn truyền **1 đối số**. Trước đây VM đổ đối số thiếu thành
                // `Value::Unit` rồi trap ở phép toán trong thân (`Sub … ()`), **lệch byte** với
                // interp (`call_closure_trong` trap arity `VS0501`). Kiểm arity ở chính tầng gọi
                // closure này để cùng thông điệp/span với interp; lambda 1 đối số (ST-56) và
                // shell `sort_by` không đổi (số đối số bằng number of params).
                if let Some(fc) = self.m.funcs.get(v.idx as usize) {
                    let need = fc.nparams as usize;
                    if args.len() != need {
                        let ten = match fc.name.as_str() {
                            "" | "<closure>" => "<fn>",
                            n => n,
                        };
                        let got = args.len();
                        return Err(Abort::Trap(
                            Trap::new(
                                RT,
                                format!("hàm `{ten}` cần {need} đối số, được {got}"),
                                span,
                            )
                            .dich(
                                vis_diag::MsgId::Arity,
                                [ten.to_string(), need.to_string(), got.to_string()],
                            ),
                        ));
                    }
                }
                self.goi_ham_bytecode(v, args, span)
            }
            Value::Builtin(n) => builtin::call(self, n, args, span),
            other => Err(Abort::Trap(Trap::mau(
                RT,
                "t0259",
                span,
                std::slice::from_ref(&(other.show()).to_string()),
            ))),
        }
    }

    fn call_1(&mut self, f: &Value, arg: Value, span: Span) -> R<Value> {
        match f {
            Value::Vm(v) => {
                // **ST-860**: đường TinyLambda trước (bảng `tiny` chỉ có hàm 1 tham số nên
                // khỏi kiểm `nparams`/`funcs` khi trúng); trượt mới kiểm arity rồi gọi chuẩn.
                if self.fast_code_ok && self.deadline.is_none() {
                    if let Some(t) = self.tiny.get(v.idx as usize).copied().flatten() {
                        if let Some(out) = self.eval_tiny(v.idx, t, &arg) {
                            return Ok(out);
                        }
                    }
                }
                if let Some(fc) = self.m.funcs.get(v.idx as usize) {
                    let need = fc.nparams as usize;
                    if need != 1 {
                        let ten = match fc.name.as_str() {
                            "" | "<closure>" => "<fn>",
                            n => n,
                        };
                        return Err(Abort::Trap(
                            Trap::new(RT, format!("hàm `{ten}` cần {need} đối số, được 1"), span)
                                .dich(
                                    vis_diag::MsgId::Arity,
                                    [ten.to_string(), need.to_string(), "1".to_string()],
                                ),
                        ));
                    }
                }
                self.goi_ham_bytecode_1(v, arg, span)
            }
            Value::Builtin(n) => builtin::call(self, n, vec![arg], span),
            other => Err(Abort::Trap(Trap::mau(
                RT,
                "t0259",
                span,
                std::slice::from_ref(&(other.show()).to_string()),
            ))),
        }
    }

    fn call_2(&mut self, f: &Value, a: Value, b: Value, span: Span) -> R<Value> {
        if let Value::Vm(v) = f {
            if self.fast_code_ok && self.deadline.is_none() {
                if let Some(t) = self.tiny.get(v.idx as usize).copied().flatten() {
                    if let Some(out) = self.eval_tiny_2(v.idx, t, &a, &b) {
                        return Ok(out);
                    }
                }
            }
        }
        self.call(f, vec![a, b], span)
    }

    fn worker_parallel(&self) -> bool {
        matches!(
            self.worker.borrow().mode,
            crate::vm::worker::Mode::Parallel(_)
        )
    }

    fn spawn_task(&mut self, fi: u32, args: Vec<Value>, ten: String, span: Span) -> R<Value> {
        crate::vm::worker::spawn_task(self, fi, args, ten, span)
    }
    fn spawn_dyn_method(
        &mut self,
        recv: Value,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> R<Value> {
        let tn = ten_kieu_value(&recv);
        let key = (tn.clone(), method.to_string());
        let Some(&fi) = self.dyn_methods.get(&key) else {
            return Err(Abort::Trap(
                Trap::new(RT, format!("`{tn}` không có phương thức `{method}`"), span).dich(
                    vis_diag::MsgId::NoMethod,
                    [tn.to_string(), method.to_string()],
                ),
            ));
        };
        if !self.dyn_async.contains(&key) {
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0572",
                span,
                &[(tn).to_string(), (method).to_string()],
            )));
        }
        let mut all = Vec::with_capacity(args.len() + 1);
        all.push(recv);
        all.extend(args);
        let ten = self.ten_than(fi);
        crate::vm::worker::spawn_task(self, fi, all, ten, span)
    }

    fn await_task(&mut self, t: &std::rc::Rc<vis_core::value::Task>, span: Span) -> R<Value> {
        crate::vm::worker::await_task(self, t, span)
    }

    fn join_tasks(&mut self) -> R<()> {
        crate::vm::worker::join_tasks(self)
    }

    // **ST-292 (P4)** — hook frame driver ↔ evaluator worker (default no-op ở trait).
    fn worker_is_task(&self, id: u32) -> bool {
        crate::vm::worker::is_worker_task(self, id)
    }

    fn worker_in_flight(&self) -> bool {
        crate::vm::worker::in_flight(self)
    }

    fn worker_pump(&mut self, block: bool) -> R<usize> {
        crate::vm::worker::pump(self, block)
    }

    fn worker_final_join(&mut self) -> R<()> {
        crate::vm::worker::final_join(self)
    }

    fn worker_cancel(&mut self, id: u32) {
        crate::vm::worker::cancel_worker(self, id);
    }
}

/// **ST-845b**: tên kiểu runtime của `Value` — dùng chung cho `call_dyn_method` và
/// `spawn_dyn_method`.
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
