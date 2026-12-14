// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-872 (VD-892)** — nhất quán ngôn ngữ: upcast `T` cụ thể/bound → `dyn Trait` qua
//! container/hàm generic và kiểm `pub`/`pub(test)` cho `const`/alias/newtype/enum variant
//! xuyên `use ./`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-st872-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn ghi(p: &Path, s: &str) {
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi tệp");
}

fn chay(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st872_upcast_t_dyn_qua_container_va_ham_generic_parity() {
    let src = r#"trait Base:
    fn base(self) -> str

trait Sub: Base:
    fn extra(self) -> str

type A:
    v: str

type B:
    v: str

impl Base for A:
    fn base(self) -> str: "A:" + self.v

impl Sub for A:
    fn extra(self) -> str: "E:" + self.v

impl Base for B:
    fn base(self) -> str: "B:" + self.v

fn nhan(d: dyn Base) -> str:
    d.base()

fn tra_ve[T: Base](x: T) -> dyn Base:
    x

fn tra_ve_opt[T: Base](x: T) -> dyn Base?:
    Some(x)

fn tra_ve_list[T: Base](xs: list[T]) -> list[dyn Base]:
    xs

fn lit_list[T: Base](x: T) -> list[dyn Base]:
    [x, x]

fn tra_ve_map[T: Base](x: T) -> map[str, dyn Base]:
    {"a": x}

fn tra_ve_res[T: Base](x: T) -> Result[dyn Base, str]:
    Ok(x)

fn tra_ve_tuple[T: Base](x: T) -> (dyn Base, int):
    (x, 1)

fn boc_show[T: Show](x: T) -> dyn Show:
    x

type Box[T: Base]:
    val: T

impl Box[T]:
    fn ra(self) -> dyn Base:
        self.val

    fn di(self) -> str:
        nhan(self.val)

fn main():
    let a = A(v: "x")
    let b = B(v: "y")
    print(nhan(a))
    print(nhan(b))
    print(tra_ve(a).base())
    match tra_ve_opt(a):
        Some(d): print(d.base())
        None: print("none")
    print(tra_ve_list([a]).len())
    print(lit_list(a).len())
    print(tra_ve_map(a)["a"].base())
    match tra_ve_res(a):
        Ok(d): print(d.base())
        Err(e): print(e)
    let (d0, n0) = tra_ve_tuple(a)
    print(d0.base() + str(n0))
    let bx = Box(val: a)
    print(bx.ra().base())
    print(bx.di())
    let s: dyn Show = boc_show(42)
    print(s.show())
    let xs: list[dyn Show] = [1, "x", true]
    for x in xs:
        print(x.show())
"#;
    let d = tam("upcast");
    let f = d.join("main.vis");
    ghi(&f, src);
    let path = f.to_str().unwrap();
    let (c0, o0, e0) = chay(&d, &["check", path]);
    assert_eq!(c0, 0, "check: {o0}\n{e0}");
    let want = "A:x\nB:y\nA:x\nA:x\n1\n2\nA:x\nA:x\nA:x1\nA:x\nA:x\n42\n1\nx\ntrue\n";
    let (ci, oi, ei) = chay(&d, &["run", "--no-cache", "--no-strict-caps", path]);
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d, &["run", "--no-cache", "--no-strict-caps", "--vm", path]);
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, want, "stdout interp: {oi:?}");
    assert_eq!(oi, ov, "interp ≢ vm");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st872_pub_const_alias_newtype_enum_xuyen_module_va_pub_test() {
    let d = tam("mod");
    ghi(
        &d.join("lib/util.vis"),
        r#"pub const SO: int = 42
pub(test) const BI: int = 9
pub type MaSo = int
pub(test) type Cam = int
pub type Email(str)
pub(test) type BiMat(str)
pub enum Mau:
    Do
    Xanh(v: int)
pub(test) enum Rieng:
    A
"#,
    );
    ghi(
        &d.join("main.vis"),
        r#"use ./lib/util as u
from ./lib/util use SO, MaSo, Email, Mau

fn main():
    print(u.SO + SO)
    let x: u.MaSo = 4
    let y: MaSo = 5
    let e: u.Email = u.Email("a@b")
    let e2: Email = Email("c@d")
    let Email(s1) = e
    let Email(s2) = e2
    print(s1 + ":" + s2)
    let m: u.Mau = u.Mau.Xanh(v: 7)
    match m:
        u.Mau.Do: print("do")
        u.Mau.Xanh(v): print(v)
    let m2: Mau = Mau.Xanh(v: 8)
    match m2:
        Mau.Do: print("do")
        Mau.Xanh(v): print(v)
    print(x + y)
"#,
    );
    let main = d.join("main.vis");
    let mp = main.to_str().unwrap();
    let (c0, o0, e0) = chay(&d, &["check", mp]);
    assert_eq!(c0, 0, "check sản phẩm: {o0}\n{e0}");
    let want = "84\na@b:c@d\n7\n8\n9\n";
    let (ci, oi, ei) = chay(&d, &["run", "--no-cache", "--no-strict-caps", mp]);
    assert_eq!(ci, 0, "interp sản phẩm: {ei}");
    let (cv, ov, ev) = chay(&d, &["run", "--no-cache", "--no-strict-caps", "--vm", mp]);
    assert_eq!(cv, 0, "vm sản phẩm: {ev}");
    assert_eq!(oi, want, "stdout sản phẩm: {oi:?}");
    assert_eq!(oi, ov, "interp ≢ vm");

    // `pub(test)` const/alias/newtype/enum vẫn ẩn ở mã sản phẩm qua cả namespace và from.
    let blocked: [(&str, &str); 6] = [
        (
            "sp_bi_ns.vis",
            "use ./lib/util as u\nfn main():\n    print(u.BI)\n",
        ),
        (
            "sp_bi_from.vis",
            "from ./lib/util use BI\nfn main():\n    print(BI)\n",
        ),
        (
            "sp_cam_ns.vis",
            "use ./lib/util as u\nfn main():\n    let x: u.Cam = 1\n    print(x)\n",
        ),
        (
            "sp_cam_from.vis",
            "from ./lib/util use Cam\nfn main():\n    let x: Cam = 1\n    print(x)\n",
        ),
        (
            "sp_newtype_ns.vis",
            "use ./lib/util as u\nfn main():\n    let x = u.BiMat(\"a\")\n    print(x)\n",
        ),
        (
            "sp_newtype_from.vis",
            "from ./lib/util use BiMat\nfn main():\n    let x = BiMat(\"a\")\n    print(x)\n",
        ),
    ];
    for (ten, src) in blocked {
        let p = d.join(ten);
        ghi(&p, src);
        let (c, o, e) = chay(&d, &["check", p.to_str().unwrap()]);
        let all = format!("{o}\n{e}");
        assert_ne!(c, 0, "{ten} phải bị chặn: {all}");
        assert!(
            all.contains("VS0301") && all.contains("pub(test)"),
            "{ten} thiếu VS0301/pub(test): {all}"
        );
    }
    for (ten, src) in [
        (
            "sp_enum_ns.vis",
            "use ./lib/util as u\nfn main():\n    let b: u.Rieng = u.Rieng.A\n    match b:\n        u.Rieng.A: print(\"a\")\n",
        ),
        (
            "sp_enum_from.vis",
            "from ./lib/util use Rieng\nfn main():\n    let b: Rieng = Rieng.A\n    match b:\n        Rieng.A: print(\"a\")\n",
        ),
    ] {
        let p = d.join(ten);
        ghi(&p, src);
        let (c, o, e) = chay(&d, &["check", p.to_str().unwrap()]);
        let all = format!("{o}\n{e}");
        assert_ne!(c, 0, "{ten} phải bị chặn: {all}");
        assert!(
            all.contains("VS0301") && all.contains("pub(test)"),
            "{ten} thiếu VS0301/pub(test): {all}"
        );
    }

    ghi(
        &d.join("tests/t.vis"),
        r#"use ../lib/util as u
from ../lib/util use BI, Cam, BiMat, Rieng

test fn ns_pub_test():
    assert u.BI == 9
    let x: u.Cam = 3
    assert x == 3
    let b: u.Rieng = u.Rieng.A
    match b:
        u.Rieng.A: assert true
    let t: u.BiMat = u.BiMat("kín")
    let u.BiMat(v) = t
    assert v == "kín"

test fn from_pub_test():
    assert BI == 9
    let x: Cam = 4
    assert x == 4
    let b: Rieng = Rieng.A
    match b:
        Rieng.A: assert true
    let t: BiMat = BiMat("mở")
    let BiMat(v) = t
    assert v == "mở"
"#,
    );
    for engine in ["--interp", "--vm"] {
        let (c, o, e) = chay(&d, &["test", "--no-strict-caps", engine, "tests/t.vis"]);
        assert_eq!(c, 0, "{engine}: stdout={o}\nstderr={e}");
        assert!(
            o.contains("ok 1 - ns_pub_test") && o.contains("ok 2 - from_pub_test"),
            "{engine}: {o}"
        );
    }

    let (c, o, e) = chay(
        &d,
        &["doc", "--public-only", "--format", "json", "lib/util.vis"],
    );
    assert_eq!(c, 0, "vis doc: {e}");
    for an in ["SO", "MaSo", "Email", "Mau"] {
        assert!(o.contains(an), "doc thiếu mục công khai `{an}`: {o}");
    }
    for an in ["BI", "Cam", "BiMat", "Rieng"] {
        assert!(!o.contains(an), "doc --public-only lộ `{an}`: {o}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
