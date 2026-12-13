// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310a (VD-285)** — bộ phương thức lõi (`list`/`str`/`map`/`chan`), tách khỏi
//! `builtin.rs` để giữ tệp dưới 1.150 dòng. Chuyển **nguyên văn**, không đổi ngữ nghĩa.

use vis_hir::hir::BinOp;
use vis_syntax::Span;

use crate::codes::{OVERFLOW, RT};
use vis_core::trap::Abort;
use vis_core::value::{Value, VisMap};

use crate::stdlib::helper::chuan_hoa_chi_so;

use super::{bin, call, trap, Host};

pub fn method(
    host: &mut dyn Host,
    recv: Value,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    // ST-412c: `show()` phổ quát — ưu tiên impl user, fallback Value::show().
    if name == "show" && args.is_empty() {
        return match host.call_dyn_method(recv.clone(), "show", vec![], span) {
            Ok(v) => Ok(v),
            Err(_) => Ok(Value::Str(recv.show())),
        };
    }
    // **R5c (VD-178)**: `x.f(a) ≡ std.<mod>.f(x, a)` — chỉ khi `f` **không** phải phương thức lõi.
    // **ST-516 S2-4**: phép loại trừ lõi tra bảng dùng chung (`tra_id`) thay
    // cho chuỗi viết tay — đủ 51 method lõi; thân handler giữ nguyên.
    let (m, la_loi) = match &recv {
        Value::List(_) => (
            "list",
            vis_hir::builtin_method::tra_id(vis_hir::builtin_method::RecvKind::List, name)
                .is_some(),
        ),
        Value::Str(_) => (
            "str",
            vis_hir::builtin_method::tra_id(vis_hir::builtin_method::RecvKind::Str, name).is_some(),
        ),
        Value::Map(_) => (
            "map",
            vis_hir::builtin_method::tra_id(vis_hir::builtin_method::RecvKind::Map, name).is_some(),
        ),
        // **ST-816**: `bytes` không có phương thức lõi ⇒ đi R5c tới `std.bytes.<name>`.
        Value::Bytes(_) => ("bytes", false),
        _ => ("", false),
    };
    // **ST-822**: `xs[a..=b]` — cận trên **bao gồm**; chuẩn hoá âm/kẹp dài như `slice` rồi gọi
    // lại đường `std.<mod>.slice` sẵn có (list phần tử, str scalar UTF-8, bytes theo byte).
    if name == "$slice_incl" {
        let [Value::Int(a), Value::Int(b)] = args.as_slice() else {
            return Err(trap(RT, "`$slice_incl` cần hai `int`", span));
        };
        let len = match &recv {
            Value::List(xs) => xs.len(),
            Value::Str(s) => s.chars().count(),
            Value::Bytes(b) => b.len(),
            _ => return Err(trap(RT, "`..=` chỉ cắt được list/str/bytes", span)),
        };
        let start = chuan_hoa_chi_so(*a, len);
        let end_norm = chuan_hoa_chi_so(*b, len);
        let end = if end_norm >= start {
            (end_norm + 1).min(len)
        } else {
            start
        };
        return call(
            host,
            &format!("std.{m}.slice"),
            vec![recv, Value::Int(start as i64), Value::Int(end as i64)],
            span,
        );
    }
    if !m.is_empty() && !la_loi {
        // **VD-270 (path.normalize)**: `s.normalize()` là sugar của `path.normalize`.
        let m = vis_hir::stdlib::module_sugar(m, name).unwrap_or(m);
        let ngan = format!("{m}.{name}");
        if vis_hir::stdlib::sig_of(&ngan).is_some() {
            // **Sóng 163 (VD-561)** — **move** `recv`/`args` thay vì clone: nhánh này `return`,
            // nên không còn ai giữ handle thứ hai; VM `tach_dich` (và interp `tach_o`) đã tách
            // ô đích ⇒ `map.insert/remove/merge` sửa **tại chỗ** thay vì `Rc::make_mut` chép map.
            let mut all = Vec::with_capacity(1 + args.len());
            all.push(recv);
            all.extend(args);
            return call(host, &format!("std.{ngan}"), all, span);
        }
    }
    match recv {
        // **ST-421b (VD-504)** — `.stream()` **chia sẻ** `Rc<Vec<Value>>` của nguồn (0 copy).
        // Trước đây nhánh dưới `unwrap_or_clone` clone **cả** `Vec<Value>` mỗi lần gọi (đo
        // `perf`: `Vec<Value>::clone` 4,5% + malloc/free ở stream n=500k). Hợp lệ ngữ nghĩa vì
        // `StreamSrc::List` chỉ đọc + CoW: nếu sau đó `xs.push` thì `Rc::make_mut` tách bản của
        // ô locals, stream giữ **đúng** ảnh chụp cũ — y hệt bản copy trước đây.
        Value::List(xs) if name == "stream" && args.is_empty() => {
            stream_from_value(Value::List(xs), span)
        }
        Value::List(xs) => list_method(host, std::rc::Rc::unwrap_or_clone(xs), name, args, span),
        Value::Str(s) => str_method(host, s, name, args, span),
        Value::Map(kv) => map_method(host, kv, name, args, span),
        // **ST-61 (VD-96)**: `send`/`recv`/`close` — **một** hiện thực cho cả interp lẫn VM.
        Value::Chan(c) => chan_method(host, c, name, args, span),
        Value::Set(xs) => set_method(host, xs, name, args, span),
        // **ST-814/815**: phương thức lõi `Option[T]`/`Result[T, E]` — receiver là enum dựng
        // sẵn. Tên lạ rơi về nhánh `other` (dyn dispatch/trap) như trước.
        Value::Enum(e)
            if e.enum_name == "Option"
                && vis_hir::builtin_method::tra_id(
                    vis_hir::builtin_method::RecvKind::Option,
                    name,
                )
                .is_some() =>
        {
            option_method(host, e, name, args, span)
        }
        Value::Enum(e)
            if e.enum_name == "Result"
                && vis_hir::builtin_method::tra_id(
                    vis_hir::builtin_method::RecvKind::Result,
                    name,
                )
                .is_some() =>
        {
            result_method(host, e, name, args, span)
        }
        Value::Record(r) if r.name == "Span" => span_method(host, &r, name, args, span),
        Value::Stream(s) => stream_method(host, s, name, args, span),
        other => {
            // ST-412c: fallback dyn dispatch cho user-impl method (receiver concrete
            // gồm cả kiểu nguyên thủy cài trait người dùng). Trượt thì giữ nguyên
            // thông điệp trap cũ để không đổi chẩn đoán ở các đường khác.
            match host.call_dyn_method(other.clone(), name, args.clone(), span) {
                Ok(v) => Ok(v),
                Err(_) => Err(trap(
                    RT,
                    format!("`{}` không có phương thức `{name}`", other.show()),
                    span,
                )),
            }
        }
    }
}

/// **ST-516 (#229, S3)**: thử impl người dùng qua host trước khi trap lõi.
/// Trượt (host không có impl) ⇒ trap `loi` nguyên văn cũ để không đổi chẩn đoán.
/// `Pending` (hủy treo async) được truyền tiếp nguyên vẹn — không nuốt thành trap.
pub(crate) fn thu_host(
    host: &mut dyn Host,
    recv: Value,
    name: &str,
    args: Vec<Value>,
    span: Span,
    loi: String,
) -> vis_core::trap::R<Value> {
    match host.call_dyn_method(recv, name, args, span) {
        Ok(v) => Ok(v),
        Err(vis_core::trap::Abort::Pending(p)) => Err(vis_core::trap::Abort::Pending(p)),
        Err(_) => Err(trap(RT, loi, span)),
    }
}

/// **ST-61 (VD-96) / VS3-2a/2b**: phương thức kênh — chuyển sang `rt::chan` (wait-set `chan(0)`
/// + `recv_timeout`/`send_timeout` chỉ đường frame test; cap ≥ 1 giữ nguyên run-to-completion
/// + `VS0505` khi hết task).
fn chan_method(
    host: &mut dyn Host,
    c: std::rc::Rc<std::cell::RefCell<crate::rt::Chan>>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    crate::rt::chan::method(host, c, name, args, span)
}

/// **ST-410c (ADR-014 Pha 2B) + ST-418a (VD-499)**: phương thức `set[T]` (CoW, thứ tự chèn tất định).
/// Nhận `Rc<VisSet>` trực tiếp (0 clone cho `len/is_empty/has/stream`), CoW O(1) cho `add/remove/union`.
fn set_method(
    host: &mut dyn Host,
    mut rc: std::rc::Rc<vis_core::value::VisSet>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "len" => {
            if !args.is_empty() {
                return Err(trap(RT, "`len` nhận 0 đối số", span));
            }
            Ok(Value::Int(rc.len() as i64))
        }
        "is_empty" => {
            if !args.is_empty() {
                return Err(trap(RT, "`is_empty` nhận 0 đối số", span));
            }
            Ok(Value::Bool(rc.is_empty()))
        }
        "has" => {
            if args.len() != 1 {
                return Err(trap(RT, "`has` nhận 1 đối số", span));
            }
            Ok(Value::Bool(rc.contains(&args[0])))
        }
        "add" => {
            if args.len() != 1 {
                return Err(trap(RT, "`add` nhận 1 đối số", span));
            }
            let v = args.into_iter().next().unwrap();
            std::rc::Rc::make_mut(&mut rc).insert(v);
            Ok(Value::Set(rc))
        }
        "remove" => {
            if args.len() != 1 {
                return Err(trap(RT, "`remove` nhận 1 đối số", span));
            }
            std::rc::Rc::make_mut(&mut rc).remove(&args[0]);
            Ok(Value::Set(rc))
        }
        "to_list" => {
            if !args.is_empty() {
                return Err(trap(RT, "`to_list` nhận 0 đối số", span));
            }
            let out = std::rc::Rc::try_unwrap(rc)
                .map(vis_core::value::VisSet::into_items)
                .unwrap_or_else(|r| r.as_slice().to_vec());
            Ok(Value::list(out))
        }
        "stream" => {
            if !args.is_empty() {
                return Err(trap(RT, "`stream` nhận 0 đối số", span));
            }
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(
                vis_core::value::VisStream {
                    src: vis_core::value::StreamSrc::Set { items: rc, idx: 0 },
                    ops: Vec::new(),
                    done: false,
                },
            ))))
        }
        "union" => {
            if args.len() != 1 {
                return Err(trap(RT, "`union` nhận 1 đối số", span));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => return Err(trap(RT, "`union` cần `set`", span)),
            };
            let s = std::rc::Rc::make_mut(&mut rc);
            // **ST-420b (VD-503)**: đặt trước chỗ cho phần tử mới, tránh 1–2 lần `Vec` phình.
            s.reserve(other.len());
            for v in other.iter() {
                s.insert(v.clone());
            }
            Ok(Value::Set(rc))
        }
        "intersect" => {
            if args.len() != 1 {
                return Err(trap(RT, "`intersect` nhận 1 đối số", span));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => return Err(trap(RT, "`intersect` cần `set`", span)),
            };
            // **ST-420b (VD-503)**: phần tử của một set vốn đã duy nhất ⇒ gom thẳng rồi dựng chỉ
            // mục băm **một lần** (`from_unique`), bỏ mọi phép tra/so trùng vô ích của `insert`.
            let mut out: Vec<Value> = Vec::with_capacity(rc.len().min(other.len()));
            for v in rc.iter() {
                if other.contains(v) {
                    out.push(v.clone());
                }
            }
            Ok(Value::Set(std::rc::Rc::new(
                vis_core::value::VisSet::from_unique(out),
            )))
        }
        "diff" => {
            if args.len() != 1 {
                return Err(trap(RT, "`diff` nhận 1 đối số", span));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => return Err(trap(RT, "`diff` cần `set`", span)),
            };
            let mut out: Vec<Value> = Vec::with_capacity(rc.len());
            for v in rc.iter() {
                if !other.contains(v) {
                    out.push(v.clone());
                }
            }
            Ok(Value::Set(std::rc::Rc::new(
                vis_core::value::VisSet::from_unique(out),
            )))
        }
        // **ST-523a (VD-616)**: hiệu đối xứng — (A\B theo thứ tự A) ++ (B\A theo thứ tự B),
        // hai đoạn rời nhau nên `from_unique` dựng chỉ mục một lần.
        "symmetric_diff" => {
            if args.len() != 1 {
                return Err(trap(RT, "`symmetric_diff` nhận 1 đối số", span));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => return Err(trap(RT, "`symmetric_diff` cần `set`", span)),
            };
            let mut out: Vec<Value> = Vec::with_capacity(rc.len() + other.len());
            for v in rc.iter() {
                if !other.contains(v) {
                    out.push(v.clone());
                }
            }
            for v in other.iter() {
                if !rc.contains(v) {
                    out.push(v.clone());
                }
            }
            Ok(Value::Set(std::rc::Rc::new(
                vis_core::value::VisSet::from_unique(out),
            )))
        }
        // Ngắn mạch; tập rỗng là tập con của mọi tập. NaN không bằng chính nó nên
        // set chứa NaN không là tập con của chính nó — nhất quán `eq_value`.
        "is_subset" => {
            if args.len() != 1 {
                return Err(trap(RT, "`is_subset` nhận 1 đối số", span));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => return Err(trap(RT, "`is_subset` cần `set`", span)),
            };
            Ok(Value::Bool(rc.iter().all(|v| other.contains(v))))
        }
        "is_superset" => {
            if args.len() != 1 {
                return Err(trap(RT, "`is_superset` nhận 1 đối số", span));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => return Err(trap(RT, "`is_superset` cần `set`", span)),
            };
            Ok(Value::Bool(other.iter().all(|v| rc.contains(v))))
        }
        _ => thu_host(
            host,
            Value::Set(rc.clone()),
            name,
            args,
            span,
            format!("`set` không có phương thức `{name}`"),
        ),
    }
}

/// **ST-410b (ADR-014 Pha 2A)**: `Span.to_str() -> "{file}:{line}:{col}"` (interp + VM).
fn span_method(
    host: &mut dyn Host,
    r: &vis_core::value::VisRecord,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "to_str" => {
            if !args.is_empty() {
                return Err(trap(
                    RT,
                    format!("`Span.to_str` nhận 0 đối số, nhận {}", args.len()),
                    span,
                ));
            }
            let mut file = "";
            let mut line: i64 = 0;
            let mut col: i64 = 0;
            for (k, v) in &r.fields {
                match (k.as_str(), v) {
                    ("file", Value::Str(s)) => file = s.as_str(),
                    ("line", Value::Int(n)) => line = *n,
                    ("col", Value::Int(n)) => col = *n,
                    _ => {}
                }
            }
            Ok(Value::Str(format!("{file}:{line}:{col}")))
        }
        _ => thu_host(
            host,
            Value::Record(std::rc::Rc::new(r.clone())),
            name,
            args,
            span,
            format!("`Span` không có phương thức `{name}`"),
        ),
    }
}

fn list_method(
    host: &mut dyn Host,
    xs: Vec<Value>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "len" => Ok(Value::Int(xs.len() as i64)),
        // **R17 (VD-178)**: `is_empty()` cho list/map/str.
        "is_empty" => Ok(Value::Bool(xs.is_empty())),
        "get" => {
            let Some(Value::Int(i)) = args.first() else {
                return Err(trap(RT, "`get` cần chỉ số `int`", span));
            };
            Ok(Value::opt(match xs.get(*i as usize) {
                Some(v) if *i >= 0 => Some(v.clone()),
                _ => None,
            }))
        }
        "first" => Ok(Value::opt(xs.first().cloned())),
        "last" => Ok(Value::opt(xs.last().cloned())),
        "push" => {
            if args.len() != 1 {
                return Err(trap(RT, "`push` cần 1 đối số", span));
            }
            let mut out = xs;
            out.push(args[0].clone());
            Ok(Value::list(out))
        }
        "map" => {
            let f = args.first().cloned().unwrap_or(Value::Unit);
            let mut out = Vec::with_capacity(xs.len());
            for x in xs {
                out.push(host.call_1(&f, x, span)?);
            }
            Ok(Value::list(out))
        }
        "flat_map" => {
            let f = args.first().cloned().unwrap_or(Value::Unit);
            let mut out: Vec<Value> = Vec::new();
            for x in xs {
                match host.call_1(&f, x, span)? {
                    Value::List(ys) => out.extend(ys.iter().cloned()),
                    other => {
                        return Err(trap(
                            RT,
                            format!(
                                "`flat_map` cần hàm trả `list`, được `{}`",
                                other.show()
                            ),
                            span,
                        ))
                    }
                }
            }
            Ok(Value::list(out))
        }
        "filter_map" => {
            let f = args.first().cloned().unwrap_or(Value::Unit);
            let mut out: Vec<Value> = Vec::new();
            for x in xs {
                let k = host.call_1(&f, x, span)?;
                if let Some(v) = k.opt_payload() {
                    out.push(v.clone());
                } else if !k.is_none() {
                    return Err(trap(
                        RT,
                        format!(
                            "`filter_map` cần hàm trả `Option`, được `{}`",
                            k.show()
                        ),
                        span,
                    ));
                }
            }
            Ok(Value::list(out))
        }
        "filter" => {
            let f = args.first().cloned().unwrap_or(Value::Unit);
            let mut out = Vec::new();
            for x in xs {
                let keep = host.call_1(&f, x.clone(), span)?;
                if keep.truthy(span)? {
                    out.push(x);
                }
            }
            Ok(Value::list(out))
        }
        "each" => {
            let f = args.first().cloned().unwrap_or(Value::Unit);
            for x in xs {
                host.call_1(&f, x, span)?;
            }
            Ok(Value::Unit)
        }
        "stream" => {
            if !args.is_empty() {
                return Err(trap(RT, "`stream` nhận 0 đối số", span));
            }
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(
                vis_core::value::VisStream {
                    src: vis_core::value::StreamSrc::List { items: std::rc::Rc::new(xs), idx: 0 },
                    ops: Vec::new(),
                    done: false,
                },
            ))))
        }
        "sum" => {
            let mut acc: Option<Value> = None;
            for x in xs {
                acc = Some(match acc {
                    None => x,
                    Some(a) => bin(BinOp::Add, a, x, span)?,
                });
            }
            Ok(acc.unwrap_or(Value::Int(0)))
        }
        // **ST-811 (K3/sum-float)**: tên **nội bộ** do engine phát khi receiver suy được là
        // `list[float]` (tyck đã định kiểu `float`) — rỗng phải là `0.0`, không phải
        // `Int(0)` trá hình trong ô `float`. Giữ **hạt = phần tử đầu** như `sum` để
        // `[-0.0].sum()` vẫn `-0.0`; không gọi `listsumfloat` (hạt `+0.0` khác ngữ nghĩa).
        // Người dùng không gõ được tên này: `xs.sum_float()` vẫn là sugar R5c → `list.sum_float`.
        "$sum_float" => {
            if !args.is_empty() {
                return Err(trap(RT, "`sum` nhận 0 đối số", span));
            }
            let mut acc: Option<Value> = None;
            for x in xs {
                acc = Some(match acc {
                    None => x,
                    Some(a) => bin(BinOp::Add, a, x, span)?,
                });
            }
            Ok(acc.unwrap_or(Value::Float(0.0)))
        }
        "join" => {
            let sep = match args.first() {
                Some(Value::Str(s)) => s.clone(),
                _ => return Err(trap(RT, "`join` cần dấu ngăn `str`", span)),
            };
            let parts: Vec<String> = xs.iter().map(Value::show).collect();
            Ok(Value::Str(parts.join(&sep)))
        }
        // **ST-523a (VD-616)**: bỏ trùng theo `eq_value`, giữ phần tử xuất hiện đầu và
        // thứ tự chèn (cùng `list.unique`/`VisSet::from_items`); NaN giữ mọi bản (NaN != NaN).
        "to_set" => {
            if !args.is_empty() {
                return Err(trap(RT, "`to_set` nhận 0 đối số", span));
            }
            Ok(Value::Set(std::rc::Rc::new(
                vis_core::value::VisSet::from_items(xs),
            )))
        }
        // **R20b (VD-178)**: `enumerate`/`any`/`all`/`find` — tách sang `builtin/list.rs`.
        "enumerate" | "any" | "all" | "find" => {
            super::list::duyet_nang_cao(host, xs, name, args, span)
        }
        other => thu_host(
            host,
            Value::list(xs),
            other,
            args,
            span,
            // **ST-812**: danh sách phải khớp arm thật (thêm `is_empty/flat_map/filter_map/stream`;
            // `$sum_float` là tên nội bộ, không liệt kê).
            format!("`list.{other}()` chưa hỗ trợ (danh sách: len is_empty get first last push map flat_map filter_map filter each stream sum join to_set enumerate any all find)"),
        ),
    }
}

/// **ST-814** — phương thức lõi `Option[T]` (`Some`/`None` là `Value::Enum`).
/// Lười đúng chỗ: closure chỉ được gọi khi `Some` (`unwrap_or_else` khi `None`).
fn option_method(
    host: &mut dyn Host,
    e: std::rc::Rc<vis_core::value::VisEnum>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    let co = e.variant == "Some" && e.args.len() == 1;
    let payload = e.args.get(0).cloned();
    match name {
        "is_some" => Ok(Value::Bool(co)),
        "is_none" => Ok(Value::Bool(!co)),
        "unwrap_or" => {
            let Some(d) = args.into_iter().next() else {
                return Err(trap(RT, "`unwrap_or` cần 1 đối số", span));
            };
            Ok(match payload {
                Some(v) if co => v,
                _ => d,
            })
        }
        "unwrap_or_else" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap(RT, "`unwrap_or_else` cần 1 đối số", span));
            };
            match payload {
                Some(v) if co => Ok(v),
                _ => host.call(&f, Vec::new(), span),
            }
        }
        "map" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap(RT, "`map` cần 1 đối số", span));
            };
            match payload {
                Some(v) if co => Ok(Value::some(host.call_1(&f, v, span)?)),
                _ => Ok(Value::none()),
            }
        }
        "and_then" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap(RT, "`and_then` cần 1 đối số", span));
            };
            match payload {
                Some(v) if co => {
                    let k = host.call_1(&f, v, span)?;
                    if k.is_some() || k.is_none() {
                        Ok(k)
                    } else {
                        Err(trap(RT, "`and_then` cần hàm trả `Option`", span))
                    }
                }
                _ => Ok(Value::none()),
            }
        }
        "filter" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap(RT, "`filter` cần 1 đối số", span));
            };
            match payload {
                Some(v) if co => {
                    let keep = host.call_1(&f, v.clone(), span)?;
                    if keep.truthy(span)? {
                        Ok(Value::some(v))
                    } else {
                        Ok(Value::none())
                    }
                }
                _ => Ok(Value::none()),
            }
        }
        "ok_or" => {
            let Some(err) = args.into_iter().next() else {
                return Err(trap(RT, "`ok_or` cần 1 đối số", span));
            };
            Ok(match payload {
                Some(v) if co => Value::ok(v),
                _ => Value::err(err),
            })
        }
        "expect" => {
            let msg = match args.into_iter().next() {
                Some(Value::Str(m)) => m,
                _ => return Err(trap(RT, "`expect` cần thông điệp `str`", span)),
            };
            match payload {
                Some(v) if co => Ok(v),
                _ => Err(trap(RT, msg, span)),
            }
        }
        other => Err(trap(
            RT,
            format!("`Option` không có phương thức `{other}`"),
            span,
        )),
    }
}

/// **ST-815** — phương thức lõi `Result[T, E]` (`Ok`/`Err` là `Value::Enum`).
/// `context` giữ nguyên nhân dạng `Error{message, source: None, span: None}` (anyhow-style).
fn result_method(
    host: &mut dyn Host,
    e: std::rc::Rc<vis_core::value::VisEnum>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    let oker = e.variant == "Ok" && e.args.len() == 1;
    let co_loi = e.variant == "Err" && e.args.len() == 1;
    let payload = e.args.get(0).cloned();
    match name {
        "is_ok" => Ok(Value::Bool(oker)),
        "is_err" => Ok(Value::Bool(co_loi)),
        "ok" => Ok(match payload {
            Some(v) if oker => Value::some(v),
            _ => Value::none(),
        }),
        "err" => Ok(match payload {
            Some(x) if co_loi => Value::some(x),
            _ => Value::none(),
        }),
        "unwrap_or" => {
            let Some(d) = args.into_iter().next() else {
                return Err(trap(RT, "`unwrap_or` cần 1 đối số", span));
            };
            Ok(match payload {
                Some(v) if oker => v,
                _ => d,
            })
        }
        "unwrap_or_else" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap(RT, "`unwrap_or_else` cần 1 đối số", span));
            };
            match payload {
                Some(v) if oker => Ok(v),
                _ => host.call(&f, Vec::new(), span),
            }
        }
        "map" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap(RT, "`map` cần 1 đối số", span));
            };
            match payload {
                Some(v) if oker => Ok(Value::ok(host.call_1(&f, v, span)?)),
                Some(x) => Ok(Value::err(x)),
                None => Ok(Value::err(Value::Unit)),
            }
        }
        "map_err" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap(RT, "`map_err` cần 1 đối số", span));
            };
            match payload {
                Some(v) if oker => Ok(Value::ok(v)),
                Some(x) => Ok(Value::err(host.call_1(&f, x, span)?)),
                None => Ok(Value::err(Value::Unit)),
            }
        }
        "and_then" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap(RT, "`and_then` cần 1 đối số", span));
            };
            match payload {
                Some(v) if oker => {
                    let k = host.call_1(&f, v, span)?;
                    let la_result = matches!(&k, Value::Enum(en) if en.enum_name == "Result");
                    if la_result {
                        Ok(k)
                    } else {
                        Err(trap(RT, "`and_then` cần hàm trả `Result`", span))
                    }
                }
                Some(x) => Ok(Value::err(x)),
                None => Ok(Value::err(Value::Unit)),
            }
        }
        "context" => {
            let msg = match args.into_iter().next() {
                Some(Value::Str(m)) => m,
                _ => return Err(trap(RT, "`context` cần thông điệp `str`", span)),
            };
            match payload {
                Some(v) if oker => Ok(Value::ok(v)),
                Some(x) => {
                    let goc = nguyen_nhan(&x);
                    Ok(Value::err(Value::ban_ghi_error(
                        format!("{msg}: {goc}"),
                        None,
                    )))
                }
                None => Ok(Value::err(Value::ban_ghi_error(msg, None))),
            }
        }
        "expect" => {
            let msg = match args.into_iter().next() {
                Some(Value::Str(m)) => m,
                _ => return Err(trap(RT, "`expect` cần thông điệp `str`", span)),
            };
            match payload {
                Some(v) if oker => Ok(v),
                Some(x) => Err(trap(RT, format!("{msg}: {}", x.show()), span)),
                None => Err(trap(RT, msg, span)),
            }
        }
        other => Err(trap(
            RT,
            format!("`Result` không có phương thức `{other}`"),
            span,
        )),
    }
}

/// **ST-815** — chuỗi nguyên nhân của `Err(e)` cho `.context(msg)`: lấy `message` nếu `e` là
/// bản ghi `Error`, ngược lại dùng `show()`.
fn nguyen_nhan(v: &Value) -> String {
    if let Value::Record(r) = v {
        if r.name == "Error" {
            for (k, f) in &r.fields {
                if k == "message" {
                    if let Value::Str(m) = f {
                        return m.clone();
                    }
                }
            }
        }
    }
    v.show()
}

fn str_method(
    host: &mut dyn Host,
    s: String,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "len" => Ok(Value::Int(s.chars().count() as i64)),
        "is_empty" => Ok(Value::Bool(s.is_empty())),
        "upper" => Ok(Value::Str(s.to_uppercase())),
        "lower" => Ok(Value::Str(s.to_lowercase())),
        "chars" => Ok(Value::list(
            s.chars().map(|c| Value::Str(c.to_string())).collect(),
        )),
        "contains" => {
            let Some(Value::Str(sub)) = args.first() else {
                return Err(trap(RT, "`contains` cần `str`", span));
            };
            Ok(Value::Bool(s.contains(sub.as_str())))
        }
        "split" => {
            let Some(Value::Str(sep)) = args.first() else {
                return Err(trap(RT, "`split` cần dấu ngăn `str`", span));
            };
            if sep.is_empty() {
                return Err(trap(RT, "`split` cần dấu ngăn khác rỗng", span));
            }
            Ok(Value::list(
                s.split(sep.as_str())
                    .map(|p| Value::Str(p.to_string()))
                    .collect(),
            ))
        }
        other => thu_host(
            host,
            Value::Str(s),
            other,
            args,
            span,
            format!(
                // **ST-812**: `is_empty` có arm thật — bổ sung vào danh sách.
                "`str.{other}()` chưa hỗ trợ (danh sách: len is_empty upper lower split chars contains)"
            ),
        ),
    }
}

fn map_method(
    host: &mut dyn Host,
    kv: std::rc::Rc<VisMap>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "len" => Ok(Value::Int(kv.len() as i64)),
        "is_empty" => Ok(Value::Bool(kv.is_empty())),
        "get" => {
            let Some(k) = args.first() else {
                return Err(trap(RT, "`get` cần 1 khoá", span));
            };
            // **ST-315b**: tra chỉ mục băm O(1) khi map đủ lớn (không chép map, không quét N).
            Ok(Value::opt(kv.get(k).cloned()))
        }
        "has" => {
            let Some(k) = args.first() else {
                return Err(trap(RT, "`has` cần 1 khoá", span));
            };
            Ok(Value::Bool(kv.contains_key(k)))
        }
        "keys" => Ok(Value::list(kv.keys().cloned().collect())),
        "values" => Ok(Value::list(kv.values().cloned().collect())),
        // **ST-705 (VD-756)**: `entries()` trả `list[tuple[K, V]]` theo thứ tự chèn; tuple
        // lúc chạy là `Value::list` (cùng mã hoá `list.enumerate`), nên `for (k, v) in …`
        // khớp pattern mà không cần biến thể `Value` mới.
        "entries" => Ok(Value::list(
            kv.iter()
                .map(|(k, v)| Value::list(vec![k.clone(), v.clone()]))
                .collect(),
        )),
        other => thu_host(
            host,
            Value::Map(kv.clone()),
            other,
            args,
            span,
            // **ST-812**: `is_empty` có arm thật — bổ sung vào danh sách.
            format!(
                "`map.{other}()` chưa hỗ trợ (danh sách: len is_empty get has keys values entries)"
            ),
        ),
    }
}
/// **ST-240 / VD-243 #172**: nhân `f64` rồi kiểm **kết quả cuối**, không `checked_mul` máy móc;
/// `100pct * i64::MAX = 2^63` vẫn là biên hợp lệ. Mọi tạo `Percent` mới cũng kiểm miền.
pub(crate) fn pct_nhan_f64(p: f64, n: f64, span: Span) -> vis_core::trap::R<i64> {
    let v = p * n;
    if !v.is_finite() || v > vis_core::value::PCT_GIOI_I64 || v < -vis_core::value::PCT_GIOI_I64 {
        return Err(trap(
            OVERFLOW,
            "tràn miền biểu diễn khi nhân percent với số (VD-243 #172)".to_string(),
            span,
        ));
    }
    Ok(v as i64)
}

/// **ST-240 / VD-243 #172**: chặn tại nơi tạo giá trị — không chỉ sửa chuỗi `show`.
pub(crate) fn pct_moi(ratio: f64, span: Span) -> vis_core::trap::R<f64> {
    if !vis_core::value::pct_hop_le(ratio) {
        return Err(trap(
            OVERFLOW,
            "kết quả percent vượt miền biểu diễn (VD-243 #172)",
            span,
        ));
    }
    Ok(ratio)
}

/// Tràn `i64` — `VS0507` (VD-43 #2/R9).
pub(crate) fn overflow(span: Span) -> Abort {
    // **R9 (VD-178)**: tràn i64 ⇒ `VS0507` (tách khỏi `VS0501`).
    trap(OVERFLOW, "tràn i64 lúc chạy (VD-43 #2)", span)
}

pub(crate) fn stream_from_value(v: Value, span: Span) -> vis_core::trap::R<Value> {
    let src = match v {
        Value::List(xs) => vis_core::value::StreamSrc::List { items: xs, idx: 0 },
        Value::Set(xs) => vis_core::value::StreamSrc::Set { items: xs, idx: 0 },
        Value::Range(a, b, inclusive) => vis_core::value::StreamSrc::Range {
            cur: a,
            end: b,
            inclusive,
        },
        other => {
            return Err(trap(
                RT,
                format!(
                    "`stream(...)` cần `list`/`set`/`range`, được `{}`",
                    other.show()
                ),
                span,
            ))
        }
    };
    Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(
        vis_core::value::VisStream {
            src,
            ops: Vec::new(),
            done: false,
        },
    ))))
}

fn stream_method(
    host: &mut dyn Host,
    s: std::rc::Rc<std::cell::RefCell<vis_core::value::VisStream>>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "map" | "filter_map" | "filter" => {
            if args.len() != 1 {
                return Err(trap(RT, format!("`{name}` nhận 1 đối số"), span));
            }
            let mut st = s
                .try_borrow()
                .map_err(|_| trap(RT, "stream đang được tiêu thụ lồng nhau", span))?
                .clone();
            let f = args[0].clone();
            st.ops.push(match name {
                "map" => vis_core::value::StreamOp::Map(f),
                "filter_map" => vis_core::value::StreamOp::FilterMap(f),
                _ => vis_core::value::StreamOp::Filter(f),
            });
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(st))))
        }
        "take" | "skip" => {
            if args.len() != 1 {
                return Err(trap(RT, format!("`{name}` nhận 1 đối số"), span));
            }
            let n = match &args[0] {
                Value::Int(i) if *i >= 0 => *i as usize,
                _ => return Err(trap(RT, format!("`{name}` cần `int >= 0`"), span)),
            };
            let mut st = s
                .try_borrow()
                .map_err(|_| trap(RT, "stream đang được tiêu thụ lồng nhau", span))?
                .clone();
            // **ST-421b (VD-504)** — `take(0)` đánh dấu kết thúc ngay tại lúc dựng: `stream_next`
            // khỏi phải quét `ops` tìm `Take { left: 0 }` **mỗi** phần tử (O(#ops)/phần tử).
            st.ops.push(match name {
                "take" if n == 0 => {
                    st.done = true;
                    vis_core::value::StreamOp::Take { left: n }
                }
                "take" => vis_core::value::StreamOp::Take { left: n },
                _ => vis_core::value::StreamOp::Skip { left: n },
            });
            Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(st))))
        }
        "collect" => {
            if !args.is_empty() {
                return Err(trap(RT, "`collect` nhận 0 đối số", span));
            }
            let mut st = s
                .try_borrow_mut()
                .map_err(|_| trap(RT, "stream đang được tiêu thụ lồng nhau", span))?;
            let mut out = Vec::new();
            while let Some(v) = stream_next(host, &mut st, span)? {
                out.push(v);
            }
            Ok(Value::list(out))
        }
        "count" => {
            if !args.is_empty() {
                return Err(trap(RT, "`count` nhận 0 đối số", span));
            }
            let mut st = s
                .try_borrow_mut()
                .map_err(|_| trap(RT, "stream đang được tiêu thụ lồng nhau", span))?;
            let mut n: i64 = 0;
            while stream_next(host, &mut st, span)?.is_some() {
                n += 1;
            }
            Ok(Value::Int(n))
        }
        "first" => {
            if !args.is_empty() {
                return Err(trap(RT, "`first` nhận 0 đối số", span));
            }
            let mut st = s
                .try_borrow_mut()
                .map_err(|_| trap(RT, "stream đang được tiêu thụ lồng nhau", span))?;
            let v = stream_next(host, &mut st, span)?;
            Ok(Value::opt(v))
        }
        _ => thu_host(
            host,
            Value::Stream(s.clone()),
            name,
            args,
            span,
            format!("`stream` không có phương thức `{name}`"),
        ),
    }
}

fn stream_pull(src: &mut vis_core::value::StreamSrc) -> Option<Value> {
    match src {
        vis_core::value::StreamSrc::List { items, idx } => {
            if *idx < items.len() {
                let v = items[*idx].clone();
                *idx += 1;
                Some(v)
            } else {
                None
            }
        }
        vis_core::value::StreamSrc::Set { items, idx } => {
            if *idx < items.len() {
                let v = items.as_slice()[*idx].clone();
                *idx += 1;
                Some(v)
            } else {
                None
            }
        }
        vis_core::value::StreamSrc::Range {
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
                *cur += 1;
                Some(v)
            } else {
                None
            }
        }
    }
}

pub fn stream_next_rc(
    host: &mut dyn Host,
    s: &std::rc::Rc<std::cell::RefCell<vis_core::value::VisStream>>,
    span: Span,
) -> vis_core::trap::R<Option<Value>> {
    let mut st = s
        .try_borrow_mut()
        .map_err(|_| trap(RT, "stream đang được tiêu thụ lồng nhau", span))?;
    stream_next(host, &mut st, span)
}

pub(crate) fn stream_next(
    host: &mut dyn Host,
    st: &mut vis_core::value::VisStream,
    span: Span,
) -> vis_core::trap::R<Option<Value>> {
    if st.done {
        return Ok(None);
    }
    'outer: loop {
        let mut v = match stream_pull(&mut st.src) {
            Some(v) => v,
            None => {
                st.done = true;
                return Ok(None);
            }
        };
        // apply ops
        let mut i = 0usize;
        let mut hit_take_zero = false;
        while i < st.ops.len() {
            match &st.ops[i] {
                vis_core::value::StreamOp::Map(f) => {
                    v = host.call_1(f, v, span)?;
                }
                vis_core::value::StreamOp::FilterMap(f) => {
                    let k = host.call_1(f, v, span)?;
                    if let Some(payload) = k.opt_payload() {
                        v = payload.clone();
                    } else if k.is_none() {
                        continue 'outer;
                    } else {
                        return Err(trap(
                            RT,
                            format!("`filter_map` cần hàm trả `Option`, được `{}`", k.show()),
                            span,
                        ));
                    }
                }
                vis_core::value::StreamOp::Filter(f) => {
                    let keep = host.call_1(f, v.clone(), span)?;
                    if !keep.truthy(span)? {
                        continue 'outer;
                    }
                }
                vis_core::value::StreamOp::Skip { left } => {
                    if *left > 0 {
                        if let vis_core::value::StreamOp::Skip { left } = &mut st.ops[i] {
                            if *left > 0 {
                                *left -= 1;
                                continue 'outer;
                            }
                        }
                    }
                }
                vis_core::value::StreamOp::Take { .. } => {
                    if let vis_core::value::StreamOp::Take { left } = &mut st.ops[i] {
                        if *left == 0 {
                            st.done = true;
                            return Ok(None);
                        }
                        *left -= 1;
                        if *left == 0 {
                            hit_take_zero = true;
                        }
                    }
                }
            }
            i += 1;
        }
        if hit_take_zero {
            st.done = true;
        }
        return Ok(Some(v));
    }
}
