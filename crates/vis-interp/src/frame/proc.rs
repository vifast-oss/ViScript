// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-274 / VD-255** — continuation stack (`process_work`) của frame evaluator.
//! Tách từ `frame.rs` cho luật R1 (≤1500 dòng/file). Mọi item dùng chung lấy qua `super`.
use super::*;
use crate::builtin::Host;
use crate::rt::fee::FeeKind;

#[path = "proc_expr.rs"]
mod proc_expr;

/// **VD-270** — bước đích gán đường (định nghĩa cạnh helper `thu_duong` ở `frame/expr.rs`).
use super::expr::NutGan;

/// **ST-1416 (0.15-1A)** — bắt đầu gỡ trap: gom mọi `defer` còn treo từ khung trong ra
/// ngoài (kể cả `Work::RunDefers` đang dở) thành stack LIFO, xoá continuation/locals để
/// vòng step chạy dọn dẹp; trap đầu tiên (`goc`) được giữ, trap kép không ghi đè.
pub(super) fn bat_dau_trap<'a>(t: Trap, frame: &mut IFrame<'a>) {
    if frame.trap.is_none() {
        frame.trap = Some(TrapCleanup {
            goc: t,
            defers: Vec::new(),
            scopes: Vec::new(),
        });
    }
    let mut moi: Vec<Value> = Vec::new();
    let mut scopes: Vec<u32> = Vec::new();
    for cf in frame.calls.iter_mut().rev() {
        // `Work::RunDefers` đang nằm trên work stack (đỉnh = cuối vec) chạy trước `cf.defers`.
        for w in cf.work.iter().rev() {
            if let Work::RunDefers { defers, .. } = w {
                moi.extend(defers.iter().rev().cloned());
            }
        }
        moi.extend(cf.defers.iter().rev().cloned());
        cf.work.clear();
        cf.loops.clear();
        cf.defers.clear();
        cf.defer_marks.clear();
        scopes.extend(cf.scopes.drain(..).rev());
    }
    frame.vals.clear();
    frame.calls.clear();
    let tc = frame.trap.as_mut().expect("vừa đặt trap");
    // Stack `defers`: phần tử cuối là kế tiếp. Đẩy ngược `moi` để `moi[0]` nằm trên cùng
    // ⇒ chạy trước cả defer còn treo của lần trap trước (trap kép trong lúc dọn).
    for v in moi.into_iter().rev() {
        tc.defers.push(v);
    }
    tc.scopes.extend(scopes);
}

/// Xử lý một work-item: tiêu thụ giá trị trên `vals`, đẩy continuation mới.
pub(super) fn process_work<'a>(it: &mut Interp<'a>, frame: &mut IFrame<'a>, w: Work<'a>) -> R<()> {
    match w {
        // ================= nền tảng =================
        Work::Eval(e) => eval_work(it, frame, e),
        Work::Exec(s) => exec_work(it, frame, s),
        Work::ApplyAwait(span) => {
            let v = frame.pop_val()?;
            let t = match v {
                Value::Task(t) => t,
                _ => return Err(Abort::Trap(Trap::mau(RT, "t0529", span, &[]))),
            };
            match crate::rt::await_task(it, &t, span) {
                Ok(r) => frame.push_val(r),
                Err(Abort::Pending(p)) => {
                    frame.cur().work.push(Work::ApplyAwait(span));
                    frame.push_val(Value::Task(t));
                    return Err(Abort::Pending(p));
                }
                Err(e) => return Err(e),
            }
            Ok(())
        }
        Work::ApplyBin { op, span } => {
            let r = frame.pop_val()?;
            let l = frame.pop_val()?;
            let v = crate::ops::bin(op, l, r, span)?;
            frame.push_val(v);
            Ok(())
        }
        Work::SpawnDyn {
            base,
            name,
            args,
            named,
            span,
        } => {
            frame.cur().work.push(Work::SpawnDynAfterBase {
                name,
                args,
                named,
                span,
            });
            frame.cur().work.push(Work::Eval(base));
            Ok(())
        }
        Work::SpawnDynAfterBase {
            name,
            args,
            named,
            span,
        } => {
            let names: Vec<String> = named.iter().map(|(n, _)| n.clone()).collect();
            frame.cur().work.push(args_works(
                args,
                named,
                span,
                vec![Work::ApplySpawnDyn {
                    name,
                    npos: args.len(),
                    names,
                    span,
                }],
            ));
            Ok(())
        }
        Work::ApplySpawnDyn {
            name,
            npos,
            names,
            span,
        } => {
            if !names.is_empty() {
                return Err(Abort::Trap(Trap::mau(RT, "t0580", span, &[])));
            }
            let (pos, _named_vals) = take_call_args_names(frame, npos, &names)?;
            let recv = frame.pop_val()?;
            let v = it.spawn_dyn_method(recv, name, pos, span)?;
            frame.push_val(v);
            Ok(())
        }
        Work::EvalArgsCont {
            args,
            named,
            idx,
            span,
            cont,
        } => {
            if idx < args.len() {
                let cf = frame.cur();
                cf.work.push(Work::EvalArgsCont {
                    args,
                    named,
                    idx: idx + 1,
                    span,
                    cont,
                });
                cf.work.push(Work::Eval(&args[idx]));
                return Ok(());
            }
            if idx - args.len() < named.len() {
                let j = idx - args.len();
                let cf = frame.cur();
                cf.work.push(Work::EvalArgsCont {
                    args,
                    named,
                    idx: idx + 1,
                    span,
                    cont,
                });
                cf.work.push(Work::Eval(&named[j].1));
                return Ok(());
            }
            append_work(frame.cur(), cont);
            Ok(())
        }
        Work::Bind {
            pat,
            opt_depth,
            span,
        } => {
            // VD-257/D — E_ASSIGN ở điểm RHS đã xong, TRƯỚC khi ghi (VD-252 §3).
            if let Some(a) = crate::frame::frame_charge(it, FeeKind::Assign, span) {
                return Err(a);
            }
            let v = frame.pop_val()?;
            let v = crate::lift::lift_opt(v, opt_depth);
            bind_pat_env(pat, &v, &frame.cur().env);
            Ok(())
        }
        Work::ApplyLetElse {
            pat,
            else_body,
            bind_sym,
            opt_depth,
            span,
        } => {
            if let Some(a) = crate::frame::frame_charge(it, FeeKind::Assign, span) {
                return Err(a);
            }
            let v = frame.pop_val()?;
            let v = crate::lift::lift_opt(v, opt_depth);
            // **VD-263 + VD-265** — cùng luật với `interp.rs` (interp mặc định) và codegen:
            // - tên trần: chỉ `Ok`/`Some` khớp (bóc **một** lớp payload), còn lại là nhánh lỗi;
            // - pattern bác được: khớp trên **toàn** giá trị; thất bại thì hoàn nguyên binding
            //   một phần trước khi chạy `else`;
            // - thất bại ⇒ chạy khối `else` (không rơi xuống nhánh khớp), binder `else e` theo
            //   `HPat::else_binds_err` (tên trần/`Ok(...)` ⇒ payload `Err`; còn lại ⇒ `()`).
            let env = frame.cur().env.clone();
            let matched = if matches!(pat, HPat::Bind { .. }) {
                match &v {
                    Value::Enum(__en)
                        if {
                            let ea = &__en.enum_name;
                            let va = &__en.variant;
                            let ag = &__en.args;
                            ((ea == "Result" && va == "Ok") || (ea == "Option" && va == "Some"))
                                && ag.len() == 1
                        } =>
                    {
                        let (_ea, _va, ag) = (&__en.enum_name, &__en.variant, &__en.args);
                        {
                            bind_pat_env(pat, &ag[0], &env);
                            true
                        }
                    }
                    _ => false,
                }
            } else {
                let snap = env.borrow().clone();
                if bind_pat_env(pat, &v, &env) {
                    true
                } else {
                    *env.borrow_mut() = snap;
                    false
                }
            };
            if !matched {
                if let Some(sym) = bind_sym {
                    let binder = crate::value::let_else_binder(pat, &v);
                    env.borrow_mut().insert(sym, binder);
                }
                frame.cur().work.push(Work::ExecBlock(else_body));
            }
            Ok(())
        }
        Work::SetVar {
            sym,
            opt_depth,
            span,
        } => {
            if let Some(a) = crate::frame::frame_charge(it, FeeKind::Assign, span) {
                return Err(a);
            }
            let v = frame.pop_val()?;
            let v = crate::lift::lift_opt(v, opt_depth);
            frame.cur().env.borrow_mut().insert(sym, v);
            frame.mutable.borrow_mut().insert(sym);
            Ok(())
        }
        Work::SetLast => {
            let v = frame.pop_val()?;
            frame.cur().last = Some(v);
            Ok(())
        }
        Work::ResetLast => {
            frame.cur().last = None;
            Ok(())
        }
        Work::PushLast => {
            let v = frame.cur().last.take().unwrap_or(Value::Unit);
            frame.push_val(v);
            Ok(())
        }
        Work::DoReturn => {
            let v = frame.pop_val()?;
            let cf = frame.cur();
            cf.last = Some(v);
            let defers = std::mem::take(&mut cf.defers);
            cf.defer_marks.clear();
            if !defers.is_empty() {
                cf.work.push(Work::FinishReturn);
                cf.work.push(Work::RunDefers {
                    defers,
                    span: Span::new(0, 0),
                });
            } else {
                finish_return(it, frame)?;
            }
            Ok(())
        }
        // **0.13-1c**: phạm vi `defer` theo khối lexical.
        Work::DeferScopeEnter => {
            let cf = frame.cur();
            let n = cf.defers.len();
            cf.defer_marks.push(n);
            Ok(())
        }
        Work::DeferScopeExit => {
            let cf = frame.cur();
            let base = cf.defer_marks.pop().unwrap_or(0);
            let defers = cf.defers.split_off(base.min(cf.defers.len()));
            if !defers.is_empty() {
                cf.work.push(Work::RunDefers {
                    defers,
                    span: Span::new(0, 0),
                });
            }
            Ok(())
        }
        Work::DeferRegister { expr, span } => {
            let env = Rc::new(RefCell::new(frame.cur().env.borrow().clone()));
            let c = crate::value::Closure {
                name: String::new(),
                params: Vec::new(),
                param_depths: Vec::new(),
                body: HBody::Expr(Box::new(expr.clone())),
                env,
                ret_depth: 0,
                frame_body: std::cell::OnceCell::new(),
            };
            frame.cur().defers.push(Value::Fn(Rc::new(c)));
            let _ = span;
            Ok(())
        }
        Work::RunDefers { mut defers, span } => {
            let Some(f) = defers.pop() else {
                return Ok(());
            };
            let cf = frame.cur();
            if !defers.is_empty() {
                cf.work.push(Work::RunDefers { defers, span });
            }
            cf.work.push(Work::DropVal);
            expr::call_value(it, frame, f, Vec::new(), Vec::new(), span)
        }
        Work::DropVal => {
            let _ = frame.pop_val()?;
            Ok(())
        }
        Work::FinishReturn => finish_return(it, frame),
        Work::FinishTry { span } => finish_try(it, frame, span),
        Work::FinishBreak {
            id,
            scope_base,
            span,
        } => {
            finish_break(it, frame, id, scope_base, span);
            Ok(())
        }
        Work::FinishContinue {
            id,
            scope_base,
            span,
        } => {
            finish_continue(it, frame, id, scope_base, span);
            Ok(())
        }
        Work::Redispatch {
            callee,
            args,
            named,
            span,
        } => {
            // **VD-258**: `ApplyNamedCall` ĐÃ pop đối số khỏi `vals` trước khi dispatch;
            // đẩy lại ở đây sẽ chèn rác vào ngăn xếp toán hạng của biểu thức bao ngoài
            // (vd `"x" == net.read(...)` ⇒ so sánh nhầm với đối số cuối).
            match dispatch(it, frame, callee, args.clone(), named.clone(), span) {
                Ok(()) => {}
                Err(Abort::Pending(p)) => {
                    frame.cur().work.push(Work::Redispatch {
                        callee,
                        args,
                        named,
                        span,
                    });
                    return Err(Abort::Pending(p));
                }
                Err(e) => return Err(e),
            }
            Ok(())
        }

        // ================= Group A: điều khiển =================
        Work::SpawnFn {
            callee,
            args,
            named,
            ten,
            span,
        } => {
            frame.cur().work.push(Work::SpawnFnAfterCallee {
                args,
                named,
                ten,
                span,
            });
            frame.cur().work.push(Work::Eval(callee));
            Ok(())
        }
        Work::SpawnFnAfterCallee {
            args,
            named,
            ten,
            span,
        } => {
            // **ST-844c2**: đối số `--tên` được đánh giá như thường; việc xếp lại theo tham
            // số closure làm ở `ApplySpawnFn` (đã có giá trị hàm + tên tham số).
            frame.cur().work.push(args_works(
                args,
                named,
                span,
                vec![Work::ApplySpawnFn {
                    npos: args.len(),
                    names: named.iter().map(|(n, _)| n.clone()).collect(),
                    ten,
                    span,
                }],
            ));
            Ok(())
        }
        Work::ApplySpawnFn {
            npos,
            names,
            ten,
            span,
        } => {
            let (pos, named_vals) = take_call_args_names(frame, npos, &names)?;
            let fv = frame.pop_val()?;
            let pos = if ten.is_empty() {
                pos
            } else {
                // **ST-844c2**: xếp đối số theo **tên tham số khai báo** (cùng bảng tĩnh mà
                // tyck/codegen dùng); lambda không có default nên thiếu tham số là lỗi rõ ràng.
                if pos.len() > ten.len() {
                    return Err(Abort::Trap(
                        Trap::new(
                            RT,
                            format!(
                                "closure cần tối đa {} đối số, được {} đối số vị trí",
                                ten.len(),
                                pos.len()
                            ),
                            span,
                        )
                        .dich(
                            vis_diag::MsgId::Arity,
                            [
                                "<closure>".to_string(),
                                ten.len().to_string(),
                                pos.len().to_string(),
                            ],
                        ),
                    ));
                }
                if let Some((n, _)) = named_vals.iter().find(|(n, _)| !ten.contains(n)) {
                    return Err(Abort::Trap(Trap::mau(
                        RT,
                        "t0581",
                        span,
                        std::slice::from_ref(&(n).to_string()),
                    )));
                }
                let mut thay = Vec::with_capacity(ten.len());
                for (i, ten_p) in ten.iter().enumerate() {
                    if let Some(v) = pos.get(i) {
                        thay.push(v.clone());
                    } else if let Some((_, v)) = named_vals.iter().find(|(n, _)| n == ten_p) {
                        thay.push(v.clone());
                    } else {
                        return Err(Abort::Trap(Trap::mau(
                            RT,
                            "t0582",
                            span,
                            std::slice::from_ref(&(ten_p).to_string()),
                        )));
                    }
                }
                thay
            };
            let mut all = Vec::with_capacity(pos.len() + 1);
            all.push(fv);
            all.extend(pos);
            let v = crate::builtin::call(it, "$spawnfn", all, span)?;
            frame.push_val(v);
            Ok(())
        }
        // **ST-844b (ADR-022 §3)**: vào `scope:` — mở scope, chạy thân, rồi `ScopeExit`.
        Work::ScopeEnter { body, span } => {
            let h = it.sched.borrow_mut().scope_enter();
            frame.cur().scopes.push(h);
            append_work(
                frame.cur(),
                vec![Work::ExecBlock(body), Work::ScopeExit { span }],
            );
            Ok(())
        }
        Work::ScopeExit { span } => match crate::rt::scope_exit(it, span) {
            Ok(()) => {
                frame.cur().scopes.pop();
                Ok(())
            }
            Err(Abort::Pending(p)) => {
                frame.cur().work.push(Work::ScopeExit { span });
                Err(Abort::Pending(p))
            }
            Err(e) => {
                frame.cur().scopes.pop();
                Err(e)
            }
        },
        Work::ExecBlock(body) => {
            append_work(frame.cur(), block_works(body));
            Ok(())
        }
        Work::EvalBlock(body) => {
            let mut w = vec![Work::ResetLast];
            w.extend(block_works(body));
            w.push(Work::PushLast);
            append_work(frame.cur(), w);
            Ok(())
        }
        Work::EvalCond {
            cond,
            on_true,
            on_false,
            span,
        } => {
            match cond {
                HCond::Expr(e) => {
                    append_work(
                        frame.cur(),
                        vec![
                            Work::Eval(e),
                            Work::ApplyCond {
                                on_true,
                                on_false,
                                span,
                            },
                        ],
                    );
                }
                HCond::Let { pat, value, .. } => {
                    append_work(
                        frame.cur(),
                        vec![
                            Work::Eval(value),
                            Work::ApplyCondLet {
                                pat,
                                on_true,
                                on_false,
                            },
                        ],
                    );
                }
            }
            Ok(())
        }
        Work::ApplyCond {
            on_true,
            on_false,
            span,
        } => {
            let v = frame.pop_val()?;
            if v.truthy(span)? {
                append_work(frame.cur(), on_true);
            } else {
                append_work(frame.cur(), on_false);
            }
            Ok(())
        }
        Work::ApplyCondLet {
            pat,
            on_true,
            on_false,
        } => {
            let v = frame.pop_val()?;
            let env = frame.cur().env.clone();
            let snap = env.borrow().clone();
            if bind_pat_env(pat, &v, &env) {
                append_work(frame.cur(), on_true);
            } else {
                *env.borrow_mut() = snap;
                append_work(frame.cur(), on_false);
            }
            Ok(())
        }
        Work::LoopInit {
            kind,
            body,
            label,
            span,
        } => {
            let k = match kind {
                LoopKindInit::While { cond } => LoopKindState::While { cond },
                LoopKindInit::For { pat, iter } => {
                    let it_v = frame.pop_val()?;
                    let items = crate::value::iter_items(it_v, iter.span())?;
                    LoopKindState::For { pat, items }
                }
                LoopKindInit::Loop => LoopKindState::Loop,
            };
            let id = frame.cur().loops.len();
            let scope_base = frame.cur().scopes.len();
            let defer_base = frame.cur().defers.len();
            let defer_mark_base = frame.cur().defer_marks.len();
            frame.cur().loops.push(LoopState {
                kind: k,
                body,
                label,
                span,
                scope_base,
                defer_base,
                defer_mark_base,
            });
            frame.cur().work.push(Work::LoopStep { id });
            Ok(())
        }
        Work::LoopMark { id } => {
            frame.cur().work.push(Work::LoopStep { id });
            Ok(())
        }
        Work::LoopStep { id } => {
            // VD-252 quy tắc 4: E_LOOP MỘT lần cho mỗi lần thử tiến vòng, GỒM
            // lần cuối sai. `LoopStep` chạy đúng một lần mỗi lần thử guard.
            let lspan = frame.cur().loops.last().expect("loop state").span;
            if let Some(a) = crate::frame::frame_charge(it, FeeKind::Loop, lspan) {
                return Err(a);
            }
            enum Step<'x> {
                While(&'x HCond, Span),
                For(&'x HPat, Option<Value>),
                Loop,
            }
            // ST-412e: stream lười cần host; tách RC trước để không xung đột borrow.
            let stream_next = {
                let cf = frame.cur();
                let state = cf.loops.last().expect("loop state");
                match &state.kind {
                    LoopKindState::For { items, .. } => {
                        items.stream_rc().map(|rc| (rc, state.span))
                    }
                    _ => None,
                }
            };
            let next_stream_val = if let Some((rc, span)) = stream_next {
                Some(vis_runtime::stream_next_rc(it, &rc, span)?)
            } else {
                None
            };
            let step = {
                let cf = frame.cur();
                let state = cf.loops.last_mut().expect("loop state");
                let span = state.span;
                match &mut state.kind {
                    LoopKindState::While { cond } => Step::While(cond, span),
                    LoopKindState::For { pat, items } => {
                        if items.stream_rc().is_some() {
                            match next_stream_val {
                                Some(v) => Step::For(pat, v),
                                None => Step::For(pat, None),
                            }
                        } else {
                            match items.next() {
                                Some(v) => Step::For(pat, Some(v)),
                                None => Step::For(pat, None),
                            }
                        }
                    }
                    LoopKindState::Loop => Step::Loop,
                }
            };
            let cf = frame.cur();
            match step {
                Step::While(cond, span) => {
                    append_work(
                        cf,
                        vec![Work::EvalCond {
                            cond,
                            on_true: vec![Work::LoopEnter { id }],
                            on_false: vec![Work::LoopExit { id }],
                            span,
                        }],
                    );
                }
                Step::For(pat, Some(v)) => {
                    let env = cf.env.clone();
                    bind_pat_env(pat, &v, &env);
                    cf.work.push(Work::LoopEnter { id });
                }
                Step::For(_, None) => {
                    cf.work.push(Work::LoopExit { id });
                }
                Step::Loop => {
                    cf.work.push(Work::LoopEnter { id });
                }
            }
            Ok(())
        }
        Work::LoopEnter { id } => {
            let body = frame.cur().loops.last().expect("loop state").body;
            frame.cur().work.push(Work::LoopMark { id });
            append_work(frame.cur(), block_works(body));
            Ok(())
        }
        Work::LoopExit { id } => {
            let cf = frame.cur();
            while cf.loops.len() > id {
                cf.loops.pop();
            }
            cf.last = None;
            Ok(())
        }
        Work::DoBreak { label, span } => {
            let cf = frame.cur();
            let id = match label {
                None => cf.loops.len().checked_sub(1),
                Some(l) => cf
                    .loops
                    .iter()
                    .rposition(|s| s.label.as_deref() == Some(l.as_str())),
            };
            let Some(id) = id else {
                return Err(Abort::Trap(Trap::mau(RT, "t0583", span, &[])));
            };
            let scope_base = cf.loops[id].scope_base;
            let defer_base = cf.loops[id].defer_base;
            let defer_mark_base = cf.loops[id].defer_mark_base;
            let defers = cf.defers.split_off(defer_base.min(cf.defers.len()));
            cf.defer_marks.truncate(defer_mark_base);
            if !defers.is_empty() {
                cf.work.push(Work::FinishBreak {
                    id,
                    scope_base,
                    span,
                });
                cf.work.push(Work::RunDefers { defers, span });
            } else {
                finish_break(it, frame, id, scope_base, span);
            }
            Ok(())
        }
        Work::DoContinue { label, span } => {
            let cf = frame.cur();
            let id = match label {
                None => cf.loops.len().checked_sub(1),
                Some(l) => cf
                    .loops
                    .iter()
                    .rposition(|s| s.label.as_deref() == Some(l.as_str())),
            };
            let Some(id) = id else {
                return Err(Abort::Trap(Trap::mau(RT, "t0584", span, &[])));
            };
            let scope_base = cf.loops[id].scope_base;
            let defer_base = cf.loops[id].defer_base;
            let defer_mark_base = cf.loops[id].defer_mark_base;
            let defers = cf.defers.split_off(defer_base.min(cf.defers.len()));
            cf.defer_marks.truncate(defer_mark_base);
            if !defers.is_empty() {
                cf.work.push(Work::FinishContinue {
                    id,
                    scope_base,
                    span,
                });
                cf.work.push(Work::RunDefers { defers, span });
            } else {
                finish_continue(it, frame, id, scope_base, span);
            }
            Ok(())
        }

        w => proc_expr::process(it, frame, w),
    }
}

fn finish_return<'a>(it: &mut Interp<'a>, frame: &mut IFrame<'a>) -> R<()> {
    let hs: Vec<u32> = {
        let cf = frame.cur();
        cf.work.clear();
        cf.loops.clear();
        cf.scopes.split_off(0)
    };
    for h in hs.into_iter().rev() {
        crate::rt::scope_abort_handle(it, h, Span::new(0, 0));
    }
    Ok(())
}

fn finish_try<'a>(it: &mut Interp<'a>, frame: &mut IFrame<'a>, span: Span) -> R<()> {
    let hs: Vec<u32> = {
        let cf = frame.cur();
        cf.work.clear();
        cf.loops.clear();
        cf.scopes.split_off(0)
    };
    for h in hs.into_iter().rev() {
        crate::rt::scope_abort_handle(it, h, span);
    }
    Ok(())
}

fn finish_break<'a>(
    it: &mut Interp<'a>,
    frame: &mut IFrame<'a>,
    id: usize,
    scope_base: usize,
    span: Span,
) {
    let cf = frame.cur();
    let hs: Vec<u32> = cf.scopes.split_off(scope_base.min(cf.scopes.len()));
    while let Some(w) = cf.work.pop() {
        if matches!(w, Work::LoopMark { id: m } if m == id) {
            break;
        }
    }
    cf.work.push(Work::LoopExit { id });
    for h in hs.into_iter().rev() {
        crate::rt::scope_abort_handle(it, h, span);
    }
}

fn finish_continue<'a>(
    it: &mut Interp<'a>,
    frame: &mut IFrame<'a>,
    id: usize,
    scope_base: usize,
    span: Span,
) {
    let cf = frame.cur();
    let hs: Vec<u32> = cf.scopes.split_off(scope_base.min(cf.scopes.len()));
    // **ST-1709 (VD-1209)**: `continue <nhãn>` nhảy tới vòng ngoài ⇒ đóng các `LoopState` bên
    // trong để `LoopStep { id }` nhìn thấy đúng vòng đích ở cuối `loops`.
    if id < cf.loops.len() {
        cf.loops.truncate(id + 1);
    }
    loop {
        match cf.work.last() {
            Some(Work::LoopMark { id: m }) if *m == id => break,
            Some(_) => {
                cf.work.pop();
            }
            None => break,
        }
    }
    for h in hs.into_iter().rev() {
        crate::rt::scope_abort_handle(it, h, span);
    }
}

/// Ghi ngược kết quả methode `push` vào biến gốc (giữ nguyên hành vi cũ của
/// `ApplyMethod`), dùng chung cho lần chạy đầu và lần retry sau `Pending`.
fn method_writeback(frame: &mut IFrame<'_>, name: &str, base_var: Option<u32>, kq: &Value) {
    if name == "push" {
        if let Some(id) = base_var {
            if frame.mutable.borrow().contains(&id) {
                frame.cur().env.borrow_mut().insert(id, kq.clone());
            }
        }
    }
}

pub(super) fn purge_terminal_frames<V>(
    frames: &mut HashMap<u32, V>,
    s: &rt::Scheduler,
    keep: Option<u32>,
) -> Vec<u32> {
    let dead: Vec<u32> = frames
        .keys()
        .copied()
        .filter(|id| *id != 0 && Some(*id) != keep)
        .filter(|id| {
            s.tasks
                .iter()
                .find(|t| t.id == *id)
                .map(|t| matches!(t.trang_thai.get(), rt::TrangThai::Xong | rt::TrangThai::Huy))
                .unwrap_or(true)
        })
        .collect();
    for id in &dead {
        frames.remove(id);
    }
    dead
}
