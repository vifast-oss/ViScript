// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — trạng thái/đăng ký timeout kênh tách cơ cấu từ `rt/chan.rs`.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) enum TimeoutState {
    None,
    Pending { key: u64, gen: u64 },
    TimedOut,
    Woken,
}

pub(super) fn timeout_handle(id: u32, send: bool) -> String {
    format!("chan-timeout:{id}:{}", u8::from(send))
}

pub(super) fn probe_timeout(host: &mut dyn Host, id: u32, send: bool) -> TimeoutState {
    let frame = host.sched().borrow().frame.current;
    let mut s = host.sched().borrow_mut();
    let Some(reg) = s
        .frame
        .reactor
        .regs
        .iter()
        .find(|r| r.handle == timeout_handle(id, send) && r.frame == frame)
        .cloned()
    else {
        return TimeoutState::None;
    };
    let key = reg.key;
    let gen = reg.gen;
    let out = s.frame.reactor.results.remove(&key);
    s.frame.reactor.fired.remove(&key);
    s.frame.reactor.regs.retain(|r| r.key != key);
    s.frame.reactor.events.retain(|e| e.key != key);
    match out {
        Some(ReactorOutcome::Error(_)) => TimeoutState::TimedOut,
        Some(_) => TimeoutState::Woken,
        None => TimeoutState::Pending { key, gen },
    }
}

pub(super) fn pending_timeout(key: u64, gen: u64, span: Span) -> Abort {
    Abort::Pending(Pending {
        task: None,
        span,
        wait: Some(Wait::Reactor { key, gen }),
    })
}

/// Đăng ký timer tổng hợp; trả `Pending` để driver đưa frame vào wait-set.
pub(super) fn register_timeout(
    host: &mut dyn Host,
    id: u32,
    send: bool,
    ms: i64,
    span: Span,
) -> Abort {
    assert!(ms > 0);
    let frame = host.sched().borrow().frame.current;
    let now = Instant::now();
    let deadline = now
        .checked_add(Duration::from_millis(ms as u64))
        .unwrap_or(now);
    let mut s = host.sched().borrow_mut();
    let key = s.frame.reactor.next_key;
    s.frame.reactor.next_key += 1;
    let gen = 0;
    s.frame.reactor.regs.push(ReactorReg {
        key,
        handle: timeout_handle(id, send),
        op: ReactorOp::Read,
        frame,
        gen,
        token: 0,
        deadline: Some(deadline),
    });
    let ev = ReactorEvent {
        // Seq rất lớn: timer tổng hợp không được trùng trigger huỷ `cancel_on_seq` của test.
        seq: u64::MAX - key,
        key,
        gen,
        outcome: ReactorOutcome::Error("chan timeout".into()),
        deadline_ms: Some(ms as u64),
    };
    // Giữ event không-deadline (I/O) phía trước; timer sắp theo (deadline, seq) để nhiều
    // timeout đồng thời nổ đúng thứ tự thời gian.
    let d = ms as u64;
    let pos = s
        .frame
        .reactor
        .events
        .iter()
        .position(|e| match e.deadline_ms {
            Some(ed) => ed > d || (ed == d && e.key > key),
            None => false,
        })
        .unwrap_or(s.frame.reactor.events.len());
    s.frame.reactor.events.insert(pos, ev);
    s.frame
        .reactor
        .log
        .push(format!("chwtimer:{id}:{send}:{key}:{ms}"));
    drop(s);
    pending_timeout(key, gen, span)
}

/// Đánh thức mọi timer tổng hợp của `(id, send)` bằng một reactor event `Ready(Unit)`;
/// frame retry thấy channel đã sẵn sàng/đóng và hoàn tất. Không xoá timer reg — lần retry
/// `probe_timeout` xoá đúng một lần.
pub(super) fn wake_chan_timeouts(host: &mut dyn Host, id: u32, send: bool) {
    let keys: Vec<(u64, u64)> = {
        let s = host.sched().borrow();
        s.frame
            .reactor
            .regs
            .iter()
            .filter(|r| r.handle == timeout_handle(id, send))
            .map(|r| (r.key, r.gen))
            .collect()
    };
    for (key, gen) in keys {
        {
            let mut s = host.sched().borrow_mut();
            s.frame.reactor.events.retain(|e| e.key != key);
        }
        let ev = ReactorEvent {
            seq: u64::MAX - key,
            key,
            gen,
            outcome: ReactorOutcome::Ready(Value::Unit),
            deadline_ms: None,
        };
        host.sched().borrow_mut().frame_reactor_fire(ev);
    }
}

pub(super) fn tham_so_timeout(
    args: Vec<Value>,
    send: bool,
    name: &str,
    span: Span,
) -> Result<(i64, Option<Value>), Abort> {
    let tong = args.len();
    let mut it = args.into_iter();
    let ms = match it.next() {
        Some(Value::Int(ms)) => ms,
        Some(other) => {
            return Err(trap_argtype(
                name,
                1,
                "int",
                other.show(),
                format!("`{name}` cần đối số đầu `ms: int`"),
                span,
            ))
        }
        None => {
            return Err(trap_arity(
                name,
                "1",
                0,
                format!("`{name}` cần đối số đầu `ms: int`"),
                span,
            ))
        }
    };
    if ms < 0 {
        return Err(Abort::Trap(
            Trap::new(
                RT,
                format!("`{name}`: `ms` không được âm (nhận {ms})"),
                span,
            )
            .dich(
                vis_diag::MsgId::NegativeMs,
                [name.to_string(), ms.to_string()],
            ),
        ));
    }
    let v = if send {
        let Some(v) = it.next() else {
            return Err(trap_arity(
                name,
                "2",
                tong,
                format!("`{name}` cần giá trị gửi"),
                span,
            ));
        };
        Some(v)
    } else {
        None
    };
    if it.next().is_some() {
        return Err(trap_arity(
            name,
            if send { "2" } else { "1" },
            tong,
            format!("`{name}` nhận quá nhiều đối số"),
            span,
        ));
    }
    Ok((ms, v))
}

pub(super) fn yeu_cau_frame(host: &dyn Host, name: &str, span: Span) -> Result<(), Abort> {
    if host.sched().borrow().frame.enabled {
        Ok(())
    } else {
        Err(Abort::Trap(
            Trap::new(
                RT,
                format!(
                    "`{name}` cần đường frame test/async (W1 sẽ flip async default); runtime đồng bộ chưa hỗ trợ"
                ),
                span,
            )
            .dich(vis_diag::MsgId::FrameRequired, [name.to_string()]),
        ))
    }
}
