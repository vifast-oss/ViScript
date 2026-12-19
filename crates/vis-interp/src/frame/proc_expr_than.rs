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
            // **0.13-1c**: chạy `defer` đang treo của call-frame trước khi rời (LIFO).
            let cf = frame.cur();
            cf.last = Some(Value::Enum(e));
            let defers = std::mem::take(&mut cf.defers);
            cf.defer_marks.clear();
            if !defers.is_empty() {
                cf.work.push(Work::FinishTry { span });
                cf.work.push(Work::RunDefers { defers, span });
            } else {
                let hs: Vec<u32> = {
                    cf.work.clear();
                    cf.loops.clear();
                    cf.scopes.split_off(0)
                };
                for h in hs.into_iter().rev() {
                    crate::rt::scope_abort_handle(it, h, span);
                }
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
