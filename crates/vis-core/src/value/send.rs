// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-411a (ADR-012 Pha 2A / VD-479)** — `SendValue` zero-copy + `SharedChan` xuyên luồng.
//!
//! Nằm ở `vis-core` để tầng `vis-runtime`/worker dùng chung mà không đảo phụ thuộc.
//! Không dùng `unsafe`; chỉ `std::sync::{Arc, Mutex, Condvar}`.

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// Dữ liệu **gửi được** qua biên worker / kênh xuyên luồng.
/// `Range`/`Builtin`/`Fn`/`Vm`/`Task`/`Cap` **không** có ở đây.
#[doc(hidden)]
#[derive(Clone, Debug)]
pub enum SendValue {
    Unit,
    Int(i64),
    Float(f64),
    Size(i64),
    Duration(i64),
    Percent(f64),
    Str(Arc<str>),
    Bool(bool),
    Bytes(Arc<[u8]>),
    Char(char),
    Path(Arc<str>),
    List(Vec<SendValue>),
    Set(Vec<SendValue>),
    Map(Vec<(SendValue, SendValue)>),
    Record(String, Vec<(String, SendValue)>),
    Enum(String, String, Vec<SendValue>),
    Time(super::TimeValue),
    Chan(Arc<SharedChan>),
    /// **ST-1418**: handle đồng bộ chia sẻ xuyên worker (`Arc<SyncHandle>`).
    Sync(Arc<super::SyncHandle>),
}

impl SendValue {
    pub fn str(s: impl Into<Arc<str>>) -> Self {
        Self::Str(s.into())
    }
    pub fn bytes(b: impl Into<Arc<[u8]>>) -> Self {
        Self::Bytes(b.into())
    }
    pub fn path(s: impl Into<Arc<str>>) -> Self {
        Self::Path(s.into())
    }

    /// Chuyển lại `Value` trong heap worker/main.
    pub fn to_value(&self) -> super::Value {
        match self {
            SendValue::Unit => super::Value::Unit,
            SendValue::Int(i) => super::Value::Int(*i),
            SendValue::Float(f) => super::Value::Float(*f),
            SendValue::Size(i) => super::Value::Size(*i),
            SendValue::Duration(i) => super::Value::Duration(*i),
            SendValue::Percent(f) => super::Value::Percent(*f),
            SendValue::Str(s) => super::Value::Str(s.as_ref().to_string()),
            SendValue::Bool(b) => super::Value::Bool(*b),
            SendValue::Bytes(b) => super::Value::Bytes(b.as_ref().to_vec()),
            SendValue::Char(c) => super::Value::Char(*c),
            SendValue::Path(s) => super::Value::Path(s.as_ref().to_string()),
            SendValue::List(xs) => super::Value::list(xs.iter().map(SendValue::to_value).collect()),
            SendValue::Set(xs) => super::Value::set(xs.iter().map(SendValue::to_value).collect()),
            SendValue::Map(kv) => super::Value::map(
                kv.iter()
                    .map(|(k, v)| (k.to_value(), v.to_value()))
                    .collect(),
            ),
            SendValue::Record(n, fs) => super::Value::record(
                n.clone(),
                fs.iter().map(|(k, v)| (k.clone(), v.to_value())).collect(),
            ),
            SendValue::Enum(a, b, args) => super::Value::enum_val(
                super::Name::new(a),
                super::Name::new(b),
                args.iter().map(SendValue::to_value).collect(),
            ),
            SendValue::Time(t) => super::Value::Time(std::rc::Rc::new(t.clone())),
            SendValue::Chan(sh) => super::Value::Chan(std::rc::Rc::new(std::cell::RefCell::new(
                super::runtime::Chan::from_shared(std::sync::Arc::clone(sh)),
            ))),
            SendValue::Sync(sh) => super::Value::Sync(Arc::clone(sh)),
        }
    }
}

impl PartialEq for SendValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Unit, Self::Unit) => true,
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a.to_bits() == b.to_bits(),
            (Self::Size(a), Self::Size(b)) => a == b,
            (Self::Duration(a), Self::Duration(b)) => a == b,
            (Self::Percent(a), Self::Percent(b)) => a.to_bits() == b.to_bits(),
            (Self::Str(a), Self::Str(b)) => a == b,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Bytes(a), Self::Bytes(b)) => a == b,
            (Self::Char(a), Self::Char(b)) => a == b,
            (Self::Path(a), Self::Path(b)) => a == b,
            (Self::List(a), Self::List(b)) => a == b,
            (Self::Set(a), Self::Set(b)) => a == b,
            (Self::Map(a), Self::Map(b)) => a == b,
            (Self::Record(an, af), Self::Record(bn, bf)) => an == bn && af == bf,
            (Self::Enum(ae, av, aa), Self::Enum(be, bv, ba)) => ae == be && av == bv && aa == ba,
            (Self::Time(a), Self::Time(b)) => a == b,
            (Self::Chan(a), Self::Chan(b)) => Arc::ptr_eq(a, b),
            (Self::Sync(a), Self::Sync(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

#[derive(Debug)]
pub enum SharedChanErr {
    Closed,
}

#[derive(Debug)]
struct PendingSend {
    value: Option<SendValue>,
    taken: bool,
}

#[derive(Debug)]
struct SharedChanInner {
    cap: usize,
    closed: bool,
    buf: VecDeque<SendValue>,
    // rendezvous (cap==0): sender xếp hàng, receiver lấy và đánh dấu taken.
    pending_sends: VecDeque<u64>,
    pending_vals: HashMap<u64, PendingSend>,
    next_token: u64,
}

/// Kênh xuyên OS thread (`Send + Sync`, 0 unsafe).
pub struct SharedChan {
    id: u32,
    mu: Mutex<SharedChanInner>,
    cv_send: Condvar,
    cv_recv: Condvar,
}

impl fmt::Debug for SharedChan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let g = self.mu.lock().unwrap_or_else(|e| e.into_inner());
        f.debug_struct("SharedChan")
            .field("id", &self.id)
            .field("cap", &g.cap)
            .field("closed", &g.closed)
            .field("buf_len", &g.buf.len())
            .finish()
    }
}

impl SharedChan {
    pub fn new(id: u32, cap: usize) -> Arc<Self> {
        Arc::new(Self {
            id,
            mu: Mutex::new(SharedChanInner {
                cap,
                closed: false,
                buf: VecDeque::new(),
                pending_sends: VecDeque::new(),
                pending_vals: HashMap::new(),
                next_token: 1,
            }),
            cv_send: Condvar::new(),
            cv_recv: Condvar::new(),
        })
    }

    pub fn from_local(id: u32, cap: usize, closed: bool, buf: VecDeque<SendValue>) -> Arc<Self> {
        Arc::new(Self {
            id,
            mu: Mutex::new(SharedChanInner {
                cap,
                closed,
                buf,
                pending_sends: VecDeque::new(),
                pending_vals: HashMap::new(),
                next_token: 1,
            }),
            cv_send: Condvar::new(),
            cv_recv: Condvar::new(),
        })
    }

    pub fn id(&self) -> u32 {
        self.id
    }
    pub fn cap(&self) -> usize {
        self.mu.lock().unwrap_or_else(|e| e.into_inner()).cap
    }
    pub fn is_closed(&self) -> bool {
        self.mu.lock().unwrap_or_else(|e| e.into_inner()).closed
    }

    pub fn close(&self) {
        let mut g = self.mu.lock().unwrap_or_else(|e| e.into_inner());
        g.closed = true;
        self.cv_send.notify_all();
        self.cv_recv.notify_all();
    }

    fn wait_timeout<'a>(
        cv: &Condvar,
        mut g: std::sync::MutexGuard<'a, SharedChanInner>,
        timeout: Option<Duration>,
        deadline: &mut Option<Instant>,
    ) -> (std::sync::MutexGuard<'a, SharedChanInner>, bool) {
        let Some(dur) = timeout else {
            g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
            return (g, false);
        };
        let dl = *deadline.get_or_insert_with(|| Instant::now() + dur);
        let now = Instant::now();
        if now >= dl {
            return (g, true);
        }
        let rem = dl.saturating_duration_since(now);
        let (g2, _to) = cv.wait_timeout(g, rem).unwrap_or_else(|e| e.into_inner());
        (g2, Instant::now() >= dl)
    }

    pub fn send(&self, v: SendValue, timeout: Option<Duration>) -> Result<bool, SharedChanErr> {
        let mut g = self.mu.lock().unwrap_or_else(|e| e.into_inner());
        let mut deadline = None;
        if g.cap > 0 {
            loop {
                if g.closed {
                    return Err(SharedChanErr::Closed);
                }
                if g.buf.len() < g.cap {
                    g.buf.push_back(v);
                    self.cv_recv.notify_one();
                    return Ok(true);
                }
                let (ng, timed_out) = Self::wait_timeout(&self.cv_send, g, timeout, &mut deadline);
                g = ng;
                if timed_out {
                    if g.closed {
                        return Err(SharedChanErr::Closed);
                    }
                    if g.buf.len() < g.cap {
                        g.buf.push_back(v);
                        self.cv_recv.notify_one();
                        return Ok(true);
                    }
                    return Ok(false);
                }
            }
        } else {
            // rendezvous: đợi receiver lấy
            if g.closed {
                return Err(SharedChanErr::Closed);
            }
            let token = g.next_token;
            g.next_token = g.next_token.wrapping_add(1).max(1);
            g.pending_sends.push_back(token);
            g.pending_vals.insert(
                token,
                PendingSend {
                    value: Some(v),
                    taken: false,
                },
            );
            self.cv_recv.notify_one();
            loop {
                if g.closed {
                    // nếu chưa bị lấy thì coi như đóng
                    let taken = g.pending_vals.get(&token).map(|p| p.taken).unwrap_or(false);
                    g.pending_vals.remove(&token);
                    g.pending_sends.retain(|t| *t != token);
                    return if taken {
                        Ok(true)
                    } else {
                        Err(SharedChanErr::Closed)
                    };
                }
                if let Some(p) = g.pending_vals.get(&token) {
                    if p.taken {
                        g.pending_vals.remove(&token);
                        return Ok(true);
                    }
                } else {
                    return Ok(true);
                }
                let (ng, timed_out) = Self::wait_timeout(&self.cv_send, g, timeout, &mut deadline);
                g = ng;
                if timed_out {
                    let taken = g.pending_vals.get(&token).map(|p| p.taken).unwrap_or(false);
                    if taken {
                        g.pending_vals.remove(&token);
                        return Ok(true);
                    }
                    g.pending_vals.remove(&token);
                    g.pending_sends.retain(|t| *t != token);
                    if g.closed {
                        return Err(SharedChanErr::Closed);
                    }
                    return Ok(false);
                }
            }
        }
    }

    pub fn recv(&self, timeout: Option<Duration>) -> Option<SendValue> {
        let mut g = self.mu.lock().unwrap_or_else(|e| e.into_inner());
        let mut deadline = None;
        loop {
            if self.cap_of(&g) > 0 {
                if let Some(v) = g.buf.pop_front() {
                    self.cv_send.notify_one();
                    return Some(v);
                }
                if g.closed {
                    return None;
                }
            } else {
                if let Some(token) = g.pending_sends.pop_front() {
                    if let Some(p) = g.pending_vals.get_mut(&token) {
                        let v = p.value.take();
                        p.taken = true;
                        self.cv_send.notify_all();
                        if let Some(v) = v {
                            return Some(v);
                        }
                    }
                    continue;
                }
                if g.closed {
                    return None;
                }
            }
            let (ng, timed_out) = Self::wait_timeout(&self.cv_recv, g, timeout, &mut deadline);
            g = ng;
            if timed_out {
                if g.cap > 0 {
                    if let Some(v) = g.buf.pop_front() {
                        self.cv_send.notify_one();
                        return Some(v);
                    }
                } else if let Some(token) = g.pending_sends.pop_front() {
                    if let Some(p) = g.pending_vals.get_mut(&token) {
                        let v = p.value.take();
                        p.taken = true;
                        self.cv_send.notify_all();
                        if let Some(v) = v {
                            return Some(v);
                        }
                    }
                }
                return None;
            }
        }
    }

    fn cap_of(&self, g: &SharedChanInner) -> usize {
        g.cap
    }
}

#[allow(dead_code)]
fn _assert_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<SendValue>();
    check::<SharedChan>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn sendvalue_str_bytes_zero_copy_clone() {
        let s = SendValue::str("hello");
        let s2 = s.clone();
        match (&s, &s2) {
            (SendValue::Str(a), SendValue::Str(b)) => assert!(Arc::ptr_eq(a, b)),
            _ => panic!("wrong variant"),
        }
        let b = SendValue::bytes(vec![1u8, 2, 3]);
        let b2 = b.clone();
        match (&b, &b2) {
            (SendValue::Bytes(a), SendValue::Bytes(b)) => assert!(Arc::ptr_eq(a, b)),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn shared_chan_cap_buffered_mt() {
        let ch = SharedChan::new(1, 4);
        let mut producers = vec![];
        for p in 0..4i64 {
            let c = ch.clone();
            producers.push(thread::spawn(move || {
                for i in 0..100i64 {
                    c.send(SendValue::Int(p * 1000 + i), None).unwrap();
                }
            }));
        }
        let mut consumers = vec![];
        let got = Arc::new(Mutex::new(Vec::<i64>::new()));
        for _ in 0..4 {
            let c = ch.clone();
            let got = got.clone();
            consumers.push(thread::spawn(move || {
                for _ in 0..100 {
                    if let Some(SendValue::Int(v)) = c.recv(None) {
                        got.lock().unwrap().push(v);
                    }
                }
            }));
        }
        for t in producers {
            t.join().unwrap();
        }
        for t in consumers {
            t.join().unwrap();
        }
        let g = got.lock().unwrap();
        assert_eq!(g.len(), 400);
    }

    #[test]
    fn shared_chan_rendezvous_mt() {
        let ch = SharedChan::new(2, 0);
        let c1 = ch.clone();
        let p = thread::spawn(move || {
            c1.send(SendValue::Int(42), None).unwrap();
        });
        let c2 = ch.clone();
        let r = thread::spawn(move || c2.recv(None));
        p.join().unwrap();
        let v = r.join().unwrap();
        assert_eq!(v, Some(SendValue::Int(42)));
    }

    #[test]
    fn shared_chan_close_wakes() {
        let ch = SharedChan::new(3, 0);
        let c1 = ch.clone();
        let r = thread::spawn(move || c1.recv(None));
        ch.close();
        assert_eq!(r.join().unwrap(), None);
    }
}
