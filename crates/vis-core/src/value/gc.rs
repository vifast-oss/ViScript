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

/// **ST-966 Pha 1A** — đóng góp cây-con của một container: `(ptr, số_lần, strong_count)`.
/// Chỉ chứa số, không giữ `Rc<Value>` nào sống; cache sống trọn một lượt `collect()`.
/// Giới hạn kích thước mỗi summary để chuỗi lồng không chia sẻ không nổ O(N²) bộ nhớ.
const DEM_CACHE_TOI_DA: usize = 128;
type CayConGop = Rc<Vec<(usize, usize, usize)>>;
type DemCache = HashMap<usize, CayConGop>;

fn gop_vao(m: &mut HashMap<usize, (usize, usize)>, con: &[(usize, usize, usize)]) -> bool {
    for &(p, c, sc) in con {
        let e = m.entry(p).or_insert((0, sc));
        e.0 += c;
        if m.len() > DEM_CACHE_TOI_DA {
            return false;
        }
    }
    true
}

fn gop_con(m: &mut HashMap<usize, (usize, usize)>, con: Option<CayConGop>) -> bool {
    match con {
        Some(g) => gop_vao(m, &g),
        None => false,
    }
}

/// Dựng/tra cache cho một container nội bộ: seed chính nó rồi gộp cây con qua `con`.
/// `None` = summary vượt trần; caller quay về đường duyệt cũ O(kích thước cây con).
fn cay_moi(
    key: usize,
    sc: usize,
    cache: &mut DemCache,
    con: impl FnOnce(&mut HashMap<usize, (usize, usize)>, &mut DemCache) -> bool,
) -> Option<CayConGop> {
    if let Some(hit) = cache.get(&key) {
        return Some(Rc::clone(hit));
    }
    let mut m: HashMap<usize, (usize, usize)> = HashMap::new();
    m.insert(key, (1, sc));
    if !con(&mut m, cache) || m.len() > DEM_CACHE_TOI_DA {
        return None;
    }
    let gop = Rc::new(m.into_iter().map(|(p, (c, sc))| (p, c, sc)).collect());
    cache.insert(key, Rc::clone(&gop));
    Some(gop)
}

fn dem_cay_con(v: &Value, cache: &mut DemCache) -> Option<CayConGop> {
    match v {
        Value::Fn(c) => {
            // không đi vào c.env (biên)
            let p = Rc::as_ptr(c) as usize;
            if let Some(hit) = cache.get(&p) {
                return Some(Rc::clone(hit));
            }
            let gop = Rc::new(vec![(p, 1, Rc::strong_count(c))]);
            cache.insert(p, Rc::clone(&gop));
            Some(gop)
        }
        Value::Vm(c) => {
            let p = Rc::as_ptr(c) as usize;
            let sc = Rc::strong_count(c);
            cay_moi(p, sc, cache, |m, cache| {
                for it in c.captured.iter() {
                    if !gop_con(m, dem_cay_con(it, cache)) {
                        return false;
                    }
                }
                true
            })
        }
        Value::Chan(_) => Some(Rc::new(Vec::new())),
        Value::List(xs) => {
            let p = Rc::as_ptr(xs) as usize;
            let sc = Rc::strong_count(xs);
            cay_moi(p, sc, cache, |m, cache| {
                for it in xs.iter() {
                    if !gop_con(m, dem_cay_con(it, cache)) {
                        return false;
                    }
                }
                true
            })
        }
        Value::Set(xs) => {
            let p = Rc::as_ptr(xs) as usize;
            let sc = Rc::strong_count(xs);
            cay_moi(p, sc, cache, |m, cache| {
                for it in xs.iter() {
                    if !gop_con(m, dem_cay_con(it, cache)) {
                        return false;
                    }
                }
                true
            })
        }
        Value::Map(mp) => {
            let p = Rc::as_ptr(mp) as usize;
            let sc = Rc::strong_count(mp);
            cay_moi(p, sc, cache, |m, cache| {
                for (k, vv) in mp.iter() {
                    if !gop_con(m, dem_cay_con(k, cache)) || !gop_con(m, dem_cay_con(vv, cache)) {
                        return false;
                    }
                }
                true
            })
        }
        Value::Record(r) => {
            let p = Rc::as_ptr(r) as usize;
            let sc = Rc::strong_count(r);
            cay_moi(p, sc, cache, |m, cache| {
                for (_, vv) in &r.fields {
                    if !gop_con(m, dem_cay_con(vv, cache)) {
                        return false;
                    }
                }
                true
            })
        }
        Value::Enum(e) => {
            let p = Rc::as_ptr(e) as usize;
            let sc = Rc::strong_count(e);
            cay_moi(p, sc, cache, |m, cache| {
                for vv in e.args.iter() {
                    if !gop_con(m, dem_cay_con(vv, cache)) {
                        return false;
                    }
                }
                true
            })
        }
        Value::Stream(s) => {
            // Stream KHÔNG vào cache của chính nó (kết quả phụ thuộc try_borrow theo ngữ cảnh).
            let p = Rc::as_ptr(s) as usize;
            let mut m: HashMap<usize, (usize, usize)> = HashMap::new();
            m.insert(p, (1, Rc::strong_count(s)));
            if let Ok(st) = s.try_borrow() {
                match &st.src {
                    super::stream::StreamSrc::List { items, .. } => {
                        let ip = Rc::as_ptr(items) as usize;
                        let isc = Rc::strong_count(items);
                        let gop = cay_moi(ip, isc, cache, |m2, cache| {
                            for it in items.iter() {
                                if !gop_con(m2, dem_cay_con(it, cache)) {
                                    return false;
                                }
                            }
                            true
                        });
                        if !gop_con(&mut m, gop) {
                            return None;
                        }
                    }
                    super::stream::StreamSrc::Set { items, .. } => {
                        let ip = Rc::as_ptr(items) as usize;
                        let isc = Rc::strong_count(items);
                        let gop = cay_moi(ip, isc, cache, |m2, cache| {
                            for it in items.iter() {
                                if !gop_con(m2, dem_cay_con(it, cache)) {
                                    return false;
                                }
                            }
                            true
                        });
                        if !gop_con(&mut m, gop) {
                            return None;
                        }
                    }
                    super::stream::StreamSrc::Range { .. } => {}
                    super::stream::StreamSrc::Lines { .. }
                    | super::stream::StreamSrc::JsonLines { .. }
                    | super::stream::StreamSrc::CsvRows { .. } => {}
                }
                for op in &st.ops {
                    match op {
                        super::stream::StreamOp::Map(f)
                        | super::stream::StreamOp::FilterMap(f)
                        | super::stream::StreamOp::Filter(f) => {
                            if !gop_con(&mut m, dem_cay_con(f, cache)) {
                                return None;
                            }
                        }
                        super::stream::StreamOp::Take { .. }
                        | super::stream::StreamOp::Skip { .. } => {}
                    }
                }
            }
            Some(Rc::new(
                m.into_iter().map(|(p, (c, sc))| (p, c, sc)).collect(),
            ))
        }
        _ => Some(Rc::new(Vec::new())),
    }
}

fn dem_them(seen: &mut HashMap<usize, (usize, usize)>, p: usize, sc: usize) {
    let e = seen.entry(p).or_insert((0, sc));
    e.0 += 1;
}

/// Đường duyệt cũ (không cache) — fallback khi summary vượt `DEM_CACHE_TOI_DA`.
fn dem_khong_cache(v: &Value, seen: &mut HashMap<usize, (usize, usize)>) {
    match v {
        Value::Fn(c) => dem_them(seen, Rc::as_ptr(c) as usize, Rc::strong_count(c)),
        Value::Vm(c) => {
            dem_them(seen, Rc::as_ptr(c) as usize, Rc::strong_count(c));
            for it in c.captured.iter() {
                dem_khong_cache(it, seen);
            }
        }
        Value::Chan(_) => {}
        Value::List(xs) => {
            dem_them(seen, Rc::as_ptr(xs) as usize, Rc::strong_count(xs));
            for it in xs.iter() {
                dem_khong_cache(it, seen);
            }
        }
        Value::Set(xs) => {
            dem_them(seen, Rc::as_ptr(xs) as usize, Rc::strong_count(xs));
            for it in xs.iter() {
                dem_khong_cache(it, seen);
            }
        }
        Value::Map(m) => {
            dem_them(seen, Rc::as_ptr(m) as usize, Rc::strong_count(m));
            for (k, vv) in m.iter() {
                dem_khong_cache(k, seen);
                dem_khong_cache(vv, seen);
            }
        }
        Value::Record(r) => {
            dem_them(seen, Rc::as_ptr(r) as usize, Rc::strong_count(r));
            for (_, vv) in &r.fields {
                dem_khong_cache(vv, seen);
            }
        }
        Value::Enum(e) => {
            dem_them(seen, Rc::as_ptr(e) as usize, Rc::strong_count(e));
            for vv in e.args.iter() {
                dem_khong_cache(vv, seen);
            }
        }
        Value::Stream(s) => {
            dem_them(seen, Rc::as_ptr(s) as usize, Rc::strong_count(s));
            if let Ok(st) = s.try_borrow() {
                match &st.src {
                    super::stream::StreamSrc::List { items, .. } => {
                        dem_them(seen, Rc::as_ptr(items) as usize, Rc::strong_count(items));
                        for it in items.iter() {
                            dem_khong_cache(it, seen);
                        }
                    }
                    super::stream::StreamSrc::Set { items, .. } => {
                        dem_them(seen, Rc::as_ptr(items) as usize, Rc::strong_count(items));
                        for it in items.iter() {
                            dem_khong_cache(it, seen);
                        }
                    }
                    _ => {}
                }
                for op in &st.ops {
                    match op {
                        super::stream::StreamOp::Map(f)
                        | super::stream::StreamOp::FilterMap(f)
                        | super::stream::StreamOp::Filter(f) => dem_khong_cache(f, seen),
                        _ => {}
                    }
                }
            }
        }
        _ => {}
    }
}

/// Pha 1A: đếm số lần container Rc trung gian được nhìn thấy từ các nút live.
/// Dừng tại biên `Value::Chan` và `Closure.env` (nút được theo dõi riêng).
fn dem_container(v: &Value, seen: &mut HashMap<usize, (usize, usize)>, cache: &mut DemCache) {
    match dem_cay_con(v, cache) {
        Some(g) => {
            for &(p, c, sc) in g.iter() {
                let e = seen.entry(p).or_insert((0, sc));
                e.0 += c;
            }
        }
        None => dem_khong_cache(v, seen),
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
    da_bung_theo_goc: &mut HashSet<usize>,
    may_subtract: bool,
) {
    match v {
        Value::Fn(c) => {
            let cp = Rc::as_ptr(c) as usize;
            if !da_bung_theo_goc.insert(cp) {
                return;
            }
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
            if !da_bung_theo_goc.insert(cp) {
                return;
            }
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
                    da_bung_theo_goc,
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
        Value::List(xs) => {
            let cp = Rc::as_ptr(xs) as usize;
            if !da_bung_theo_goc.insert(cp) {
                return;
            }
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
                    da_bung_theo_goc,
                    child_sub,
                );
            }
        }
        Value::Set(xs) => {
            let cp = Rc::as_ptr(xs) as usize;
            if !da_bung_theo_goc.insert(cp) {
                return;
            }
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
                    da_bung_theo_goc,
                    child_sub,
                );
            }
        }
        Value::Map(m) => {
            let cp = Rc::as_ptr(m) as usize;
            if !da_bung_theo_goc.insert(cp) {
                return;
            }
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
                    da_bung_theo_goc,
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
                    da_bung_theo_goc,
                    child_sub,
                );
            }
        }
        Value::Record(r) => {
            let cp = Rc::as_ptr(r) as usize;
            if !da_bung_theo_goc.insert(cp) {
                return;
            }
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
                    da_bung_theo_goc,
                    child_sub,
                );
            }
        }
        Value::Enum(e) => {
            let cp = Rc::as_ptr(e) as usize;
            if !da_bung_theo_goc.insert(cp) {
                return;
            }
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
                    da_bung_theo_goc,
                    child_sub,
                );
            }
        }
        Value::Stream(s) => {
            let cp = Rc::as_ptr(s) as usize;
            if !da_bung_theo_goc.insert(cp) {
                return;
            }
            let (seen_n, strong_n) = container_refs
                .get(&cp)
                .copied()
                .unwrap_or((0, Rc::strong_count(s)));
            let internal = seen_n == strong_n;
            let first = visited_containers.insert(cp);
            let child_sub = may_subtract && internal && first;
            if let Ok(st) = s.try_borrow() {
                match &st.src {
                    super::stream::StreamSrc::List { items, .. } => {
                        // B3: items Rc<Vec<Value>> là container riêng; phải kiểm internal/first.
                        let ip = Rc::as_ptr(items) as usize;
                        if da_bung_theo_goc.insert(ip) {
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
                                    da_bung_theo_goc,
                                    item_sub,
                                );
                            }
                        }
                    }
                    super::stream::StreamSrc::Set { items, .. } => {
                        let ip = Rc::as_ptr(items) as usize;
                        if da_bung_theo_goc.insert(ip) {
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
                                    da_bung_theo_goc,
                                    item_sub,
                                );
                            }
                        }
                    }
                    super::stream::StreamSrc::Range { .. } => {}
                    super::stream::StreamSrc::Lines { .. }
                    | super::stream::StreamSrc::JsonLines { .. }
                    | super::stream::StreamSrc::CsvRows { .. } => {}
                }
                for op in &st.ops {
                    match op {
                        super::stream::StreamOp::Map(f)
                        | super::stream::StreamOp::FilterMap(f)
                        | super::stream::StreamOp::Filter(f) => {
                            visit_edges(
                                u,
                                f,
                                live,
                                ext_rc,
                                edges,
                                edges_seen,
                                container_refs,
                                visited_containers,
                                da_bung_theo_goc,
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

        // Pha 1A: đếm container Rc trung gian (không clone Value), cache cục bộ cho một lượt
        let mut container_refs: HashMap<usize, (usize, usize)> = HashMap::new();
        let mut borrow_blocked: HashSet<usize> = HashSet::new();
        {
            let mut dem_cache: DemCache = HashMap::new();
            for (p, n) in &live {
                let ok =
                    with_node_values(n, |v| dem_container(v, &mut container_refs, &mut dem_cache));
                if !ok {
                    // đang bị borrow trên stack Rust: coi là gốc sống bảo thủ
                    borrow_blocked.insert(*p);
                    if let Some(x) = ext_rc.get_mut(p) {
                        *x += 1;
                    }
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
            let mut da_bung_theo_goc: HashSet<usize> = HashSet::new();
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
                    &mut da_bung_theo_goc,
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
#[path = "gc_tests.rs"]
mod tests;
