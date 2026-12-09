// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 134 (VD-532)** — `std.args`: wrapper mỏng quanh `vis_core::args` (thuần, không host).
//! Lỗi spec/argv là **dữ liệu** (`Err(Error)`), không trap.

use super::super::*;

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::ArgsParse => {
            let argv = ds_chuoi(name, &args[0], 0, span)?;
            let spec = ds_chuoi(name, &args[1], 1, span)?;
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
