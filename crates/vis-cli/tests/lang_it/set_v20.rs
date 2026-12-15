// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-410c (ADR-014 Pha 2B / VD-477)** — `set[T]` tách biệt (Value::Set 32B),
//! phương thức + len/for/==/!=, parity interp ≡ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tag_sach(t: &str) -> String {
    t.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn tam(tag: &str) -> PathBuf {
    let tag = tag_sach(tag);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-setv20-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay_ca_hai(tag: &str, src: &str) -> [(i32, String, String); 2] {
    let d = tam(tag);
    let p = d.join(format!("{}.vis", tag_sach(tag)));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    let mo = |extra: &[&str]| -> (i32, String, String) {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.arg("run").arg("--no-strict-caps").arg("--no-cache");
        c.args(extra);
        c.arg(&p);
        let o = c.output().expect("chạy vis");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let a = mo(&["--interp"]);
    let b = mo(&[]);
    let _ = std::fs::remove_dir_all(&d);
    [a, b]
}

fn ok_eq(tag: &str, src: &str, expect: &str) {
    let [a, b] = chay_ca_hai(tag, src);
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "exit != 0: {r:?}");
        assert_eq!(r.1, expect, "stdout mismatch: {r:?}");
    }
    assert_eq!(a.1, b.1);
}

/// (1) literal + dedup giữ thứ tự chèn + len.
#[test]
fn set_literal_dedup_len() {
    ok_eq(
        "dedup",
        "fn main() -> ():\n    let s = set{1, 2, 2, 3, 1}\n    print(s.len())\n    print(s)\n",
        "3\nset{1, 2, 3}\n",
    );
}

/// (2) has/add/remove (bất biến, trả set mới) + is_empty.
#[test]
fn set_has_add_remove() {
    ok_eq(
        "has_add",
        "fn main() -> ():\n    let s = set{1, 2}\n    print(s.has(2))\n    print(s.has(9))\n    let s2 = s.add(3).add(2)\n    print(s2.len())\n    let s3 = s2.remove(1)\n    print(s3.has(1))\n    print(s3.len())\n    print(s.is_empty())\n    print(set{}.is_empty())\n",
        "true\nfalse\n3\nfalse\n2\nfalse\ntrue\n",
    );
}

/// (3) union/intersect/diff.
#[test]
fn set_union_intersect_diff() {
    ok_eq(
        "ops",
        "fn main() -> ():\n    let a = set{1, 2, 3}\n    let b = set{3, 4}\n    print(a.union(b))\n    print(a.intersect(b))\n    print(a.diff(b))\n",
        "set{1, 2, 3, 4}\nset{3}\nset{1, 2}\n",
    );
}

/// **ST-523a (VD-616)** — `to_set`/`symmetric_diff`/`is_subset`/`is_superset` + NaN.
#[test]
fn set_to_set_subset_symmetric_diff() {
    ok_eq(
        "to_set",
        "fn main() -> ():\n    let xs = [3, 1, 3, 2]\n    let s = xs.to_set()\n    print(s)\n    print([].to_set().len())\n    print([[1], [1], [2]].to_set().len())\n    print([0.0 / 0.0, 0.0 / 0.0].to_set().len())\n",
        "set{3, 1, 2}\n0\n2\n2\n",
    );
    ok_eq(
        "subset_symdiff",
        "fn main() -> ():\n    let a = set{1, 2, 3}\n    let b = set{3, 4}\n    let c = set{1, 2}\n    print(c.is_subset(a))\n    print(a.is_subset(c))\n    print(a.is_superset(c))\n    print(set{}.is_subset(a))\n    print(a.is_superset(set{}))\n    print(a.symmetric_diff(b))\n    print(a.symmetric_diff(a).len())\n",
        "true\nfalse\ntrue\ntrue\ntrue\nset{1, 2, 4}\n0\n",
    );
}

/// **ST-523a (VD-616)** — `list[fn].to_set()` bị chối cùng luật khoá như literal `set{…}`.
#[test]
fn to_set_fn_bi_tu_choi() {
    let [a, b] = chay_ca_hai(
        "bad_to_set_fn",
        "fn main() -> ():\n    let g = fn(x: int) -> int: x\n    let xs = [g]\n    print(xs.to_set())\n",
    );
    for r in [&a, &b] {
        assert_ne!(r.0, 0, "phải từ chối fn qua to_set: {r:?}");
        assert!(r.2.contains("VS0412"), "phải báo VS0412: {r:?}");
    }
}

/// (4) to_list + len(set).
#[test]
fn set_to_list_va_len() {
    ok_eq(
        "to_list",
        "fn main() -> ():\n    let s = set{\"b\", \"a\", \"b\"}\n    let xs = s.to_list()\n    print(len(xs))\n    print(len(s))\n    print(xs.get(0) ?? \"\")\n    print(xs.get(1) ?? \"\")\n",
        "2\n2\nb\na\n",
    );
}

/// (5) for x in set (giữ thứ tự chèn).
#[test]
fn set_for_iter() {
    ok_eq(
        "for_set",
        "fn main() -> ():\n    let s = set{3, 1, 2, 1}\n    var tong = 0\n    for x in s:\n        tong = tong + x\n    print(tong)\n",
        "6\n",
    );
}

/// (6) ==/!= không phụ thuộc thứ tự.
#[test]
fn set_eq_khong_thu_tu() {
    ok_eq(
        "eq",
        "fn main() -> ():\n    let a = set{1, 2, 3}\n    let b = set{3, 2, 1}\n    let c = set{1, 2}\n    print(a == b)\n    print(a != b)\n    print(a == c)\n",
        "true\nfalse\nfalse\n",
    );
}

/// **#217 (VD-597 Q8)**: float/NaN cho qua set — khử trùng theo `==`, NaN mỗi lần
/// chèn một entry (hệ quả `NaN == NaN` là false, tài liệu hoá ở SPEC qua [ST-00]).
#[test]
fn set_float_va_nan_duoc_nhan() {
    ok_eq(
        "float_nan",
        "fn main() -> ():\n    let s = set{1.5, 1.5, 2.5}\n    print(s.len())\n    let nan = 0.0 / 0.0\n    let t = set{nan, nan}\n    print(t.len())\n",
        "2\n2\n",
    );
}

/// **#217**: phần tử bản ghi (kể cả trường list) so sánh cấu trúc và khử trùng.
#[test]
fn set_record_va_list_trong_record() {
    ok_eq(
        "record_dedup",
        "type P:\n    x: int\nfn main() -> ():\n    let s = set{P(x: 1), P(x: 1), P(x: 2)}\n    print(s.len())\n    print(s.has(P(x: 1)))\n",
        "2\ntrue\n",
    );
    ok_eq(
        "record_list_dedup",
        "type R:\n    xs: list[int]\nfn main() -> ():\n    let s = set{R(xs: [1, 2]), R(xs: [1, 2]), R(xs: [2, 1])}\n    print(s.len())\n",
        "2\n",
    );
}

/// **#217**: khoá `fn` (trực tiếp hoặc trong trường bản ghi) bị chối ở set literal.
#[test]
fn set_fn_bi_tu_choi() {
    let [a, b] = chay_ca_hai(
        "bad_fn",
        "fn main() -> ():\n    let g = fn(x: int) -> int: x\n    print(set{g})\n",
    );
    for r in [&a, &b] {
        assert_ne!(r.0, 0, "phải từ chối fn: {r:?}");
        assert!(r.2.contains("VS0412"), "phải báo VS0412: {r:?}");
    }
    let [a, b] = chay_ca_hai(
        "bad_fn_field",
        "type Box:\n    f: fn(int) -> int\nfn main() -> ():\n    let g = fn(x: int) -> int: x\n    print(set{Box(f: g)})\n",
    );
    for r in [&a, &b] {
        assert_ne!(r.0, 0, "phải từ chối trường fn: {r:?}");
        assert!(r.2.contains("VS0412"), "phải báo VS0412: {r:?}");
    }
}

/// **#217**: bản ghi tự tham chiếu vào được set/map không treo (chuỳ visited).
#[test]
fn set_map_node_tu_tham_chieu() {
    ok_eq(
        "node_selfref",
        "use std/map\ntype Node:\n    v: int\n    next: Node?\nfn main() -> ():\n    let s = set{Node(v: 1, next: None)}\n    print(s.len())\n    var m: map[Node, int] = {}\n    m = map.insert(m, Node(v: 1, next: None), 9)\n    print(m[Node(v: 1, next: None)])\n",
        "1\n9\n",
    );
}

/// **#217**: chú thích khoá xấu (`map[fn, int]`) bị chối ngay ở resolve_ann.
#[test]
fn set_map_chu_thich_khoa_xau_bi_choi() {
    let [a, b] = chay_ca_hai(
        "bad_annot_key",
        "fn main() -> ():\n    var m: map[fn(int) -> int, int] = {}\n    print(m.len())\n",
    );
    for r in [&a, &b] {
        assert_ne!(r.0, 0, "phải từ chối khoá fn qua chú thích: {r:?}");
        assert!(r.2.contains("VS0412"), "phải báo VS0412: {r:?}");
    }
}

/// (8) từ chối gán set[T] <-> list[T] => VS0412.
#[test]
fn set_list_khong_gan_duoc() {
    let [a, b] = chay_ca_hai(
        "bad_assign",
        "fn main() -> ():\n    let s: set[int] = [1, 2]\n    print(s)\n",
    );
    for r in [&a, &b] {
        assert_ne!(r.0, 0, "phải từ chối gán list->set: {r:?}");
        assert!(r.2.contains("VS0412"), "phải báo VS0412: {r:?}");
    }
}

/// (9, ST-410d) set rỗng có chú thích kiểu + add (đường generic/set rỗng).
#[test]
fn set_rong_co_chu_thich() {
    ok_eq(
        "empty_ann",
        "fn main() -> ():\n    let s: set[int] = set{}\n    let s2 = s.add(1)\n    print(s2.len())\n    print(s2.has(1))\n",
        "1\ntrue\n",
    );
}

/// (10, ST-410d) generic fn nhận set[T] (khép khe hở hop_nhat/same/thay_gen/erase_gen).
#[test]
fn set_generic_fn() {
    ok_eq(
        "set_generic",
        "fn dem[T](s: set[T]) -> int:\n    s.len()\nfn main() -> ():\n    print(dem(set{1, 2}))\n    print(dem(set{\"a\"}))\n",
        "2\n1\n",
    );
}

/// (11, ST-410d) `.vish` có khai báo đầu tệp không panic Span RecId (hồi quy doc-examples).
#[test]
fn vish_khai_bao_dau_khong_panic_span() {
    let d = tam("vish_span");
    let p = d.join("demo.vish");
    std::fs::write(
        &p,
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nlet x = 1\nprint(x)\n",
    )
    .expect("ghi");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg("--syntax")
        .arg(&p)
        .output()
        .expect("chạy vis");
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    let _ = std::fs::remove_dir_all(&d);
    let code = o.status.code().unwrap_or(-1);
    assert_eq!(code, 0, "exit={code} stdout={out} stderr={err}");
    assert!(
        !out.contains("Span phải là RecId") && !err.contains("Span phải là RecId"),
        "không được panic RecId Span: stdout={out} stderr={err}"
    );
}

/// (12, ST-418a/VD-499) CoW alias: add/union không sửa bản gốc; has O(1) ngữ nghĩa.
#[test]
fn set_cow_alias_add_union() {
    ok_eq(
        "cow_alias",
        "fn main() -> ():\n    let a = set{1, 2, 3}\n    let b = a\n    let a2 = a.add(99)\n    print(a.has(99))\n    print(b.has(99))\n    print(a2.has(99))\n    let c = a.union(set{10})\n    print(a.has(10))\n    print(c.has(10))\n",
        "false\nfalse\ntrue\nfalse\ntrue\n",
    );
}

/// (13, ST-418a/VD-499) CoW add không ghi đè phần tử đã có; duplicate giữ kích thước.
#[test]
fn set_add_trung_khong_tang() {
    ok_eq(
        "set_dup",
        "fn main() -> ():\n    let a = set{1, 2}\n    let b = a.add(2)\n    print(a.len())\n    print(b.len())\n    print(b.has(2))\n",
        "2\n2\ntrue\n",
    );
}
