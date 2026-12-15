// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-869 (VD-894 / ADR-024) + ST-880d (ADR-033)** — `vis test` giữ ngữ cảnh module gốc
//! (`--test-entry`) và tầm nhìn `pub(pkg)` theo biên gói (`ChuSoHuu`).

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-st869-{tag}-{}-{}",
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

/// Tạo gói path `tpl@0.1.0` live-read (`d/tpl/vis.toml` + `src/main.vis`), khai trong
/// `d/vis.toml` rồi `vis sync` sinh `vis.lock` v4.
fn cai_goi_gia(d: &Path, src: &str) {
    let main = "src/main.vis";
    ghi(
        &d.join("tpl/vis.toml"),
        "[package]\nname = \"tpl\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&d.join("tpl").join(main), src);
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\ntpl = { path = \"tpl\" }\n",
    );
    let (c, o, e) = chay(d, &["sync"]);
    assert_eq!(c, 0, "sync tpl: stdout={o} stderr={e}");
}

/// `vis test` chạy `test fn` trên **đường dẫn gốc** ⇒ `use ./sibling`, `use ../`, `vis.lock`
/// và tệp có `fn main()` đều hoạt động trên cả interp lẫn VM.
#[test]
fn vis_test_giu_ngu_canh_va_khong_dung_fn_main() {
    let d = tam("context");
    cai_goi_gia(&d, "pub fn tra_loi() -> int:\n    9\n");
    ghi(&d.join("shared.vis"), "pub fn gia_tri() -> int:\n    41\n");
    ghi(&d.join("mod/sib.vis"), "pub fn ban() -> int:\n    1\n");
    ghi(
        &d.join("mod/t.vis"),
        "use ./sib\nuse ../shared as sh\nfrom pkg/tpl use tra_loi\nfn main():\n    print(\"KHONG_PHAI_TEST\")\ntest fn kiem_ngu_canh():\n    assert sib.ban() == 1\n    assert sh.gia_tri() == 41\n    assert tra_loi() == 9\n",
    );
    {
        let engine = "--interp";
        let (c, o, e) = chay(
            &d.join("mod"),
            &["test", "--no-strict-caps", engine, "t.vis"],
        );
        assert_eq!(c, 0, "{engine}: stdout={o}\nstderr={e}");
        assert!(o.contains("ok 1 - kiem_ngu_canh"), "{engine}: {o}");
        assert!(
            !o.contains("KHONG_PHAI_TEST"),
            "{engine}: chạy nhầm fn main: {o}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// `pub(pkg)` thấy qua `use ../lib/util` + `from ../lib/util use` trong cùng gói (sản phẩm,
/// `test fn`), ẩn khỏi `vis doc --public-only`.
#[test]
fn pub_pkg_xanh_cung_goi_va_an_khoi_doc() {
    let d = tam("pubtest");
    ghi(
        &d.join("lib/util.vis"),
        "pub fn cong_khai() -> int:\n    1\npub(pkg) fn noi_bo() -> int:\n    2\npub(pkg) const SO: int = 3\npub(pkg) type KiemTra:\n    x: int\npub(pkg) enum TrangThai:\n    Ok\n    Bad\npub(pkg) trait DacBiet:\n    fn ten(self) -> str\n",
    );
    let tests = d.join("tests/t.vis");
    ghi(
        &tests,
        "use ../lib/util as u\nfrom ../lib/util use noi_bo, SO, KiemTra, TrangThai\ntest fn qua_ns():\n    assert u.noi_bo() == 2\n    let k: u.KiemTra = u.KiemTra(x: 7)\n    assert k.x == 7\n    let s: u.TrangThai = u.TrangThai.Ok\n    match s:\n        u.TrangThai.Ok: assert true\n        u.TrangThai.Bad: assert true\ntest fn qua_from():\n    assert noi_bo() == 2\n    assert SO == 3\n    let k: KiemTra = KiemTra(x: 8)\n    assert k.x == 8\n    let s: TrangThai = TrangThai.Bad\n    match s:\n        TrangThai.Ok: assert true\n        TrangThai.Bad: assert true\n",
    );
    let (c, o, e) = chay(&d, &["check", tests.to_str().unwrap()]);
    assert_eq!(c, 0, "check test file: {o}\n{e}");
    {
        let engine = "--interp";
        let (c, o, e) = chay(&d, &["test", "--no-strict-caps", engine, "tests/t.vis"]);
        assert_eq!(c, 0, "{engine}: {o}\n{e}");
        assert!(
            o.contains("ok 1 - qua_ns") && o.contains("ok 2 - qua_from"),
            "{o}"
        );
    }

    // **ST-880d (ADR-033)**: cùng gói (script rời không `vis.toml` ⇒ `ChuSoHuu::Goc`) thì
    // mọi tệp sản phẩm đều thấy `pub(pkg)`.
    let san_ns = d.join("sp_ns.vis");
    ghi(
        &san_ns,
        "use ./lib/util as u\nfn f() -> int:\n    u.noi_bo()\nfn main():\n    print(f())\n",
    );
    let (c, o, e) = chay(
        &d,
        &[
            "run",
            "--no-strict-caps",
            "--no-cache",
            san_ns.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "ns cùng gói: {o}\n{e}");
    assert_eq!(o.trim(), "2");

    let san_from = d.join("sp_from.vis");
    ghi(
        &san_from,
        "from ./lib/util use noi_bo\nfn f() -> int:\n    noi_bo()\nfn main():\n    print(f())\n",
    );
    let (c, o, e) = chay(
        &d,
        &[
            "run",
            "--no-strict-caps",
            "--no-cache",
            san_from.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "from cùng gói: {o}\n{e}");
    assert_eq!(o.trim(), "2");

    let san_kieu = d.join("sp_kieu.vis");
    ghi(
        &san_kieu,
        "use ./lib/util as u\nfn f() -> int:\n    let k: u.KiemTra = u.KiemTra(x: 1)\n    k.x\nfn main():\n    print(f())\n",
    );
    let (c, o, e) = chay(
        &d,
        &[
            "run",
            "--no-strict-caps",
            "--no-cache",
            san_kieu.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "kiểu pub(pkg) cùng gói: {o}\n{e}");
    assert_eq!(o.trim(), "1");

    let san_trait = d.join("sp_trait.vis");
    ghi(
        &san_trait,
        "use ./lib/util as u\ntype M:\n    x: int\nimpl u.DacBiet for M:\n    fn ten(self) -> str:\n        \"m\"\nfn main():\n    print(\"x\")\n",
    );
    let (c, o, e) = chay(&d, &["check", san_trait.to_str().unwrap()]);
    assert_eq!(c, 0, "trait pub(pkg) cùng gói: {o}\n{e}");

    let (c, o, e) = chay(
        &d,
        &["doc", "--public-only", "--format", "json", "lib/util.vis"],
    );
    assert_eq!(c, 0, "vis doc: {e}");
    assert!(o.contains("cong_khai"), "thiếu mục công khai: {o}");
    for an in ["noi_bo", "KiemTra", "TrangThai", "DacBiet", "\"SO\""] {
        assert!(!o.contains(an), "doc --public-only lộ `{an}`: {o}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// `pub(pkg)` **không bao giờ** thấy xuyên `pkg.*` (kể cả khi chạy `vis test`), và
/// `pub(...)` khác `pub(pkg)` (kể cả `pub(test)` đã bỏ) báo `VS0201`.
#[test]
fn pub_pkg_khong_xuyen_pkg_va_parser_am() {
    let d = tam("pkg");
    cai_goi_gia(
        &d,
        "pub fn cong_khai() -> int:\n    1\npub(pkg) fn bi_mat() -> int:\n    2\n",
    );
    ghi(
        &d.join("t_from.vis"),
        "from pkg/tpl use bi_mat\ntest fn thu():\n    assert bi_mat() == 2\n",
    );
    let (c, o, e) = chay(&d, &["check", "t_from.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "from pkg phải ẩn pub(pkg): {all}");
    assert!(all.contains("VS0301") && all.contains("pub(pkg)"), "{all}");
    let (c, o, e) = chay(&d, &["test", "--no-strict-caps", "--interp", "t_from.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "vis test vẫn không thấy pub(pkg) từ pkg: {all}");

    ghi(
        &d.join("t_ns.vis"),
        "use pkg/tpl as p\ntest fn thu():\n    assert p.bi_mat() == 2\n",
    );
    let (c, o, e) = chay(&d, &["check", "t_ns.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "ns pkg phải ẩn pub(pkg): {all}");
    assert!(all.contains("VS0301") && all.contains("pub(pkg)"), "{all}");

    for (ten, src) in [
        (
            "am1.vis",
            "pub(foo) fn x() -> int:\n    1\nfn main(): print(x())\n",
        ),
        (
            "am2.vis",
            "pub() fn x() -> int:\n    1\nfn main(): print(x())\n",
        ),
        (
            "am3.vis",
            "pub(test) fn x() -> int:\n    1\nfn main(): print(x())\n",
        ),
        ("am4.vis", "pub(test) use ./lib/util\nfn main(): print(1)\n"),
    ] {
        ghi(&d.join(ten), src);
        let (c, o, e) = chay(&d, &["check", ten]);
        let all = format!("{o}\n{e}");
        assert_ne!(c, 0, "{ten}: {all}");
        assert!(
            all.contains("VS0201")
                && all.contains(
                    "chỉ hỗ trợ `pub` hoặc `pub(pkg)` — `pub(test)` đã bỏ ở v0.7.0, dùng `test fn` cùng tệp hoặc `pub(pkg)`"
                ),
            "{ten}: {all}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
