// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-814/815** — phương thức lõi `Option`/`Result`, tách khỏi `method.rs` (R1-mềm).

use super::*;

pub(super) fn option_method(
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
                return Err(trap_arity(
                    "unwrap_or",
                    "1",
                    0,
                    "`unwrap_or` cần 1 đối số",
                    span,
                ));
            };
            Ok(match payload {
                Some(v) if co => v,
                _ => d,
            })
        }
        "unwrap_or_else" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap_arity(
                    "unwrap_or_else",
                    "1",
                    0,
                    "`unwrap_or_else` cần 1 đối số",
                    span,
                ));
            };
            match payload {
                Some(v) if co => Ok(v),
                _ => host.call(&f, Vec::new(), span),
            }
        }
        "map" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap_arity("map", "1", 0, "`map` cần 1 đối số", span));
            };
            match payload {
                Some(v) if co => Ok(Value::some(host.call_1(&f, v, span)?)),
                _ => Ok(Value::none()),
            }
        }
        "and_then" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap_arity(
                    "and_then",
                    "1",
                    0,
                    "`and_then` cần 1 đối số",
                    span,
                ));
            };
            match payload {
                Some(v) if co => {
                    let k = host.call_1(&f, v, span)?;
                    if k.is_some() || k.is_none() {
                        Ok(k)
                    } else {
                        Err(trap_dich(
                            RT,
                            "`and_then` cần hàm trả `Option`",
                            span,
                            vis_diag::MsgId::CallbackReturn,
                            ["and_then_option".to_string(), k.show()],
                        ))
                    }
                }
                _ => Ok(Value::none()),
            }
        }
        "filter" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap_arity("filter", "1", 0, "`filter` cần 1 đối số", span));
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
                return Err(trap_arity("ok_or", "1", 0, "`ok_or` cần 1 đối số", span));
            };
            Ok(match payload {
                Some(v) if co => Value::ok(v),
                _ => Value::err(err),
            })
        }
        "unwrap" => match payload {
            Some(v) if co => Ok(v),
            _ => Err(vis_core::trap::trap_mau(
                crate::codes::RT,
                "t0559",
                span,
                &[],
            )),
        },
        "expect" => {
            let msg = match args.into_iter().next() {
                Some(Value::Str(m)) => m,
                Some(other) => {
                    return Err(trap_argtype(
                        "expect",
                        1,
                        "str",
                        other.show(),
                        "`expect` cần thông điệp `str`",
                        span,
                    ))
                }
                None => {
                    return Err(trap_arity(
                        "expect",
                        "1",
                        0,
                        "`expect` cần thông điệp `str`",
                        span,
                    ))
                }
            };
            match payload {
                Some(v) if co => Ok(v),
                _ => Err(trap(RT, msg, span)),
            }
        }
        other => Err(trap_dich(
            RT,
            format!("`Option` không có phương thức `{other}`"),
            span,
            vis_diag::MsgId::NoMethod,
            ["Option".to_string(), other.to_string()],
        )),
    }
}

/// **ST-815** — phương thức lõi `Result[T, E]` (`Ok`/`Err` là `Value::Enum`).
/// `context` giữ nguyên nhân dạng `Error{message, source: None, span: None}` (anyhow-style).
pub(super) fn result_method(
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
                return Err(trap_arity(
                    "unwrap_or",
                    "1",
                    0,
                    "`unwrap_or` cần 1 đối số",
                    span,
                ));
            };
            Ok(match payload {
                Some(v) if oker => v,
                _ => d,
            })
        }
        "unwrap_or_else" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap_arity(
                    "unwrap_or_else",
                    "1",
                    0,
                    "`unwrap_or_else` cần 1 đối số",
                    span,
                ));
            };
            match payload {
                Some(v) if oker => Ok(v),
                _ => host.call(&f, Vec::new(), span),
            }
        }
        "map" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap_arity("map", "1", 0, "`map` cần 1 đối số", span));
            };
            match payload {
                Some(v) if oker => Ok(Value::ok(host.call_1(&f, v, span)?)),
                Some(x) => Ok(Value::err(x)),
                None => Ok(Value::err(Value::Unit)),
            }
        }
        "map_err" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap_arity(
                    "map_err",
                    "1",
                    0,
                    "`map_err` cần 1 đối số",
                    span,
                ));
            };
            match payload {
                Some(v) if oker => Ok(Value::ok(v)),
                Some(x) => Ok(Value::err(host.call_1(&f, x, span)?)),
                None => Ok(Value::err(Value::Unit)),
            }
        }
        "and_then" => {
            let Some(f) = args.into_iter().next() else {
                return Err(trap_arity(
                    "and_then",
                    "1",
                    0,
                    "`and_then` cần 1 đối số",
                    span,
                ));
            };
            match payload {
                Some(v) if oker => {
                    let k = host.call_1(&f, v, span)?;
                    let la_result = matches!(&k, Value::Enum(en) if en.enum_name == "Result");
                    if la_result {
                        Ok(k)
                    } else {
                        Err(trap_dich(
                            RT,
                            "`and_then` cần hàm trả `Result`",
                            span,
                            vis_diag::MsgId::CallbackReturn,
                            ["and_then_result".to_string(), k.show()],
                        ))
                    }
                }
                Some(x) => Ok(Value::err(x)),
                None => Ok(Value::err(Value::Unit)),
            }
        }
        "context" => {
            let msg = match args.into_iter().next() {
                Some(Value::Str(m)) => m,
                Some(other) => {
                    return Err(trap_argtype(
                        "context",
                        1,
                        "str",
                        other.show(),
                        "`context` cần thông điệp `str`",
                        span,
                    ))
                }
                None => {
                    return Err(trap_arity(
                        "context",
                        "1",
                        0,
                        "`context` cần thông điệp `str`",
                        span,
                    ))
                }
            };
            match payload {
                Some(v) if oker => Ok(Value::ok(v)),
                Some(x) => {
                    // **ST-1411**: giữ nguyên nhân dạng `Error` trong trường `source` (chuỗi
                    // ngữ cảnh lồng nhau truy được); `message` vẫn gộp `msg: gốc` như cũ.
                    // **ST-1417**: kế thừa `kind`/`code` của `Error` gốc; nguồn không phải
                    // `Error` mang `kind = "context"`, `code = ""`.
                    let goc = nguyen_nhan(&x);
                    let (source, kind, code) = if la_ban_ghi_error(&x) {
                        let (k, ma) = match &x {
                            Value::Record(r) => {
                                let lay = |ten: &str| {
                                    r.fields.iter().find_map(|(n, v)| {
                                        if n == ten {
                                            if let Value::Str(s) = v {
                                                Some(s.clone())
                                            } else {
                                                None
                                            }
                                        } else {
                                            None
                                        }
                                    })
                                };
                                (
                                    lay("kind").unwrap_or_else(|| "error".to_string()),
                                    lay("code").unwrap_or_default(),
                                )
                            }
                            _ => unreachable!("đã kiểm Error"),
                        };
                        (Value::some(x.clone()), k, ma)
                    } else {
                        (Value::none(), "context".to_string(), String::new())
                    };
                    Ok(Value::err(Value::record(
                        "Error",
                        vec![
                            ("message".to_string(), Value::Str(format!("{msg}: {goc}"))),
                            ("source".to_string(), source),
                            ("span".to_string(), Value::none()),
                            ("kind".to_string(), Value::Str(kind)),
                            ("code".to_string(), Value::Str(code)),
                        ],
                    )))
                }
                None => Ok(Value::err(Value::ban_ghi_error(msg, None))),
            }
        }
        "unwrap" => match payload {
            Some(v) if oker => Ok(v),
            Some(x) => Err(vis_core::trap::trap_mau(
                crate::codes::RT,
                "t0560",
                span,
                std::slice::from_ref(&(x.show()).to_string()),
            )),
            None => Err(vis_core::trap::trap_mau(
                crate::codes::RT,
                "t0561",
                span,
                &[],
            )),
        },
        "unwrap_err" => match payload {
            Some(x) if co_loi => Ok(x),
            Some(v) => Err(vis_core::trap::trap_mau(
                crate::codes::RT,
                "t0562",
                span,
                std::slice::from_ref(&(v.show()).to_string()),
            )),
            None => Err(vis_core::trap::trap_mau(
                crate::codes::RT,
                "t0563",
                span,
                &[],
            )),
        },
        "expect" => {
            let msg = match args.into_iter().next() {
                Some(Value::Str(m)) => m,
                Some(other) => {
                    return Err(trap_argtype(
                        "expect",
                        1,
                        "str",
                        other.show(),
                        "`expect` cần thông điệp `str`",
                        span,
                    ))
                }
                None => {
                    return Err(trap_arity(
                        "expect",
                        "1",
                        0,
                        "`expect` cần thông điệp `str`",
                        span,
                    ))
                }
            };
            match payload {
                Some(v) if oker => Ok(v),
                Some(x) => Err(vis_core::trap::trap_mau(
                    crate::codes::RT,
                    "t0564",
                    span,
                    &[(msg).to_string(), (x.show()).to_string()],
                )),
                None => Err(trap(RT, msg, span)),
            }
        }
        other => Err(trap_dich(
            RT,
            format!("`Result` không có phương thức `{other}`"),
            span,
            vis_diag::MsgId::NoMethod,
            ["Result".to_string(), other.to_string()],
        )),
    }
}
