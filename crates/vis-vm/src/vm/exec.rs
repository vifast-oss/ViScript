// SPDX-License-Identifier: MIT OR Apache-2.0
//! Vòng lặp thực thi bytecode `Th::exec` tách khỏi `vm.rs` (**ST-311a / VD-286**, **ST-419a / VD-501**).
//!
//! Chứa đủ phòng vệ runtime: `MAX_FRAMES`, `MAX_ITER_DEPTH` (`#195`), `safety_fuel`,
//! `deadline` wall-clock monotonic (`#195`), và `pop_frame` trap writeback ngoài miền (`#190`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use vis_bytecode::{Instr, GLOBAL_SLOT_BASE};
use vis_core::trap::{Abort, Trap, R};
use vis_core::value::{self, Value, VmFunc};
use vis_runtime::builtin::{self, Host};
use vis_runtime::codes::RT;
use vis_syntax::Span;

use super::fast_exec::{exec_fast_loop, FastLoopExit};
use super::fast_ops::{
    fast_bin_int, fast_interp, span_at, try_fast_call_method, try_fast_index, try_fast_set_list,
};
use super::vm_helpers::*;
use super::{
    Frame, ResolvedBuiltin, Th, Vm, VmError, DEADLINE_CODE, MAX_FRAMES, MAX_ITER_DEPTH,
    SAFETY_FUEL_CODE,
};
use crate::vm_frame::{MethodKind, MethodLoop};

impl<'m> Th<'m> {
    pub(crate) fn exec(&mut self, vm: &mut Vm<'_>) -> R<Value> {
        let m = self.m;
        loop {
            if !self.methods.is_empty() {
                self.method_poll(vm)?;
            } else if vm.fast_code_ok {
                match exec_fast_loop(self, vm) {
                    FastLoopExit::ReturnRoot(v) => return Ok(v),
                    FastLoopExit::Trap(a) => return Err(a),
                    FastLoopExit::Fallback => {}
                }
            }
            let Some(fr) = self.frames.last() else {
                return Ok(Value::Unit);
            };
            // Ghi nhận độ sâu ngăn xếp **lớn nhất của khung** (bất biến fuzz ST-21: `dinh ≤ need`).
            let depth_cur = self.st.len().saturating_sub(fr.st_base);
            if depth_cur > vm.dinh {
                vm.dinh = depth_cur;
            }
            let fi = fr.fi;
            let pc = fr.pc;
            let f = &m.funcs[fi as usize];
            if pc >= f.code.len() {
                // Hết mã mà không `Return`/`Halt` — trả `()`.
                let v = Value::Unit;
                self.pop_frame(Span::new(0, 0))?;
                if self.frames.is_empty() {
                    return Ok(v);
                }
                self.st.push(v);
                continue;
            }

            let ins = f.code[pc];
            // **ST-276 (VD-256) + ST-419a**: đường nhanh budget O(1) không vòng lặp; chỉ rơi về
            // `budget_charge` khi sắp trap `VS0510` hoặc bật trace/quota/worker.
            if vm.budget_fast_ok {
                let w = vm
                    .budget_fast_w
                    .get(fi as usize)
                    .and_then(|v| v.get(pc))
                    .copied()
                    .unwrap_or(0) as i64;
                if w != 0 {
                    if w <= vm.budget_remaining {
                        vm.budget_remaining -= w;
                        vm.budget_used += w;
                    } else {
                        vm.budget_charge(fi, pc, span_at(f, pc))?;
                    }
                }
            } else if vm.budget_fee.is_some() || vm.steps & 1023 == 0 {
                vm.budget_charge(fi, pc, span_at(f, pc))?;
            }

            self.frames.last_mut().expect("khung").pc = pc + 1;
            vm.steps += 1;
            if vm.steps > vm.safety_fuel {
                let cap = vm.safety_fuel;
                return Err(Abort::Trap(
                    Trap::new(
                        SAFETY_FUEL_CODE,
                        format!(
                            "VM safety fuel cạn (>{cap} lệnh) — hàng rào an toàn bytecode, không phải ngân sách ngữ nghĩa"
                        ),
                        span_at(f, pc),
                    )
                    .dich(vis_diag::MsgId::SafetyFuel, [cap.to_string()]),
                ));
            }
            if vm.steps & 0xFFF == 0 {
                if let Some(dl) = vm.deadline {
                    if std::time::Instant::now() >= dl {
                        return Err(Abort::Trap(
                            Trap::new(
                                DEADLINE_CODE,
                                "VM hết thời gian chạy tối đa (deadline wall-clock)",
                                span_at(f, pc),
                            )
                            .dich(
                                vis_diag::MsgId::DeadlineExceeded,
                                std::iter::empty::<String>(),
                            ),
                        ));
                    }
                }
            }
            match ins {
                Instr::Const(i) => {
                    let v = match vm.decoded_consts.get(i as usize) {
                        Some(Some(Ok(val))) => val.clone(),
                        _ => vm.lit(i, span_at(f, pc))?,
                    };
                    self.st.push(v);
                }
                Instr::LoadLocal(i) => {
                    let v = if i >= GLOBAL_SLOT_BASE {
                        vm.doc_global((i - GLOBAL_SLOT_BASE) as usize, span_at(f, pc))?
                    } else {
                        let fr = self.frames.last().expect("khung");
                        if (i as usize) < fr.local_len {
                            self.locals[fr.local_base + i as usize].clone()
                        } else {
                            vm.doc_local(self.cur_locals(), i, span_at(f, pc))?
                        }
                    };
                    self.st.push(v);
                }
                Instr::StoreLocal(i) | Instr::Assign(i) | Instr::BindLocal(i) => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    if i >= GLOBAL_SLOT_BASE {
                        let k = (i - GLOBAL_SLOT_BASE) as usize;
                        if k >= vm.globals.len() {
                            return Err(vm.hong(VmError::BadIdx(i as u32), span_at(f, pc)));
                        }
                        vm.globals[k] = Some(v);
                    } else {
                        let fr = self.frames.last().expect("khung");
                        if (i as usize) < fr.local_len {
                            self.locals[fr.local_base + i as usize] = v;
                        } else {
                            let locals = self.cur_locals_mut();
                            vm.ghi_local(locals, i, v, span_at(f, pc))?;
                        }
                    }
                }
                Instr::LoadCaptured(i) => {
                    let fr = self.frames.last().expect("khung");
                    let v = vm.doc_captured(fr.captured().as_slice(), i, span_at(f, pc))?;
                    self.st.push(v);
                }
                Instr::Pop => {
                    self.pop(vm, span_at(f, pc))?;
                }
                Instr::Dup => {
                    let base = self.st_base();
                    if self.st.len() <= base {
                        return Err(vm.hong(VmError::StackUnderflow, span_at(f, pc)));
                    }
                    let v = self.st.last().expect("đã kiểm > base").clone();
                    self.st.push(v);
                }
                Instr::Bin(op) => {
                    let base = self.st_base();
                    let len = self.st.len();
                    if len >= base + 2 && op != vis_hir::BinOp::Pipe {
                        if let Some(res) = fast_bin_int(op, &self.st[len - 2], &self.st[len - 1]) {
                            self.st.pop();
                            self.st[len - 2] = res;
                            if vm.quota_take_hit() {
                                let cur = vm.sched.borrow().frame.current;
                                vm.sched.borrow_mut().frame.log.push(format!("quota:{cur}"));
                                return Err(Abort::Pending(vis_core::value::Pending {
                                    task: None,
                                    wait: None,
                                    span: span_at(f, pc),
                                }));
                            }
                            continue;
                        }
                    }
                    let sp = span_at(f, pc);
                    let r = self.pop(vm, sp)?;
                    let l = self.pop(vm, sp)?;
                    let v = if op == vis_hir::BinOp::Pipe {
                        vm.call(&r, vec![l], sp)?
                    } else {
                        builtin::bin(op, l, r, sp)?
                    };
                    self.st.push(v);
                }
                Instr::Un(op) => {
                    let sp = span_at(f, pc);
                    let v = self.pop(vm, sp)?;
                    let v = builtin::un(op, v, sp)?;
                    self.st.push(v);
                }
                Instr::Call(callee, n) => {
                    let cf = vm.func(callee)?;
                    let nlocals = cf.nlocals.max(1) as usize;
                    let argc = n as usize;
                    let base = self.st_base();
                    if self.st.len() < base + argc {
                        return Err(vm.hong(VmError::StackUnderflow, span_at(f, pc)));
                    }
                    if self.frames.len() + vm.depth + 1 >= MAX_FRAMES {
                        return Err(Abort::Trap(Trap::new(
                            RT,
                            format!("gọi hàm quá sâu (>{MAX_FRAMES} khung) — đệ quy không có điểm dừng?"),
                            span_at(f, pc),
                        )));
                    }
                    // **ST-419a (VD-501)**: chuyển thẳng `argc` đối số từ cuối `self.st` vào
                    // `self.locals` phẳng — 0 `Vec` trung gian từ `pop_n` và 0 alloc `Frame`.
                    let arg_start = self.st.len() - argc;
                    let local_base = self.locals.len();
                    let copy_n = argc.min(nlocals);
                    self.locals.extend(self.st.drain(arg_start..).take(copy_n));
                    if nlocals > copy_n {
                        self.locals.resize(local_base + nlocals, Value::Unit);
                    }
                    let st_base = self.st.len();
                    let iter_base = self.iters.len();
                    let scope_base = {
                        let sch = vm.sched.borrow();
                        sch.scope_depth(sch.scope_owner())
                    };
                    self.frames.push(Frame {
                        fi: callee,
                        pc: 0,
                        st_base,
                        local_base,
                        local_len: nlocals,
                        iter_base,
                        extras: None,
                        scope_base,
                    });
                }
                Instr::CallBuiltin(i, n) => {
                    let sp = span_at(f, pc);
                    let res = vm.resolved_builtin(i, sp)?;
                    // **ST-420a (VD-503)**: đường thường (`!frame_on`) + `std.*` chỉ-đọc ⇒ gọi
                    // thẳng trên lát `&self.st[start..]` — 0 `pop_n`, 0 cấp phát `Vec` đối số.
                    let frame_on = vm.sched.borrow().frame.enabled;
                    let lat = match res {
                        ResolvedBuiltin::Std(id) if !frame_on => {
                            vis_runtime::stdlib::std_can_slice(id).then_some(id)
                        }
                        _ => None,
                    };
                    if let Some(id) = lat {
                        let base = self.st_base();
                        let argc = n as usize;
                        if self.st.len() < base + argc {
                            return Err(vm.hong(VmError::StackUnderflow, sp));
                        }
                        let start = self.st.len() - argc;
                        let kq = vis_runtime::stdlib::call_std_slice(vm, id, &self.st[start..], sp);
                        self.st.truncate(start);
                        self.st.push(kq?);
                    } else {
                        let args = self.pop_n(vm, n as usize, sp)?;
                        // **Sóng 163 (VD-561)** — `m = map.insert(m, k, v)` (dạng free): tách ô
                        // đích khi lệnh kế ghi lại đúng ô ⇒ `Rc::make_mut` sửa tại chỗ. Chỉ ba
                        // hàm `std` cần sở hữu (`std_can_slice == false`); `!frame_on` giữ
                        // nguyên đường `Pending` (không tách khi call có thể yield/resume).
                        let da = match res {
                            ResolvedBuiltin::Std(id)
                                if !frame_on
                                    && !args.is_empty()
                                    && !vis_runtime::stdlib::std_can_slice(id) =>
                            {
                                self.tach_dich(vm, &args[0])
                            }
                            _ => None,
                        };
                        match res {
                            ResolvedBuiltin::MatchNoArm => {
                                return Err(Abort::Trap(Trap::new(
                                    RT,
                                    "`match` không khớp nhánh nào (không xét hết bị lọt)",
                                    sp,
                                )));
                            }
                            ResolvedBuiltin::MauListGe => {
                                let ok = match args.as_slice() {
                                    [Value::List(xs), Value::Int(n)] => {
                                        *n >= 0 && xs.len() >= *n as usize
                                    }
                                    _ => false,
                                };
                                self.st.push(Value::Bool(ok));
                            }
                            ResolvedBuiltin::MauListTail => {
                                let v = match args.as_slice() {
                                    [Value::List(xs), Value::Int(n)] => {
                                        let n = (*n).max(0) as usize;
                                        Value::list(xs.iter().skip(n).cloned().collect())
                                    }
                                    _ => Value::Unit,
                                };
                                self.st.push(v);
                            }
                            res => {
                                let v =
                                    crate::vm_frame::call_builtin_frame(self, vm, res, args, sp)?;
                                self.tra_dich(vm, &v, da);
                                self.st.push(v);
                            }
                        }
                    }
                }
                Instr::CallMethod(i, n) => {
                    let frame_on = vm.sched.borrow().frame.enabled;
                    let argc = n as usize;
                    let ten_s = vm.ten_str(i, span_at(f, pc))?;
                    // **ST-419a (VD-501)**: đường nhanh 0-alloc `String` & 0-`pop_n` cho
                    // `list.{push,len,is_empty,get}`, `map.{get,has,len,is_empty}`,
                    // `set.{has,add,remove,len,is_empty}`, `str.{len,is_empty}`.
                    if !frame_on {
                        if let Some(res) = try_fast_call_method(self, vm, ten_s, argc) {
                            let v = res?;
                            self.st.push(v);
                            if vm.quota_take_hit() {
                                let cur = vm.sched.borrow().frame.current;
                                vm.sched.borrow_mut().frame.log.push(format!("quota:{cur}"));
                                return Err(Abort::Pending(vis_core::value::Pending {
                                    task: None,
                                    wait: None,
                                    span: span_at(f, pc),
                                }));
                            }
                            continue;
                        }
                    }
                    let sp = span_at(f, pc);
                    let args = self.pop_n(vm, argc, sp)?;
                    let recv = self.pop(vm, sp)?;
                    if frame_on {
                        let kind = match (&recv, ten_s) {
                            (Value::List(_), "map") => Some(MethodKind::Map),
                            (Value::List(_), "filter") => Some(MethodKind::Filter),
                            (Value::List(_), "each") => Some(MethodKind::Each),
                            _ => None,
                        };
                        if let (Value::List(items), Some(kind)) = (&recv, kind) {
                            let cb = args.into_iter().next().unwrap_or(Value::Unit);
                            self.methods.push(MethodLoop {
                                kind,
                                f: cb,
                                items: items.to_vec(),
                                idx: 0,
                                acc: Vec::new(),
                                item: None,
                                awaiting: false,
                                base_frames: self.frames.len(),
                                span: sp,
                            });
                            continue;
                        }
                    }
                    let da = self.tach_dich(vm, &recv);
                    let v = if frame_on {
                        crate::vm_frame::call_method_frame(self, vm, recv, args, ten_s, sp)?
                    } else {
                        builtin::method(vm, recv, ten_s, args, sp)?
                    };
                    self.tra_dich(vm, &v, da);
                    self.st.push(v);
                }
                Instr::Jump(d) => {
                    let target = pc as i64 + d as i64;
                    if target < 0 || target > f.code.len() as i64 {
                        let fr = self.frames.last().expect("khung");
                        self.day(fr, target, vm, span_at(f, pc), "Jump")?;
                    }
                    self.dat_pc(target as usize);
                }
                Instr::JumpIfFalse(d) => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    let ok = match v {
                        Value::Bool(b) => b,
                        _ => v.truthy(span_at(f, pc))?,
                    };
                    if !ok {
                        let target = pc as i64 + d as i64;
                        if target < 0 || target > f.code.len() as i64 {
                            let fr = self.frames.last().expect("khung");
                            self.day(fr, target, vm, span_at(f, pc), "JumpIfFalse")?;
                        }
                        self.dat_pc(target as usize);
                    }
                }
                Instr::JumpIfNotTrue(d) => {
                    let base = self.st_base();
                    if self.st.len() <= base {
                        return Err(vm.hong(VmError::StackUnderflow, span_at(f, pc)));
                    }
                    let ok = match self.st.last().expect("đã kiểm > base") {
                        Value::Bool(b) => *b,
                        other => other.truthy(span_at(f, pc))?,
                    };
                    if !ok {
                        let target = pc as i64 + d as i64;
                        if target < 0 || target > f.code.len() as i64 {
                            let fr = self.frames.last().expect("khung");
                            self.day(fr, target, vm, span_at(f, pc), "JumpIfNotTrue")?;
                        }
                        self.dat_pc(target as usize);
                    }
                }
                Instr::JumpIfNone(d) => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    if v.is_none() {
                        let target = pc as i64 + d as i64;
                        if target < 0 || target > f.code.len() as i64 {
                            let fr = self.frames.last().expect("khung");
                            self.day(fr, target, vm, span_at(f, pc), "JumpIfNone")?;
                        }
                        self.dat_pc(target as usize);
                    }
                }
                Instr::JumpIfSome(d) => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    if v.is_some() {
                        let target = pc as i64 + d as i64;
                        if target < 0 || target > f.code.len() as i64 {
                            let fr = self.frames.last().expect("khung");
                            self.day(fr, target, vm, span_at(f, pc), "JumpIfSome")?;
                        }
                        self.dat_pc(target as usize);
                    }
                }
                Instr::Return | Instr::Halt => {
                    let sp = span_at(f, pc);
                    let base = self.st_base();
                    let v = if self.st.len() > base {
                        self.st.pop().unwrap_or(Value::Unit)
                    } else {
                        Value::Unit
                    };
                    // **ST-844b**: `return` xuyên scope ⇒ huỷ mọi scope mở trong khung.
                    let sb = self.frames.last().map(|f| f.scope_base).unwrap_or(0);
                    let owner = {
                        let sch = vm.sched.borrow();
                        sch.scope_owner()
                    };
                    vis_runtime::rt::scope_abort_to(vm, owner, sb, sp);
                    self.pop_frame(sp)?;
                    if self.frames.is_empty() {
                        return Ok(v);
                    }
                    self.st.push(v);
                }
                Instr::MakeList(n) | Instr::MakeTuple(n) => {
                    let items = self.pop_n(vm, n as usize, span_at(f, pc))?;
                    self.st.push(Value::list(items));
                }
                Instr::MakeSet(n) => {
                    let items = self.pop_n(vm, n as usize, span_at(f, pc))?;
                    self.st.push(Value::set(items));
                }
                Instr::MakeMap(n) => {
                    // **ST-864a**: bốc cặp thẳng từ đỉnh `st` (bỏ `pop_n` + `Vec<(K,V)>`), giữ
                    // nguyên thứ tự chèn/last-wins của `VisMap::insert`; `span_at` chỉ gọi khi lỗi.
                    let base = self.st_base();
                    let n = n as usize;
                    if self.st.len() < base + 2 * n {
                        return Err(vm.hong(VmError::StackUnderflow, span_at(f, pc)));
                    }
                    let start = self.st.len() - 2 * n;
                    let mut m = if n >= 64 {
                        vis_core::value::VisMap::with_capacity_indexed(n)
                    } else {
                        vis_core::value::VisMap::with_capacity(n)
                    };
                    for i in 0..n {
                        let k = std::mem::replace(&mut self.st[start + 2 * i], Value::Unit);
                        let v = std::mem::replace(&mut self.st[start + 2 * i + 1], Value::Unit);
                        m.insert(k, v);
                    }
                    self.st.truncate(start);
                    self.st.push(Value::map_tu(m));
                }
                Instr::MakeRecord(t, n) => {
                    let sp = span_at(f, pc);
                    // **ST-860**: tên kiểu lấy từ cache `Name` (nội bộ hoá) — 0 `String`/bản ghi.
                    let ten = match vm
                        .record_tags
                        .get(t as usize)
                        .and_then(|c| c.get())
                        .cloned()
                    {
                        Some(n) => n,
                        None => {
                            let n = vis_core::value::Name::new(vm.ten_str(t, sp)?);
                            if let Some(c) = vm.record_tags.get(t as usize) {
                                let _ = c.set(n.clone());
                            }
                            n
                        }
                    };
                    // **ST-860 (sort_records)**: bốc thẳng cặp (khoá, giá trị) từ đỉnh `st`,
                    // bỏ `Vec` trung gian của `pop_n` và **move** chuỗi khoá `Value::Str` thay
                    // vì `k.show()` chép thêm một `String` cho mỗi trường mỗi bản ghi.
                    let base = self.st_base();
                    if self.st.len() < base + 2 * n as usize {
                        return Err(vm.hong(VmError::StackUnderflow, sp));
                    }
                    let mut fields: Vec<(String, Value)> = Vec::with_capacity(n as usize);
                    for _ in 0..n {
                        let v = self.st.pop().expect("đã kiểm đủ 2n");
                        let k = self.st.pop().expect("đã kiểm đủ 2n");
                        let ten_truong = match k {
                            Value::Str(s) => s,
                            other => other.show(),
                        };
                        fields.push((ten_truong, v));
                    }
                    fields.reverse();
                    self.st.push(Value::record_ten(ten, fields));
                }
                Instr::MakeEnum(v, n) => {
                    let sp = span_at(f, pc);
                    let tag = match vm.enum_tags.get(v as usize).and_then(|c| c.get()).cloned() {
                        Some(t) => t,
                        None => {
                            let duong = vm.ten_str(v, sp)?;
                            let t = match duong.rsplit_once('.') {
                                Some((a, b)) => (value::Name::new(a), value::Name::new(b)),
                                None => (value::Name::new(""), value::Name::new(duong)),
                            };
                            if let Some(c) = vm.enum_tags.get(v as usize) {
                                let _ = c.set(t.clone());
                            }
                            t
                        }
                    };
                    let args = self.pop_n(vm, n as usize, sp)?;
                    self.st.push(Value::enum_val(tag.0, tag.1, args));
                }
                Instr::MakeSome => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    self.st.push(Value::some(v));
                }
                Instr::MakeNone => self.st.push(Value::none()),
                Instr::MakeOk => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    self.st.push(Value::ok(v));
                }
                Instr::MakeErr => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    self.st.push(Value::err(v));
                }
                Instr::MakeClosure(cl_fi, n) => {
                    let cap = self.pop_n(vm, n as usize, span_at(f, pc))?;
                    let needs_cells = vm
                        .closure_mirrors
                        .get(cl_fi as usize)
                        .is_some_and(|m| !m.is_empty());
                    let func = if needs_cells {
                        let f_rc = Rc::new(VmFunc {
                            idx: cl_fi,
                            captured: cap.clone(),
                        });
                        let ptr = Rc::as_ptr(&f_rc) as usize;
                        vm.closure_cells.insert(ptr, Rc::new(RefCell::new(cap)));
                        f_rc
                    } else {
                        Rc::new(VmFunc {
                            idx: cl_fi,
                            captured: cap,
                        })
                    };
                    self.st.push(Value::Vm(func));
                }
                Instr::Field(i) => {
                    let sp = span_at(f, pc);
                    let ten = vm.ten_str(i, sp)?;
                    let v = self.pop(vm, sp)?;
                    let v = field(&v, ten, sp)?;
                    self.st.push(v);
                }
                Instr::Index => {
                    let base = self.st_base();
                    if !try_fast_index(&mut self.st, base) {
                        let sp = span_at(f, pc);
                        let idx = self.pop(vm, sp)?;
                        let base_v = self.pop(vm, sp)?;
                        let v = index(&base_v, &idx, sp)?;
                        self.st.push(v);
                    }
                }
                Instr::IndexOpt => {
                    let sp = span_at(f, pc);
                    let idx = self.pop(vm, sp)?;
                    let base_v = self.pop(vm, sp)?;
                    let v = index_opt(&base_v, &idx);
                    self.st.push(v);
                }
                Instr::Set => {
                    if !try_fast_set_list(self, vm) {
                        let sp = span_at(f, pc);
                        let v = self.pop(vm, sp)?;
                        let idx = self.pop(vm, sp)?;
                        let mut base_v = self.pop(vm, sp)?;
                        let da = self.tach_dich(vm, &base_v);
                        let kq = set(&mut base_v, &idx, v, sp);
                        self.tra_dich(vm, &base_v, da);
                        kq?;
                        self.st.push(base_v);
                    }
                }
                Instr::With(n) => {
                    let sp = span_at(f, pc);
                    let flat = self.pop_n(vm, 2 * n as usize, sp)?;
                    let mut pairs = Vec::with_capacity(n as usize);
                    let mut it = flat.into_iter();
                    while let (Some(k), Some(v)) = (it.next(), it.next()) {
                        pairs.push((k.show(), v));
                    }
                    let mut base_v = self.pop(vm, sp)?;
                    let da = self.tach_dich(vm, &base_v);
                    let kq = with(&mut base_v, pairs, sp);
                    self.tra_dich(vm, &base_v, da);
                    kq?;
                    self.st.push(base_v);
                }
                Instr::Interp(n) => {
                    let base = self.st_base();
                    match fast_interp(&mut self.st, base, n as usize) {
                        Some(v) => self.st.push(v),
                        None => return Err(vm.hong(VmError::StackUnderflow, span_at(f, pc))),
                    }
                }
                Instr::Format(i) => {
                    let sp = span_at(f, pc);
                    let v = self.pop(vm, sp)?;
                    let spec = match vm.lit(i, sp)? {
                        Value::Str(s) => s,
                        _ => return Err(vm.hong(VmError::BadIdx(i), sp)),
                    };
                    let s = vis_runtime::lit::dinh_dang(&v, &spec, sp)?;
                    self.st.push(Value::Str(s));
                }
                Instr::IterInit => {
                    let sp = span_at(f, pc);
                    if self.iters.len() >= MAX_ITER_DEPTH {
                        return Err(Abort::Trap(Trap::new(
                            RT,
                            format!(
                                "vòng lặp `for` lồng quá sâu (>{MAX_ITER_DEPTH} bộ lặp) — bytecode hỏng?"
                            ),
                            sp,
                        )));
                    }
                    let iter_len = self.iters.len();
                    let next_pc = pc + 1;
                    if let Some(Instr::IterNext(d)) = f.code.get(next_pc) {
                        let end_pc = next_pc as i64 + i64::from(*d);
                        if end_pc >= 0 {
                            if let Some(slot) =
                                self.frames.last_mut().expect("khung").loop_ends_mut()
                            {
                                slot.get_or_insert_with(|| Box::new(HashMap::new()))
                                    .entry(end_pc as usize)
                                    .or_insert(iter_len);
                            }
                        }
                    }
                    let it = self.pop(vm, sp)?;
                    let items = vis_runtime::iter_items(it, sp)?;
                    self.iters.push(items);
                }
                Instr::IterNext(d) => {
                    let stream_next = {
                        let Some(items) = self.iters.last() else {
                            return Err(vm.hong(VmError::StackUnderflow, span_at(f, pc)));
                        };
                        items.stream_rc()
                    };
                    let next = if let Some(rc) = stream_next {
                        vis_runtime::stream_next_rc(vm, &rc, span_at(f, pc))?
                    } else {
                        let Some(items) = self.iters.last_mut() else {
                            return Err(vm.hong(VmError::StackUnderflow, span_at(f, pc)));
                        };
                        items.next()
                    };
                    match next {
                        Some(v) => self.st.push(v),
                        None => {
                            self.iters.pop();
                            let target = pc as i64 + d as i64;
                            if target < 0 || target > f.code.len() as i64 {
                                let fr = self.frames.last().expect("khung");
                                self.day(fr, target, vm, span_at(f, pc), "IterNext")?;
                            }
                            self.dat_pc(target as usize);
                        }
                    }
                }
                Instr::TestLit(i) => {
                    let sp = span_at(f, pc);
                    let want = vm.lit(i, sp)?;
                    let v = self.pop(vm, sp)?;
                    self.st.push(Value::Bool(value::eq(&v, &want)));
                }
                Instr::TestCtor(i, n) => {
                    let sp = span_at(f, pc);
                    let ten = vm.ten_str(i, sp)?;
                    let v = self.pop(vm, sp)?;
                    let var_muon = ten.rsplit('.').next().unwrap_or(ten);
                    let ok = match &v {
                        Value::Enum(__en) => {
                            __en.variant.as_ref() == var_muon && __en.args.len() == n as usize
                        }
                        _ => false,
                    };
                    self.st.push(Value::Bool(ok));
                }
                Instr::TestTuple(n) => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    let ok = match &v {
                        Value::List(xs) => xs.len() == n as usize,
                        Value::Unit => n == 0,
                        _ => false,
                    };
                    self.st.push(Value::Bool(ok));
                }
                Instr::TestList(n) => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    let ok = matches!(&v, Value::List(xs) if xs.len() == n as usize);
                    self.st.push(Value::Bool(ok));
                }
                Instr::TestRecord(_, n, open) => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    let ok = matches!(&v, Value::Record(r)
                        if r.fields.len() == n as usize || open != 0);
                    self.st.push(Value::Bool(ok));
                }
                Instr::TestRange(a, b, incl) => {
                    let sp = span_at(f, pc);
                    // **ST-784**: `u32::MAX` = đầu mút **mở** (`18..`) — không nạp const.
                    let lo = if a == u32::MAX {
                        None
                    } else {
                        Some(vm.lit(a, sp)?)
                    };
                    let hi = if b == u32::MAX {
                        None
                    } else {
                        Some(vm.lit(b, sp)?)
                    };
                    let v = self.pop(vm, sp)?;
                    let ok = match (&v, lo.as_ref(), hi.as_ref()) {
                        (Value::Int(x), Some(Value::Int(l)), Some(Value::Int(h))) => {
                            if incl != 0 {
                                x >= l && x <= h
                            } else {
                                x >= l && x < h
                            }
                        }
                        // **ST-783**: range pattern không chỉ `int` — dùng **cùng** `cmp_value`
                        // với interp (char/str/float/size/duration/percent). Trước đây VM trả
                        // `false` mọi kiểu khác ⇒ hai engine lệch kết quả im lặng.
                        _ => {
                            let duoi = match (lo.as_ref(), &v) {
                                (None, _) => true,
                                (Some(l), _) => {
                                    matches!(v.cmp_value(l),
                                        Some(o) if o != std::cmp::Ordering::Less)
                                }
                            };
                            let tren = match (hi.as_ref(), &v) {
                                (None, _) => true,
                                (Some(h), _) => match v.cmp_value(h) {
                                    Some(o) if incl != 0 => o != std::cmp::Ordering::Greater,
                                    Some(o) => o == std::cmp::Ordering::Less,
                                    None => false,
                                },
                            };
                            duoi && tren
                        }
                    };
                    self.st.push(Value::Bool(ok));
                }
                Instr::CallValue(n) => {
                    let sp = span_at(f, pc);
                    let args = self.pop_n(vm, n as usize, sp)?;
                    let fv = self.pop(vm, sp)?;
                    match fv {
                        Value::Vm(vf) => {
                            self.push_vm_frame(vm, &vf, args, sp)?;
                        }
                        other => {
                            let v = builtin::Host::call(vm, &other, args, sp)?;
                            self.st.push(v);
                        }
                    }
                }
                Instr::IsUnit => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    self.st.push(Value::Bool(v.is_unit()));
                }
                Instr::PushUnit => self.st.push(Value::Unit),
                Instr::Swap => {
                    let sp = span_at(f, pc);
                    let b = self.pop(vm, sp)?;
                    let a = self.pop(vm, sp)?;
                    self.st.push(b);
                    self.st.push(a);
                }
                Instr::BoolAnd => {
                    let sp = span_at(f, pc);
                    let b = self.pop(vm, sp)?;
                    let a = self.pop(vm, sp)?;
                    self.st.push(Value::Bool(a.truthy(sp)? && b.truthy(sp)?));
                }
                Instr::BoolOr => {
                    let sp = span_at(f, pc);
                    let b = self.pop(vm, sp)?;
                    let a = self.pop(vm, sp)?;
                    self.st.push(Value::Bool(a.truthy(sp)? || b.truthy(sp)?));
                }
                Instr::UnwrapOpt => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    match v {
                        Value::Enum(e)
                            if e.enum_name == "Option"
                                && e.variant == "Some"
                                && e.args.len() == 1 =>
                        {
                            let v = e.args.get(0).expect("Some luôn có một đối số").clone();
                            self.st.push(v);
                        }
                        other => self.st.push(other),
                    }
                }
                Instr::Unwrap(i) => {
                    let v = self.pop(vm, span_at(f, pc))?;
                    let x = match &v {
                        Value::Enum(__en) => __en.args.get(i as usize).cloned(),
                        Value::List(xs) => xs.get(i as usize).cloned(),
                        _ => None,
                    };
                    self.st.push(x.unwrap_or(Value::Unit));
                }
                Instr::Try => {
                    let sp = span_at(f, pc);
                    let v = self.pop(vm, sp)?;
                    match &v {
                        Value::Enum(e)
                            if ((e.enum_name == "Option" && e.variant == "None")
                                || (e.enum_name == "Result" && e.variant == "Err")) =>
                        {
                            // **ST-844b**: `?` xuyên scope ⇒ huỷ như `return`.
                            let sb = self.frames.last().map(|f| f.scope_base).unwrap_or(0);
                            let owner = {
                                let sch = vm.sched.borrow();
                                sch.scope_owner()
                            };
                            vis_runtime::rt::scope_abort_to(vm, owner, sb, sp);
                            self.pop_frame(sp)?;
                            if self.frames.is_empty() {
                                return Ok(v);
                            }
                            self.st.push(v);
                        }
                        Value::Enum(e)
                            if ((e.enum_name == "Option" && e.variant == "Some")
                                || (e.enum_name == "Result" && e.variant == "Ok"))
                                && e.args.len() == 1 =>
                        {
                            self.st.push(e.args.get(0).expect("độ dài 1").clone());
                        }
                        other => self.st.push(other.clone()),
                    }
                }
            }
            if vm.quota_take_hit() {
                let cur = vm.sched.borrow().frame.current;
                vm.sched.borrow_mut().frame.log.push(format!("quota:{cur}"));
                return Err(Abort::Pending(vis_core::value::Pending {
                    task: None,
                    wait: None,
                    span: span_at(f, pc),
                }));
            }
        }
    }
}
