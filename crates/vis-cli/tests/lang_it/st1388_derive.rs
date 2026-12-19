// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1388 (0.13-2a, ADR-038)** — `derives Default/Ord/Hash`: giá trị mặc định theo kiểu,
//! so sánh thứ tự trường/biến thể, băm ổn định, chẩn đoán `float`/`fn`, parity interp ≡ VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st1388-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay_vis(tag: &str, lenh: &str, src: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg(lenh);
    if lenh == "run" {
        c.args(["--no-cache", "--no-strict-caps"]);
        if !vm {
            c.arg("--interp");
        }
    }
    let o = c.arg(&f).output().expect("chạy vis");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

fn parity(tag: &str, src: &str, want: &str) {
    let a = chay_vis(tag, "run", src, false);
    let b = chay_vis(tag, "run", src, true);
    assert_eq!(a.0, 0, "[{tag}] interp stderr: {}", a.2);
    assert_eq!(b.0, 0, "[{tag}] vm stderr: {}", b.2);
    assert_eq!(a.1, want, "[{tag}] interp stdout khác dự kiến: {:?}", a.1);
    assert_eq!(a.1, b.1, "[{tag}] interp ≢ vm");
}

fn check_loi(tag: &str, src: &str, ma: &str) -> String {
    let (c, o, e) = chay_vis(tag, "check", src, false);
    let tap = format!("{o}{e}");
    assert_ne!(c, 0, "[{tag}] phải đỏ; TAP: {tap}");
    assert!(tap.contains(ma), "[{tag}] thiếu {ma}: {tap}");
    tap
}

#[test]
fn st1388_default_record_enum_nested_parity() {
    let src = r#"type Diem derives Default:
    x: int
    y: str
    on: bool
    f: float
    b: bytes
    xs: list[int]
    s: set[int]
    m: map[str, int]
    o: int?

type Ngoai derives Default:
    d: Diem

enum Chon derives Default:
    A(f: fn(int) -> int)
    B(n: int, ten: str)
    C

fn main():
    let d: Diem = Diem.default()
    print(d)
    print(d.x)
    print(d.on)
    print(d.f)
    print(d.b)
    print(d.xs)
    print(d.s)
    print(d.m)
    print(d.o)
    let n: Ngoai = Ngoai.default()
    print(n.d.y)
    let c: Chon = Chon.default()
    print(c)
"#;
    parity(
        "default",
        src,
        "Diem(x: 0, y: , on: false, f: 0, b: b\"\", xs: [], s: set{}, m: {}, o: None)\n0\nfalse\n0\nb\"\"\n[]\nset{}\n{}\nNone\n\nB(0, )\n",
    );
}

#[test]
fn st1388_ord_record_enum_nested_parity() {
    let src = r#"enum M derives Ord:
    Z(f: int)
    A
    B(s: str)

type Hop derives Ord, Eq:
    m: M
    n: list[int]

fn main():
    let z: M = M.Z(f: 1)
    let a: M = M.A
    print(z.cmp(a) < 0)
    print(a.cmp(z) > 0)
    print(a.cmp(a))
    let h1: Hop = {m: M.A, n: [1, 2]}
    let h2: Hop = {m: M.A, n: [1, 2]}
    let h3: Hop = {m: M.A, n: [1, 3]}
    print(h1.cmp(h2))
    print(h1 == h2)
    print(h1.cmp(h3) < 0)
    print(h3.cmp(h1) > 0)
    let r1: Hop = {m: M.B(s: "a"), n: []}
    let r2: Hop = {m: M.B(s: "b"), n: []}
    print(r1.cmp(r2) < 0)
    let q1: Hop = {m: M.A, n: []}
    print(q1.cmp(r1) < 0)
    print(M.A.cmp(M.B(s: "x")) < 0)
"#;
    parity(
        "ord",
        src,
        "true\ntrue\n0\n0\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\n",
    );
}

#[test]
fn st1388_hash_on_dinh_va_khong_phu_thu_tu_parity() {
    let src = r#"type Hop derives Hash:
    a: int
    b: str
    c: list[int]
    d: map[str, int]

enum E derives Hash:
    A(n: int)
    B

fn main():
    let h1: Hop = {a: 1, b: "x", c: [1, 2], d: {"k": 1, "z": 2}}
    let h2: Hop = {a: 1, b: "x", c: [1, 2], d: {"z": 2, "k": 1}}
    let h3: Hop = {a: 2, b: "x", c: [1, 2], d: {"k": 1, "z": 2}}
    print(h1.hash() == h1.hash())
    print(h1.hash() == h2.hash())
    print(h1.hash() != h3.hash())
    print("abc".hash() == "abc".hash())
    print("abc".hash() != "abd".hash())
    print([1, 2, 3].hash() == [1, 2, 3].hash())
    print([1, 2, 3].hash() != [3, 2, 1].hash())
    print(set{1, 2, 3}.hash() == set{3, 2, 1}.hash())
    print({ "a": 1, "b": 2 }.hash() == { "b": 2, "a": 1 }.hash())
    print(E.A(n: 1).hash() == E.A(n: 1).hash())
    print(E.A(n: 1).hash() != E.B.hash())
"#;
    parity(
        "hash",
        src,
        "true\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\n",
    );
}

#[test]
fn st1388_generic_default_ord_hash_parity() {
    let src = r#"type Hop[T] derives Default, Ord, Hash:
    val: T
    xs: list[int]

fn main():
    let d: Hop[int] = Hop.default[int]()
    print(d)
    print(Hop[int](val: 2, xs: [1]).cmp(Hop[int](val: 1, xs: [9])) > 0)
    print(Hop[str](val: "a", xs: []).hash() == Hop[str](val: "a", xs: []).hash())
"#;
    parity("generic", src, "Hop(val: 0, xs: [])\ntrue\ntrue\n");
}

#[test]
fn st1388_float_fn_bi_tu_choi_ord_hash_va_default() {
    check_loi("ord-float", "type F derives Ord:\n    x: float\n", "VS0403");
    check_loi(
        "ord-list-float",
        "type F derives Ord:\n    x: list[float]\n",
        "VS0403",
    );
    check_loi(
        "hash-fn",
        "type F derives Hash:\n    x: fn(int) -> int\n",
        "VS0403",
    );
    check_loi(
        "hash-float",
        "type F derives Hash:\n    x: float\n",
        "VS0403",
    );
    check_loi(
        "default-fn",
        "type F derives Default:\n    x: fn(int) -> int\n",
        "VS0403",
    );
    check_loi(
        "default-enum-fn",
        "enum E derives Default:\n    A(f: fn(int) -> int)\n    B(g: fn(int) -> int)\n",
        "VS0403",
    );
    check_loi("derive-la", "type F derives La:\n    x: int\n", "VS0403");
}
