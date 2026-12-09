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
    let a = mo(&[]);
    let b = mo(&["--vm"]);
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

/// (7) từ chối phần tử không so sánh bằng được (float) => VS0412.
#[test]
fn set_float_bi_tu_choi() {
    let [a, b] = chay_ca_hai(
        "bad_float",
        "fn main() -> ():\n    let s = set{1.0, 2.0}\n    print(s)\n",
    );
    for r in [&a, &b] {
        assert_ne!(r.0, 0, "phải từ chối float: {r:?}");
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

/// (13, ST-418a/VD-499) 1 == 1.0 cùng miền số ⇒ một phần tử; NaN không bằng chính nó ⇒ chèn mới.
#[test]
fn set_nan_va_so_hon_hop() {
    ok_eq(
        "nan_eq",
        "fn main() -> ():\n    let a = set{1}\n    let b = a.add(1.0)\n    print(b.len())\n    print(b.has(1.0))\n    let c = set{1.0/0.0 - 1.0/0.0}\n    let d = c.add(1.0/0.0 - 1.0/0.0)\n    print(d.len())\n",
        "1\ntrue\n2\n",
    );
}
