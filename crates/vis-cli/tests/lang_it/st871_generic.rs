// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-871 (VD-892)** — `derives Eq/Show/Json` cho kiểu generic và đệ quy kiểu generic
//! `Node[T]?`: parity interp ≡ VM + JSON roundtrip; kiểm ràng buộc Eq theo instantiation thật.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st871-{tag}-{}-{n}", std::process::id()));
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
        c.args(["--no-cache"]);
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

#[test]
fn st871_record_generic_derive_eq_show_json() {
    let src = r#"use std/json

type Hop[T] derives Eq, Show, Json:
    val: T

fn mo_ta[T](h: Hop[T]) -> str:
    h.show()

fn main():
    let a = Hop[int](val: 7)
    let b = Hop[int](val: 7)
    let c = Hop[int](val: 8)
    print(a.show())
    print(mo_ta(a))
    print(a.eq(b))
    print(a.eq(c))
    match json.encode(a.to_json()):
        Ok(s): print(s)
        Err(e): print(e.message)
    match Hop.from_json[int](a.to_json()):
        Ok(x): print(x.val)
        Err(e): print(e.message)
    let s = Hop[str](val: "hi")
    match json.encode(s.to_json()):
        Ok(t): print(t)
        Err(e): print(e.message)
    match Hop.from_json[str](s.to_json()):
        Ok(x): print(x.val)
        Err(e): print(e.message)
"#;
    parity(
        "rec-gen",
        src,
        "Hop(val: 7)\nHop(val: 7)\ntrue\nfalse\n{\"val\":7}\n7\n{\"val\":\"hi\"}\nhi\n",
    );
}

#[test]
fn st871_enum_generic_derive_eq_show_json() {
    let src = r#"use std/json

enum Either[A, B] derives Eq, Show, Json:
    Trai(a: A)
    Phai(b: B)

fn main():
    let x: Either[int, str] = Either.Trai(5)
    let y: Either[int, str] = Either.Trai(5)
    let z: Either[int, str] = Either.Phai("oke")
    print(x.show())
    print(x.eq(y))
    print(x.eq(z))
    match json.encode(z.to_json()):
        Ok(s): print(s)
        Err(e): print(e.message)
    match Either.from_json[int, str](z.to_json()):
        Ok(v): print(v.show())
        Err(e): print(e.message)
"#;
    parity(
        "enum-gen",
        src,
        "Trai(5)\ntrue\nfalse\n{\"Phai\":\"oke\"}\nPhai(oke)\n",
    );
}

#[test]
fn st871_node_generic_de_quy() {
    let src = r#"type Node[T] derives Eq, Show:
    val: T
    next: Node[T]?

fn cong(n: Node[int]) -> int:
    match n.next:
        Some(t): n.val + cong(t)
        None: n.val

fn main():
    let ds = Node[int](val: 1, next: Some(Node[int](val: 2, next: Some(Node[int](val: 3, next: None)))))
    let ds2 = Node[int](val: 1, next: Some(Node[int](val: 2, next: Some(Node[int](val: 3, next: None)))))
    let khac = Node[int](val: 9, next: None)
    print(cong(ds))
    print(ds.eq(ds2))
    print(ds.eq(khac))
    print(ds.show())
    let ss = Node[str](val: "a", next: Some(Node[str](val: "b", next: None)))
    print(cong_str(ss))
    print(ss.eq(Node[str](val: "a", next: Some(Node[str](val: "b", next: None)))))

fn cong_str(n: Node[str]) -> str:
    match n.next:
        Some(t): n.val + cong_str(t)
        None: n.val
"#;
    parity(
        "node",
        src,
        "6\ntrue\nfalse\nNode(val: 1, next: Some(Node(val: 2, next: Some(Node(val: 3, next: None)))))\nab\ntrue\n",
    );
}

#[test]
fn st871_eq_generic_float_bao_loi_khi_instantiate() {
    let src = r#"type Hop[T] derives Eq:
    val: T

fn main():
    let h = Hop[float](val: 1.5)
    print(h.eq(h))
"#;
    let (code, out, err) = chay_vis("eq-float", "check", src, false);
    let all = format!("{out}{err}");
    assert_ne!(code, 0, "Eq trên Hop[float] phải bị từ chối: {all}");
    assert!(
        all.contains("VS0403"),
        "phải có VS0403 cho derive Eq trên Hop[float]: {all}"
    );
}

#[test]
fn st871_enum_generic_de_quy_va_nested_json() {
    let src = r#"use std/json

enum Cay[T] derives Eq, Show:
    La(v: T)
    Nut(l: Cay[T], r: Cay[T])

type Pair[A, B] derives Json:
    a: A
    b: B

type Box[T] derives Json:
    v: T

fn tong(c: Cay[int]) -> int:
    match c:
        La(v): v
        Nut(l, r): tong(l) + tong(r)

fn main():
    let a: Cay[int] = Cay.La(1)
    let b: Cay[int] = Cay.La(2)
    let c: Cay[int] = Cay.Nut(l: a, r: b)
    print(tong(c))
    print(c.show())
    print(c.eq(Cay.Nut(l: a, r: b)))
    let x = Box[Pair[int, str]](v: Pair[int, str](a: 1, b: "z"))
    match json.encode(x.to_json()):
        Ok(s): print(s)
        Err(e): print(e.message)
    match Box.from_json[Pair[int, str]](x.to_json()):
        Ok(y): print(y.v.a)
        Err(e): print(e.message)
"#;
    parity(
        "tree-json",
        src,
        "3\nNut(La(1), La(2))\ntrue\n{\"v\":{\"a\":1,\"b\":\"z\"}}\n1\n",
    );
}

#[test]
fn st871_from_json_tinh_suy_theo_instantiation_hoac_expect() {
    let src = r#"use std/json

type Hop[T] derives Json:
    val: T

fn main():
    let a = Hop[int](val: 7)
    match Hop.from_json(a.to_json()):
        Ok(x): print(x.val)
        Err(e): print(e.message)
    let s = Hop[str](val: "hi")
    let r: Result[Hop[str], Error] = Hop.from_json(s.to_json())
    match r:
        Ok(x): print(x.val)
        Err(e): print(e.message)
"#;
    parity("static-json", src, "7\nhi\n");
}

#[test]
fn st871_hof_carve_trong_than_generic_audit() {
    // Audit #237 (ST-813 đóng giới hạn có lý do): chú thích tham số closure trong thân generic
    // vẫn được carve khi gặp `T` trần; kiểm tra hành vi tài liệu không đổi và chạy sạch hai engine.
    let src = r#"fn f[T](xs: list[T]) -> list[int]:
    xs.map((x: int) => 1)

fn main():
    print(f(["a"]))
    print(f([9]))
"#;
    parity("hof-audit", src, "[1]\n[1]\n");
}
