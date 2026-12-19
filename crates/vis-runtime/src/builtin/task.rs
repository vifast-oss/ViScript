// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844 (ADR-022/VD-875)** — builtin structured concurrency phase A:
//! `task_cancel`, `t.cancel()`, `task_await_timeout`/`t.await_timeout(ms)`, `task_all`, `task_race`.
//!
//! `await_timeout(ms>0)` chỉ chạy trong frame async (timer hợp tác ST-843); ngoài frame trả trap
//! `VS0501` như `recv_timeout`. `task_race` trả task hoàn thành trước theo thứ tự list, **không**
//! huỷ loser (hợp đồng ADR-022 §1).

use std::rc::Rc;
use std::time::{Duration, Instant};

use vis_core::trap::{Abort, R};
use vis_core::value::{Task, TrangThai, Value};
use vis_syntax::Span;

use super::{trap_argtype, trap_arity, trap_dich, Host};
use crate::codes::RT;
use crate::rt::Scheduler;

/// Điểm vào free builtin `task_*`.
pub(crate) fn goi(host: &mut dyn Host, name: &str, args: Vec<Value>, span: Span) -> R<Value> {
    match name {
        "task_cancel" => {
            let t = task_arg(name, &args, 0, span)?;
            let ok = {
                let mut s = host.sched().borrow_mut();
                huy(&mut s, &t)
            };
            if ok {
                host.worker_cancel(t.id);
            }
            Ok(Value::Bool(ok))
        }
        "task_await_timeout" => {
            let t = task_arg(name, &args, 0, span)?;
            let ms = match args.get(1) {
                Some(Value::Int(n)) => *n,
                Some(v) => {
                    return Err(trap_argtype(
                        "task_await_timeout",
                        2,
                        "int",
                        v.show(),
                        "`task_await_timeout` cần `ms` là `int`",
                        span,
                    ))
                }
                None => {
                    return Err(trap_arity(
                        "task_await_timeout",
                        "2",
                        args.len(),
                        "`task_await_timeout` cần `ms` là `int`",
                        span,
                    ))
                }
            };
            await_timeout(host, &t, ms, span)
        }
        "task_all" => {
            let xs = list_arg(name, &args, 0, span)?;
            let mut out = Vec::with_capacity(xs.len());
            for v in xs {
                let Value::Task(t) = v else {
                    return Err(trap_argtype(
                        "task_all",
                        1,
                        "list[Task[T]]",
                        v.show(),
                        "`task_all` cần `list[Task[T]]`",
                        span,
                    ));
                };
                out.push(host.await_task(&t, span)?);
            }
            Ok(Value::list(out))
        }
        "task_race" => {
            let xs = list_arg(name, &args, 0, span)?;
            let mut tasks = Vec::with_capacity(xs.len());
            for v in xs {
                let Value::Task(t) = v else {
                    return Err(trap_argtype(
                        "task_race",
                        1,
                        "list[Task[T]]",
                        v.show(),
                        "`task_race` cần `list[Task[T]]`",
                        span,
                    ));
                };
                tasks.push(t);
            }
            if tasks.is_empty() {
                return Err(vis_core::trap::trap_mau(
                    crate::codes::RT,
                    "t0541",
                    span,
                    &[],
                ));
            }
            // Probe kết quả đã xong theo thứ tự list (tất định).
            for t in &tasks {
                if t.trang_thai.get() == TrangThai::Xong {
                    return host.await_task(t, span);
                }
            }
            // Phase A: chờ task đầu; các task còn lại không bị huỷ.
            host.await_task(&tasks[0], span)
        }
        _ => unreachable!("builtin::task::goi chỉ nhận task_*"),
    }
}

/// Phương thức `t.cancel()` / `t.await_timeout(ms)`.
pub(crate) fn method(
    host: &mut dyn Host,
    t: Rc<Task>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> R<Value> {
    match name {
        "cancel" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "cancel",
                    "0",
                    args.len(),
                    "`cancel()` không nhận đối số",
                    span,
                ));
            }
            let ok = {
                let mut s = host.sched().borrow_mut();
                huy(&mut s, &t)
            };
            if ok {
                host.worker_cancel(t.id);
            }
            Ok(Value::Bool(ok))
        }
        "await_timeout" => {
            let ms = match args.first() {
                Some(Value::Int(n)) => *n,
                Some(v) => {
                    return Err(trap_argtype(
                        "await_timeout",
                        1,
                        "int",
                        v.show(),
                        "`await_timeout(ms)` cần `int`",
                        span,
                    ))
                }
                None => {
                    return Err(trap_arity(
                        "await_timeout",
                        "1",
                        0,
                        "`await_timeout(ms)` cần `int`",
                        span,
                    ))
                }
            };
            await_timeout(host, &t, ms, span)
        }
        _ => Err(trap_dich(
            RT,
            format!("`Task` không có phương thức `{name}`"),
            span,
            vis_diag::MsgId::NoMethod,
            ["Task".to_string(), name.to_string()],
        )),
    }
}

/// Huỷ hợp tác: `Moi` ⇒ gỡ ready + đánh `Huy`; `Pending/DangChay` trong frame ⇒ ghi request
/// tại safe point; `Xong`/`Huy` ⇒ `false`.
pub(crate) fn huy(s: &mut Scheduler, t: &Rc<Task>) -> bool {
    match t.trang_thai.get() {
        TrangThai::Xong | TrangThai::Huy => false,
        TrangThai::Moi => {
            t.trang_thai.set(TrangThai::Huy);
            if let Some(idx) = s.tasks.iter().position(|x| x.id == t.id) {
                s.ready.retain(|&i| i != idx);
            }
            s.frame.ready.retain(|id| *id != t.id);
            true
        }
        TrangThai::Pending | TrangThai::DangChay => {
            if s.frame.enabled {
                // Đã có request (lần gọi trước) ⇒ idempotent `false`; request trùng bị bỏ.
                if s.frame.cancelled.contains(&t.id) || s.frame.cancel_req.contains(&t.id) {
                    return false;
                }
                s.frame_cancel_request_for_test(t.id);
                true
            } else {
                false
            }
        }
    }
}

fn await_timeout(host: &mut dyn Host, t: &Rc<Task>, ms: i64, span: Span) -> R<Value> {
    if ms < 0 {
        return Err(trap_dich(
            RT,
            "`await_timeout` cần `ms >= 0`",
            span,
            vis_diag::MsgId::NegativeMs,
            ["await_timeout".to_string(), ms.to_string()],
        ));
    }
    let trong_frame = host.sched().borrow().frame.enabled;
    let id = host.sched().borrow().frame.current;
    // Task đã kết thúc (kể cả vừa được đánh thức trước hạn): dọn waiter/timer của chính
    // frame này rồi trả cache — không để timer cũ làm chậm `await_timeout` kế tiếp.
    if matches!(t.trang_thai.get(), TrangThai::Xong | TrangThai::Huy) {
        if trong_frame {
            let mut s = host.sched().borrow_mut();
            s.frame.waiters.retain(|w| w.frame != id);
            s.frame.await_hen.remove(&id);
            huy_timer(&mut s, id);
        }
        return if t.trang_thai.get() == TrangThai::Xong {
            Ok(Value::some(host.await_task(t, span)?))
        } else {
            // Dùng đúng đường cache/trap của `await`.
            host.await_task(t, span)
        };
    }
    if ms == 0 {
        return Ok(Value::none());
    }
    if !trong_frame {
        return Err(vis_core::trap::trap_mau(
            crate::codes::RT,
            "t0542",
            span,
            &[],
        ));
    }
    // **ST-844**: giữ hạn **gốc** của lần gọi; retry do timer hết hạn trả `None` đúng một
    // lần (không đăng ký timer mới làm trôi hạn), retry do task xong đi nhánh cache ở trên.
    let con_lai = {
        let mut s = host.sched().borrow_mut();
        match s.frame.await_hen.get(&id).copied() {
            Some((tid, dl)) if tid == t.id => {
                let now = Instant::now();
                if now >= dl {
                    s.frame.await_hen.remove(&id);
                    s.frame.waiters.retain(|w| w.frame != id);
                    huy_timer(&mut s, id);
                    return Ok(Value::none());
                }
                (dl - now).as_millis().max(1) as i64
            }
            _ => {
                let dl = Instant::now() + Duration::from_millis(ms as u64);
                s.frame.await_hen.insert(id, (t.id, dl));
                ms
            }
        }
    };
    // **ST-844**: task `Moi` tạo bằng `await f()` (không `spawn`) chưa nằm trong ready —
    // đẩy vào để scheduler chạy và đánh thức waiter, đúng ngữ nghĩa `await` trên frame.
    {
        let mut s = host.sched().borrow_mut();
        if t.trang_thai.get() == TrangThai::Moi
            && !s.frame.external.contains_key(&t.id)
            && !s.frame.ready.contains(&t.id)
        {
            s.frame.ready.push_back(t.id);
        }
        // Đăng ký waiter task để task xong đánh thức sớm; timer là chốt hạn.
        if let Some(w) = s.frame_await(id, t) {
            s.frame_register(w);
        }
    }
    let kq = { host.sched().borrow_mut().frame_reactor_sleep(con_lai, span) };
    match kq {
        Ok(_) => {
            // Timer nổ: nếu task vừa xong thì vẫn trả giá trị, ngược lại None.
            let mut s = host.sched().borrow_mut();
            s.frame.waiters.retain(|w| w.frame != id);
            s.frame.await_hen.remove(&id);
            drop(s);
            if t.trang_thai.get() == TrangThai::Xong {
                Ok(Value::some(host.await_task(t, span)?))
            } else {
                Ok(Value::none())
            }
        }
        Err(Abort::Pending(p)) => {
            if t.trang_thai.get() == TrangThai::Xong {
                let mut s = host.sched().borrow_mut();
                s.frame.waiters.retain(|w| w.frame != id);
                s.frame.await_hen.remove(&id);
                huy_timer(&mut s, id);
                drop(s);
                return Ok(Value::some(host.await_task(t, span)?));
            }
            if t.trang_thai.get() == TrangThai::Huy {
                let mut s = host.sched().borrow_mut();
                s.frame.waiters.retain(|w| w.frame != id);
                s.frame.await_hen.remove(&id);
                huy_timer(&mut s, id);
                drop(s);
                return host.await_task(t, span);
            }
            Err(Abort::Pending(p))
        }
        Err(e) => Err(e),
    }
}

/// Gỡ timer sleep của frame (khi task xong/cancel trước hạn).
fn huy_timer(s: &mut Scheduler, frame: u32) {
    let handle = format!("sleep:{frame}");
    let keys: Vec<u64> = s
        .frame
        .reactor
        .regs
        .iter()
        .filter(|r| r.handle == handle && r.frame == frame)
        .map(|r| r.key)
        .collect();
    for key in keys {
        s.frame.reactor.regs.retain(|r| r.key != key);
        s.frame.reactor.events.retain(|e| e.key != key);
        s.frame.reactor.results.remove(&key);
        s.frame.reactor.fired.remove(&key);
    }
}

fn task_arg(name: &str, args: &[Value], i: usize, span: Span) -> R<Rc<Task>> {
    match args.get(i) {
        Some(Value::Task(t)) => Ok(Rc::clone(t)),
        Some(v) => Err(trap_argtype(
            name,
            i + 1,
            "Task[T]",
            v.show(),
            format!("`{name}` cần `Task[T]`"),
            span,
        )),
        None => Err(trap_arity(
            name,
            &(i + 1).to_string(),
            args.len(),
            format!("`{name}` cần `Task[T]`"),
            span,
        )),
    }
}

fn list_arg(name: &str, args: &[Value], i: usize, span: Span) -> R<Vec<Value>> {
    match args.get(i) {
        Some(Value::List(xs)) => Ok(std::rc::Rc::unwrap_or_clone(Rc::clone(xs)).into_vec()),
        Some(v) => Err(trap_argtype(
            name,
            i + 1,
            "list[Task[T]]",
            v.show(),
            format!("`{name}` cần `list[Task[T]]`"),
            span,
        )),
        None => Err(trap_arity(
            name,
            &(i + 1).to_string(),
            args.len(),
            format!("`{name}` cần `list[Task[T]]`"),
            span,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    use vis_core::trap::Abort;
    use vis_core::value::Value;

    struct HostMin {
        out: String,
        sched: RefCell<Scheduler>,
    }

    impl HostMin {
        fn new() -> Self {
            Self {
                out: String::new(),
                sched: RefCell::new(Scheduler::new()),
            }
        }
    }

    impl Host for HostMin {
        fn out(&mut self) -> &mut String {
            &mut self.out
        }

        fn call(&mut self, _: &Value, _: Vec<Value>, span: Span) -> R<Value> {
            Err(vis_core::trap::trap_mau(
                crate::codes::RT,
                "t0543",
                span,
                &[],
            ))
        }

        fn sched(&self) -> &RefCell<Scheduler> {
            &self.sched
        }

        fn goi_than(&mut self, _: u32, _: Vec<Value>, span: Span) -> R<Value> {
            Err(vis_core::trap::trap_mau(
                crate::codes::RT,
                "t0544",
                span,
                &[],
            ))
        }

        fn spawn_task(&mut self, than: u32, args: Vec<Value>, ten: String, span: Span) -> R<Value> {
            let t = self.sched.borrow_mut().spawn(than, args, ten, span);
            Ok(Value::Task(t))
        }

        fn await_task(&mut self, t: &Rc<Task>, span: Span) -> R<Value> {
            crate::rt::await_task_off(self, t, span)
        }

        fn join_tasks(&mut self) -> R<()> {
            Ok(())
        }
    }

    fn tao(h: &HostMin, ten: &str) -> Rc<Task> {
        h.sched
            .borrow_mut()
            .spawn(0, Vec::new(), ten.to_string(), Span::default())
    }

    /// **ST-844 (ADR-022 §6.1)** — `cancel` task `Moi`: lần đầu `true`, lần hai `false`;
    /// `await` sau huỷ trap `VS0506`.
    #[test]
    fn cancel_moi_idempotent_va_await_trap_vs0506() {
        let mut h = HostMin::new();
        let t = tao(&h, "viec");
        assert!(matches!(
            goi(
                &mut h,
                "task_cancel",
                vec![Value::Task(Rc::clone(&t))],
                Span::default()
            )
            .unwrap(),
            Value::Bool(true)
        ));
        assert!(
            h.sched.borrow().ready.is_empty(),
            "task Moi bị huỷ phải rời ready"
        );
        assert!(matches!(
            goi(
                &mut h,
                "task_cancel",
                vec![Value::Task(Rc::clone(&t))],
                Span::default()
            )
            .unwrap(),
            Value::Bool(false)
        ));
        match h.await_task(&t, Span::default()) {
            Err(Abort::Trap(tr)) => {
                assert_eq!(tr.code.short, "VS0506", "{:?}", tr.code);
                assert!(tr.msg.contains("huỷ"), "{}", tr.msg);
            }
            other => panic!("phải trap VS0506, được {other:?}"),
        }
    }

    /// **ST-844 (§6.3)** — `await_timeout`: xong trước hạn ⇒ `Some`; `ms=0` thăm dò;
    /// quá hạn trong frame ⇒ `None` (không huỷ task).
    #[test]
    fn await_timeout_tham_do_va_het_han_trong_frame() {
        let mut h = HostMin::new();
        let span = Span::default();
        let xong = tao(&h, "xong");
        xong.trang_thai.set(TrangThai::Xong);
        *xong.kq.borrow_mut() = Some(Ok(Value::Int(7)));
        let v = method(
            &mut h,
            Rc::clone(&xong),
            "await_timeout",
            vec![Value::Int(0)],
            span,
        )
        .unwrap();
        assert!(
            matches!(&v, Value::Enum(e) if e.variant == "Some" && matches!(e.args[0], Value::Int(7))),
            "{v:?}"
        );

        let chua = tao(&h, "chua");
        chua.trang_thai.set(TrangThai::Pending);
        let v = method(
            &mut h,
            Rc::clone(&chua),
            "await_timeout",
            vec![Value::Int(0)],
            span,
        )
        .unwrap();
        assert!(
            matches!(v, Value::Enum(ref e) if e.variant == "None"),
            "{v:?}"
        );

        h.sched.borrow_mut().frame.enabled = true;
        h.sched.borrow_mut().frame.current = 1;
        assert!(matches!(
            method(
                &mut h,
                Rc::clone(&chua),
                "await_timeout",
                vec![Value::Int(10)],
                span
            ),
            Err(Abort::Pending(_))
        ));
        assert_eq!(
            h.sched.borrow().frame.reactor.regs.len(),
            1,
            "phải đăng ký timer"
        );
        h.sched.borrow_mut().frame_next();
        let v = method(
            &mut h,
            Rc::clone(&chua),
            "await_timeout",
            vec![Value::Int(10)],
            span,
        )
        .unwrap();
        assert!(
            matches!(v, Value::Enum(ref e) if e.variant == "None"),
            "{v:?}"
        );
        assert_eq!(
            chua.trang_thai.get(),
            TrangThai::Pending,
            "hết hạn không được huỷ task"
        );

        // Task xong **trước** hạn trong lúc frame treo ⇒ retry trả `Some`, dọn timer/hạn.
        let som = tao(&h, "som");
        som.trang_thai.set(TrangThai::Pending);
        assert!(matches!(
            method(
                &mut h,
                Rc::clone(&som),
                "await_timeout",
                vec![Value::Int(500)],
                span
            ),
            Err(Abort::Pending(_))
        ));
        som.trang_thai.set(TrangThai::Xong);
        *som.kq.borrow_mut() = Some(Ok(Value::Int(9)));
        let v = method(
            &mut h,
            Rc::clone(&som),
            "await_timeout",
            vec![Value::Int(500)],
            span,
        )
        .unwrap();
        assert!(
            matches!(&v, Value::Enum(e) if e.variant == "Some" && matches!(e.args[0], Value::Int(9))),
            "{v:?}"
        );
        assert!(
            h.sched.borrow().frame.reactor.regs.is_empty(),
            "timer của await_timeout phải được dọn"
        );
        assert!(
            h.sched.borrow().frame.await_hen.is_empty(),
            "hạn await_timeout phải được dọn"
        );
    }

    /// **ST-844 (§6.2)** — `cancel` task `Pending` trong frame: ghi request, dọn waiter/timer
    /// tại safe point, chuyển `Huy`, `await` trap `VS0506`.
    #[test]
    fn cancel_pending_frame_don_sach_va_trap() {
        use crate::rt::{Wait, Waiter};

        let mut h = HostMin::new();
        let span = Span::default();
        let t = tao(&h, "treo");
        t.trang_thai.set(TrangThai::Pending);
        {
            let mut s = h.sched.borrow_mut();
            s.frame.enabled = true;
            s.frame.current = 1;
            s.frame.waiters.push(Waiter {
                frame: 1,
                wait: Wait::Task(t.id),
                gen: 0,
            });
        }
        assert!(matches!(
            goi(
                &mut h,
                "task_cancel",
                vec![Value::Task(Rc::clone(&t))],
                span
            )
            .unwrap(),
            Value::Bool(true)
        ));
        assert_eq!(h.sched.borrow().frame.cancel_req, vec![t.id]);
        assert_eq!(h.sched.borrow_mut().frame_cancel_process_for_test(), 1);
        assert_eq!(t.trang_thai.get(), TrangThai::Huy);
        assert!(
            h.sched.borrow().frame.waiters.is_empty(),
            "waiter của task bị huỷ phải được dọn"
        );
        assert!(matches!(
            h.await_task(&t, span),
            Err(Abort::Trap(tr)) if tr.code.short == "VS0506"
        ));
    }

    /// **ST-844 (§6.4/6.5)** — `task_all` giữ thứ tự, list rỗng `[]`; `task_race` list rỗng trap.
    #[test]
    fn task_all_giu_thu_tu_va_race_rong_trap() {
        let mut h = HostMin::new();
        let span = Span::default();
        let mut ds = Vec::new();
        for n in [3, 1, 2] {
            let t = tao(&h, "so");
            t.trang_thai.set(TrangThai::Xong);
            *t.kq.borrow_mut() = Some(Ok(Value::Int(n)));
            ds.push(Value::Task(t));
        }
        let v = goi(&mut h, "task_all", vec![Value::list(ds)], span).unwrap();
        match v {
            Value::List(xs) => {
                let ns: Vec<i64> = xs
                    .iter()
                    .map(|v| match v {
                        Value::Int(n) => *n,
                        _ => panic!("phải int: {v:?}"),
                    })
                    .collect();
                assert_eq!(ns, vec![3, 1, 2]);
            }
            other => panic!("phải list: {other:?}"),
        }
        let v = goi(&mut h, "task_all", vec![Value::list(Vec::new())], span).unwrap();
        assert!(matches!(v, Value::List(xs) if xs.is_empty()));
        // Trap ở phần tử giữa: fail-fast, giữ nguyên mã lỗi của task.
        let ok = tao(&h, "ok");
        ok.trang_thai.set(TrangThai::Xong);
        *ok.kq.borrow_mut() = Some(Ok(Value::Int(1)));
        let hong = tao(&h, "hong");
        hong.trang_thai.set(TrangThai::Xong);
        *hong.kq.borrow_mut() = Some(Err(vis_core::trap::Trap::mau(RT, "t0540", span, &[])));
        match goi(
            &mut h,
            "task_all",
            vec![Value::list(vec![Value::Task(ok), Value::Task(hong)])],
            span,
        ) {
            Err(Abort::Trap(tr)) => assert!(tr.msg.contains("no"), "{}", tr.msg),
            other => panic!("task_all phải trap theo phần tử lỗi: {other:?}"),
        }
        // `task_race`: task đã xong thắng, không đụng loser còn `Moi`.
        let thang = tao(&h, "thang");
        thang.trang_thai.set(TrangThai::Xong);
        *thang.kq.borrow_mut() = Some(Ok(Value::Int(42)));
        let thua = tao(&h, "thua");
        let v = goi(
            &mut h,
            "task_race",
            vec![Value::list(vec![
                Value::Task(Rc::clone(&thua)),
                Value::Task(thang),
            ])],
            span,
        )
        .unwrap();
        assert!(matches!(v, Value::Int(42)), "{v:?}");
        assert_eq!(
            thua.trang_thai.get(),
            TrangThai::Moi,
            "race phase A không huỷ loser"
        );
        match goi(&mut h, "task_race", vec![Value::list(Vec::new())], span) {
            Err(Abort::Trap(tr)) => assert_eq!(tr.code.short, "VS0501", "{:?}", tr.code),
            other => panic!("phải trap VS0501: {other:?}"),
        }
    }
}
