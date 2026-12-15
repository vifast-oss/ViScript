// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
use crate::value::show;

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

/// **ST-864a**: `from_flat` phải y hệt `from_pairs` (last-wins giữ vị trí đầu, `Int`/`Float`
/// cùng miền, `NaN` không khớp chính nó) và bulk ≥ 64 có chỉ mục.
#[test]
fn from_flat_khop_from_pairs_va_bulk() {
    let pa = vec![Value::Int(1), Value::Int(20), s("a"), Value::Int(1)];
    let pb = vec![
        Value::Float(1.0),
        Value::Int(30),
        s("a"),
        Value::Int(2),
        Value::Float(f64::NAN),
        Value::Int(7),
        Value::Float(f64::NAN),
        Value::Int(8),
    ];
    let a = VisMap::from_flat(pa.clone());
    let b = VisMap::from_flat(pb.clone());
    let pairs = |flat: &[Value]| -> Vec<(Value, Value)> {
        flat.as_chunks::<2>()
            .0
            .iter()
            .map(|c| (c[0].clone(), c[1].clone()))
            .collect()
    };
    assert_eq!(
        show(&a.clone().thanh_gia_tri()),
        show(&Value::map(pairs(&pa)))
    );
    assert_eq!(
        show(&b.clone().thanh_gia_tri()),
        show(&Value::map(pairs(&pb)))
    );
    assert_eq!(b.len(), 4, "Int/Float trùng miền gộp, hai NaN tách entry");
    assert_eq!(b.get(&Value::Int(1)).map(Value::show), Some("30".into()));
    assert_eq!(b.get(&s("a")).map(Value::show), Some("2".into()));

    // Bulk ≥ 64: dựng chỉ mục sẵn nhưng kết quả y hệt từng cặp.
    for bulk in [64usize, 150] {
        let mut flat = Vec::with_capacity(bulk * 2);
        let mut ps = Vec::with_capacity(bulk);
        for i in 0..bulk {
            let k = Value::Int((i as i64) % 70);
            let v = Value::Int((i as i64) * 2);
            flat.push(k.clone());
            flat.push(v.clone());
            ps.push((k, v));
        }
        let mf = VisMap::from_flat(flat);
        let mp = VisMap::from_pairs(ps);
        let unique = bulk.min(70);
        assert_eq!(mf.len(), unique);
        assert!(mf.co_chi_muc());
        for i in 0..unique as i64 {
            assert!(mf.get(&Value::Int(i)).is_some());
        }
        assert_eq!(show(&mf.thanh_gia_tri()), show(&mp.thanh_gia_tri()));
    }
}

/// **ST-859**: `from_pairs` bulk ≥ 64 dựng chỉ mục sẵn nhưng phải y hệt `insert` tuần tự
/// (last-wins giữ vị trí đầu, khoá trùng số học, NaN không khớp chính nó).
#[test]
fn from_pairs_bulk_khop_insert_tuan_tu() {
    let mut pairs: Vec<(Value, Value)> = Vec::new();
    for i in 0..150 {
        pairs.push((s(&format!("k{}", i % 90)), Value::Int(i)));
    }
    pairs.push((Value::Int(1), Value::Int(1000)));
    pairs.push((Value::Float(1.0), Value::Int(1001)));
    pairs.push((Value::Float(f64::NAN), Value::Int(7)));
    pairs.push((Value::Float(f64::NAN), Value::Int(8)));
    let bulk = VisMap::from_pairs(pairs.clone());
    let mut seq = VisMap::new();
    for (k, v) in pairs {
        seq.insert(k, v);
    }
    assert_eq!(bulk.len(), seq.len(), "cùng số entry");
    assert!(bulk.co_chi_muc(), "bulk ≥64 phải có sẵn chỉ mục");
    let bk: Vec<String> = bulk.keys().map(Value::show).collect();
    let sk: Vec<String> = seq.keys().map(Value::show).collect();
    assert_eq!(bk, sk, "cùng thứ tự chèn/giữ khoá gốc");
    let bv: Vec<String> = bulk.values().map(Value::show).collect();
    let sv: Vec<String> = seq.values().map(Value::show).collect();
    assert_eq!(bv, sv, "cùng giá trị last-wins/NaN");
    assert!(bulk
        .get(&s("k0"))
        .is_some_and(|v| v.eq_value(&Value::Int(90))));
    assert!(bulk
        .get(&Value::Int(1))
        .is_some_and(|v| v.eq_value(&Value::Int(1001))));
}

#[test]
fn giu_thu_tu_va_last_wins_tai_cho() {
    let mut m = VisMap::new();
    m.insert(s("a"), Value::Int(1));
    m.insert(s("b"), Value::Int(2));
    m.insert(s("a"), Value::Int(3));
    assert_eq!(m.len(), 2);
    assert!(m.get(&s("a")).is_some_and(|v| v.eq_value(&Value::Int(3))));
    assert_eq!(m.keys().map(|k| k.show()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(show(&m.clone().thanh_gia_tri()), "{\"a\": 3, \"b\": 2}");
}

#[test]
fn map_values_giu_thu_tu_va_chi_muc() {
    let mut m = VisMap::new();
    for i in 0..10 {
        m.insert(s(&format!("k{i}")), Value::Int(i));
    }
    assert!(m.co_chi_muc(), "10 khoá vô hướng phải có chỉ mục");
    let m = m.map_values(|v| match v {
        Value::Int(n) => Value::Int(n + 100),
        x => x,
    });
    assert!(m.co_chi_muc(), "map_values không được làm mất chỉ mục");
    assert_eq!(
        m.keys().map(Value::show).collect::<Vec<_>>(),
        (0..10).map(|i| format!("k{i}")).collect::<Vec<_>>(),
        "giữ nguyên thứ tự chèn"
    );
    assert_eq!(
        m.get_str("k7").map(Value::show),
        Some("107".to_string()),
        "giá trị đã biến đổi, khoá/chỉ mục vẫn đúng"
    );
}

#[test]
fn khoa_trung_eq_value_int_float_percent() {
    let mut m = VisMap::new();
    m.insert(Value::Int(1), Value::Int(10));
    m.insert(Value::Float(1.0), Value::Int(20));
    assert_eq!(m.len(), 1);
    assert!(m
        .get(&Value::Int(1))
        .is_some_and(|v| v.eq_value(&Value::Int(20))));
    assert!(m
        .get(&Value::Float(1.0))
        .is_some_and(|v| v.eq_value(&Value::Int(20))));

    let mut m = VisMap::new();
    m.insert(Value::Percent(0.5), Value::Int(1));
    m.insert(Value::Float(0.5), Value::Int(2));
    assert_eq!(m.len(), 1);
    assert!(m
        .get(&Value::Percent(0.5))
        .is_some_and(|v| v.eq_value(&Value::Int(2))));
}

#[test]
fn nan_khong_khop_chinh_no() {
    let mut m = VisMap::new();
    m.insert(Value::Float(f64::NAN), Value::Int(1));
    m.insert(Value::Float(f64::NAN), Value::Int(2));
    assert_eq!(m.len(), 2);
    assert!(m.get(&Value::Float(f64::NAN)).is_none());
}

#[test]
fn get_float_khi_co_int_va_percent_tra_entry_cu_nhat() {
    // `eq_value(Int, Percent)` **sai** (không bắc cầu qua Float) nên map giữ **hai** entry;
    // `Float(1.0)` khớp cả hai ⇒ `get` phải trả entry **chèn trước** như `find` tuyến tính cũ.
    let mut m = VisMap::new();
    m.insert(Value::Int(1), Value::Int(10));
    m.insert(Value::Percent(1.0), Value::Int(20));
    assert_eq!(m.len(), 2);
    assert_eq!(
        m.get(&Value::Float(1.0)).map(Value::show),
        Some("10".to_string())
    );
    assert_eq!(
        m.get(&Value::Int(1)).map(Value::show),
        Some("10".to_string())
    );
    assert_eq!(
        m.get(&Value::Percent(1.0)).map(Value::show),
        Some("20".to_string())
    );
    // `insert(Float(1.0))` cập nhật entry **cũ nhất** (Int) như quét tuyến tính cũ.
    m.insert(Value::Float(1.0), Value::Int(99));
    assert_eq!(m.len(), 2);
    assert_eq!(
        m.get(&Value::Int(1)).map(Value::show),
        Some("99".to_string())
    );
}

#[test]
fn remove_roi_set_lai_chen_cuoi() {
    let mut m = VisMap::new();
    m.insert(s("a"), Value::Int(1));
    m.insert(s("b"), Value::Int(2));
    m.insert(s("c"), Value::Int(3));
    assert!(m
        .remove(&s("b"))
        .is_some_and(|v| v.eq_value(&Value::Int(2))));
    m.insert(s("b"), Value::Int(9));
    assert_eq!(show(&m.thanh_gia_tri()), "{\"a\": 1, \"c\": 3, \"b\": 9}");
}

#[test]
fn remove_va_merge_khoa_khong_bac_cau_n8() {
    // **ST-316a F5** (đóng finding `ST-315b` F5): 8 entry, trong đó `Int(1)` và
    // `Percent(1.0)` **băm trùng** (cùng miền số với `Float(1.0)`) nhưng `eq_value` **sai**
    // (không bắc cầu) ⇒ phải là **hai** entry; bucket chỉ mục chứa cả hai nên `get`/`remove`/
    // `merge` phải trả đúng entry như quét tuyến tính cũ, không gộp nham.
    let mut m = VisMap::new();
    m.insert(Value::Int(1), Value::Int(10));
    m.insert(Value::Percent(1.0), Value::Int(20));
    for i in 0..6 {
        m.insert(Value::Int(100 + i), Value::Int(i));
    }
    assert_eq!(m.len(), 8);
    assert!(m.co_chi_muc(), "8 entry phải dựng chỉ mục băm");
    assert_eq!(
        m.keys().map(Value::show).collect::<Vec<_>>(),
        ["1", "100pct", "100", "101", "102", "103", "104", "105"]
    );
    // `Float(1.0)` khớp cả hai khoá băm trùng ⇒ trả entry **chèn trước** (`Int(1)`).
    assert_eq!(
        m.get(&Value::Float(1.0)).map(Value::show),
        Some("10".to_string())
    );
    assert_eq!(
        m.get(&Value::Int(1)).map(Value::show),
        Some("10".to_string())
    );
    assert_eq!(
        m.get(&Value::Percent(1.0)).map(Value::show),
        Some("20".to_string())
    );

    // `remove(Int(1))` chỉ bỏ đúng entry đó; `Percent(1.0)` còn nguyên, thứ tự giữ (Q3).
    assert!(m
        .remove(&Value::Int(1))
        .is_some_and(|v| v.eq_value(&Value::Int(10))));
    assert_eq!(m.len(), 7);
    assert!(m.get(&Value::Int(1)).is_none());
    assert_eq!(
        m.get(&Value::Percent(1.0)).map(Value::show),
        Some("20".to_string())
    );
    assert_eq!(
        m.get(&Value::Float(1.0)).map(Value::show),
        Some("20".to_string()),
        "`Float` còn khớp entry cũ nhất còn lại (Percent)"
    );
    assert_eq!(
        m.keys().map(Value::show).collect::<Vec<_>>(),
        ["100pct", "100", "101", "102", "103", "104", "105"]
    );
    // Chèn lại `Int(1)` ⇒ **cuối** (Q3), vẫn tách khỏi `Percent(1.0)`.
    m.insert(Value::Int(1), Value::Int(11));
    assert_eq!(m.len(), 8);
    assert_eq!(
        m.keys().last().map(Value::show),
        Some("1".to_string()),
        "remove rồi set lại phải chèn cuối"
    );

    // `merge` với `Float(1.0)` cập nhật entry **cũ nhất** (`Percent`), **không** đụng `Int(1)`;
    // khoá mới nối cuối, khoá đã có giữ vị trí.
    let other = VisMap::from_pairs(vec![
        (Value::Float(1.0), Value::Int(99)),
        (Value::Int(7), Value::Int(70)),
    ]);
    m.merge(&other);
    assert_eq!(m.len(), 9);
    assert_eq!(
        m.get(&Value::Percent(1.0)).map(Value::show),
        Some("99".to_string())
    );
    assert_eq!(
        m.get(&Value::Int(1)).map(Value::show),
        Some("11".to_string()),
        "`Int(1)` tách khỏi `Float`/`Percent`, không bị `merge` ghi đè"
    );
    assert_eq!(
        m.keys().map(Value::show).collect::<Vec<_>>(),
        ["100pct", "100", "101", "102", "103", "104", "105", "1", "7"]
    );
    assert_eq!(
        show(&m.thanh_gia_tri()),
        "{100pct: 99, 100: 0, 101: 1, 102: 2, 103: 3, 104: 4, 105: 5, 1: 11, 7: 70}"
    );
}

#[test]
fn chi_muc_dung_tu_nguong_va_khoa_phuc_tap_fallback() {
    let nho =
        VisMap::from_pairs((0..NGUONG_CHI_MUC - 1).map(|i| (Value::Int(i as i64), Value::Int(0))));
    assert!(!nho.co_chi_muc());
    let lon =
        VisMap::from_pairs((0..NGUONG_CHI_MUC).map(|i| (Value::Int(i as i64), Value::Int(0))));
    assert!(lon.co_chi_muc());

    let mut m =
        VisMap::from_pairs((0..NGUONG_CHI_MUC).map(|i| (Value::Int(i as i64), Value::Int(0))));
    m.insert(Value::list(vec![Value::Int(1)]), Value::Int(7));
    assert!(m
        .get(&Value::list(vec![Value::Int(1)]))
        .is_some_and(|v| v.eq_value(&Value::Int(7))));
    assert_eq!(m.len(), NGUONG_CHI_MUC + 1);
}

#[test]
fn toan_khoa_phuc_tap_co_cap_chi_muc() {
    // **ST-315b review F2**: N ≥ ngưỡng nhưng **mọi** khoá đều không băm được ⇒ tuyệt đối
    // không dựng `dau`/`sau`; get/insert/remove vẫn đúng bằng quét tuyến tính.
    // **ST-516 (#232)**: khoá phức hợp nay băm được đệ quy (`bam_khoa`) ⇒
    // map toàn khoá phức tạp **có** chỉ mục từ ngưỡng trở lên; ngữ nghĩa
    // get/insert/remove không đổi.
    let mut m =
        VisMap::from_pairs((0..16).map(|i| (Value::list(vec![Value::Int(i)]), Value::Int(i))));
    assert_eq!(m.len(), 16);
    assert!(
        m.co_chi_muc(),
        "toàn khoá phức tạp (list) nay được cấp phát chỉ mục"
    );
    assert!(m
        .get(&Value::list(vec![Value::Int(3)]))
        .is_some_and(|v| v.eq_value(&Value::Int(3))));
    assert!(m
        .insert(Value::list(vec![Value::Int(3)]), Value::Int(99))
        .is_some_and(|v| v.eq_value(&Value::Int(3))));
    assert_eq!(m.len(), 16, "insert khoá trùng không thêm entry");
    assert!(m.co_chi_muc(), "insert khoá phức tạp giữ chỉ mục");
    assert!(m
        .remove(&Value::list(vec![Value::Int(5)]))
        .is_some_and(|v| v.eq_value(&Value::Int(5))));
    assert_eq!(m.len(), 15);
    assert!(m.co_chi_muc(), "remove giữ chỉ mục cho khoá phức tạp");

    // `merge` last-wins + nối cuối, vẫn không dựng chỉ mục khi mọi khoá phức tạp.
    let khac =
        VisMap::from_pairs((16..20).map(|i| (Value::list(vec![Value::Int(i)]), Value::Int(i))));
    m.merge(&khac);
    assert_eq!(m.len(), 19);
    assert!(m.co_chi_muc(), "merge khoá phức tạp giữ chỉ mục");
    assert!(m
        .get(&Value::list(vec![Value::Int(19)]))
        .is_some_and(|v| v.eq_value(&Value::Int(19))));
    assert_eq!(
        m.keys().map(Value::show).collect::<Vec<_>>()[15..],
        ["[16]", "[17]", "[18]", "[19]"],
        "merge nối khoá mới ở cuối, giữ thứ tự chèn"
    );

    // Có **một** khoá vô hướng ⇒ chỉ mục được dựng (không tắt chỉ mục vĩnh viễn).
    m.insert(Value::Str("k".into()), Value::Int(1));
    assert!(m.co_chi_muc(), "có khoá băm được phải dựng chỉ mục");
    assert!(m
        .get(&Value::Str("k".into()))
        .is_some_and(|v| v.eq_value(&Value::Int(1))));
}

/// **ST-420b (VD-503)** — `get_str` phải bằng `get(&Value::Str)` trên mọi cỡ map (có/không
/// chỉ mục), **không** khớp khoá `Path`/`Int` khác kiểu.
#[test]
fn get_str_khop_get_value_str() {
    for n in [0usize, 1, 7, 8, 9, 64] {
        let mut m = VisMap::new();
        for i in 0..n {
            m.insert(s(&format!("k{i}")), Value::Int(i as i64));
        }
        for i in 0..n {
            let k = format!("k{i}");
            assert_eq!(
                m.get_str(&k).map(Value::show),
                m.get(&s(&k)).map(Value::show),
                "n={n} khoá {k}"
            );
        }
        assert!(m.get_str("khong-co").is_none());
    }
    let mut m = VisMap::new();
    m.insert(Value::Path("p".into()), Value::Int(1));
    m.insert(Value::Int(2), Value::Int(2));
    assert!(m.get_str("p").is_none(), "Path không phải Str");
    assert!(m.get_str("2").is_none(), "Int không phải Str");
}
/// **ST-516 (#232)**: khoá phức hợp hoà-hợp `eq_value` phải cùng băm
/// (`eq ⇒ hash bằng nhau`); chiều ngược do bucket so lại quyết.
#[test]
fn bam_khoa_phuc_nhat_quan_eq() {
    use super::super::show_eq::bam_khoa;
    let rec_ab = Value::record(
        "Hop",
        vec![("a".into(), Value::Int(1)), ("b".into(), s("x"))],
    );
    let rec_ba = Value::record(
        "TenKhac",
        vec![("b".into(), s("x")), ("a".into(), Value::Int(1))],
    );
    let set_12 = Value::set(vec![Value::Int(1), Value::Int(2)]);
    let set_21 = Value::set(vec![Value::Int(2), Value::Int(1)]);
    let pairs: Vec<(Value, Value)> = vec![
        (rec_ab, rec_ba),
        (
            Value::list(vec![Value::Int(0)]),
            Value::list(vec![Value::Float(0.0)]),
        ),
        (
            Value::list(vec![Value::Float(-0.0)]),
            Value::list(vec![Value::Float(0.0)]),
        ),
        (
            Value::map(vec![(s("a"), Value::Int(1)), (s("b"), Value::Int(2))]),
            Value::map(vec![(s("b"), Value::Int(2)), (s("a"), Value::Int(1))]),
        ),
        (set_12, set_21),
        (Value::Unit, Value::Unit),
        (
            Value::list(vec![Value::record("", vec![("k".into(), Value::Int(3))])]),
            Value::list(vec![Value::record(
                "Ten",
                vec![("k".into(), Value::Int(3))],
            )]),
        ),
    ];
    for (a, b) in &pairs {
        assert!(a.eq_value(b), "cặp phải eq: {} vs {}", a.show(), b.show());
        assert_eq!(
            bam_khoa(a),
            bam_khoa(b),
            "eq phải cùng băm: {} vs {}",
            a.show(),
            b.show()
        );
    }
    // Enum khác tên enum: không eq, và băm phải khác nhánh enum.
    let e1 = Value::enum_val("Option", "Some", vec![Value::Int(1)]);
    let e2 = Value::enum_val("Foo", "Some", vec![Value::Int(1)]);
    assert!(!e1.eq_value(&e2));
    assert_ne!(bam_khoa(&e1), bam_khoa(&e2));
    // Trường trùng tên: eq may đúng theo đa tập nhưng băm từ chối (None ⇒ quét tuyến tính).
    let dup = Value::record(
        "",
        vec![("a".into(), Value::Int(1)), ("a".into(), Value::Int(1))],
    );
    assert_eq!(bam_khoa(&dup), None);
    // Khoá record trong map lớn thật: get đúng sau khi có chỉ mục.
    let mut m = VisMap::new();
    for i in 0..16 {
        m.insert(
            Value::record("", vec![("i".into(), Value::Int(i))]),
            Value::Int(i * 10),
        );
    }
    assert!(m.co_chi_muc(), "16 khoá bản ghi phải có chỉ mục");
    assert!(m
        .get(&Value::record("TenKhac", vec![("i".into(), Value::Int(7))]))
        .is_some_and(|v| v.eq_value(&Value::Int(70))));
}
/// **ST-516 (#232, AN)**: ca chéo trùng-tên/không-trùng-tên qua `so_none` —
/// `dup=[a:1,a:1]` băm `None` nhưng `eq` với `nodup=[a:1,b:1]` ở một chiều
/// (đa tập của `eq_value`); map chứa entry `None` phải quét tuyến tính để
/// không mất khoá, và trở lại đường bucket sau khi gỡ hết entry `None`.
#[test]
fn khoa_trung_ten_truong_qua_so_none() {
    let dup = Value::record(
        "",
        vec![("a".into(), Value::Int(1)), ("a".into(), Value::Int(1))],
    );
    let nodup = Value::record(
        "",
        vec![("a".into(), Value::Int(1)), ("b".into(), Value::Int(1))],
    );
    assert!(dup.eq_value(&nodup));
    assert!(!nodup.eq_value(&dup));
    let mut m = VisMap::new();
    for i in 0..8 {
        m.insert(s(&format!("k{i}")), Value::Int(i as i64));
    }
    m.insert(dup.clone(), Value::Int(111));
    assert_eq!(m.len(), 9);
    assert!(
        m.get(&nodup).is_some_and(|v| v.eq_value(&Value::Int(111))),
        "get(nodup) phải quét trúng entry dup"
    );
    let cu = m.insert(nodup.clone(), Value::Int(113));
    assert!(
        matches!(cu.as_ref(), Some(v) if v.eq_value(&Value::Int(111))),
        "insert phải cập nhật entry dup: {cu:?}"
    );
    assert_eq!(m.len(), 9, "không thêm entry mới");
    assert!(m
        .remove(&nodup)
        .is_some_and(|v| v.eq_value(&Value::Int(113))));
    assert_eq!(m.len(), 8);
    // Sau khi gỡ entry None, bucket lại dùng được với khoá cũ.
    assert!(m.get(&s("k3")).is_some_and(|v| v.eq_value(&Value::Int(3))));
    // Chiều ngược: map chỉ chứa nodup + padding, get(dup) phải None.
    let mut m2 = VisMap::new();
    for i in 0..8 {
        m2.insert(s(&format!("k{i}")), Value::Int(i as i64));
    }
    m2.insert(nodup.clone(), Value::Int(5));
    assert!(
        m2.get(&dup).is_none(),
        "nodup.eq(dup)=false và query None ⇒ quét ra None"
    );
}
