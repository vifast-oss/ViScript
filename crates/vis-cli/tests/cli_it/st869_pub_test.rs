// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-869 (VD-894 / ADR-024)** — `vis test` giữ ngữ cảnh module gốc (`--test-entry`) và
//! tầm nhìn `pub(test)` bảo vệ đóng gói.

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

fn sha_hex(text: &str) -> String {
    let mut t = text.replace("\r\n", "\n");
    if !t.ends_with('\n') {
        t.push('\n');
    }
    vis_bytecode::format::bytes_hash(t.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Tạo gói giả lập `tpl@0.1.0` trong `d/.vis/pkg/tpl/0.1.0/src/main.vis` + `d/vis.lock`.
fn cai_goi_gia(d: &Path, src: &str) {
    let main = "src/main.vis";
    ghi(&d.join(".vis/pkg/tpl/0.1.0").join(main), src);
    let fsha = sha_hex(src);
    let zero = "0".repeat(64);
    let lock = format!(
        "{{\"lock\":3,\"roots\":{{\"tpl\":\"=0.1.0\"}},\"packages\":[{{\"name\":\"tpl\",\"version\":\"0.1.0\",\"version_req\":\"=0.1.0\",\"entry\":\"{main}\",\"sha256\":\"{zero}\",\"files\":[{{\"path\":\"{main}\",\"sha256\":\"{fsha}\"}}],\"deps\":{{}}}}]}}\n"
    );
    ghi(&d.join("vis.lock"), &lock);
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
    for engine in ["--interp", "--vm"] {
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

/// `pub(test)` thấy qua `use ../lib/util` + `from ../lib/util use` trong `test fn`
/// (`vis check` + `vis test`), bị `VS0301` ở mã sản phẩm, ẩn khỏi `vis doc --public-only`.
#[test]
fn pub_test_xanh_trong_test_va_bi_chan_o_san_pham() {
    let d = tam("pubtest");
    ghi(
        &d.join("lib/util.vis"),
        "pub fn cong_khai() -> int:\n    1\npub(test) fn noi_bo() -> int:\n    2\npub(test) const SO: int = 3\npub(test) type KiemTra:\n    x: int\npub(test) enum TrangThai:\n    Ok\n    Bad\npub(test) trait DacBiet:\n    fn ten(self) -> str\n",
    );
    let tests = d.join("tests/t.vis");
    ghi(
        &tests,
        "use ../lib/util as u\nfrom ../lib/util use noi_bo, SO, KiemTra, TrangThai\ntest fn qua_ns():\n    assert u.noi_bo() == 2\n    let k: u.KiemTra = u.KiemTra(x: 7)\n    assert k.x == 7\n    let s: u.TrangThai = u.TrangThai.Ok\n    match s:\n        u.TrangThai.Ok: assert true\n        u.TrangThai.Bad: assert true\ntest fn qua_from():\n    assert noi_bo() == 2\n    assert SO == 3\n    let k: KiemTra = KiemTra(x: 8)\n    assert k.x == 8\n    let s: TrangThai = TrangThai.Bad\n    match s:\n        TrangThai.Ok: assert true\n        TrangThai.Bad: assert true\n",
    );
    let (c, o, e) = chay(&d, &["check", tests.to_str().unwrap()]);
    assert_eq!(c, 0, "check test file: {o}\n{e}");
    for engine in ["--interp", "--vm"] {
        let (c, o, e) = chay(&d, &["test", "--no-strict-caps", engine, "tests/t.vis"]);
        assert_eq!(c, 0, "{engine}: {o}\n{e}");
        assert!(
            o.contains("ok 1 - qua_ns") && o.contains("ok 2 - qua_from"),
            "{o}"
        );
    }

    let san_ns = d.join("sp_ns.vis");
    ghi(
        &san_ns,
        "use ./lib/util as u\nfn f() -> int:\n    u.noi_bo()\nfn main():\n    print(f())\n",
    );
    let (c, o, e) = chay(&d, &["check", san_ns.to_str().unwrap()]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "phải chặn ns ở sản phẩm: {all}");
    assert!(all.contains("VS0301") && all.contains("pub(test)"), "{all}");

    let san_from = d.join("sp_from.vis");
    ghi(
        &san_from,
        "from ./lib/util use noi_bo\nfn f() -> int:\n    noi_bo()\nfn main():\n    print(f())\n",
    );
    let (c, o, e) = chay(&d, &["check", san_from.to_str().unwrap()]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "phải chặn from ở sản phẩm: {all}");
    assert!(all.contains("VS0301") && all.contains("pub(test)"), "{all}");

    let san_kieu = d.join("sp_kieu.vis");
    ghi(
        &san_kieu,
        "use ./lib/util as u\nfn f() -> int:\n    let k: u.KiemTra = u.KiemTra(x: 1)\n    k.x\nfn main():\n    print(f())\n",
    );
    let (c, o, e) = chay(&d, &["check", san_kieu.to_str().unwrap()]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "phải chặn kiểu pub(test): {all}");
    assert!(all.contains("VS0301") && all.contains("pub(test)"), "{all}");

    let san_trait = d.join("sp_trait.vis");
    ghi(
        &san_trait,
        "use ./lib/util as u\ntype M:\n    x: int\nimpl u.DacBiet for M:\n    fn ten(self) -> str:\n        \"m\"\nfn main():\n    print(\"x\")\n",
    );
    let (c, o, e) = chay(&d, &["check", san_trait.to_str().unwrap()]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "phải chặn trait pub(test): {all}");
    assert!(all.contains("VS0301") && all.contains("pub(test)"), "{all}");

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

/// `pub(test)` **không bao giờ** thấy xuyên `pkg.*` (kể cả khi chạy `vis test`), và
/// `pub(...)` khác `pub(test)` báo `VS0201`.
#[test]
fn pub_test_khong_xuyen_pkg_va_parser_am() {
    let d = tam("pkg");
    cai_goi_gia(
        &d,
        "pub fn cong_khai() -> int:\n    1\npub(test) fn bi_mat() -> int:\n    2\n",
    );
    ghi(
        &d.join("t_from.vis"),
        "from pkg/tpl use bi_mat\ntest fn thu():\n    assert bi_mat() == 2\n",
    );
    let (c, o, e) = chay(&d, &["check", "t_from.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "from pkg phải ẩn pub(test): {all}");
    assert!(all.contains("VS0301") && all.contains("pub(test)"), "{all}");
    let (c, o, e) = chay(&d, &["test", "--no-strict-caps", "--interp", "t_from.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "vis test vẫn không thấy pub(test) từ pkg: {all}");

    ghi(
        &d.join("t_ns.vis"),
        "use pkg/tpl as p\ntest fn thu():\n    assert p.bi_mat() == 2\n",
    );
    let (c, o, e) = chay(&d, &["check", "t_ns.vis"]);
    let all = format!("{o}\n{e}");
    assert_ne!(c, 0, "ns pkg phải ẩn pub(test): {all}");
    assert!(all.contains("VS0301") && all.contains("pub(test)"), "{all}");

    for (ten, src) in [
        (
            "am1.vis",
            "pub(foo) fn x() -> int:\n    1\nfn main(): print(x())\n",
        ),
        (
            "am2.vis",
            "pub() fn x() -> int:\n    1\nfn main(): print(x())\n",
        ),
    ] {
        ghi(&d.join(ten), src);
        let (c, o, e) = chay(&d, &["check", ten]);
        let all = format!("{o}\n{e}");
        assert_ne!(c, 0, "{ten}: {all}");
        assert!(
            all.contains("VS0201") && all.contains("chỉ hỗ trợ `pub` hoặc `pub(test)`"),
            "{ten}: {all}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
