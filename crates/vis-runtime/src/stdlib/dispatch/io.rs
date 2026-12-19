// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 118 (VD-515)** — dispatch `std.io.*` (chỉ qua [`Host::io`](crate::builtin::Host::io)).
//!
//! `eprint`/`eprintln` ghi **stderr thật** của tiến trình (không đụng buffer `stdout` của
//! engine, nên không phá tính tất định của `print`); lỗi ghi ⇒ `Err(Error)`, không trap.
//! `is_tty` chỉ xét **stdout**: bị chuyển vào pipe/tệp ⇒ `false`.
//!
//! **ST-1387 (ADR-039 / 0.13-5c)**: thao tác terminal (`is_tty`, `read_line`, `read_stdin`)
//! cần `cap[Term]` dưới chế độ quyền ⇒ thiếu trap `VS0604`; `eprint`/`eprintln` (stderr chẩn
//! đoán/log) không phải quyền terminal nên không đòi `cap[Term]`.

use super::super::*;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::IoEprint => {
            let s = chuoi(name, &args[0], 0, span)?;
            let h = host.io().ok_or_else(|| khong_host(name, span))?;
            let r = h.eprint(s);
            hop_nhat_fs_ten(name, r.map(|()| Value::Unit), span)
        }
        StdId::IoEprintln => {
            let s = chuoi(name, &args[0], 0, span)?;
            let h = host.io().ok_or_else(|| khong_host(name, span))?;
            let r = h.eprintln(s);
            hop_nhat_fs_ten(name, r.map(|()| Value::Unit), span)
        }
        StdId::IoIsTty => {
            kiem_quyen(host.kiem_cap_term(), span)?;
            let h = host.io().ok_or_else(|| khong_host(name, span))?;
            Ok(Value::Bool(h.is_tty()))
        }
        StdId::IoReadStdin => {
            kiem_quyen(host.kiem_cap_term(), span)?;
            if host.sched().borrow().frame.enabled {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                    None,
                )));
            }
            let h = host.io().ok_or_else(|| khong_host(name, span))?;
            match h.read_stdin() {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {e}"),
                    None,
                ))),
            }
        }
        StdId::IoReadLine => {
            kiem_quyen(host.kiem_cap_term(), span)?;
            if host.sched().borrow().frame.enabled {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                    None,
                )));
            }
            let h = host.io().ok_or_else(|| khong_host(name, span))?;
            match h.read_line() {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {e}"),
                    None,
                ))),
            }
        }
        _ => unreachable!("dispatch::io::goi chỉ nhận StdId::Io*"),
    }
}
