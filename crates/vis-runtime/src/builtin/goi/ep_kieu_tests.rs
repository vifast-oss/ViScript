// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — test `ep_kieu` tách cơ cấu từ `builtin/goi.rs`.
use super::ep_kieu;
use vis_core::value::Value;
use vis_syntax::Span;

fn goi(ten: &str, v: Value) -> vis_core::trap::R<Value> {
    ep_kieu(ten, &[v], Span::new(0, 0))
}

fn ok(ten: &str, v: Value) -> Value {
    goi(ten, v).expect("không trap")
}

fn err(ten: &str, v: Value) -> (&'static str, String) {
    match goi(ten, v) {
        Err(vis_core::trap::Abort::Trap(t)) => (t.code.short, t.msg),
        other => panic!("trap mong đợi, được {other:?}"),
    }
}

#[test]
fn identity_va_bool() {
    assert_eq!(ok("int", Value::Int(-7)).show(), "-7");
    assert_eq!(ok("float", Value::Float(1.5)).show(), "1.5");
    assert_eq!(ok("int", Value::Bool(true)).show(), "1");
    assert_eq!(ok("int", Value::Bool(false)).show(), "0");
    assert_eq!(ok("float", Value::Bool(true)).show(), "1");
    assert_eq!(ok("float", Value::Bool(false)).show(), "0");
    assert_eq!(ok("float", Value::Int(3)).show(), "3");
    assert!(matches!(ok("int", Value::Int(-7)), Value::Int(_)));
    assert!(matches!(ok("float", Value::Int(3)), Value::Float(_)));
}

#[test]
fn float_sang_int_cat_ve_khong() {
    assert_eq!(ok("int", Value::Float(3.9)).show(), "3");
    assert_eq!(ok("int", Value::Float(-3.9)).show(), "-3");
    assert_eq!(
        ok("int", Value::Float(i64::MIN as f64)).show(),
        i64::MIN.to_string()
    );
    assert!(matches!(ok("int", Value::Float(3.9)), Value::Int(_)));
}

#[test]
fn float_sang_int_vuot_mien_la_vs0507() {
    for f in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        9_223_372_036_854_775_808.0,
        // làm tròn f64: +1 so với 2^63 vẫn dính biên, phải lùi rõ 1 ULP (2048)
        -9_223_372_036_854_778_000.0,
    ] {
        assert_eq!(err("int", Value::Float(f)).0, "VS0507", "f = {f}");
    }
}

#[test]
fn str_va_kieu_khac_bi_tu_choi_ro() {
    let (ma, msg) = err("int", Value::Str("42".into()));
    assert_eq!(ma, "VS0501");
    assert!(msg.contains("str.parse_int"), "{msg}");
    let (ma, msg) = err("float", Value::Str("1.5".into()));
    assert_eq!(ma, "VS0501");
    assert!(msg.contains("str.parse_float"), "{msg}");
    assert_eq!(err("int", Value::Unit).0, "VS0501");
}

/// **ST-1292** — `path(str) -> path` ở runtime: chỉ nhận `str`; sai kiểu/arity ⇒ `VS0501`.
#[test]
fn ep_path_str_va_phong_thu_runtime() {
    let sp = Span::new(0, 0);
    let ok = super::than::ep_path(&[Value::Str("a/b".into())], sp).expect("str phải thành path");
    assert!(matches!(ok, Value::Path(p) if p == "a/b"));
    let trap = |args: &[Value]| match super::than::ep_path(args, sp) {
        Err(vis_core::trap::Abort::Trap(t)) => (t.code.short, t.msg),
        other => panic!("trap mong đợi, được {other:?}"),
    };
    let (ma, msg) = trap(&[Value::Int(1)]);
    assert_eq!(ma, "VS0501");
    assert!(msg.contains("str"), "{msg}");
    let (ma, msg) = trap(&[Value::Path("a".into())]);
    assert_eq!(ma, "VS0501");
    assert!(msg.contains("str"), "{msg}");
    let (ma, msg) = trap(&[]);
    assert_eq!(ma, "VS0501");
    assert!(msg.contains("1 đối số"), "{msg}");
    let (ma, _) = trap(&[Value::Str("a".into()), Value::Str("b".into())]);
    assert_eq!(ma, "VS0501");
}
