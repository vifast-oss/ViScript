// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-823** — (a) `Config()` khi mọi trường có mặc định; (b) unit variant trần theo kiểu
//! đích (`let m: Mau = Do`, `f(Do)`, `return Do`), cục bộ vẫn thắng, thiếu kiểu đích gợi ý.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st823-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, mode: &[&str]) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp");
    let bin = env!("CARGO_BIN_EXE_vis");
    let out = Command::new(bin)
        .args(mode)
        .arg(&f)
        .current_dir(&d)
        .output()
        .expect("chạy vis");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

const DUONG: &str = r#"type Config:
    host: str = "localhost"
    port: int = 8080

enum Mau:
    Do
    Xanh

enum Lop:
    Do
    Vang

fn f(m: Mau) -> str:
    match m:
        Do: return "mau-do"
        Xanh: return "mau-xanh"

fn g(l: Lop) -> str:
    match l:
        Do: return "lop-do"
        Vang: return "lop-vang"

fn lay() -> Mau:
    return Do

fn main():
    let c = Config()
    print(c.host, c.port)
    let c2: Config = Config()
    print(c2.port)
    let m: Mau = Do
    print(m)
    print(f(Do))
    print(g(Do))
    print(lay())
    let mo: Mau? = Do
    print(mo)
    let xs: list[Mau] = [Do, Xanh]
    print(xs)
"#;

#[test]
fn ctor_rong_va_unit_variant_hai_engine() {
    let (ca, oa, ea) = chay("duong", DUONG, &["run", "--interp", "--no-cache"]);
    assert_eq!(ca, 0, "interp: {oa} {ea}");
    let (cb, ob, eb) = chay("duong-vm", DUONG, &["run", "--no-cache"]);
    assert_eq!(cb, 0, "VM: {ob} {eb}");
    assert_eq!(ob, oa, "VM phải cùng byte stdout");
    assert_eq!(
        oa, "localhost 8080\n8080\nDo\nmau-do\nlop-do\nDo\nSome(Do)\n[Do, Xanh]\n",
        "interp sai: {oa} {ea}"
    );
}

#[test]
fn ctor_rong_ca_am() {
    for (tag, src, ma, chu) in [
        (
            "thieu-bat-buoc",
            "type U:\n    a: int\n    b: int = 7\n\nfn main():\n    print(U())\n",
            "VS0412",
            "dựng bản ghi `U` thiếu trường",
        ),
        (
            "lit-an-danh",
            "type C:\n    host: str = \"x\"\n\nfn main():\n    let c: C = {}\n    print(c)\n",
            "VS0412",
            "",
        ),
    ] {
        let (c, o, e) = chay(tag, src, &["check"]);
        let all = format!("{o}{e}");
        assert_eq!(c, 1, "[{tag}] phải đỏ: {all}");
        assert!(all.contains(ma), "[{tag}] cần {ma}: {all}");
        if !chu.is_empty() {
            assert!(all.contains(chu), "[{tag}] cần `{chu}`: {all}");
        }
    }
}

#[test]
fn unit_variant_ca_am() {
    for (tag, src, phai, khong) in [
        (
            "thieu-annot",
            "enum Mau:\n    Do\n\nfn main():\n    let m = Do\n    print(m)\n",
            "gợi ý: dùng `Mau.Do`",
            "",
        ),
        (
            "hai-enum",
            "enum A:\n    Do\n\nenum B:\n    Do\n\nfn main():\n    let m = Do\n    print(m)\n",
            "tên không tồn tại: `Do`",
            "gợi ý: dùng",
        ),
        (
            "payload",
            "enum Shape:\n    Circle(r: float)\n    Empty\n\nfn main():\n    let s: Shape = Circle\n    print(s)\n",
            "tên không tồn tại: `Circle`",
            "gợi ý: dùng",
        ),
        (
            "cuc-bo-thang",
            "enum Mau:\n    Do\n\nfn main():\n    var Do = 1\n    let m: Mau = Do\n    print(m)\n",
            "VS0412",
            "gợi ý: dùng `Mau.Do`",
        ),
    ] {
        let (c, o, e) = chay(tag, src, &["check"]);
        let all = format!("{o}{e}");
        assert_eq!(c, 1, "[{tag}] phải đỏ: {all}");
        assert!(all.contains(phai), "[{tag}] cần `{phai}`: {all}");
        if !khong.is_empty() {
            assert!(!all.contains(khong), "[{tag}] không được có `{khong}`: {all}");
        }
    }
}
