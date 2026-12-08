// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-411c (ADR-012 Pha 3 / VD-479)** — CycleTracker 0 unsafe (Bacon–Rajan dạng đơn giản, sound).
//!
//! Mục tiêu: cắt chu trình `Env <-> Closure` và chu trình `Chan` tự giữ `Value::Chan`.
//! Chỉ thu khi chắc chắn không còn tham chiếu ngoài tập `live`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::{Rc, Weak};

use super::runtime::Chan;
use super::Env;
use super::Value;

#[derive(Clone)]
enum TrackedNode {
    Env(Weak<RefCell<HashMap<u32, Value>>>),
    Chan(Weak<RefCell<Chan>>),
}

impl TrackedNode {
    fn as_ptr(&self) -> usize {
        match self {
            TrackedNode::Env(w) => w.as_ptr() as usize,
            TrackedNode::Chan(w) => w.as_ptr() as usize,
        }
    }
    fn strong_count(&self) -> usize {
        match self {
            TrackedNode::Env(w) => w.strong_count(),
            TrackedNode::Chan(w) => w.strong_count(),
        }
    }
    fn upgrade(&self) -> Option<StrongNode> {
        match self {
            TrackedNode::Env(w) => w.upgrade().map(StrongNode::Env),
            TrackedNode::Chan(w) => w.upgrade().map(StrongNode::Chan),
        }
    }
}

#[derive(Clone)]
enum StrongNode {
    Env(Rc<RefCell<HashMap<u32, Value>>>),
    Chan(Rc<RefCell<Chan>>),
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GcStats {
    pub scanned: usize,
    pub collected: usize,
    pub live_after: usize,
}

const DEFAULT_THRESHOLD: usize = 1024;

struct CycleTracker {
    nodes: Vec<TrackedNode>,
    threshold: usize,
    total_collected: usize,
    total_runs: usize,
}

impl Default for CycleTracker {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            threshold: DEFAULT_THRESHOLD,
            total_collected: 0,
            total_runs: 0,
        }
    }
}

thread_local! {
    static TRACKER: RefCell<CycleTracker> = RefCell::new(CycleTracker::default());
}

pub fn track_env(env: &Env) {
    TRACKER.with(|t| {
        let mut tr = t.borrow_mut();
        tr.nodes.push(TrackedNode::Env(Rc::downgrade(env)));
        if tr.nodes.len() >= tr.threshold {
            drop(tr);
            collect();
        }
    });
}

pub fn track_chan(chan: &Rc<RefCell<Chan>>) {
    TRACKER.with(|t| {
        let mut tr = t.borrow_mut();
        tr.nodes.push(TrackedNode::Chan(Rc::downgrade(chan)));
        if tr.nodes.len() >= tr.threshold {
            drop(tr);
            collect();
        }
    });
}

pub fn live_count() -> usize {
    TRACKER.with(|t| {
        t.borrow()
            .nodes
            .iter()
            .filter(|n| n.strong_count() > 0)
            .count()
    })
}

pub fn reset_for_test() {
    TRACKER.with(|t| {
        let mut tr = t.borrow_mut();
        tr.nodes.clear();
        tr.threshold = DEFAULT_THRESHOLD;
        tr.total_collected = 0;
        tr.total_runs = 0;
    });
}

fn with_node_values(node: &StrongNode, mut f: impl FnMut(&Value)) -> bool {
    match node {
        StrongNode::Env(rc) => match rc.try_borrow() {
            Ok(m) => {
                for v in m.values() {
                    f(v);
                }
                true
            }
            Err(_) => false,
        },
        StrongNode::Chan(rc) => match rc.try_borrow() {
            Ok(c) => {
                for v in c.buf.iter() {
                    f(v);
                }
                for sw in &c.send_waiters {
                    f(&sw.value);
                }
                for v in c.recv_values.values() {
                    f(v);
                }
                true
            }
            Err(_) => false,
        },
    }
}

/// Pha 1A: đếm số lần container Rc trung gian được nhìn thấy từ các nút live.
/// Dừng tại biên `Value::Chan` và `Closure.env` (nút được theo dõi riêng).
fn dem_container(v: &Value, seen: &mut HashMap<usize, (usize, usize)>) {
    match v {
        Value::Fn(c) => {
            let p = Rc::as_ptr(c) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(c)));
            e.0 += 1;
            // không đi vào c.env (biên)
        }
        Value::Vm(c) => {
            let p = Rc::as_ptr(c) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(c)));
            e.0 += 1;
            for it in c.captured.iter() {
                dem_container(it, seen);
            }
        }
        Value::Chan(_) => {
            // biên tracked node
        }
        Value::List(xs) | Value::Set(xs) => {
            let p = Rc::as_ptr(xs) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(xs)));
            e.0 += 1;
            for it in xs.iter() {
                dem_container(it, seen);
            }
        }
        Value::Map(m) => {
            let p = Rc::as_ptr(m) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(m)));
            e.0 += 1;
            for (k, vv) in m.iter() {
                dem_container(k, seen);
                dem_container(vv, seen);
            }
        }
        Value::Record(r) => {
            let p = Rc::as_ptr(r) as usize;
            let e = seen.entry(p).or_insert((0, Rc::strong_count(r)));
            e.0 += 1;
            for (_, vv) in &r.fields {
                dem_container(vv, seen);
            }
        }
        Value::Enum(e) => {
            let p = Rc::as_ptr(e) as usize;
            let en = seen.entry(p).or_insert((0, Rc::strong_count(e)));
            en.0 += 1;
            for vv in e.args.iter() {
                dem_container(vv, seen);
            }
        }
        Value::Dyn(d) => {
            let p = Rc::as_ptr(d) as usize;
            let en = seen.entry(p).or_insert((0, Rc::strong_count(d)));
            en.0 += 1;
            dem_container(&d.inner, seen);
        }
        Value::Stream(s) => {
            let p = Rc::as_ptr(s) as usize;
            let en = seen.entry(p).or_insert((0, Rc::strong_count(s)));
            en.0 += 1;
            if let Ok(st) = s.try_borrow() {
                match &st.src {
                    super::stream::StreamSrc::List { items, .. }
                    | super::stream::StreamSrc::Set { items, .. } => {
                        // B3: items là Rc<Vec<Value>> riêng — phải đếm như container (giống Value::List).
                        let ip = Rc::as_ptr(items) as usize;
                        let ien = seen.entry(ip).or_insert((0, Rc::strong_count(items)));
                        ien.0 += 1;
                        for it in items.iter() {
                            dem_container(it, seen);
                        }
                    }
                    super::stream::StreamSrc::Range { .. } => {}
                }
                for op in &st.ops {
                    match op {
                        super::stream::StreamOp::Map(f) | super::stream::StreamOp::Filter(f) => {
                            dem_container(f, seen)
                        }
                        super::stream::StreamOp::Take { .. }
                        | super::stream::StreamOp::Skip { .. } => {}
                    }
                }
            }
        }
        _ => {}
    }
}

/// Pha 1B: duyệt từ giá trị, phát hiện cạnh tới nút live.
/// - Mọi cạnh tới dst trong live được ghi vào `edges[u]` (dedup cho BFS).
/// - Trừ `ext_rc[dst]` cho MỌI cạnh trùng khi `may_subtract == true`.
/// - `may_subtract` chỉ true khi toàn bộ đường đi từ nút live tới biên là nội bộ,
///   và container trung gian nội bộ (nếu có) mới được "tiêu thụ" lần đầu toàn cục.
#[allow(clippy::too_many_arguments)]
fn visit_edges(
    u: usize,
    v: &Value,
    live: &HashMap<usize, StrongNode>,
    ext_rc: &mut HashMap<usize, usize>,
    edges: &mut HashMap<usize, Vec<usize>>,
    edges_seen: &mut HashSet<usize>,
    container_refs: &HashMap<usize, (usize, usize)>,
    visited_containers: &mut HashSet<usize>,
    may_subtract: bool,
) {
    match v {
        Value::Fn(c) => {
            let cp = Rc::as_ptr(c) as usize;
            let (seen_n, strong_n) = container_refs
                .get(&cp)
                .copied()
                .unwrap_or((0, Rc::strong_count(c)));
            let internal = seen_n == strong_n;
            let first = visited_containers.insert(cp);
            let child_sub = may_subtract && internal && first;
            let dst = Rc::as_ptr(&c.env) as usize;
            if live.contains_key(&dst) {
                if edges_seen.insert(dst) {
                    edges.entry(u).or_default().push(dst);
                }
                if child_sub {
                    if let Some(x) = ext_rc.get_mut(&dst) {
                        *x = x.saturating_sub(1);
                    }
                }
            }
        }
        Value::Vm(c) => {
            let cp = Rc::as_ptr(c) as usize;
            let (seen_n, strong_n) = container_refs
                .get(&cp)
                .copied()
                .unwrap_or((0, Rc::strong_count(c)));
            let internal = seen_n == strong_n;
            let first = visited_containers.insert(cp);
            let child_sub = may_subtract && internal && first;
            for it in c.captured.iter() {
                visit_edges(
                    u,
                    it,
                    live,
                    ext_rc,
                    edges,
                    edges_seen,
                    container_refs,
                    visited_containers,
                    child_sub,
                );
            }
        }
        Value::Chan(c) => {
            let dst = Rc::as_ptr(c) as usize;
            if live.contains_key(&dst) {
                if edges_seen.insert(dst) {
                    edges.entry(u).or_default().push(dst);
                }
                if may_subtract {
                    if let Some(x) = ext_rc.get_mut(&dst) {
                        *x = x.saturating_sub(1);
                    }
                }
            }
        }
        Value::List(xs) | Value::Set(xs) => {
            let cp = Rc::as_ptr(xs) as usize;
            let (seen_n, strong_n) = container_refs
                .get(&cp)
                .copied()
                .unwrap_or((0, Rc::strong_count(xs)));
            let internal = seen_n == strong_n;
            let first = visited_containers.insert(cp);
            let child_sub = may_subtract && internal && first;
            for it in xs.iter() {
                visit_edges(
                    u,
                    it,
                    live,
                    ext_rc,
                    edges,
                    edges_seen,
                    container_refs,
                    visited_containers,
                    child_sub,
                );
            }
        }
        Value::Map(m) => {
            let cp = Rc::as_ptr(m) as usize;
            let (seen_n, strong_n) = container_refs
                .get(&cp)
                .copied()
                .unwrap_or((0, Rc::strong_count(m)));
            let internal = seen_n == strong_n;
            let first = visited_containers.insert(cp);
            let child_sub = may_subtract && internal && first;
            for (k, vv) in m.iter() {
                visit_edges(
                    u,
                    k,
                    live,
                    ext_rc,
                    edges,
                    edges_seen,
                    container_refs,
                    visited_containers,
                    child_sub,
                );
                visit_edges(
                    u,
                    vv,
                    live,
                    ext_rc,
                    edges,
                    edges_seen,
                    container_refs,
                    visited_containers,
                    child_sub,
                );
            }
        }
        Value::Record(r) => {
            let cp = Rc::as_ptr(r) as usize;
            let (seen_n, strong_n) = container_refs
                .get(&cp)
                .copied()
                .unwrap_or((0, Rc::strong_count(r)));
            let internal = seen_n == strong_n;
            let first = visited_containers.insert(cp);
            let child_sub = may_subtract && internal && first;
            for (_, vv) in &r.fields {
                visit_edges(
                    u,
                    vv,
                    live,
                    ext_rc,
                    edges,
                    edges_seen,
                    container_refs,
                    visited_containers,
                    child_sub,
                );
            }
        }
        Value::Enum(e) => {
            let cp = Rc::as_ptr(e) as usize;
            let (seen_n, strong_n) = container_refs
                .get(&cp)
                .copied()
                .unwrap_or((0, Rc::strong_count(e)));
            let internal = seen_n == strong_n;
            let first = visited_containers.insert(cp);
            let child_sub = may_subtract && internal && first;
            for vv in e.args.iter() {
                visit_edges(
                    u,
                    vv,
                    live,
                    ext_rc,
                    edges,
                    edges_seen,
                    container_refs,
                    visited_containers,
                    child_sub,
                );
            }
        }
        Value::Dyn(d) => {
            let cp = Rc::as_ptr(d) as usize;
            let (seen_n, strong_n) = container_refs
                .get(&cp)
                .copied()
                .unwrap_or((0, Rc::strong_count(d)));
            let internal = seen_n == strong_n;
            let first = visited_containers.insert(cp);
            let child_sub = may_subtract && internal && first;
            visit_edges(
                u,
                &d.inner,
                live,
                ext_rc,
                edges,
                edges_seen,
                container_refs,
                visited_containers,
                child_sub,
            );
        }
        Value::Stream(s) => {
            let cp = Rc::as_ptr(s) as usize;
            let (seen_n, strong_n) = container_refs
                .get(&cp)
                .copied()
                .unwrap_or((0, Rc::strong_count(s)));
            let internal = seen_n == strong_n;
            let first = visited_containers.insert(cp);
            let child_sub = may_subtract && internal && first;
            if let Ok(st) = s.try_borrow() {
                match &st.src {
                    super::stream::StreamSrc::List { items, .. }
                    | super::stream::StreamSrc::Set { items, .. } => {
                        // B3: items Rc<Vec<Value>> là container riêng; phải kiểm internal/first.
                        let ip = Rc::as_ptr(items) as usize;
                        let (seen_i, strong_i) = container_refs
                            .get(&ip)
                            .copied()
                            .unwrap_or((0, Rc::strong_count(items)));
                        let items_internal = seen_i == strong_i;
                        let items_first = visited_containers.insert(ip);
                        let item_sub = child_sub && items_internal && items_first;
                        for it in items.iter() {
                            visit_edges(
                                u,
                                it,
                                live,
                                ext_rc,
                                edges,
                                edges_seen,
                                container_refs,
                                visited_containers,
                                item_sub,
                            );
                        }
                    }
                    super::stream::StreamSrc::Range { .. } => {}
                }
                for op in &st.ops {
                    match op {
                        super::stream::StreamOp::Map(f) | super::stream::StreamOp::Filter(f) => {
                            visit_edges(
                                u,
                                f,
                                live,
                                ext_rc,
                                edges,
                                edges_seen,
                                container_refs,
                                visited_containers,
                                child_sub,
                            );
                        }
                        super::stream::StreamOp::Take { .. }
                        | super::stream::StreamOp::Skip { .. } => {}
                    }
                }
            }
        }
        _ => {}
    }
}

pub fn collect() -> GcStats {
    TRACKER.with(|t| {
        let mut tr = t.borrow_mut();
        tr.total_runs += 1;
        // prune dead + dedup
        let mut seen: HashSet<usize> = HashSet::new();
        let mut live: HashMap<usize, StrongNode> = HashMap::new();
        let mut kept: Vec<TrackedNode> = Vec::new();
        for n in tr.nodes.drain(..) {
            if n.strong_count() == 0 {
                continue;
            }
            let p = n.as_ptr();
            if !seen.insert(p) {
                // đã có bản theo dõi; bỏ qua bản trùng
                continue;
            }
            if let Some(s) = n.upgrade() {
                live.insert(p, s);
            }
            kept.push(n);
        }
        tr.nodes = kept;
        let scanned = live.len();
        if scanned == 0 {
            tr.threshold = DEFAULT_THRESHOLD;
            return GcStats {
                scanned,
                collected: 0,
                live_after: 0,
            };
        }

        // ext_rc = strong_count - 1 (the temp strong ref in live)
        let mut ext_rc: HashMap<usize, usize> = HashMap::new();
        for (p, n) in &live {
            let sc = match n {
                StrongNode::Env(rc) => Rc::strong_count(rc),
                StrongNode::Chan(rc) => Rc::strong_count(rc),
            };
            ext_rc.insert(*p, sc.saturating_sub(1));
        }

        // Pha 1A: đếm container Rc trung gian (không clone Value)
        let mut container_refs: HashMap<usize, (usize, usize)> = HashMap::new();
        let mut borrow_blocked: HashSet<usize> = HashSet::new();
        for (p, n) in &live {
            let ok = with_node_values(n, |v| dem_container(v, &mut container_refs));
            if !ok {
                // đang bị borrow trên stack Rust: coi là gốc sống bảo thủ
                borrow_blocked.insert(*p);
                if let Some(x) = ext_rc.get_mut(p) {
                    *x += 1;
                }
            }
        }

        // Pha 1B: dựng cạnh và trừ ext_rc có điều kiện
        let mut edges: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut visited_containers: HashSet<usize> = HashSet::new();
        for (p, n) in &live {
            if borrow_blocked.contains(p) {
                continue;
            }
            let mut edges_seen: HashSet<usize> = HashSet::new();
            edges.entry(*p).or_default();
            let _ = with_node_values(n, |v| {
                visit_edges(
                    *p,
                    v,
                    &live,
                    &mut ext_rc,
                    &mut edges,
                    &mut edges_seen,
                    &container_refs,
                    &mut visited_containers,
                    true,
                );
            });
        }

        // mark reachable from roots (ext_rc > 0)
        let mut reachable: HashSet<usize> = HashSet::new();
        let mut q: VecDeque<usize> = VecDeque::new();
        for (p, rcx) in &ext_rc {
            if *rcx > 0 {
                reachable.insert(*p);
                q.push_back(*p);
            }
        }
        // borrow_blocked cũng là gốc
        for p in &borrow_blocked {
            if reachable.insert(*p) {
                q.push_back(*p);
            }
        }
        while let Some(u) = q.pop_front() {
            if let Some(es) = edges.get(&u) {
                for &v in es {
                    if reachable.insert(v) {
                        q.push_back(v);
                    }
                }
            }
        }

        // sweep unreachable
        let mut collected = 0usize;
        for (p, n) in &live {
            if reachable.contains(p) {
                continue;
            }
            match n {
                StrongNode::Env(rc) => {
                    if let Ok(mut m) = rc.try_borrow_mut() {
                        m.clear();
                    }
                }
                StrongNode::Chan(rc) => {
                    if let Ok(mut c) = rc.try_borrow_mut() {
                        c.buf.clear();
                        c.send_waiters.clear();
                        c.recv_waiters.clear();
                        c.recv_values.clear();
                        c.shared = None;
                    }
                }
            }
            collected += 1;
        }
        // drop strong refs
        drop(live);

        tr.nodes.retain(|n| n.strong_count() > 0);
        let live_after = tr.nodes.len();
        tr.total_collected += collected;
        tr.threshold = (live_after.saturating_mul(2)).max(DEFAULT_THRESHOLD);
        GcStats {
            scanned,
            collected,
            live_after,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Closure, Value};
    use vis_hir::hir::HBody;

    fn mk_env() -> Env {
        Rc::new(RefCell::new(HashMap::new()))
    }

    fn mk_closure(env: Env) -> Value {
        let c = Closure {
            name: "cl".into(),
            params: Vec::new(),
            param_depths: Vec::new(),
            body: HBody::Stmts(vec![]),
            env,
            ret_depth: 0,
            frame_body: std::cell::OnceCell::new(),
        };
        Value::Fn(Rc::new(c))
    }

    #[test]
    fn collect_cycle_env_closure() {
        reset_for_test();
        let a = mk_env();
        let b = mk_env();
        let ca = mk_closure(Rc::clone(&b));
        let cb = mk_closure(Rc::clone(&a));
        a.borrow_mut().insert(1, ca);
        b.borrow_mut().insert(2, cb);
        track_env(&a);
        track_env(&b);
        drop(a);
        drop(b);
        let st = collect();
        assert_eq!(st.live_after, 0);
        assert!(st.collected >= 2);
    }

    #[test]
    fn stress_10k_env_cycles_live_after_zero() {
        reset_for_test();
        for i in 0..10_000u32 {
            let a = mk_env();
            let b = mk_env();
            let ca = mk_closure(Rc::clone(&b));
            let cb = mk_closure(Rc::clone(&a));
            a.borrow_mut().insert(i, ca);
            b.borrow_mut().insert(i + 1, cb);
            track_env(&a);
            track_env(&b);
            // drop both -> cycle rác
        }
        let st = collect();
        assert_eq!(st.live_after, 0, "live_after phải 0, got {:?}", st);
    }

    #[test]
    fn stress_10k_chan_cycles_live_after_zero() {
        reset_for_test();
        for i in 0..10_000u32 {
            let c1 = Rc::new(RefCell::new(Chan {
                id: i,
                cap: 1,
                buf: std::collections::VecDeque::new(),
                closed: false,
                shared: None,
                send_waiters: std::collections::VecDeque::new(),
                recv_waiters: std::collections::VecDeque::new(),
                recv_values: HashMap::new(),
            }));
            let c2 = Rc::new(RefCell::new(Chan {
                id: i + 10_000_000,
                cap: 1,
                buf: std::collections::VecDeque::new(),
                closed: false,
                shared: None,
                send_waiters: std::collections::VecDeque::new(),
                recv_waiters: std::collections::VecDeque::new(),
                recv_values: HashMap::new(),
            }));
            c1.borrow_mut().buf.push_back(Value::Chan(Rc::clone(&c2)));
            c2.borrow_mut().buf.push_back(Value::Chan(Rc::clone(&c1)));
            track_chan(&c1);
            track_chan(&c2);
            drop(c1);
            drop(c2);
        }
        let st = collect();
        assert_eq!(st.live_after, 0, "live_after phải 0, got {:?}", st);
    }

    #[test]
    fn soundness_closure_chia_se_khong_bi_xoa_nham() {
        reset_for_test();
        // cl sống bên ngoài, env_cl của cl phải còn nguyên.
        let env_cl = mk_env();
        env_cl.borrow_mut().insert(99, Value::Int(42));
        let cl = mk_closure(Rc::clone(&env_cl));
        // Env A: chu trình chết + giữ clone của cl (shared)
        let a = mk_env();
        let self_cl = mk_closure(Rc::clone(&a)); // tạo chu trình A -> closure -> A
        a.borrow_mut().insert(1, self_cl);
        a.borrow_mut().insert(2, cl.clone()); // clone cl còn sống ngoài
        track_env(&a);
        track_env(&env_cl);
        drop(a); // A chết (chỉ còn chu trình), nhưng cl còn sống ngoài
        drop(env_cl); // bắt buộc: chỉ còn cl giữ env_cl
        let _ = collect();
        // cl.env (env_cl) vẫn phải đọc được
        match &cl {
            Value::Fn(c) => {
                let got = c.env.borrow().get(&99).cloned();
                match got {
                    Some(Value::Int(42)) => {}
                    other => panic!("env của closure chia sẻ bị xoá nhầm: {:?}", other),
                }
            }
            _ => panic!("không phải closure"),
        }
        drop(cl);
        collect();
    }

    #[test]
    fn soundness_list_chan_chia_se_khong_bi_xoa_nham() {
        reset_for_test();
        let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
            id: 7,
            cap: 1,
            buf: std::collections::VecDeque::new(),
            closed: false,
            shared: None,
            send_waiters: std::collections::VecDeque::new(),
            recv_waiters: std::collections::VecDeque::new(),
            recv_values: HashMap::new(),
        }));
        c.borrow_mut().buf.push_back(Value::Int(123));
        let list = Value::list(vec![Value::Chan(Rc::clone(&c))]);
        // Env A chết giữ clone của list (list còn sống ngoài)
        let a = mk_env();
        let self_cl = mk_closure(Rc::clone(&a));
        a.borrow_mut().insert(1, self_cl);
        a.borrow_mut().insert(2, list.clone());
        track_env(&a);
        track_chan(&c);
        drop(a);
        drop(c); // bắt buộc: chỉ còn list giữ c
        let _ = collect();
        // đọc qua list (không giữ c cục bộ)
        match &list {
            Value::List(xs) => match xs.first() {
                Some(Value::Chan(ch)) => {
                    assert_eq!(ch.borrow().buf.len(), 1, "buf của chan chia sẻ bị xoá nhầm");
                    match ch.borrow().buf.front().cloned() {
                        Some(Value::Int(123)) => {}
                        other => panic!("buf giá trị sai: {:?}", other),
                    }
                }
                other => panic!("shape sai: {:?}", other),
            },
            _ => panic!("không phải list"),
        }
        drop(list);
        collect();
    }

    #[test]
    fn soundness_enum_chan_chia_se_khong_bi_xoa_nham() {
        reset_for_test();
        let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
            id: 11,
            cap: 1,
            buf: std::collections::VecDeque::new(),
            closed: false,
            shared: None,
            send_waiters: std::collections::VecDeque::new(),
            recv_waiters: std::collections::VecDeque::new(),
            recv_values: HashMap::new(),
        }));
        c.borrow_mut().buf.push_back(Value::Int(77));
        let some_v = Value::some(Value::Chan(Rc::clone(&c)));
        // Env A chết giữ clone của some_v (some_v còn sống ngoài)
        let a = mk_env();
        let self_cl = mk_closure(Rc::clone(&a));
        a.borrow_mut().insert(1, self_cl);
        a.borrow_mut().insert(2, some_v.clone());
        track_env(&a);
        track_chan(&c);
        drop(a);
        drop(c); // bắt buộc: chỉ còn some_v giữ c
        let _ = collect();
        // c.buf không được bị xoá
        match &some_v {
            Value::Enum(e) => {
                let inner = e.args.first().cloned();
                match inner {
                    Some(Value::Chan(ch)) => {
                        assert_eq!(
                            ch.borrow().buf.len(),
                            1,
                            "buf của chan trong enum chia sẻ bị xoá nhầm"
                        );
                    }
                    other => panic!("shape sai: {:?}", other),
                }
            }
            _ => panic!("không phải enum"),
        }
        drop(some_v);
        collect();
    }

    #[test]
    fn cycle_qua_enum_noi_bo_duoc_thu() {
        reset_for_test();
        // Enum(Some(chan)) nằm trong chu trình env; không còn tham chiếu ngoài => phải thu được.
        let a = mk_env();
        let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
            id: 99,
            cap: 1,
            buf: std::collections::VecDeque::new(),
            closed: false,
            shared: None,
            send_waiters: std::collections::VecDeque::new(),
            recv_waiters: std::collections::VecDeque::new(),
            recv_values: HashMap::new(),
        }));
        let e = Value::some(Value::Chan(Rc::clone(&c)));
        let self_cl = mk_closure(Rc::clone(&a));
        a.borrow_mut().insert(1, self_cl);
        a.borrow_mut().insert(2, e);
        track_env(&a);
        track_chan(&c);
        drop(a);
        drop(c);
        let st = collect();
        assert_eq!(st.live_after, 0, "chu trình qua Enum phải được thu: {st:?}");
    }

    #[test]
    fn soundness_stream_chia_se_list_chan_khong_bi_xoa_nham() {
        reset_for_test();
        // xs (list Rc) còn sống ngoài; stream giữ xs và nằm trong chu trình chết.
        let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
            id: 77,
            cap: 1,
            buf: std::collections::VecDeque::from([Value::Int(42)]),
            closed: false,
            shared: None,
            send_waiters: std::collections::VecDeque::new(),
            recv_waiters: std::collections::VecDeque::new(),
            recv_values: HashMap::new(),
        }));
        let xs: Rc<Vec<Value>> = Rc::new(vec![Value::Chan(Rc::clone(&c))]);
        let st = Value::Stream(Rc::new(RefCell::new(super::super::VisStream {
            src: super::super::stream::StreamSrc::List {
                items: Rc::clone(&xs),
                idx: 0,
            },
            ops: Vec::new(),
            done: false,
        })));
        let a = mk_env();
        let self_cl = mk_closure(Rc::clone(&a));
        a.borrow_mut().insert(1, self_cl);
        a.borrow_mut().insert(2, st);
        track_env(&a);
        track_chan(&c);
        drop(a);
        drop(c); // chỉ xs (ngoài) giữ chan
        let _ = collect();
        // xs còn sống => phần tử chan phải còn nguyên.
        match &xs[0] {
            Value::Chan(ch) => {
                let got = ch.borrow().buf.front().cloned();
                match got {
                    Some(Value::Int(42)) => {}
                    other => panic!("chan trong list chia sẻ bị xoá nhầm: {other:?}"),
                }
            }
            other => panic!("phần tử list bị hỏng: {other:?}"),
        }
    }

    #[test]
    fn cycle_qua_stream_map_closure_duoc_thu() {
        reset_for_test();
        // env -> stream([1]).map(closure_to_env) tạo chu trình qua op closure.
        let a = mk_env();
        let cl = mk_closure(Rc::clone(&a));
        let st = Value::Stream(Rc::new(RefCell::new(super::super::VisStream {
            src: super::super::stream::StreamSrc::List {
                items: Rc::new(vec![Value::Int(1)]),
                idx: 0,
            },
            ops: vec![super::super::stream::StreamOp::Map(cl)],
            done: false,
        })));
        a.borrow_mut().insert(1, st);
        track_env(&a);
        drop(a);
        let stt = collect();
        assert_eq!(
            stt.live_after, 0,
            "chu trình qua stream.map(closure) phải được thu: {stt:?}"
        );
    }

    #[test]
    fn cycle_mot_env_hai_bien_cung_chan_ve_env() {
        reset_for_test();
        let a = mk_env();
        let ch = Rc::new(RefCell::new(crate::value::runtime::Chan {
            id: 9,
            cap: 1,
            buf: std::collections::VecDeque::new(),
            closed: false,
            shared: None,
            send_waiters: std::collections::VecDeque::new(),
            recv_waiters: std::collections::VecDeque::new(),
            recv_values: HashMap::new(),
        }));
        // chan trỏ ngược về env qua closure
        let cl = mk_closure(Rc::clone(&a));
        ch.borrow_mut().buf.push_back(cl);
        // env giữ 2 biến cùng trỏ tới 1 chan
        a.borrow_mut().insert(1, Value::Chan(Rc::clone(&ch)));
        a.borrow_mut().insert(2, Value::Chan(Rc::clone(&ch)));
        track_env(&a);
        track_chan(&ch);
        drop(a);
        drop(ch);
        let st = collect();
        assert_eq!(
            st.live_after, 0,
            "chu trình 1 env + 2 ref tới 1 chan phải thu được: {:?}",
            st
        );
    }

    #[test]
    fn cycle_qua_dyn_duoc_thu() {
        reset_for_test();
        let a = mk_env();
        let cl = mk_closure(Rc::clone(&a));
        // env -> Dyn(closure -> env) tạo chu trình qua Value::Dyn
        let d = Rc::new(crate::value::VisDyn {
            trait_name: "Show".into(),
            inner: cl,
        });
        a.borrow_mut().insert(1, Value::Dyn(d));
        track_env(&a);
        drop(a);
        let st = collect();
        assert_eq!(
            st.live_after, 0,
            "chu trình qua Dyn phải thu được: {:?}",
            st
        );
    }

    #[test]
    fn soundness_dyn_chia_se_khong_bi_xoa_nham() {
        reset_for_test();
        let c = Rc::new(RefCell::new(crate::value::runtime::Chan {
            id: 99,
            cap: 2,
            buf: std::collections::VecDeque::new(),
            closed: false,
            shared: None,
            send_waiters: std::collections::VecDeque::new(),
            recv_waiters: std::collections::VecDeque::new(),
            recv_values: HashMap::new(),
        }));
        c.borrow_mut().buf.push_back(Value::Int(123));
        let d = Rc::new(crate::value::VisDyn {
            trait_name: "Show".into(),
            inner: Value::Chan(Rc::clone(&c)),
        });
        // Env A chết giữ clone của d (d còn sống ngoài, d giữ chan).
        let a = mk_env();
        let self_cl = mk_closure(Rc::clone(&a));
        a.borrow_mut().insert(1, self_cl);
        a.borrow_mut().insert(2, Value::Dyn(Rc::clone(&d)));
        track_env(&a);
        track_chan(&c);
        drop(a);
        drop(c); // chỉ còn d (ngoài) giữ chan
        let _st = collect();
        // env tạm đã bị thu, nhưng chan vẫn sống vì d (ngoài) còn giữ.
        match &d.inner {
            Value::Chan(ch) => {
                assert_eq!(
                    ch.borrow().buf.len(),
                    1,
                    "buf của chan trong Dyn bị xoá nhầm"
                );
                match ch.borrow().buf.front().cloned() {
                    Some(Value::Int(123)) => {}
                    other => panic!("buf giá trị sai: {:?}", other),
                }
            }
            _ => panic!("Dyn.inner phải là Chan"),
        }
    }
}
