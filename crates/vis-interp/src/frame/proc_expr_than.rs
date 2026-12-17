// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — arm `Work::ApplyTry` tách cơ cấu từ `frame/proc_expr.rs`.
use super::*;

pub(super) fn apply_try<'a>(it: &mut Interp<'a>, frame: &mut IFrame<'a>, span: Span) -> R<()> {
    let v = frame.pop_val()?;
    match v {
        Value::Enum(e) if e.enum_name == "Option" && e.variant == "Some" && e.args.len() == 1 => {
            frame.push_val(e.args.get(0).expect("độ dài 1").clone());
        }
        Value::Enum(e) if e.enum_name == "Result" && e.variant == "Ok" && e.args.len() == 1 => {
            frame.push_val(e.args.get(0).expect("độ dài 1").clone());
        }
        Value::Enum(e) => {
            // Trả sớm từ khung hiện tại (khớp `Instr::Try` của VM): bỏ mọi
            // continuation còn lại của khung ⇒ side-effect sau `?` KHÔNG chạy.
            // **ST-844c3 (audit B2)**: `?` xuyên `scope:` cũng phải huỷ mọi scope
            // còn mở của call-frame, như `Work::DoReturn` và `Instr::Try` của VM.
            let hs: Vec<u32> = {
                let cf = frame.cur();
                cf.last = Some(Value::Enum(e));
                cf.work.clear();
                cf.loops.clear();
                cf.scopes.split_off(0)
            };
            for h in hs.into_iter().rev() {
                crate::rt::scope_abort_handle(it, h, span);
            }
        }
        other => {
            return Err(Abort::Trap(Trap::mau(
                RT,
                "t0585",
                span,
                std::slice::from_ref(&(other.show()).to_string()),
            )))
        }
    }
    Ok(())
}
