// SPDX-License-Identifier: MIT OR Apache-2.0
//! Khớp **pattern** (ST-13b/ST-15b) — tách khỏi `interp.rs` cho gọn (R1 ≤ 1.500 dòng).

use crate::interp::{lit_value, Interp};
use crate::value::{Env, Value};
use vis_hir::HPat;

/// Khớp pattern và ghi binding vào `env` — **một nguồn** cho `Interp` và frame
/// (`VD-571`): `Or` hoàn nguyên nhánh sai, `Ctor` so đúng tên biến thể, list/record/range
/// giữ nguyên ngữ nghĩa cũ.
pub(crate) fn khop_pat(pat: &HPat, v: &Value, env: &Env) -> bool {
    match pat {
        HPat::Wild { .. } | HPat::Rest { .. } => true,
        HPat::Bind { sym, .. } => {
            env.borrow_mut().insert(*sym, v.clone());
            true
        }
        HPat::Lit { lit, .. } => lit_value(lit).map(|l| l.eq_value(v)).unwrap_or(false),
        HPat::Or { alts, .. } => {
            for a in alts {
                let snap = env.borrow().clone();
                if khop_pat(a, v, env) {
                    return true;
                }
                *env.borrow_mut() = snap;
            }
            false
        }
        HPat::Ctor { path, args, .. } => {
            let name = path.last().cloned().unwrap_or_default();
            let low = name.to_ascii_lowercase();
            match v {
                Value::Enum(__en) => {
                    let (_, variant, vargs) = (&__en.enum_name, &__en.variant, &__en.args);
                    {
                        if variant != &name {
                            return false;
                        }
                        khop_all(args, vargs, env)
                    }
                }
                Value::Bool(b) => match low.as_str() {
                    "true" => *b,
                    "false" => !*b,
                    _ => false,
                },
                _ => false,
            }
        }
        HPat::Tuple { items, .. } => match v {
            Value::Unit if items.is_empty() => true,
            Value::List(xs) if xs.len() == items.len() => items
                .iter()
                .zip(xs.iter())
                .all(|(p, x)| khop_pat(p, x, env)),
            _ => false,
        },
        HPat::List { items, rest, .. } => match v {
            Value::List(xs) if xs.len() >= items.len() => {
                for (p, x) in items.iter().zip(xs.iter()) {
                    if !khop_pat(p, x, env) {
                        return false;
                    }
                }
                if let Some(r) = rest {
                    let tail = Value::list(xs[items.len()..].to_vec());
                    khop_pat(r, &tail, env)
                } else {
                    xs.len() == items.len()
                }
            }
            _ => false,
        },
        HPat::Record { fields, .. } => match v {
            Value::Record(r) => {
                let vfields = &r.fields;
                for (n, sub) in fields {
                    if n.is_empty() {
                        continue;
                    }
                    let Some((_, val)) = vfields.iter().find(|(f, _)| f == n) else {
                        return false;
                    };
                    if let Some(p) = sub {
                        if !khop_pat(p, val, env) {
                            return false;
                        }
                    }
                }
                true
            }
            _ => false,
        },
        HPat::Range {
            lo, hi, inclusive, ..
        } => {
            let lit_of = |p: &HPat| -> Option<Value> {
                if let HPat::Lit { lit, .. } = p {
                    lit_value(lit).ok()
                } else {
                    None
                }
            };
            // **ST-784**: `18..` — đầu mút trên **mở** (None). Đầu dưới luôn có theo văn phạm,
            // nhưng xử lý đối xứng để không phụ thuộc chi tiết parser.
            let a0 = match lo {
                None => None,
                Some(p) => match lit_of(p) {
                    Some(v) => Some(v),
                    None => return false,
                },
            };
            let b0 = match hi {
                None => None,
                Some(p) => match lit_of(p) {
                    Some(v) => Some(v),
                    None => return false,
                },
            };
            let ok_lo = match &a0 {
                None => true,
                Some(a0) => match v.cmp_value(a0) {
                    Some(o) => o != std::cmp::Ordering::Less,
                    None => return false,
                },
            };
            let ok_hi = match &b0 {
                None => true,
                Some(b0) => match v.cmp_value(b0) {
                    Some(o) if *inclusive => o != std::cmp::Ordering::Greater,
                    Some(o) => o == std::cmp::Ordering::Less,
                    None => return false,
                },
            };
            ok_lo && ok_hi
        }
    }
}

pub(crate) fn khop_all(pats: &[HPat], vals: &[Value], env: &Env) -> bool {
    if pats.len() != vals.len() {
        return false;
    }
    pats.iter()
        .zip(vals.iter())
        .all(|(p, v)| khop_pat(p, v, env))
}

impl<'a> Interp<'a> {
    pub(crate) fn bind_pat(&mut self, pat: &HPat, v: &Value) {
        let _ = self.bind_pat_bool(pat, v);
    }

    /// Khớp pattern và **ghi** binding; `false` ⇒ đã hoàn nguyên môi trường nhánh `Or`.
    pub(crate) fn bind_pat_bool(&mut self, pat: &HPat, v: &Value) -> bool {
        khop_pat(pat, v, &self.env)
    }
}

#[cfg(test)]
mod s173_tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    use vis_hir::{Lit, LitKind};
    use vis_syntax::Span;

    fn env() -> Env {
        Rc::new(RefCell::new(HashMap::new()))
    }
    fn s() -> Span {
        Span::default()
    }
    fn bind(sym: u32, name: &str) -> HPat {
        HPat::Bind {
            name: name.into(),
            span: s(),
            sym,
        }
    }
    fn lit(text: &str) -> HPat {
        HPat::Lit {
            lit: Lit {
                kind: LitKind::Int,
                text: text.into(),
            },
            span: s(),
        }
    }

    #[test]
    fn or_hoan_nguyen_nhanh_sai() {
        let e = env();
        let pat = HPat::Or {
            alts: vec![
                HPat::Tuple {
                    items: vec![bind(1, "a"), lit("9")],
                    span: s(),
                },
                bind(2, "b"),
            ],
            span: s(),
        };
        assert!(khop_pat(&pat, &Value::Int(5), &e));
        let m = e.borrow();
        assert!(!m.contains_key(&1), "nhánh Or sai phải hoàn nguyên `a`");
        assert!(matches!(m.get(&2), Some(Value::Int(5))));
    }

    #[test]
    fn list_rest_record_range_ctor() {
        let e = env();
        let pat = HPat::List {
            items: vec![bind(1, "h")],
            rest: Some(Box::new(bind(2, "t"))),
            span: s(),
        };
        assert!(khop_pat(
            &pat,
            &Value::list(vec![Value::Int(1), Value::Int(2), Value::Int(3)]),
            &e
        ));
        {
            let m = e.borrow();
            assert!(matches!(m.get(&1), Some(Value::Int(1))));
            match m.get(&2) {
                Some(Value::List(xs)) => assert_eq!(xs.len(), 2),
                other => panic!("rest phải list 2 phần tử, được {other:?}"),
            }
        }

        let e2 = env();
        let rec = HPat::Record {
            name: Some("R".into()),
            fields: vec![("x".into(), Some(bind(3, "x")))],
            open: false,
            span: s(),
        };
        let v = Value::record("R", vec![("x".into(), Value::Int(4))]);
        assert!(khop_pat(&rec, &v, &e2));
        assert!(matches!(e2.borrow().get(&3), Some(Value::Int(4))));

        let e3 = env();
        let range = HPat::Range {
            lo: Some(Box::new(lit("1"))),
            hi: Some(Box::new(lit("5"))),
            inclusive: true,
            span: s(),
        };
        assert!(khop_pat(&range, &Value::Int(5), &e3));
        assert!(!khop_pat(&range, &Value::Int(6), &e3));

        let e4 = env();
        let t = HPat::Ctor {
            path: vec!["true".into()],
            args: vec![],
            span: s(),
        };
        assert!(khop_pat(&t, &Value::Bool(true), &e4));
        assert!(!khop_pat(&t, &Value::Bool(false), &e4));
    }
}
