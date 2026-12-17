// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 134 (VD-532)** — `std.args`: wrapper mỏng quanh `vis_core::args` (thuần, không host).
//! Lỗi spec/argv là **dữ liệu** (`Err(Error)`), không trap.

use super::super::*;

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::ArgsParse => {
            let argv = match ds_chuoi_kq(name, &args[0], 0, span)? {
                Ok(v) => v,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            let spec = match ds_chuoi_kq(name, &args[1], 1, span)? {
                Ok(v) => v,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            match vis_core::args::parse(&argv, &spec) {
                Ok(v) => Ok(Value::ok(v)),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(e, None))),
            }
        }
        StdId::ArgsHelp => {
            let program = chuoi(name, &args[0], 0, span)?;
            let spec = ds_chuoi(name, &args[1], 1, span)?;
            Ok(Value::Str(vis_core::args::help(program, &spec)))
        }
        _ => unreachable!("dispatch::args::goi chỉ nhận StdId::Args*"),
    }
}

fn ds_chuoi(name: &str, v: &Value, i: usize, span: Span) -> Result<Vec<String>, Abort> {
    let xs = danh_sach(name, v, i, span)?;
    let mut out = Vec::with_capacity(xs.len());
    for (j, x) in xs.iter().enumerate() {
        out.push(chuoi(name, x, j + 1, span)?.to_string());
    }
    Ok(out)
}

/// **ST-1245** — như `ds_chuoi` nhưng lỗi phần tử trả `Err(String)` cho hàm `Result` (`args.parse`).
fn ds_chuoi_kq(
    name: &str,
    v: &Value,
    i: usize,
    span: Span,
) -> Result<Result<Vec<String>, String>, Abort> {
    let xs = danh_sach(name, v, i, span)?;
    let mut out = Vec::with_capacity(xs.len());
    for (j, x) in xs.iter().enumerate() {
        let Value::Str(s) = x else {
            return Ok(Err(format!(
                "`{name}`: phần tử {j} phải là `str`, được `{}`",
                x.show()
            )));
        };
        out.push(s.clone());
    }
    Ok(Ok(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1245_args_parse_phan_tu_sai_kieu_la_err() {
        for (argv, spec) in [
            (vec![Value::Int(1)], vec![Value::Str("v:flag".into())]),
            (vec![Value::Str("-v".into())], vec![Value::Int(2)]),
        ] {
            let v = goi(
                StdId::ArgsParse,
                &[Value::list(argv), Value::list(spec)],
                Span::default(),
            )
            .unwrap();
            match v {
                Value::Enum(e) if e.variant == "Err" => {
                    let msg = e.args[0].show();
                    assert!(msg.contains("phải là `str`"), "{msg}");
                }
                other => panic!("args.parse phải trả Err dữ liệu, được {other:?}"),
            }
        }
    }
}
