// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1441 (0.15-2A/VD-1037)** — runtime đa kênh hỗn hợp cho cú pháp `select:`.
//!
//! Builtin nội bộ `$select_wait` nhận mã hoá phẳng do tầng hạ sinh:
//! `(n, kind₁, arg1₁, arg2₁, guard₁, …, kindₙ, arg1ₙ, arg2ₙ, guardₙ)` với
//! `kind`: `0` recv (`arg1` kênh), `1` send (`arg1` kênh, `arg2` giá trị),
//! `2` timeout (`arg1` ms), `3` else, `4` await (`arg1` `Task[T]`). Mỗi nhánh guard false
//! bị bỏ qua khi vào. Kết quả là **chỉ số nhánh nguồn** thắng; nhánh recv đã tiêu thụ giá
//! trị và cất vào `FrameTest.select_result` để `$select_take(kênh)` trả `T?`; nhánh await
//! để thân nhánh tự `await` task đã xong (lấy cache/lan lỗi như bình thường).
//!
//! Bất biến giữ như `select_*` cũ: quét xoay vòng theo `select_turn` (fairness), claim
//! chung `Rc<RefCell<Option<usize>>>` cho mọi hướng/kênh, timer dùng reactor timer
//! hiện có, mọi waiter/timer được gỡ đúng một lần khi thắng/huỷ.

use std::cell::RefCell;
use std::rc::Rc;

use vis_syntax::Span;

use super::select::{dang_ky_timer, probe_timer, xoa_timer_key};
use super::{Chan, ChanSend, ChanSendState, Pending, Scheduler, Wait};
use crate::builtin::Host;
use crate::codes::{DEADLOCK, RT};
use vis_core::trap::{Abort, Trap, R};
use vis_core::value::{Task, TrangThai, Value};

#[derive(Debug, Clone)]
pub(crate) struct SelectAnyOp {
    /// Chỉ số nhánh nguồn 0..n.
    pub(crate) idx: usize,
    /// 0 = recv, 1 = send, 4 = await task.
    pub(crate) kind: u8,
    pub(crate) id: u32,
    /// Giá trị gửi cho nhánh send.
    pub(crate) value: Value,
    pub(crate) chan: Option<Rc<RefCell<Chan>>>,
    pub(crate) task: Option<Rc<Task>>,
}

impl SelectAnyOp {
    fn la_gui(&self) -> bool {
        self.kind == 1
    }
    fn la_task(&self) -> bool {
        self.kind == 4
    }
    fn chan(&self) -> Option<&Rc<RefCell<Chan>>> {
        self.chan.as_ref()
    }
}

#[derive(Debug)]
pub struct SelectAnyState {
    pub(crate) ops: Vec<SelectAnyOp>,
    pub(crate) start: usize,
    pub(crate) claim: Rc<RefCell<Option<usize>>>,
    pub(crate) timer: Option<(u64, u64)>,
    /// Nhánh timeout đang chờ (nếu có) — chỉ số nguồn + ms.
    pub(crate) timeout: Option<(usize, i64)>,
}

fn trap_arity(name: &str, want: &str, got: usize, msg: &str, span: Span) -> Abort {
    Abort::Trap(
        Trap::new(
            RT,
            format!("`{name}`: {msg} (nhận {got}, cần {want})"),
            span,
        )
        .dich(
            vis_diag::MsgId::Arity,
            [name.to_string(), want.to_string(), got.to_string()],
        ),
    )
}

pub(crate) fn call(host: &mut dyn Host, name: &str, args: Vec<Value>, span: Span) -> R<Value> {
    if !host.sched().borrow().frame.enabled {
        return Err(Abort::Trap(
            Trap::new(
                RT,
                "`select` cần đường frame test/async — runtime đồng bộ chưa hỗ trợ `select`",
                span,
            )
            .dich(vis_diag::MsgId::FrameRequired, ["select".to_string()]),
        ));
    }
    match name {
        "$select_wait" => wait(host, args, span),
        "$select_take" => take(host, args, span),
        _ => Err(vis_core::trap::trap_mau(
            RT,
            "t0506",
            span,
            std::slice::from_ref(&(name).to_string()),
        )),
    }
}

fn take(host: &mut dyn Host, args: Vec<Value>, span: Span) -> R<Value> {
    if args.len() != 1 {
        return Err(trap_arity(
            "select",
            "1",
            args.len(),
            "`select_take` nhận đúng 1 kênh",
            span,
        ));
    }
    let frame = host.sched().borrow().frame.current;
    let v = host.sched().borrow_mut().frame.select_result.remove(&frame);
    Ok(v.unwrap_or_else(Value::none))
}

fn doc_kenh(v: Value, span: Span) -> R<Rc<RefCell<Chan>>> {
    match v {
        Value::Chan(c) => Ok(c),
        other => {
            let shown = other.show();
            Err(Abort::Trap(
                Trap::new(
                    RT,
                    format!("`select`: nhánh kênh cần `Chan[T]`, được `{shown}`"),
                    span,
                )
                .dich(
                    vis_diag::MsgId::ArgTypeMismatch,
                    ["select".into(), "1".into(), "Chan[T]".into(), shown],
                ),
            ))
        }
    }
}

fn wait(host: &mut dyn Host, args: Vec<Value>, span: Span) -> R<Value> {
    let Some(Value::Int(n)) = args.first() else {
        return Err(trap_arity(
            "select",
            "1 + 4*n",
            args.len(),
            "`select_wait` thiếu số nhánh",
            span,
        ));
    };
    if *n < 1 || args.len() != 1 + 4 * (*n as usize) {
        return Err(trap_arity(
            "select",
            "1 + 4*n",
            args.len(),
            "`select_wait` sai số đối số",
            span,
        ));
    }
    let n_arms = *n as usize;
    let mut ch_ops: Vec<SelectAnyOp> = Vec::new();
    let mut else_idx: Option<usize> = None;
    let mut timeout_best: Option<(usize, i64)> = None;
    for i in 0..n_arms {
        let base = 1 + i * 4;
        let Some(Value::Int(kind)) = args.get(base) else {
            return Err(Abort::Trap(
                Trap::new(RT, "`select_wait`: mã nhánh không phải int", span).dich(
                    vis_diag::MsgId::TypeMismatch,
                    ["select kind".into(), "int".into(), "?".into()],
                ),
            ));
        };
        let Some(Value::Bool(guard)) = args.get(base + 3) else {
            return Err(Abort::Trap(
                Trap::new(RT, "`select_wait`: guard không phải bool", span).dich(
                    vis_diag::MsgId::TypeMismatch,
                    ["select guard".into(), "bool".into(), "?".into()],
                ),
            ));
        };
        if !*guard {
            continue;
        }
        match *kind {
            0 | 1 => {
                let c = doc_kenh(args[base + 1].clone(), span)?;
                let id = c.borrow().id;
                let value = if *kind == 1 {
                    args[base + 2].clone()
                } else {
                    Value::Unit
                };
                ch_ops.push(SelectAnyOp {
                    idx: i,
                    kind: *kind as u8,
                    id,
                    value,
                    chan: Some(c),
                    task: None,
                });
            }
            4 => {
                let t = match args.get(base + 1) {
                    Some(Value::Task(t)) => Rc::clone(t),
                    other => {
                        let shown = other.map(|v| v.show()).unwrap_or_else(|| "?".into());
                        return Err(Abort::Trap(
                            Trap::new(
                                RT,
                                format!("`select`: nhánh await cần `Task[T]`, được `{shown}`"),
                                span,
                            )
                            .dich(
                                vis_diag::MsgId::ArgTypeMismatch,
                                ["select".into(), "1".into(), "Task[T]".into(), shown],
                            ),
                        ));
                    }
                };
                let id = t.id;
                ch_ops.push(SelectAnyOp {
                    idx: i,
                    kind: 4,
                    id,
                    value: Value::Unit,
                    chan: None,
                    task: Some(t),
                });
            }
            2 => {
                let ms = match args.get(base + 1) {
                    Some(Value::Int(ms)) if *ms >= 0 => *ms,
                    Some(Value::Int(ms)) => {
                        return Err(Abort::Trap(
                            Trap::new(
                                RT,
                                format!("`select`: timeout ms không được âm (nhận {ms})"),
                                span,
                            )
                            .dich(
                                vis_diag::MsgId::NegativeMs,
                                ["select".into(), ms.to_string()],
                            ),
                        ))
                    }
                    _ => {
                        return Err(Abort::Trap(
                            Trap::new(RT, "`select`: timeout ms phải int", span).dich(
                                vis_diag::MsgId::TypeMismatch,
                                ["select timeout".into(), "int".into(), "?".into()],
                            ),
                        ))
                    }
                };
                if timeout_best.is_none_or(|(bi, bms)| ms < bms || (ms == bms && i < bi)) {
                    timeout_best = Some((i, ms));
                }
            }
            3 => {
                if else_idx.is_none() {
                    else_idx = Some(i);
                }
            }
            _ => {
                return Err(Abort::Trap(
                    Trap::new(RT, format!("`select_wait`: mã nhánh lạ {kind}"), span).dich(
                        vis_diag::MsgId::TypeMismatch,
                        ["select kind".into(), "0..4".into(), kind.to_string()],
                    ),
                ))
            }
        }
    }

    let frame = host.sched().borrow().frame.current;
    host.sched().borrow_mut().frame.select_result.remove(&frame);
    // Lấy state cũ (retry sau wake) hoặc tạo mới.
    let cu = host.sched().borrow_mut().frame.select_any.remove(&frame);
    let st = match cu {
        Some(s) => s,
        None => {
            let start = {
                let mut sc = host.sched().borrow_mut();
                let t = sc.frame.select_turn;
                sc.frame.select_turn = t.wrapping_add(1);
                let kenh_n = ch_ops.len().max(1);
                (t as usize) % kenh_n
            };
            SelectAnyState {
                ops: ch_ops,
                start,
                claim: Rc::new(RefCell::new(None)),
                timer: None,
                timeout: timeout_best,
            }
        }
    };
    let start = st.start;
    let timer = st.timer;
    let claim = {
        let c = st.claim.borrow();
        *c
    };
    let timeout = st.timeout;
    host.sched().borrow_mut().frame.select_any.insert(frame, st);

    // Retry: bỏ waiter cũ của frame (giữ recv_values đã ghép).
    don_waiters_old(host, frame);
    let timed_out = if let Some((key, gen)) = timer {
        if probe_timer(host, key, gen) {
            if let Some(s) = host.sched().borrow_mut().frame.select_any.get_mut(&frame) {
                s.timer = None;
            }
            true
        } else {
            false
        }
    } else {
        false
    };

    // 1) Kênh đã thắng từ lần trước (claim).
    if let Some(idx) = claim {
        let op = host
            .sched()
            .borrow()
            .frame
            .select_any
            .get(&frame)
            .and_then(|s| s.ops.iter().find(|o| o.idx == idx).cloned());
        if let Some(op) = op {
            if op.la_task() {
                don_xong(host, frame, true);
                return Ok(Value::Int(op.idx as i64));
            }
            if op.la_gui() {
                don_xong(host, frame, true);
                return Ok(Value::Int(op.idx as i64));
            }
            let Some(c) = op.chan() else {
                don_xong(host, frame, true);
                return Ok(Value::Int(op.idx as i64));
            };
            let v = c.borrow_mut().recv_values.remove(&frame);
            let closed = c.borrow().closed;
            if let Some(v) = v {
                host.sched()
                    .borrow_mut()
                    .frame
                    .select_result
                    .insert(frame, Value::some(v));
                don_xong(host, frame, true);
                return Ok(Value::Int(op.idx as i64));
            }
            if closed {
                host.sched()
                    .borrow_mut()
                    .frame
                    .select_result
                    .insert(frame, Value::none());
                don_xong(host, frame, true);
                return Ok(Value::Int(op.idx as i64));
            }
            // Claim mà chưa có giá trị ⇒ chờ tiếp; giữ state + claim.
            let st = host.sched().borrow_mut().frame.select_any.remove(&frame);
            if let Some(st) = st {
                host.sched().borrow_mut().frame.select_any.insert(frame, st);
            }
            return Err(Abort::Pending(Pending {
                task: None,
                span,
                wait: None,
            }));
        }
    }

    // 2) Quét các nhánh kênh theo thứ tự xoay vòng bắt đầu từ `start`.
    let ket_qua = {
        let ops = host
            .sched()
            .borrow()
            .frame
            .select_any
            .get(&frame)
            .map(|s| s.ops.clone())
            .unwrap_or_default();
        let n_kenh = ops.len().max(1);
        let mut kq: Option<(usize, u8, Option<Value>, bool)> = None;
        'quet: for pass in 0..n_kenh {
            let pos = (start + pass) % n_kenh;
            // `start` là chỉ số trong danh sách kênh đang hoạt động; quay vòng danh sách.
            let Some(op) = ops.get(pos) else { continue };
            if op.la_task() {
                let xong = op.task.as_ref().is_some_and(|t| {
                    matches!(t.trang_thai.get(), TrangThai::Xong | TrangThai::Huy)
                });
                if xong {
                    kq = Some((op.idx, 4, None, false));
                    break 'quet;
                }
                continue;
            }
            let Some(c) = op.chan() else { continue };
            if op.la_gui() {
                if c.borrow().closed {
                    continue;
                }
                let r = crate::rt::chan::method(
                    host,
                    Rc::clone(c),
                    "send_timeout",
                    vec![Value::Int(0), op.value.clone()],
                    span,
                );
                match r {
                    Ok(Value::Bool(true)) => {
                        kq = Some((op.idx, 1, None, false));
                        break 'quet;
                    }
                    Ok(Value::Bool(false)) => continue,
                    Ok(other) => {
                        return Err(vis_core::trap::trap_mau(
                            RT,
                            "t0507",
                            span,
                            std::slice::from_ref(&(other.show()).to_string()),
                        ))
                    }
                    Err(Abort::Pending(_)) => continue,
                    Err(e) => return Err(e),
                }
            } else {
                if let Some(v) = c.borrow_mut().recv_values.remove(&frame) {
                    kq = Some((op.idx, 0, Some(v), false));
                    break 'quet;
                }
                let closed = c.borrow().closed;
                let r = crate::rt::chan::method(
                    host,
                    Rc::clone(c),
                    "recv_timeout",
                    vec![Value::Int(0)],
                    span,
                );
                match r {
                    Ok(v) => {
                        let mut some = None;
                        let mut la_none = false;
                        if let Some((_, var, mut a)) = v.into_enum() {
                            if var.as_str() == "Some" {
                                some = a.pop();
                            } else {
                                la_none = true;
                            }
                        }
                        if let Some(vv) = some {
                            kq = Some((op.idx, 0, Some(vv), false));
                            break 'quet;
                        }
                        if closed && la_none {
                            kq = Some((op.idx, 0, None, true));
                            break 'quet;
                        }
                    }
                    Err(Abort::Pending(_)) => continue,
                    Err(e) => return Err(e),
                }
            }
        }
        kq
    };
    if let Some((idx, kind, val, dong)) = ket_qua {
        if kind == 0 {
            let stored = match val {
                Some(v) => Value::some(v),
                None if dong => Value::none(),
                None => Value::none(),
            };
            host.sched()
                .borrow_mut()
                .frame
                .select_result
                .insert(frame, stored);
        }
        don_xong(host, frame, true);
        return Ok(Value::Int(idx as i64));
    }

    // 3) Không kênh nào sẵn sàng: else (default) > timeout 0 > chờ > deadlock.
    if let Some(idx) = else_idx {
        don_xong(host, frame, true);
        return Ok(Value::Int(idx as i64));
    }
    if timed_out {
        if let Some((idx, _)) = timeout {
            don_xong(host, frame, true);
            return Ok(Value::Int(idx as i64));
        }
    }
    if let Some((idx, ms)) = timeout {
        if ms == 0 {
            don_xong(host, frame, true);
            return Ok(Value::Int(idx as i64));
        }
    }
    // Còn kênh sống không? recv kênh đóng đã bị chọn ở trên; send kênh đóng bị bỏ qua.
    let (ops, timer, timeout) = {
        let s = host.sched().borrow();
        let Some(st) = s.frame.select_any.get(&frame) else {
            return Err(Abort::Trap(
                Trap::new(RT, "`select`: mất trạng thái", span)
                    .dich(vis_diag::MsgId::DeadlockKind, ["select".into()]),
            ));
        };
        (st.ops.clone(), st.timer, st.timeout)
    };
    let con_song = ops.iter().any(|op| {
        if op.la_task() {
            op.task
                .as_ref()
                .is_some_and(|t| !matches!(t.trang_thai.get(), TrangThai::Xong | TrangThai::Huy))
        } else if let Some(c) = op.chan() {
            !c.borrow().closed
        } else {
            false
        }
    });
    if !con_song && else_idx.is_none() && timeout.is_none() {
        don_xong(host, frame, false);
        return Err(Abort::Trap(
            Trap::new(
                DEADLOCK,
                "deadlock: `select` không còn nhánh nào có thể thức (mọi kênh đóng/rỗng, không timeout/else)",
                span,
            )
            .dich(vis_diag::MsgId::DeadlockKind, ["select".to_string()]),
        ));
    }
    if !con_song && timeout.is_none() && else_idx.is_none() {
        don_xong(host, frame, false);
        return Err(Abort::Trap(
            Trap::new(
                DEADLOCK,
                "deadlock: `select` không còn kênh mở để chờ",
                span,
            )
            .dich(vis_diag::MsgId::DeadlockKind, ["select".to_string()]),
        ));
    }

    // 4) Đăng ký wait-set trên mọi nhánh kênh/task còn chờ + timer (nếu có).
    let mut waits: Vec<(Wait, u64)> = Vec::new();
    for op in &ops {
        if op.la_task() {
            let (w, g) = {
                let sc = host.sched().borrow();
                match sc.frame.external.get(&op.id) {
                    Some((key, gen)) => (
                        Wait::Event {
                            key: *key,
                            gen: *gen,
                        },
                        *gen,
                    ),
                    None => (Wait::Task(op.id), sc.frame.gen),
                }
            };
            if !waits.iter().any(|(x, _)| *x == w) {
                waits.push((w, g));
            }
            continue;
        }
        let Some(c) = op.chan() else { continue };
        if c.borrow().closed {
            continue;
        }
        {
            let mut ch = c.borrow_mut();
            if op.la_gui() {
                if !ch.send_waiters.iter().any(|s| s.frame == frame && s.select) {
                    ch.send_waiters.push_back(ChanSend {
                        frame,
                        value: op.value.clone(),
                        state: ChanSendState::Pending,
                        select: true,
                    });
                }
            } else if !ch.recv_waiters.contains(&frame) {
                ch.recv_waiters.push_back(frame);
            }
        }
        let w = Wait::Chan {
            id: op.id,
            send: op.la_gui(),
        };
        if !waits.iter().any(|(x, _)| *x == w) {
            waits.push((w, 0));
        }
    }
    let timer_waiter = if let Some((idx, ms)) = timeout {
        if ms > 0 && !timed_out {
            let (key, gen) = match timer {
                Some(t) => t,
                None => {
                    let t = dang_ky_timer(host, frame, ms);
                    if let Some(s) = host.sched().borrow_mut().frame.select_any.get_mut(&frame) {
                        s.timer = Some(t);
                    }
                    t
                }
            };
            let _ = idx;
            host.sched().borrow_mut().frame_register(super::Waiter {
                frame,
                wait: Wait::Reactor { key, gen },
                gen,
            });
            Some((key, gen))
        } else {
            None
        }
    } else {
        None
    };
    let mut it = waits.into_iter();
    if let Some((first_wait, _)) = it.next() {
        for (w, g) in it {
            host.sched().borrow_mut().frame_register(super::Waiter {
                frame,
                wait: w,
                gen: g,
            });
        }
        return Err(Abort::Pending(Pending {
            task: None,
            span,
            wait: Some(first_wait),
        }));
    }
    if let Some((key, gen)) = timer_waiter {
        return Err(Abort::Pending(Pending {
            task: None,
            span,
            wait: Some(Wait::Reactor { key, gen }),
        }));
    }
    // Còn kênh mở nhưng không đăng ký được waiter nào (ví dụ chỉ send trên kênh đầy
    // không có receiver) — vẫn là deadlock nếu không timer/else.
    don_xong(host, frame, false);
    Err(Abort::Trap(
        Trap::new(
            DEADLOCK,
            "deadlock: `select` không có nguồn sự kiện nào (kênh gửi đầy, không receiver)",
            span,
        )
        .dich(vis_diag::MsgId::DeadlockKind, ["select".to_string()]),
    ))
}

fn don_waiters_old(host: &mut dyn Host, frame: u32) {
    host.sched().borrow_mut().frame.waiters.retain(|w| {
        !(w.frame == frame
            && matches!(
                w.wait,
                Wait::Chan { .. } | Wait::Task(_) | Wait::Event { .. }
            ))
    });
    let kenh: Vec<_> = host
        .sched()
        .borrow()
        .kenh
        .iter()
        .filter_map(|s| s.w.upgrade())
        .collect();
    for c in kenh {
        let mut ch = c.borrow_mut();
        ch.recv_waiters.retain(|f| *f != frame);
        ch.send_waiters.retain(|s| !(s.frame == frame && s.select));
    }
}

/// Dọn waiter kênh + timer + state của frame sau khi chọn xong (hoặc trap).
fn don_xong(host: &mut dyn Host, frame: u32, _xoa_value: bool) {
    let kenh: Vec<_> = host
        .sched()
        .borrow()
        .kenh
        .iter()
        .filter_map(|s| s.w.upgrade())
        .collect();
    for c in kenh {
        let mut ch = c.borrow_mut();
        ch.recv_waiters.retain(|f| *f != frame);
        ch.send_waiters.retain(|s| !(s.frame == frame && s.select));
        if _xoa_value {
            ch.recv_values.remove(&frame);
        }
    }
    let st = host.sched().borrow_mut().frame.select_any.remove(&frame);
    if let Some(st) = st {
        xoa_timer_key(host, st.timer);
    }
    host.sched().borrow_mut().frame.waiters.retain(|w| {
        !(w.frame == frame
            && matches!(
                w.wait,
                Wait::Chan { .. } | Wait::Task(_) | Wait::Event { .. }
            ))
    });
}

/// `frame_cancel_one` gọi: dọn state + result + waiter/timer của `select_any`.
pub(crate) fn huy_frame(sched: &mut Scheduler, frame: u32) {
    let st = sched.frame.select_any.remove(&frame);
    sched.frame.select_result.remove(&frame);
    if let Some((key, _)) = st.as_ref().and_then(|s| s.timer) {
        sched.frame.reactor.results.remove(&key);
        sched.frame.reactor.fired.remove(&key);
        sched.frame.reactor.regs.retain(|r| r.key != key);
        sched.frame.reactor.events.retain(|e| e.key != key);
        sched
            .frame
            .waiters
            .retain(|w| !matches!(w.wait, Wait::Reactor { key: k, .. } if k == key));
    }
    let kenh: Vec<_> = sched.kenh.iter().filter_map(|s| s.w.upgrade()).collect();
    for c in kenh {
        let mut ch = c.borrow_mut();
        ch.recv_waiters.retain(|f| *f != frame);
        ch.send_waiters.retain(|s| !(s.frame == frame && s.select));
        ch.recv_values.remove(&frame);
    }
}
