// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-872b (VD-896 / ADR-024 §6)** — đường dẫn `/` thống nhất + facade `pub use` /
//! `pub from ... use` nhiều tầng.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-st872b-{tag}-{}-{}",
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
fn st872b_slash_va_tu_choi_dot_cu() {
    let d = tam("slash");
    ghi(
        &d.join("lib/a.vis"),
        "pub fn cong(x: int) -> int:\n    x + 1\n",
    );
    ghi(&d.join("lib/b.vis"), "pub fn gia_tri() -> int:\n    40\n");
    ghi(
        &d.join("main.vis"),
        "use std/math\nuse ./lib/a as a\nfrom ./lib/b use gia_tri\nfn main():\n    print(math.floor(2.9))\n    print(a.cong(1))\n    print(gia_tri() + 2)\n",
    );
    let (c, o, e) = chay(
        &d,
        &[
            "run",
            "--interp",
            "--no-strict-caps",
            "--no-cache",
            "main.vis",
        ],
    );
    assert_eq!(c, 0, "{o}\n{e}");
    let (cv, ov, ev) = chay(&d, &["run", "--no-strict-caps", "--no-cache", "main.vis"]);
    assert_eq!(cv, 0, "{ov}\n{ev}");
    assert_eq!(o, ov);
    assert_eq!(o, "2\n2\n42\n");

    let vsh = d.join("run.vish");
    ghi(
        &vsh,
        "use std:\n    fs, math\n    env\nfrom std/math use sin as ss\nprint(math.floor(3.9))\nprint(ss(0.0))\n",
    );
    {
        let eng = "--interp";
        let (c, o, e) = chay(
            &d,
            &[
                "run",
                "--no-strict-caps",
                "--no-cache",
                eng,
                vsh.to_str().unwrap(),
            ],
        );
        assert_eq!(c, 0, "{eng}: {o}\n{e}");
        assert_eq!(o, "3\n0\n", "{eng}");
    }

    let am: &[(&str, &str, &str)] = &[
        (
            "dot_std.vis",
            "use std.math\nfn main(): print(1)\n",
            "use std/math",
        ),
        (
            "dot_pkg.vis",
            "use pkg.web.router\nfn main(): print(1)\n",
            "use pkg/web/router",
        ),
        (
            "dot_from.vis",
            "from std.math use sin\nfn main(): print(1)\n",
            "from std/math use",
        ),
        (
            "pubtest_use.vis",
            "pub(test) use ./lib/a\nfn main(): print(1)\n",
            "",
        ),
        (
            "pubtest_from.vis",
            "pub(test) from ./lib/a use cong\nfn main(): print(1)\n",
            "",
        ),
    ];
    for (ten, src, can) in am {
        let p = d.join(ten);
        ghi(&p, src);
        let (c, o, e) = chay(&d, &["check", p.to_str().unwrap()]);
        let all = format!("{o}\n{e}");
        assert_ne!(c, 0, "{ten}: phải lỗi: {all}");
        assert!(all.contains("VS0201"), "{ten}: thiếu VS0201: {all}");
        if !can.is_empty() {
            assert!(
                all.contains("dùng dấu `/`"),
                "{ten}: thiếu gợi ý `/`: {all}"
            );
            assert!(all.contains(can), "{ten}: thiếu `{can}`: {all}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st872b_facade_pub_use_pub_from_nhieu_tang() {
    let d = tam("facade");
    ghi(
        &d.join("lib/sub.vis"),
        r#"pub fn bar(x: int) -> int:
    x + 1
pub type Foo:
    x: int
pub enum Status:
    Ok
    Bad
pub trait Tr:
    fn ten(self) -> str
impl Tr for Foo:
    fn ten(self) -> str:
        "foo"
pub type Email(str)
pub(pkg) fn bi() -> int:
    9
fn rieng() -> int:
    2
"#,
    );
    ghi(
        &d.join("lib/mid.vis"),
        "pub use ./sub as s\npub from ./sub use Foo, bar, Status, Tr, Email\n",
    );
    ghi(
        &d.join("lib/root.vis"),
        "pub use ./mid\npub from ./mid use bar as mid_bar\n",
    );
    ghi(
        &d.join("main.vis"),
        r#"use ./lib/root as a
from ./lib/root use mid_bar
fn main():
    print(a.mid_bar(1))
    print(a.mid.s.bar(2))
    print(a.mid.bar(3))
    let f: a.mid.Foo = a.mid.Foo(x: 4)
    print(f.x)
    let e: a.mid.Email = a.mid.Email("a@b")
    let a.mid.Email(s) = e
    print(s)
    let st: a.mid.Status = a.mid.Status.Ok
    match st:
        a.mid.Status.Ok: print("ok")
        a.mid.Status.Bad: print("bad")
    let d: dyn a.mid.Tr = f
    print(d.ten())
    print(mid_bar(10))
"#,
    );
    let mp = d.join("main.vis");
    let path = mp.to_str().unwrap();
    let (c, o, e) = chay(&d, &["check", path]);
    assert_eq!(c, 0, "check: {o}\n{e}");
    let want = "2\n3\n4\n4\na@b\nok\nfoo\n11\n";
    let (ci, oi, ei) = chay(
        &d,
        &["run", "--interp", "--no-strict-caps", "--no-cache", path],
    );
    assert_eq!(ci, 0, "interp: {oi}\n{ei}");
    let (cv, ov, ev) = chay(&d, &["run", "--no-strict-caps", "--no-cache", path]);
    assert_eq!(cv, 0, "vm: {ov}\n{ev}");
    assert_eq!(oi, want, "stdout: {oi:?}");
    assert_eq!(oi, ov, "interp ≢ vm");

    // `use`/`from` thường không truyền bắc cầu.
    ghi(&d.join("lib/no.vis"), "use ./sub\nfrom ./sub use bar\n");
    ghi(
        &d.join("nontrans.vis"),
        "use ./lib/no as n\nfn main():\n    print(n.bar(1))\n",
    );
    let (c, o, e) = chay(&d, &["check", "nontrans.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "use thường không được truyền bắc cầu: {all}");
    assert!(all.contains("VS0301"), "{all}");
    ghi(
        &d.join("nontrans2.vis"),
        "from ./lib/no use bar\nfn main():\n    print(bar(1))\n",
    );
    let (c, o, e) = chay(&d, &["check", "nontrans2.vis"]);
    assert_ne!(c, 0, "from thường không được truyền bắc cầu: {o}\n{e}");

    // `pub use` không lộ private; `pub(pkg)` lộ trong cùng gói (ADR-033).
    ghi(
        &d.join("hidden_private.vis"),
        "use ./lib/root as a\nfn main():\n    print(a.mid.s.rieng())\n",
    );
    let (c, o, e) = chay(&d, &["check", "hidden_private.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "private: {all}");
    assert!(all.contains("VS0301"), "private: {all}");
    ghi(
        &d.join("pubpkg_cung_goi.vis"),
        "use ./lib/root as a\nfn main():\n    print(a.mid.s.bi())\n",
    );
    let (c, o, e) = chay(
        &d,
        &[
            "run",
            "--no-strict-caps",
            "--no-cache",
            "pubpkg_cung_goi.vis",
        ],
    );
    assert_eq!(c, 0, "pub(pkg) cùng gói: {o}\n{e}");
    assert_eq!(o.trim(), "9");

    // `pub from` chỉ mục `pub` — `private` hoặc `pub(pkg)` ⇒ VS0301.
    for (ten, src, tu) in [
        ("pfrom_priv.vis", "pub from ./lib/sub use rieng\n", "rieng"),
        ("pfrom_test.vis", "pub from ./lib/sub use bi\n", "bi"),
    ] {
        ghi(&d.join(ten), src);
        let (c, o, e) = chay(&d, &["check", ten]);
        let all = format!("{o}\n{e}");
        assert_ne!(c, 0, "{ten}: {all}");
        assert!(all.contains("VS0301") && all.contains(tu), "{ten}: {all}");
    }

    // Trùng mặt tiền ⇒ VS0302.
    for (ten, src) in [
        (
            "dup_item.vis",
            "pub fn bar() -> int:\n    1\npub from ./lib/sub use bar\n",
        ),
        (
            "dup_from.vis",
            "pub from ./lib/sub use bar\npub from ./lib/mid use bar\n",
        ),
        (
            "dup_ns.vis",
            "pub fn s() -> int:\n    1\npub use ./lib/sub as s\n",
        ),
    ] {
        ghi(&d.join(ten), src);
        let (c, o, e) = chay(&d, &["check", ten]);
        let all = format!("{o}\n{e}");
        assert_ne!(c, 0, "{ten}: {all}");
        assert!(all.contains("VS0302"), "{ten}: {all}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st872b_doc_public_only_hien_facade_va_an_rieng() {
    let d = tam("doc");
    ghi(
        &d.join("lib/http.vis"),
        "pub fn get(url: str) -> str:\n    url\npub type Request:\n    url: str\npub enum Status:\n    Ok\n    Bad\nfn bi_mat() -> int:\n    1\n",
    );
    ghi(
        &d.join("lib/router.vis"),
        "pub use ../http as http\npub from ../http use Request, Status as HttpStatus\npub fn route() -> int:\n    1\n",
    );
    ghi(
        &d.join("lib/middleware.vis"),
        "pub fn cors() -> str:\n    \"cors\"\n",
    );
    ghi(
        &d.join("lib/root.vis"),
        "pub use ./router\npub use ./middleware as mw\npub from ./router use:\n    Request, route\n    Status as HttpStatus\n",
    );
    let root = d.join("lib/root.vis");
    let rp = root.to_str().unwrap();
    let (c, o, e) = chay(&d, &["doc", "--public-only", "--format", "json", rp]);
    assert_eq!(c, 0, "doc json: {e}");
    for can in [
        "pub use ./router",
        "pub use ./middleware as mw",
        "pub from ./router use Request",
        "pub from ./router use route",
        "pub from ./router use Status as HttpStatus",
    ] {
        assert!(o.contains(can), "doc json thiếu `{can}`: {o}");
    }
    assert!(!o.contains("bi_mat"), "doc lộ private: {o}");
    let (c, o, e) = chay(&d, &["doc", "--public-only", rp]);
    assert_eq!(c, 0, "doc md: {e}");
    assert!(o.contains("pub use ./router"), "{o}");
    assert!(
        o.contains("pub from ./router use Status as HttpStatus"),
        "{o}"
    );
    let _ = std::fs::remove_dir_all(&d);
}
