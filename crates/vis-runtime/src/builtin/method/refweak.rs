// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1369 (ADR-035 hướng A)** — phương thức lõi `ref[T]`/`weak[T]`.
//!
//! Ô nhớ là `Rc<RefCell<Value>>`; mọi thao tác dùng `try_borrow`/`try_borrow_mut` để lỗi mượn
//! động trả trap `VS0501` rõ ràng thay vì panic Rust. `weak[T]` chỉ nâng cấp được khi ô nhớ còn
//! sống (`upgrade` trả `None` sau khi `ref` cuối bị huỷ).

use super::*;

use std::cell::RefCell;
use std::rc::{Rc, Weak};

fn loi_dang_muon(span: Span, thao_tac: &str) -> Abort {
    vis_core::trap::trap_mau(RT, "t0626", span, &[thao_tac.to_string()])
}

/// Đọc bản sao giá trị trong ô `ref[T]`. Trả trap nếu ô đang bị mượn đột biến.
pub(super) fn doc_o(rc: &Rc<RefCell<Value>>, span: Span) -> vis_core::trap::R<Value> {
    match rc.try_borrow() {
        Ok(g) => Ok(g.clone()),
        Err(_) => Err(loi_dang_muon(span, "đọc")),
    }
}

/// Ghi đè giá trị vào ô `ref[T]`, trả bản cũ cho `replace` (hoặc `Unit` cho `set`).
fn ghi_o(rc: &Rc<RefCell<Value>>, v: Value, tra_cu: bool, span: Span) -> vis_core::trap::R<Value> {
    match rc.try_borrow_mut() {
        Ok(mut g) => {
            let cu = std::mem::replace(&mut *g, v);
            Ok(if tra_cu { cu } else { Value::Unit })
        }
        Err(_) => Err(loi_dang_muon(span, "ghi")),
    }
}

pub(super) fn ref_method(
    host: &mut dyn Host,
    rc: Rc<RefCell<Value>>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "get" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "get",
                    "0",
                    args.len(),
                    "`ref.get` nhận 0 đối số",
                    span,
                ));
            }
            doc_o(&rc, span)
        }
        "set" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "set",
                    "1",
                    args.len(),
                    "`ref.set` nhận 1 đối số",
                    span,
                ));
            }
            let v = args.into_iter().next().expect("đã kiểm args.len() == 1");
            ghi_o(&rc, v, false, span)
        }
        "replace" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "replace",
                    "1",
                    args.len(),
                    "`ref.replace` nhận 1 đối số",
                    span,
                ));
            }
            let v = args.into_iter().next().expect("đã kiểm args.len() == 1");
            ghi_o(&rc, v, true, span)
        }
        "weak" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "weak",
                    "0",
                    args.len(),
                    "`ref.weak` nhận 0 đối số",
                    span,
                ));
            }
            Ok(Value::Weak(Rc::downgrade(&rc)))
        }
        "is_alive" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "is_alive",
                    "0",
                    args.len(),
                    "`ref.is_alive` nhận 0 đối số",
                    span,
                ));
            }
            Ok(Value::Bool(true))
        }
        _ => thu_host(
            host,
            Value::Ref(rc),
            name,
            args,
            span,
            format!("`ref` không có phương thức `{name}`"),
        ),
    }
}

pub(super) fn weak_method(
    host: &mut dyn Host,
    w: Weak<RefCell<Value>>,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    match name {
        "upgrade" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "upgrade",
                    "0",
                    args.len(),
                    "`weak.upgrade` nhận 0 đối số",
                    span,
                ));
            }
            Ok(Value::opt(w.upgrade().map(Value::Ref)))
        }
        "is_alive" => {
            if !args.is_empty() {
                return Err(trap_arity(
                    "is_alive",
                    "0",
                    args.len(),
                    "`weak.is_alive` nhận 0 đối số",
                    span,
                ));
            }
            Ok(Value::Bool(w.strong_count() > 0))
        }
        _ => thu_host(
            host,
            Value::Weak(w),
            name,
            args,
            span,
            format!("`weak` không có phương thức `{name}`"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **ST-1369**: mượn đột biến đang giữ ⇒ `get`/`set` trả trap `VS0501`, không panic Rust.
    #[test]
    fn muon_dong_trap_khong_panic() {
        let sp = Span::new(0, 0);
        let rc = Rc::new(RefCell::new(Value::Int(7)));
        {
            let _giu = rc.borrow_mut();
            let e = doc_o(&rc, sp).expect_err("đang mượn phải lỗi");
            match e {
                Abort::Trap(t) => assert_eq!(t.code.short, "VS0501"),
                other => panic!("phải là trap: {other:?}"),
            }
            let e = ghi_o(&rc, Value::Int(8), false, sp).expect_err("đang mượn phải lỗi");
            match e {
                Abort::Trap(t) => assert_eq!(t.code.short, "VS0501"),
                other => panic!("phải là trap: {other:?}"),
            }
        }
        assert_eq!(doc_o(&rc, sp).expect("mượn xong đọc được").show(), "7");
    }

    /// **ST-1369**: `weak` sống khi còn `ref`, chết (`upgrade` None) khi `ref` cuối drop.
    #[test]
    fn weak_het_song_theo_ref() {
        let rc = Rc::new(RefCell::new(Value::Int(1)));
        let w = Rc::downgrade(&rc);
        assert_eq!(w.strong_count(), 1);
        assert_eq!(
            doc_o(&w.upgrade().expect("còn sống"), Span::new(0, 0))
                .unwrap()
                .show(),
            "1"
        );
        drop(rc);
        assert_eq!(w.strong_count(), 0);
        assert!(w.upgrade().is_none());
    }
}
