// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-874 (VD-898)** — kéo một phần tử từ `StreamSrc` (kể cả nguồn lười dòng/CSV/NDJSON),
//! tách khỏi `method.rs` để giữ R1-mềm ≤ 1.000 dòng.

use vis_core::trap::R;
use vis_core::value::stream::{CsvStreamState, StreamOp, StreamSrc, VisStream};
use vis_core::value::Value;
use vis_syntax::Span;

use super::method::{stream_next, stream_next_rc};
use super::{trap_dich, Host};
use crate::codes::RT;
use std::rc::Rc;

/// Kéo 1 phần tử từ nguồn stream. Lỗi giữa luồng là trap `VS0501` tại `span` của lần kéo.
pub(super) fn stream_pull(
    host: &mut dyn Host,
    src: &mut StreamSrc,
    span: Span,
) -> R<Option<Value>> {
    match src {
        StreamSrc::List { items, idx } => {
            if *idx < items.len() {
                let v = items[*idx].clone();
                *idx += 1;
                Ok(Some(v))
            } else {
                Ok(None)
            }
        }
        StreamSrc::Set { items, idx } => {
            if *idx < items.len() {
                let v = items.as_slice()[*idx].clone();
                *idx += 1;
                Ok(Some(v))
            } else {
                Ok(None)
            }
        }
        StreamSrc::Range {
            cur,
            end,
            inclusive,
        } => {
            let ok = if *inclusive {
                *cur <= *end
            } else {
                *cur < *end
            };
            if ok {
                let v = Value::Int(*cur);
                // **ST-897** — `..=` chạm `i64::MAX` không được cộng tràn panic (như `iter.rs`).
                match cur.checked_add(1) {
                    Some(n) => *cur = n,
                    None => *inclusive = false,
                }
                Ok(Some(v))
            } else {
                Ok(None)
            }
        }
        StreamSrc::Lines { reader, label } => {
            let mut r = reader.0.try_borrow_mut().map_err(|_| {
                trap_dich(
                    RT,
                    "stream dòng đang được tiêu thụ lồng nhau",
                    span,
                    vis_diag::MsgId::StreamReentry,
                    std::iter::empty::<String>(),
                )
            })?;
            match r.next_line() {
                Ok(Some(s)) => Ok(Some(Value::Str(s))),
                Ok(None) => Ok(None),
                Err(e) => Err(vis_core::trap::trap_mau(
                    crate::codes::RT,
                    "t0552",
                    span,
                    &[(label).to_string(), (e).to_string()],
                )),
            }
        }
        StreamSrc::JsonLines {
            inner,
            line_no,
            done,
        } => {
            if *done {
                return Ok(None);
            }
            loop {
                let v = {
                    let mut ir = inner.try_borrow_mut().map_err(|_| {
                        trap_dich(
                            RT,
                            "`json.decode_lines_stream` đang được tiêu thụ lồng nhau",
                            span,
                            vis_diag::MsgId::StreamReentry,
                            std::iter::empty::<String>(),
                        )
                    })?;
                    stream_next(host, &mut ir, span)?
                };
                let Some(v) = v else {
                    *done = true;
                    return Ok(None);
                };
                let Value::Str(line) = v else {
                    *done = true;
                    return Err(vis_core::trap::trap_mau(
                        crate::codes::RT,
                        "t0553",
                        span,
                        std::slice::from_ref(&(v.show()).to_string()),
                    ));
                };
                *line_no += 1;
                let dong = line.trim();
                if dong.is_empty() {
                    continue;
                }
                return match vis_core::json::decode_strict_boc(dong) {
                    Ok(j) => Ok(Some(j)),
                    Err(e) => {
                        *done = true;
                        Err(vis_core::trap::trap_mau(
                            crate::codes::RT,
                            "t0554",
                            span,
                            &[(*line_no).to_string(), (e).to_string()],
                        ))
                    }
                };
            }
        }
        StreamSrc::CsvRows { inner, state, done } => {
            if *done {
                return Ok(None);
            }
            loop {
                if let Some(row) = state.rows.pop_front() {
                    return Ok(Some(Value::list(
                        row.into_iter().map(Value::Str).collect::<Vec<_>>(),
                    )));
                }
                let v = {
                    let mut ir = inner.try_borrow_mut().map_err(|_| {
                        trap_dich(
                            RT,
                            "`csv.stream` đang được tiêu thụ lồng nhau",
                            span,
                            vis_diag::MsgId::StreamReentry,
                            std::iter::empty::<String>(),
                        )
                    })?;
                    stream_next(host, &mut ir, span)?
                };
                let Some(v) = v else {
                    *done = true;
                    if state.in_quotes || state.sau_quote {
                        return Err(vis_core::trap::trap_mau(
                            crate::codes::RT,
                            "t0555",
                            span,
                            &[],
                        ));
                    }
                    return Ok(None);
                };
                let Value::Str(mut line) = v else {
                    *done = true;
                    return Err(vis_core::trap::trap_mau(
                        crate::codes::RT,
                        "t0556",
                        span,
                        std::slice::from_ref(&(v.show()).to_string()),
                    ));
                };
                // Mỗi phần tử của stream vào là một dòng vật lý (không có `\n`); thêm newline
                // logic để phân cách record, kể cả field quote kéo nhiều dòng.
                line.push('\n');
                if let Err(e) = csv_feed(state, &line, ',') {
                    *done = true;
                    return Err(vis_core::trap::trap_mau(
                        crate::codes::RT,
                        "t0557",
                        span,
                        std::slice::from_ref(&(e).to_string()),
                    ));
                }
            }
        }
    }
}

/// Nạp một khối ký tự vào máy trạng thái CSV RFC 4180 (cùng luật với `csv.parse_with`).
fn csv_feed(st: &mut CsvStreamState, chunk: &str, delim: char) -> Result<(), String> {
    let cs: Vec<char> = chunk.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if !st.bo_bom_xong {
            st.bo_bom_xong = true;
            if c == '\u{feff}' {
                i += 1;
                continue;
            }
        }
        if st.in_quotes {
            match c {
                '"' => {
                    if cs.get(i + 1) == Some(&'"') {
                        st.field.push('"');
                        i += 2;
                    } else {
                        st.in_quotes = false;
                        st.sau_quote = true;
                        i += 1;
                    }
                }
                _ => {
                    st.field.push(c);
                    i += 1;
                }
            }
            continue;
        }
        if st.sau_quote {
            if c == delim || c == '\r' || c == '\n' {
                st.sau_quote = false;
            } else {
                return Err(format!(
                    "sau dấu đóng quote phải là `{delim}`/xuống dòng, gặp `{c}`"
                ));
            }
        }
        match c {
            '"' => {
                if !st.field.is_empty() {
                    return Err("quote xuất hiện giữa field không được quote".to_string());
                }
                st.in_quotes = true;
                st.co_du_lieu = true;
                i += 1;
            }
            c if c == delim => {
                st.row.push(std::mem::take(&mut st.field));
                st.co_du_lieu = true;
                st.ket_thuc_bang_newline = false;
                i += 1;
            }
            '\r' | '\n' => {
                if c == '\r' && cs.get(i + 1) == Some(&'\n') {
                    i += 2;
                } else {
                    i += 1;
                }
                st.row.push(std::mem::take(&mut st.field));
                st.rows.push_back(std::mem::take(&mut st.row));
                st.co_du_lieu = false;
                st.ket_thuc_bang_newline = true;
            }
            _ => {
                st.field.push(c);
                st.co_du_lieu = true;
                st.ket_thuc_bang_newline = false;
                i += 1;
            }
        }
    }
    Ok(())
}

/// **ST-1409** — ước lượng **chặn trên** số phần tử còn lại của nguồn (List/Set/Range).
/// `None` = không đoán được (nguồn lười/lỗi/ops làm phình như `flat_map`).
fn uoc_luong_src(src: &StreamSrc) -> Option<usize> {
    match src {
        StreamSrc::List { items, idx } => Some(items.len().saturating_sub(*idx)),
        StreamSrc::Set { items, idx } => Some(items.len().saturating_sub(*idx)),
        StreamSrc::Range {
            cur,
            end,
            inclusive,
        } => {
            if *cur > *end || (!*inclusive && *cur == *end) {
                return Some(0);
            }
            let n: i128 = (*end as i128 - *cur as i128) + i128::from(*inclusive);
            if n <= 0 {
                Some(0)
            } else if n > usize::MAX as i128 {
                None
            } else {
                Some(n as usize)
            }
        }
        _ => None,
    }
}

fn uoc_luong_ops(src: &StreamSrc, ops: &[StreamOp]) -> Option<usize> {
    let mut n = uoc_luong_src(src)?;
    for op in ops {
        match op {
            StreamOp::Map(_)
            | StreamOp::Filter(_)
            | StreamOp::FilterMap(_)
            | StreamOp::Enumerate { .. }
            | StreamOp::TakeWhile { .. }
            | StreamOp::DropWhile { .. } => {}
            StreamOp::FlatMap { .. } => return None,
            StreamOp::Take { left } => n = n.min(*left),
            StreamOp::Skip { left } => n = n.saturating_sub(*left),
            StreamOp::Chain {
                other,
                upstream_done,
            } => {
                let b = uoc_luong_stream(other)?;
                n = if *upstream_done { b } else { n.checked_add(b)? };
            }
            StreamOp::Zip { other, done } => {
                if *done {
                    n = 0;
                } else {
                    n = n.min(uoc_luong_stream(other)?);
                }
            }
        }
    }
    Some(n)
}

fn uoc_luong_stream(st: &VisStream) -> Option<usize> {
    if st.done {
        return Some(0);
    }
    uoc_luong_ops(&st.src, &st.ops)
}

/// Bản rút gọn của `StreamOp` cho một bước kéo: clone `Value` callback (Rc/builtin nhẹ)
/// hoặc chép cờ đếm, tách khỏi borrow `st` để gọi đệ quy `stream_pull_ops` an toàn borrow.
enum Buoc {
    Map(Value),
    FilterMap(Value),
    Filter(Value),
    Take(usize),
    Skip(usize),
    TakeWhile(Value, bool),
    DropWhile(Value, bool),
    Enumerate(i64),
}

/// **ST-1386 (0.13-3b/ADR-036)** — kéo phần tử sau `k` op đầu của pipeline (ops[0..k]).
///
/// `k == 0` là nguồn thô (`StreamSrc`); `k >= 1` áp `ops[k-1]` lên dòng `ops[0..k-1]`.
/// Toán tử có trạng thái (`flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`,
/// `zip`) giữ trạng thái ngay trong `StreamOp` và chỉ kéo thêm upstream khi thật cần —
/// không vật chất hoá cả stream, chuỗi op lồng nhau đi đúng thứ tự đăng ký.
pub(super) fn stream_pull_ops(
    host: &mut dyn Host,
    st: &mut VisStream,
    k: usize,
    span: Span,
) -> R<Option<Value>> {
    if k == 0 {
        if st.done {
            return Ok(None);
        }
        return stream_pull(host, &mut st.src, span);
    }
    let idx = k - 1;
    loop {
        // `chain`: kéo hết upstream rồi chuyển sang bản sao `other` (không mượn chồng).
        if matches!(&st.ops[idx], StreamOp::Chain { .. }) {
            let upstream_done = match &st.ops[idx] {
                StreamOp::Chain { upstream_done, .. } => *upstream_done,
                _ => false,
            };
            if !upstream_done {
                if let Some(v) = stream_pull_ops(host, st, idx, span)? {
                    return Ok(Some(v));
                }
                if let StreamOp::Chain { upstream_done, .. } = &mut st.ops[idx] {
                    *upstream_done = true;
                }
            }
            return match &mut st.ops[idx] {
                StreamOp::Chain { other, .. } => stream_next(host, other, span),
                _ => unreachable!(),
            };
        }
        // `zip`: kéo một cặp từ hai phía, dừng ở phía ngắn hơn.
        if matches!(&st.ops[idx], StreamOp::Zip { .. }) {
            let da_done = match &st.ops[idx] {
                StreamOp::Zip { done, .. } => *done,
                _ => false,
            };
            if da_done {
                return Ok(None);
            }
            // **ST-1409**: kéo phía **ngắn hơn** trước nếu ước lượng được (Range/List/Set +
            // Take/Skip/Chain/Zip…). Nhờ vậy khi phía ngắn cạn, phía dài không bị kéo thừa
            // phần tử (vd `stream(0..1e9).zip([10,20])` chỉ kéo trái 2 lần). Không đoán được
            // thì giữ thứ tự cũ (trái trước) — trường hợp đó vẫn có thể kéo thừa 1 phần tử.
            let pull_b_truoc = {
                let trai = uoc_luong_ops(&st.src, &st.ops[..idx]);
                let phai = match &st.ops[idx] {
                    StreamOp::Zip { other, .. } => uoc_luong_stream(other),
                    _ => None,
                };
                match (trai, phai) {
                    (Some(l), Some(r)) => r < l,
                    (None, Some(_)) => true,
                    _ => false,
                }
            };
            if pull_b_truoc {
                let b_opt = match &mut st.ops[idx] {
                    StreamOp::Zip { other, .. } => stream_next(host, other, span)?,
                    _ => unreachable!(),
                };
                let Some(b) = b_opt else {
                    if let StreamOp::Zip { done, .. } = &mut st.ops[idx] {
                        *done = true;
                    }
                    return Ok(None);
                };
                let Some(a) = stream_pull_ops(host, st, idx, span)? else {
                    if let StreamOp::Zip { done, .. } = &mut st.ops[idx] {
                        *done = true;
                    }
                    return Ok(None);
                };
                return Ok(Some(Value::list(vec![a, b])));
            }
            let Some(a) = stream_pull_ops(host, st, idx, span)? else {
                if let StreamOp::Zip { done, .. } = &mut st.ops[idx] {
                    *done = true;
                }
                return Ok(None);
            };
            let b_opt = match &mut st.ops[idx] {
                StreamOp::Zip { other, .. } => stream_next(host, other, span)?,
                _ => unreachable!(),
            };
            let Some(b) = b_opt else {
                if let StreamOp::Zip { done, .. } = &mut st.ops[idx] {
                    *done = true;
                }
                return Ok(None);
            };
            return Ok(Some(Value::list(vec![a, b])));
        }
        // `flat_map`: phát hết list hiện tại (hoặc stream con đang mở) rồi mới kéo/phân rã
        // phần tử kế tiếp. **ST-1423**: callback trả `stream[U]` được bung lười từng phần tử.
        if matches!(&st.ops[idx], StreamOp::FlatMap { .. }) {
            let (f, cur, cur_idx, inner) = match &st.ops[idx] {
                StreamOp::FlatMap {
                    f,
                    cur,
                    idx: ci,
                    inner,
                } => (f.clone(), Rc::clone(cur), *ci, inner.clone()),
                _ => unreachable!(),
            };
            if cur_idx < cur.len() {
                let v = cur[cur_idx].clone();
                if let StreamOp::FlatMap { idx: ci, .. } = &mut st.ops[idx] {
                    *ci = cur_idx + 1;
                }
                return Ok(Some(v));
            }
            if let Some(Value::Stream(rc)) = inner {
                match stream_next_rc(host, &rc, span)? {
                    Some(v) => return Ok(Some(v)),
                    None => {
                        if let StreamOp::FlatMap { inner: slot, .. } = &mut st.ops[idx] {
                            *slot = None;
                        }
                        continue;
                    }
                }
            }
            let Some(x) = stream_pull_ops(host, st, idx, span)? else {
                return Ok(None);
            };
            let y = host.call_1(&f, x, span)?;
            match y {
                Value::List(items) => {
                    if let StreamOp::FlatMap {
                        cur: c, idx: ci, ..
                    } = &mut st.ops[idx]
                    {
                        *c = items;
                        *ci = 0;
                    }
                }
                Value::Stream(rc) => {
                    if let StreamOp::FlatMap { inner: slot, .. } = &mut st.ops[idx] {
                        *slot = Some(Value::Stream(rc));
                    }
                }
                other => {
                    return Err(trap_dich(
                        RT,
                        format!(
                            "`flat_map` cần hàm trả `list` hoặc `stream`, được `{}`",
                            other.show()
                        ),
                        span,
                        vis_diag::MsgId::CallbackReturn,
                        ["stream_flat_map".to_string(), other.show()],
                    ))
                }
            }
            continue;
        }
        let buoc = match &st.ops[idx] {
            StreamOp::Map(f) => Buoc::Map(f.clone()),
            StreamOp::FilterMap(f) => Buoc::FilterMap(f.clone()),
            StreamOp::Filter(f) => Buoc::Filter(f.clone()),
            StreamOp::Take { left } => Buoc::Take(*left),
            StreamOp::Skip { left } => Buoc::Skip(*left),
            StreamOp::TakeWhile { f, stopped } => Buoc::TakeWhile(f.clone(), *stopped),
            StreamOp::DropWhile { f, dropping } => Buoc::DropWhile(f.clone(), *dropping),
            StreamOp::Enumerate { next } => Buoc::Enumerate(*next),
            StreamOp::FlatMap { .. } | StreamOp::Chain { .. } | StreamOp::Zip { .. } => {
                unreachable!()
            }
        };
        match buoc {
            Buoc::Map(f) => {
                let Some(v) = stream_pull_ops(host, st, idx, span)? else {
                    return Ok(None);
                };
                return host.call_1(&f, v, span).map(Some);
            }
            Buoc::Filter(f) => {
                let Some(v) = stream_pull_ops(host, st, idx, span)? else {
                    return Ok(None);
                };
                let keep = host.call_1(&f, v.clone(), span)?;
                if keep.truthy(span)? {
                    return Ok(Some(v));
                }
                continue;
            }
            Buoc::FilterMap(f) => {
                let Some(v) = stream_pull_ops(host, st, idx, span)? else {
                    return Ok(None);
                };
                let kq = host.call_1(&f, v, span)?;
                if let Some(payload) = kq.opt_payload() {
                    return Ok(Some(payload.clone()));
                }
                if kq.is_none() {
                    continue;
                }
                return Err(trap_dich(
                    RT,
                    format!("`filter_map` cần hàm trả `Option`, được `{}`", kq.show()),
                    span,
                    vis_diag::MsgId::CallbackReturn,
                    ["filter_map".to_string(), kq.show()],
                ));
            }
            Buoc::Skip(left) => {
                if left == 0 {
                    return stream_pull_ops(host, st, idx, span);
                }
                let Some(_) = stream_pull_ops(host, st, idx, span)? else {
                    return Ok(None);
                };
                if let StreamOp::Skip { left } = &mut st.ops[idx] {
                    *left -= 1;
                }
                continue;
            }
            Buoc::Take(left) => {
                if left == 0 {
                    return Ok(None);
                }
                let Some(v) = stream_pull_ops(host, st, idx, span)? else {
                    return Ok(None);
                };
                if let StreamOp::Take { left } = &mut st.ops[idx] {
                    *left = left.saturating_sub(1);
                }
                return Ok(Some(v));
            }
            Buoc::TakeWhile(f, stopped) => {
                if stopped {
                    return Ok(None);
                }
                let Some(v) = stream_pull_ops(host, st, idx, span)? else {
                    return Ok(None);
                };
                let keep = host.call_1(&f, v.clone(), span)?;
                if keep.truthy(span)? {
                    return Ok(Some(v));
                }
                if let StreamOp::TakeWhile { stopped, .. } = &mut st.ops[idx] {
                    *stopped = true;
                }
                return Ok(None);
            }
            Buoc::DropWhile(f, dropping) => {
                let Some(v) = stream_pull_ops(host, st, idx, span)? else {
                    return Ok(None);
                };
                if !dropping {
                    return Ok(Some(v));
                }
                let keep_drop = host.call_1(&f, v.clone(), span)?;
                if !keep_drop.truthy(span)? {
                    if let StreamOp::DropWhile { dropping, .. } = &mut st.ops[idx] {
                        *dropping = false;
                    }
                    return Ok(Some(v));
                }
                continue;
            }
            Buoc::Enumerate(next) => {
                let Some(v) = stream_pull_ops(host, st, idx, span)? else {
                    return Ok(None);
                };
                if let StreamOp::Enumerate { next: n } = &mut st.ops[idx] {
                    *n = n.saturating_add(1);
                }
                return Ok(Some(Value::list(vec![Value::Int(next), v])));
            }
        }
    }
}
