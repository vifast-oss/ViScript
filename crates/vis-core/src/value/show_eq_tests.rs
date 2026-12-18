// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

fn dag_list_voi_day(depth: usize, day: i64) -> Value {
    let mut x = Value::list(vec![Value::Int(day)]);
    for _ in 0..depth {
        x = Value::list(vec![x.clone(), x.clone()]);
    }
    x
}

fn dag_list(depth: usize) -> Value {
    dag_list_voi_day(depth, 1)
}

fn dag_map_voi(depth: usize, lech: bool) -> Value {
    let mut m = Value::map(
        (0..8)
            .map(|i| (Value::Str(format!("k{i}")), Value::Int(i)))
            .collect(),
    );
    for lv in 0..depth {
        let mut pairs: Vec<(Value, Value)> = vec![
            (Value::Str("a".into()), m.clone()),
            (Value::Str("b".into()), m.clone()),
        ];
        for i in 0..6 {
            let val = if lech && lv == depth - 1 && i == 0 {
                Value::Int(999)
            } else {
                Value::Int(i)
            };
            pairs.push((Value::Str(format!("pad{lv}_{i}")), val));
        }
        m = Value::map(pairs);
    }
    m
}

fn dag_map(depth: usize) -> Value {
    dag_map_voi(depth, false)
}

fn dag_set(depth: usize) -> Value {
    let mut x = Value::set(vec![Value::list(vec![Value::Int(1)])]);
    for _ in 0..depth {
        x = Value::set(vec![Value::map(vec![(Value::Str("x".into()), x.clone())])]);
    }
    x
}

#[test]
fn st928_dag_list_map_set_khong_mu() {
    let a = dag_list(24);
    let b = dag_list(24);
    assert!(a.eq_value(&b) && b.eq_value(&a));
    let khac = dag_list_voi_day(24, 2);
    assert!(!a.eq_value(&khac) && !khac.eq_value(&a));

    let a = dag_map(14);
    let b = dag_map(14);
    assert!(a.eq_value(&b) && b.eq_value(&a));
    let khac = dag_map_voi(14, true);
    assert!(!a.eq_value(&khac) && !khac.eq_value(&a));

    let a = dag_set(14);
    let b = dag_set(14);
    assert!(a.eq_value(&b) && b.eq_value(&a));
    assert_eq!(bam_khoa(&a), bam_khoa(&b));
    assert!(bam_khoa(&a).is_some());

    let a = dag_list(24);
    let b = dag_list(24);
    assert!(bam_khoa(&a).is_some() && bam_khoa(&a) == bam_khoa(&b));
    let a = dag_map(14);
    let b = dag_map(14);
    assert!(bam_khoa(&a).is_some() && bam_khoa(&a) == bam_khoa(&b));
}

#[test]
fn st928_cung_rc_chua_nan_van_false_va_thu_tu_khoa() {
    let x = Value::list(vec![Value::Float(f64::NAN)]);
    assert!(!x.eq_value(&x.clone()), "cùng Rc nhưng NaN vẫn false");
    assert!(!x.eq_value(&x));

    let dup = Value::record(
        "",
        vec![("a".into(), Value::Int(1)), ("a".into(), Value::Int(1))],
    );
    let nodup = Value::record(
        "",
        vec![("a".into(), Value::Int(1)), ("b".into(), Value::Int(1))],
    );
    for _ in 0..2 {
        assert!(dup.eq_value(&nodup));
        assert!(!nodup.eq_value(&dup));
    }
    assert_eq!(bam_khoa(&dup), None);
}

fn oracle_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Percent(x), Value::Float(y)) | (Value::Float(y), Value::Percent(x)) => *x == *y,
        (Value::Int(x), Value::Float(y)) | (Value::Float(y), Value::Int(x)) => (*x as f64) == *y,
        (Value::Float(x), Value::Float(y)) => x == y,
        (Value::List(x), Value::List(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(u, v)| oracle_eq(u, v))
        }
        (Value::Set(x), Value::Set(y)) => {
            x.len() == y.len() && x.iter().all(|u| y.iter().any(|v| oracle_eq(u, v)))
        }
        (Value::Map(x), Value::Map(y)) => {
            fn gop(m: &VisMap) -> Vec<&(Value, Value)> {
                let mut out: Vec<&(Value, Value)> = Vec::new();
                for e in m.iter() {
                    if let Some(p) = out.iter_mut().find(|p| oracle_eq(&p.0, &e.0)) {
                        *p = e;
                    } else {
                        out.push(e);
                    }
                }
                out
            }
            let (ga, gb) = (gop(x), gop(y));
            ga.len() == gb.len()
                && ga.iter().all(|(k, v)| {
                    gb.iter()
                        .any(|(k2, v2)| oracle_eq(k, k2) && oracle_eq(v, v2))
                })
        }
        (Value::Record(x), Value::Record(y)) => {
            x.fields.len() == y.fields.len()
                && x.fields
                    .iter()
                    .all(|(n, v)| y.fields.iter().any(|(n2, v2)| n == n2 && oracle_eq(v, v2)))
        }
        (Value::Enum(x), Value::Enum(y)) => {
            x.enum_name == y.enum_name
                && x.variant == y.variant
                && x.args.len() == y.args.len()
                && x.args
                    .iter()
                    .zip(y.args.iter())
                    .all(|(u, v)| oracle_eq(u, v))
        }
        (Value::Int(x), Value::Int(y)) => x == y,
        (Value::Size(x), Value::Size(y)) | (Value::Duration(x), Value::Duration(y)) => x == y,
        (Value::Percent(x), Value::Percent(y)) => x == y,
        (Value::Str(x), Value::Str(y)) | (Value::Path(x), Value::Path(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Char(x), Value::Char(y)) => x == y,
        (Value::Bytes(x), Value::Bytes(y)) => x == y,
        (Value::Unit, Value::Unit) => true,
        _ => false,
    }
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.0 >> 33
    }
}

fn sinh_gia_tri(rng: &mut Lcg, depth: usize, kho: &mut Vec<Value>) -> Value {
    if depth == 0 || rng.next().is_multiple_of(4) {
        return match rng.next() % 10 {
            0 => Value::Int((rng.next() % 3) as i64 - 1),
            1 => Value::Float(match rng.next() % 4 {
                0 => f64::NAN,
                1 => 0.0,
                2 => -0.0,
                _ => (rng.next() % 3) as f64 - 1.0,
            }),
            2 => Value::Percent(match rng.next() % 3 {
                0 => 0.5,
                1 => 1.0,
                _ => f64::NAN,
            }),
            3 => {
                let s = ["a", "b", "x"][(rng.next() as usize) % 3];
                Value::Str(s.to_string())
            }
            4 => Value::Bool(rng.next().is_multiple_of(2)),
            5 => Value::Unit,
            6 => Value::Char(if rng.next().is_multiple_of(2) {
                'a'
            } else {
                'b'
            }),
            7 => Value::Bytes(vec![(rng.next() % 3) as u8]),
            8 => Value::Size((rng.next() % 3) as i64),
            _ => Value::Duration((rng.next() % 3) as i64),
        };
    }
    if !kho.is_empty() && rng.next().is_multiple_of(4) {
        return kho[(rng.next() as usize) % kho.len()].clone();
    }
    let n = (rng.next() % 4) as usize;
    let v = match rng.next() % 5 {
        0 => Value::list((0..n).map(|_| sinh_gia_tri(rng, depth - 1, kho)).collect()),
        1 => Value::set((0..n).map(|_| sinh_gia_tri(rng, depth - 1, kho)).collect()),
        2 => {
            let pairs = (0..n)
                .map(|_| {
                    (
                        sinh_gia_tri(rng, depth - 1, kho),
                        sinh_gia_tri(rng, depth - 1, kho),
                    )
                })
                .collect();
            Value::map(pairs)
        }
        3 => {
            let fs: Vec<(String, Value)> = (0..n)
                .map(|_i| {
                    let ten = match rng.next() % 3 {
                        0 => "a",
                        1 => "b",
                        _ => "c",
                    };
                    (ten.to_string(), sinh_gia_tri(rng, depth - 1, kho))
                })
                .collect();
            Value::record(
                if rng.next().is_multiple_of(2) {
                    ""
                } else {
                    "R"
                },
                fs,
            )
        }
        _ => {
            if rng.next().is_multiple_of(2) {
                Value::some(sinh_gia_tri(rng, depth - 1, kho))
            } else {
                Value::none()
            }
        }
    };
    if kho.len() < 400 {
        kho.push(v.clone());
    }
    v
}

/// **ST-1299**: băm chuỗi nhanh vẫn giữ hợp đồng `bam_str == bam_khoa(Str)` và `eq ⇒ cùng
/// băm` cho mọi độ dài (rỗng, ≤ 8 B, > 8 B, UTF-8 nhiều byte), `Path` cùng đường băm riêng.
#[test]
fn st1299_bam_chuoi_nhat_quan_moi_do_dai() {
    for s in [
        "",
        "a",
        "id",
        "v",
        "k19999",
        "12345678",
        "123456789",
        "một chuỗi tiếng Việt dài hơn tám byte",
        "ế",
        "😀abc",
    ] {
        let a = Value::Str(s.to_string());
        let b = Value::Str(String::from(s));
        assert_eq!(bam_khoa(&a), Some(bam_str(s)));
        assert_eq!(bam_khoa(&a), bam_khoa(&b));
        // Str ≠ Path: tag khác nhau ⇒ băm khác nhau (cùng thứ tự, không phụ thuộc độ dài).
        let hs = bam_khoa(&Value::Str(s.to_string())).expect("str băm được");
        let hp = bam_khoa(&Value::Path(s.to_string())).expect("path băm được");
        assert_ne!(hs, hp, "tag Str/Path phải tách nhau: {s:?}");
    }
}

#[test]
fn st928_oracle_differential() {
    let mut rng = Lcg(0x5eed_9280_1234_abcd);
    let mut kho = Vec::new();
    let mut vals = Vec::new();
    for _ in 0..180 {
        vals.push(sinh_gia_tri(&mut rng, 3, &mut kho));
    }
    for a in &vals {
        for b in &vals {
            let got = a.eq_value(b);
            let want = oracle_eq(a, b);
            assert_eq!(got, want, "lệch oracle: {a:?} vs {b:?}");
            if want {
                assert_eq!(
                    bam_khoa(a),
                    bam_khoa(b),
                    "eq nhưng lệch băm: {a:?} vs {b:?}"
                );
            }
        }
    }
}

#[test]
fn st960_ghi_so_bien_va_range() {
    for n in [
        0,
        1,
        -1,
        9,
        10,
        -10,
        99,
        100,
        -100,
        1234567890,
        i64::MIN,
        i64::MAX,
    ] {
        assert_eq!(Value::Int(n).show(), n.to_string(), "int {n}");
    }
    assert_eq!(
        Value::Range(i64::MIN, i64::MAX, false).show(),
        "-9223372036854775808..9223372036854775807"
    );
}

#[test]
fn st960_show_luoi_byte_exact() {
    let s = |x: &str| Value::Str(x.into());
    let m = |pairs: Vec<(Value, Value)>| Value::map(pairs);
    let rec = |ten: &str, fs: Vec<(&str, Value)>| {
        Value::record(
            ten,
            fs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        )
    };
    let cap_w = Value::cap("Dir", "./x", false);
    // **ST-984**: Task/Chan/Stream chưa có ca unit (handle khó dựng trong unit test này);
    // ba nhánh đó là hằng-chuỗi chép nguyên văn khỏi thân cũ (st971 §4.3) — ghi nhận tại đây
    // thay vì dựng handle đắt đỏ. `Fn` (Closure) thì dựng được rẻ và đã thêm ca ngay dưới.
    let cases: Vec<(Value, &str)> = vec![
        (Value::Unit, "()"),
        (Value::Float(f64::NAN), "NaN"),
        (Value::Float(f64::INFINITY), "inf"),
        (Value::Float(f64::NEG_INFINITY), "-inf"),
        (Value::Float(1.0), "1"),
        (Value::Float(1.5), "1.5"),
        (Value::Size(0), "0b"),
        (Value::Size(1024), "1.02kb"),
        (Value::Size(999_995), "1000kb"),
        (Value::Size(-1024), "-1.02kb"),
        (Value::Duration(0), "0ns"),
        (Value::Duration(150_000_000), "150ms"),
        (Value::Duration(90_000_000_000), "1m30s"),
        (Value::Percent(0.5), "50pct"),
        (Value::Percent(0.125), "12.5pct"),
        (Value::Str("a\nb".into()), "a\nb"),
        (Value::Bool(true), "true"),
        (Value::Bool(false), "false"),
        (Value::Bytes(vec![b'a', b'b', b'c']), "b\"abc\""),
        (
            Value::Bytes(vec![0, 34, 92, 255]),
            "b\"\\x00\\x22\\x5c\\xff\"",
        ),
        (Value::Char('a'), "'a'"),
        (Value::Char('\n'), "'\\n'"),
        (Value::Char('\''), "'\\''"),
        (Value::Path("a/b".into()), "a/b"),
        (Value::list(vec![]), "[]"),
        (Value::list(vec![Value::Int(1), Value::Int(2)]), "[1, 2]"),
        (
            Value::list(vec![Value::list(vec![Value::Int(1)]), Value::list(vec![])]),
            "[[1], []]",
        ),
        (Value::set(vec![]), "set{}"),
        (
            Value::set(vec![Value::Int(2), Value::Int(1), Value::Int(2)]),
            "set{2, 1}",
        ),
        (m(vec![]), "{}"),
        (
            m(vec![(s("b"), Value::Int(2)), (s("a"), Value::Int(1))]),
            "{\"b\": 2, \"a\": 1}",
        ),
        (
            m(vec![(s("a"), Value::Int(1)), (s("a"), Value::Int(2))]),
            "{\"a\": 2}",
        ),
        (m(vec![(s("a\"b"), Value::Int(1))]), "{\"a\"b\": 1}"),
        (m(vec![(Value::Int(1), Value::Int(2))]), "{1: 2}"),
        (
            m(vec![(
                Value::list(vec![Value::Int(1), Value::Int(2)]),
                Value::Bool(true),
            )]),
            "{[1, 2]: true}",
        ),
        (rec("", vec![]), "{}"),
        (rec("", vec![("x", Value::Int(1))]), "{x: 1}"),
        (
            rec("Hop", vec![("a", Value::Int(1)), ("b", s("s"))]),
            "Hop(a: 1, b: s)",
        ),
        (rec("Hop#R3", vec![("a", Value::Int(1))]), "Hop(a: 1)"),
        (rec("Hop", vec![]), "Hop()"),
        (Value::ban_ghi_error("lỗi!", None), "lỗi!"),
        (Value::ban_ghi_error("lỗi!", Some(Value::Int(7))), "lỗi!"),
        (
            rec("Error", vec![("source", Value::none())]),
            "{unknown Error}",
        ),
        (rec("Error", vec![("message", Value::Int(42))]), "42"),
        (
            rec("Error", vec![("message", s("dau")), ("message", s("sau"))]),
            "dau",
        ),
        (Value::none(), "None"),
        (Value::some(Value::Int(1)), "Some(1)"),
        (
            Value::enum_val("E", "A", vec![Value::Int(1), Value::Int(2)]),
            "A(1, 2)",
        ),
        (Value::enum_val("E", "B", vec![]), "B"),
        (Value::Range(0, 10, false), "0..10"),
        (Value::Range(0, 10, true), "0..=10"),
        (Value::Builtin("print"), "<builtin print>"),
        (
            Value::Vm(std::rc::Rc::new(VmFunc {
                idx: 0,
                captured: vec![],
            })),
            "<fn>",
        ),
        (
            Value::Fn(std::rc::Rc::new(Closure {
                name: "cl".into(),
                params: vec![],
                param_depths: vec![],
                body: vis_hir::hir::HBody::Stmts(vec![]),
                env: std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new())),
                ret_depth: 0,
                frame_body: std::cell::OnceCell::new(),
            })),
            "<fn>",
        ),
        (Value::cap("Dir", "./x", true), "<cap[Dir] ./x>"),
        (Value::cap("Dir", "", true), "<cap[Dir]>"),
        (cap_w, "<cap[Dir] ./x>"),
    ];
    for (i, (v, want)) in cases.iter().enumerate() {
        assert_eq!(&v.show(), want, "ca corpus {i}: {v:?}");
    }
}
