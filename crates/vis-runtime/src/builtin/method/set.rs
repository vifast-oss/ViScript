// SPDX-License-Identifier: MIT OR Apache-2.0
//! Phương thức lõi `set.*` (tách từ method.rs để giữ R1-mềm).

use vis_core::value::Value;
use vis_syntax::Span;

use super::{thu_host, trap_argtype, trap_arity, Host};

pub(super) fn set_method(
    host: &mut dyn Host,
    mut rc: std::rc::Rc<vis_core::value::VisSet>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "len" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "len",
                    "0",
                    args.len(),
                    "`len` nhận 0 đối số",
                    span,
                ));
            }
            Ok(Value::Int(rc.len() as i64))
        }
        "is_empty" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "is_empty",
                    "0",
                    args.len(),
                    "`is_empty` nhận 0 đối số",
                    span,
                ));
            }
            Ok(Value::Bool(rc.is_empty()))
        }
        "has" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "has",
                    "1",
                    args.len(),
                    "`has` nhận 1 đối số",
                    span,
                ));
            }
            Ok(Value::Bool(rc.contains(&args[0])))
        }
        "add" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "add",
                    "1",
                    args.len(),
                    "`add` nhận 1 đối số",
                    span,
                ));
            }
            let v = args.into_iter().next().unwrap();
            std::rc::Rc::make_mut(&mut rc).insert(v);
            Ok(Value::Set(rc))
        }
        "remove" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "remove",
                    "1",
                    args.len(),
                    "`remove` nhận 1 đối số",
                    span,
                ));
            }
            std::rc::Rc::make_mut(&mut rc).remove(&args[0]);
            Ok(Value::Set(rc))
        }
        "to_list" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "to_list",
                    "0",
                    args.len(),
                    "`to_list` nhận 0 đối số",
                    span,
                ));
            }
            let out = std::rc::Rc::try_unwrap(rc)
                .map(vis_core::value::VisSet::into_items)
                .unwrap_or_else(|r| r.as_slice().to_vec());
            Ok(Value::list(out))
        }
        "stream" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "stream",
                    "0",
                    args.len(),
                    "`stream` nhận 0 đối số",
                    span,
                ));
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
                return Err(trap_arity(
                    "union",
                    "1",
                    args.len(),
                    "`union` nhận 1 đối số",
                    span,
                ));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => {
                    return Err(trap_argtype(
                        "union",
                        1,
                        "set",
                        args[0].show(),
                        "`union` cần `set`",
                        span,
                    ))
                }
            };
            // **ST-865a**: lõi union một lượt (cấp đúng sức chứa, không clone-rồi-reserve).
            Ok(Value::Set(std::rc::Rc::new(rc.union_voi(other))))
        }
        "intersect" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "intersect",
                    "1",
                    args.len(),
                    "`intersect` nhận 1 đối số",
                    span,
                ));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => {
                    return Err(trap_argtype(
                        "intersect",
                        1,
                        "set",
                        args[0].show(),
                        "`intersect` cần `set`",
                        span,
                    ))
                }
            };
            // **ST-865a**: băm mỗi phần tử một lần (tra `other` + dựng chỉ mục kết quả).
            Ok(Value::Set(std::rc::Rc::new(rc.loc_giu(other, true))))
        }
        "diff" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "diff",
                    "1",
                    args.len(),
                    "`diff` nhận 1 đối số",
                    span,
                ));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => {
                    return Err(trap_argtype(
                        "diff",
                        1,
                        "set",
                        args[0].show(),
                        "`diff` cần `set`",
                        span,
                    ))
                }
            };
            Ok(Value::Set(std::rc::Rc::new(rc.loc_giu(other, false))))
        }
        // **ST-523a (VD-616)**: hiệu đối xứng — (A\B theo thứ tự A) ++ (B\A theo thứ tự B),
        // hai đoạn rời nhau nên `from_unique` dựng chỉ mục một lần.
        "symmetric_diff" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "symmetric_diff",
                    "1",
                    args.len(),
                    "`symmetric_diff` nhận 1 đối số",
                    span,
                ));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => {
                    return Err(trap_argtype(
                        "symmetric_diff",
                        1,
                        "set",
                        args[0].show(),
                        "`symmetric_diff` cần `set`",
                        span,
                    ))
                }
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
                return Err(trap_arity(
                    "is_subset",
                    "1",
                    args.len(),
                    "`is_subset` nhận 1 đối số",
                    span,
                ));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => {
                    return Err(trap_argtype(
                        "is_subset",
                        1,
                        "set",
                        args[0].show(),
                        "`is_subset` cần `set`",
                        span,
                    ))
                }
            };
            Ok(Value::Bool(rc.iter().all(|v| other.contains(v))))
        }
        "is_superset" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "is_superset",
                    "1",
                    args.len(),
                    "`is_superset` nhận 1 đối số",
                    span,
                ));
            }
            let other = match &args[0] {
                Value::Set(v) => v.as_ref(),
                _ => {
                    return Err(trap_argtype(
                        "is_superset",
                        1,
                        "set",
                        args[0].show(),
                        "`is_superset` cần `set`",
                        span,
                    ))
                }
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
