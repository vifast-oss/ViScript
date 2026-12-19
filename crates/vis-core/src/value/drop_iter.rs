// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1407 (0.15-1A)** — `Drop` lặp cho các payload chứa `Value` (`VisList`/`VisMap`/`VisSet`/
//! `VisRecord`/`VisEnum`/`VisRef`) để giải phóng đồ thị lồng sâu trên stack nhỏ (1 MiB) mà
//! không tràn call stack.
//!
//! `Value` **không** tự cài `Drop` (giữ nguyên mẫu khớp sở hữu ở mọi nơi và `size_of == 32`);
//! thay vào đó payload của các biến thể chứa con có `Drop` riêng. Khi `Rc` cuối rụng, payload
//! lấy các `Value` con ra, đẩy các con **còn là container** vào worklist lặp; con vô hướng được
//! thả ngay (không cấp worklist cho list phẳng). Với container con duy nhất, lấy nội dung ra qua
//! `take_*`/`into_parts` rồi thả payload rỗng — không gọi đệ quy destructor của nó.
//!
//! `Rc` dùng chung (`strong_count > 1`) chỉ giảm refcount như cũ; chu trình `Rc` (ref tự trỏ/
//! closure–env) không do `Drop` xử lý mà do `CycleTracker` thu (ST-1425 theo dõi cả `Ref`).

use std::rc::Rc;

use super::{EnumArgs, Value, VisEnum, VisList, VisMap, VisRecord, VisRef, VisSet};

/// `true` nếu `Value` là container có thể chứa `Value` con (cần đi vào worklist).
fn la_con(v: &Value) -> bool {
    matches!(
        v,
        Value::List(_)
            | Value::Map(_)
            | Value::Set(_)
            | Value::Record(_)
            | Value::Enum(_)
            | Value::Ref(_)
    )
}

/// Thả một tập `Value` bằng worklist lặp: con vô hướng thả ngay, con container đẩy vào stack.
fn drop_nhieu<I: IntoIterator<Item = Value>>(ds: I) {
    let mut stack: Vec<Value> = Vec::new();
    for v in ds {
        if la_con(&v) {
            stack.push(v);
        }
    }
    while let Some(v) = stack.pop() {
        xu_ly(v, &mut stack);
    }
}

/// Xử lý một `Value` container đã tách khỏi chủ: lấy con nếu `Rc` duy nhất rồi đẩy con container
/// vào `stack`; `Rc` chia sẻ chỉ giảm refcount (payload sống tiếp ở chủ khác).
fn xu_ly(v: Value, stack: &mut Vec<Value>) {
    match v {
        Value::List(rc) => {
            if let Ok(mut l) = Rc::try_unwrap(rc) {
                let items = l.take_items();
                drop(l);
                day_con(items, stack);
            }
        }
        Value::Map(rc) => {
            if let Ok(mut m) = Rc::try_unwrap(rc) {
                let entries = m.take_entries();
                drop(m);
                for (k, val) in entries {
                    if la_con(&k) {
                        stack.push(k);
                    }
                    if la_con(&val) {
                        stack.push(val);
                    }
                }
            }
        }
        Value::Set(rc) => {
            if let Ok(mut s) = Rc::try_unwrap(rc) {
                let items = s.take_items();
                drop(s);
                day_con(items, stack);
            }
        }
        Value::Record(rc) => {
            if let Ok(r) = Rc::try_unwrap(rc) {
                let (_, fields) = r.into_parts();
                for (_, val) in fields {
                    if la_con(&val) {
                        stack.push(val);
                    }
                }
            }
        }
        Value::Enum(rc) => {
            if let Ok(e) = Rc::try_unwrap(rc) {
                let (_, _, args) = e.into_parts();
                day_con(args, stack);
            }
        }
        Value::Ref(rc) => {
            if let Ok(mut r) = Rc::try_unwrap(rc) {
                let inner = r.take_inner();
                drop(r);
                if la_con(&inner) {
                    stack.push(inner);
                }
            }
        }
        _ => {}
    }
}

fn day_con<I: IntoIterator<Item = Value>>(ds: I, stack: &mut Vec<Value>) {
    for v in ds {
        if la_con(&v) {
            stack.push(v);
        }
    }
}

impl Drop for VisList {
    fn drop(&mut self) {
        if self.items.is_empty() {
            return;
        }
        let items = self.take_items();
        drop_nhieu(items);
    }
}

impl Drop for VisMap {
    fn drop(&mut self) {
        let entries = self.take_entries();
        if entries.is_empty() {
            return;
        }
        drop_nhieu(entries.into_iter().flat_map(|(k, v)| [k, v]));
    }
}

impl Drop for VisSet {
    fn drop(&mut self) {
        let items = self.take_items();
        if items.is_empty() {
            return;
        }
        drop_nhieu(items);
    }
}

impl Drop for VisRecord {
    fn drop(&mut self) {
        if self.fields.is_empty() {
            return;
        }
        let fields = std::mem::take(&mut self.fields);
        drop_nhieu(fields.into_iter().map(|(_, v)| v));
    }
}

impl Drop for VisEnum {
    fn drop(&mut self) {
        if self.args.is_empty() {
            return;
        }
        let args = std::mem::replace(&mut self.args, EnumArgs::Zero).into_vec();
        drop_nhieu(args);
    }
}

impl Drop for VisRef {
    fn drop(&mut self) {
        let inner = self.take_inner();
        if la_con(&inner) {
            drop_nhieu(std::iter::once(inner));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Name, VisRecord};

    /// Dựng chuỗi lồng sâu theo kiểu chỉ định rồi drop trên thread stack 1 MiB — trước ST-1407
    /// `Rc<Vec<Value>>`/map/record/enum/ref đệ quy làm tràn stack (Windows 1 MiB đã lộ ở 5.000).
    fn thu_drop_stack_1m(
        ten: &str,
        depth: usize,
        mut tao: impl FnMut(Value) -> Value + Send + 'static,
    ) {
        let h = std::thread::Builder::new()
            .name(format!("drop-{ten}"))
            .stack_size(1024 * 1024)
            .spawn(move || {
                let mut v = Value::Int(7);
                for _ in 0..depth {
                    v = tao(v);
                }
                drop(v);
            })
            .expect("spawn");
        h.join()
            .unwrap_or_else(|_| panic!("{ten}: drop {depth} sâu panic/tràn stack"));
    }

    #[test]
    fn drop_lap_list_50k_stack_1m() {
        thu_drop_stack_1m("list", 50_000, |v| Value::list(vec![v]));
    }

    #[test]
    fn drop_lap_map_50k_stack_1m() {
        thu_drop_stack_1m("map", 50_000, |v| {
            Value::Map(Rc::new(VisMap::from_pairs(vec![(Value::Int(0), v)])))
        });
    }

    #[test]
    fn drop_lap_set_20k_stack_1m() {
        thu_drop_stack_1m("set", 20_000, |v| Value::set(vec![v]));
    }

    #[test]
    fn drop_lap_record_50k_stack_1m() {
        thu_drop_stack_1m("record", 50_000, |v| {
            Value::Record(Rc::new(VisRecord {
                name: Name::new("R"),
                fields: vec![("x".to_string(), v)],
            }))
        });
    }

    #[test]
    fn drop_lap_enum_50k_stack_1m() {
        thu_drop_stack_1m("enum", 50_000, |v| Value::enum_val("E", "V", vec![v]));
    }

    #[test]
    fn drop_lap_ref_50k_stack_1m() {
        thu_drop_stack_1m("ref", 50_000, Value::new_ref);
    }

    /// DAG chia sẻ: cùng một list con xuất hiện nhiều nơi; drop cha chỉ giảm refcount, bản còn lại
    /// vẫn dùng được; drop bản cuối mới giải phóng (không double-free/đệ quy).
    #[test]
    fn drop_dag_chia_se_giam_refcount_dung() {
        let con = Value::list(vec![Value::Int(1), Value::Int(2)]);
        let cha = Value::list(vec![con.clone(), Value::list(vec![con.clone()])]);
        drop(cha);
        assert_eq!(con.show(), "[1, 2]");
        drop(con);
    }
}
