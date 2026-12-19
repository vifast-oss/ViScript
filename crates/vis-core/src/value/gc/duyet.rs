// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1425** — duyệt cạnh `Value` cho `CycleTracker` tách khỏi `value/gc.rs` (giữ R1-mềm).
use super::*;

/// **ST-1386** — duyệt `StreamSrc` + `ops` của `VisStream` (không tính node Rc của chính
/// stream; `Value::Stream` đã tính node trước, còn `chain/zip.other` là `Box` nội bộ).
#[allow(clippy::too_many_arguments)]
pub(super) fn visit_stream_no_node(
    u: usize,
    st: &crate::value::stream::VisStream,
    live: &HashMap<usize, StrongNode>,
    ext_rc: &mut HashMap<usize, usize>,
    edges: &mut HashMap<usize, Vec<usize>>,
    edges_seen: &mut HashSet<usize>,
    container_refs: &HashMap<usize, (usize, usize)>,
    visited_containers: &mut HashSet<usize>,
    da_bung_theo_goc: &mut HashSet<usize>,
    may_subtract: bool,
) {
    match &st.src {
        crate::value::stream::StreamSrc::List { items, .. } => {
            let ip = Rc::as_ptr(items) as usize;
            if da_bung_theo_goc.insert(ip) {
                let (seen_i, strong_i) = container_refs
                    .get(&ip)
                    .copied()
                    .unwrap_or((0, Rc::strong_count(items)));
                let items_internal = seen_i == strong_i;
                let items_first = visited_containers.insert(ip);
                let item_sub = may_subtract && items_internal && items_first;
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
        crate::value::stream::StreamSrc::Set { items, .. } => {
            let ip = Rc::as_ptr(items) as usize;
            if da_bung_theo_goc.insert(ip) {
                let (seen_i, strong_i) = container_refs
                    .get(&ip)
                    .copied()
                    .unwrap_or((0, Rc::strong_count(items)));
                let items_internal = seen_i == strong_i;
                let items_first = visited_containers.insert(ip);
                let item_sub = may_subtract && items_internal && items_first;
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
        crate::value::stream::StreamSrc::Range { .. }
        | crate::value::stream::StreamSrc::Lines { .. }
        | crate::value::stream::StreamSrc::JsonLines { .. }
        | crate::value::stream::StreamSrc::CsvRows { .. } => {}
    }
    for op in &st.ops {
        match op {
            crate::value::stream::StreamOp::Map(f)
            | crate::value::stream::StreamOp::FilterMap(f)
            | crate::value::stream::StreamOp::Filter(f)
            | crate::value::stream::StreamOp::TakeWhile { f, .. }
            | crate::value::stream::StreamOp::DropWhile { f, .. } => {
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
                    may_subtract,
                );
            }
            crate::value::stream::StreamOp::FlatMap { f, cur, inner, .. } => {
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
                    may_subtract,
                );
                if let Some(v) = inner {
                    visit_edges(
                        u,
                        v,
                        live,
                        ext_rc,
                        edges,
                        edges_seen,
                        container_refs,
                        visited_containers,
                        da_bung_theo_goc,
                        may_subtract,
                    );
                }
                let ip = Rc::as_ptr(cur) as usize;
                if da_bung_theo_goc.insert(ip) {
                    let (seen_i, strong_i) = container_refs
                        .get(&ip)
                        .copied()
                        .unwrap_or((0, Rc::strong_count(cur)));
                    let items_internal = seen_i == strong_i;
                    let items_first = visited_containers.insert(ip);
                    let item_sub = may_subtract && items_internal && items_first;
                    for it in cur.iter() {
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
            crate::value::stream::StreamOp::Chain { other, .. }
            | crate::value::stream::StreamOp::Zip { other, .. } => {
                visit_stream_no_node(
                    u,
                    other,
                    live,
                    ext_rc,
                    edges,
                    edges_seen,
                    container_refs,
                    visited_containers,
                    da_bung_theo_goc,
                    may_subtract,
                );
            }
            crate::value::stream::StreamOp::Take { .. }
            | crate::value::stream::StreamOp::Skip { .. }
            | crate::value::stream::StreamOp::Enumerate { .. } => {}
        }
    }
}

/// Pha 1B: duyệt từ giá trị, phát hiện cạnh tới nút live.
/// - Mọi cạnh tới dst trong live được ghi vào `edges[u]` (dedup cho BFS).
/// - Trừ `ext_rc[dst]` cho MỌI cạnh trùng khi `may_subtract == true`.
/// - `may_subtract` chỉ true khi toàn bộ đường đi từ nút live tới biên là nội bộ,
///   và container trung gian nội bộ (nếu có) mới được "tiêu thụ" lần đầu toàn cục.
#[allow(clippy::too_many_arguments)]
pub(super) fn visit_edges(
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
        Value::Ref(rc) => {
            // **ST-1425**: ô nhớ `ref` là nút được theo dõi riêng (như `Chan`); nếu chưa
            // theo dõi (hiếm) thì không trừ ext_rc (bảo thủ, không thu nhầm).
            let dst = Rc::as_ptr(rc) as usize;
            if live.contains_key(&dst) {
                if edges_seen.insert(dst) {
                    edges.entry(u).or_default().push(dst);
                }
                if may_subtract {
                    if let Some(x) = ext_rc.get_mut(&dst) {
                        *x = x.saturating_sub(1);
                    }
                }
            } else if let Ok(cell) = rc.try_borrow() {
                visit_edges(
                    u,
                    &cell,
                    live,
                    ext_rc,
                    edges,
                    edges_seen,
                    container_refs,
                    visited_containers,
                    da_bung_theo_goc,
                    false,
                );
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
                visit_stream_no_node(
                    u,
                    &st,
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
        _ => {}
    }
}
