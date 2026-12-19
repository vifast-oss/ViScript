// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1402** — fixture setup/teardown MVP cho `vis test`: hàm cấp tệp `before_each()` /
//! `after_each()` quanh mỗi `test fn` (chỉ trong tệp có `test fn`), thứ tự trước → test → sau,
//! lỗi hook làm ca đỏ, `--filter`/`--list` không chạy hook; không có hook giữ nguyên hành vi.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn tam(tag: &str) -> PathBuf {
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-fixture-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn ghi(d: &Path, ten: &str, src: &str) {
    std::fs::write(d.join(ten), src).expect("ghi nguồn");
}

fn vis(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn kiem_tap(tap: &str) -> Vec<&str> {
    let ls: Vec<&str> = tap.lines().collect();
    assert_eq!(ls.first().copied(), Some("TAP version 13"), "TAP: {tap:?}");
    let plan: usize = ls
        .get(1)
        .and_then(|l| l.strip_prefix("1.."))
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("thiếu plan: {tap:?}"));
    let so = ls
        .iter()
        .filter(|l| l.starts_with("ok ") || l.starts_with("not ok "))
        .count();
    assert_eq!(plan, so, "plan {plan} ≠ {so}: {tap:?}");
    ls
}

#[test]
fn st1402_hook_thu_tu_va_parity_hai_engine() {
    let d = tam("thu-tu");
    ghi(
        &d,
        "hooks.vis",
        "var state = 0\n\nfn before_each():\n    state = state + 1\n\nfn after_each():\n    assert state == 2\n\ntest fn mot():\n    assert state == 1\n    state = 2\n\ntest fn hai():\n    assert state == 1\n    state = 2\n",
    );
    let (ci, oi, ei) = vis(&["test", "--interp", "--no-strict-caps", d.to_str().unwrap()]);
    assert_eq!(ci, 0, "interp: {oi} {ei}");
    assert_eq!(
        oi, "TAP version 13\n1..2\nok 1 - mot\nok 2 - hai\n",
        "{oi:?}"
    );
    kiem_tap(&oi);
    let (cv, ov, ev) = vis(&["test", "--no-strict-caps", d.to_str().unwrap()]);
    assert_eq!(cv, 0, "vm: {ov} {ev}");
    assert_eq!(ov, oi, "TAP lệch interp/VM");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1402_hook_loi_lam_ca_do_va_loc_list_khong_chay() {
    let d = tam("loi");
    ghi(
        &d,
        "before_hong.vis",
        "fn before_each():\n    assert 1 == 2\n\ntest fn mot():\n    assert true\n",
    );
    ghi(
        &d,
        "after_hong.vis",
        "fn after_each():\n    assert 1 == 2\n\ntest fn mot():\n    assert true\n",
    );
    for ten in ["before_hong.vis", "after_hong.vis"] {
        let p = d.join(ten);
        let (c, o, e) = vis(&[
            "test",
            "--no-strict-caps",
            "--filter",
            "mot",
            p.to_str().unwrap(),
        ]);
        assert_eq!(c, 1, "{ten}: {o} {e}");
        assert!(o.contains("not ok 1 - mot"), "{ten}: {o}");
        kiem_tap(&o);
    }
    // `--list` không chạy hook (hook hỏng vẫn liệt kê exit 0).
    let p = d.join("before_hong.vis");
    let (c, o, e) = vis(&["test", "--no-strict-caps", "--list", p.to_str().unwrap()]);
    assert_eq!(c, 0, "--list: {o} {e}");
    assert!(o.contains("mot"), "{o}");
    // `--filter` không khớp không chạy hook.
    let (c, o, e) = vis(&[
        "test",
        "--no-strict-caps",
        "--filter",
        "khong_khop",
        p.to_str().unwrap(),
    ]);
    assert_eq!(c, 0, "filter rỗng: {o} {e}");
    assert_eq!(o, "TAP version 13\n1..0\n");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1402_hook_khong_ap_cho_fixture_khong_co_test_fn() {
    let d = tam("fixture");
    ghi(
        &d,
        "khong_test.vis",
        "fn before_each():\n    assert 1 == 2\n\nprint(\"ok\")\n",
    );
    std::fs::write(
        d.join("khong_test.out"),
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nok\n",
    )
    .unwrap();
    let (c, o, e) = vis(&["test", "--no-strict-caps", d.to_str().unwrap()]);
    assert_eq!(c, 0, "fixture không test fn không được chạy hook: {o} {e}");
    assert_eq!(o, "TAP version 13\n1..1\nok 1 - khong_test.vis\n", "{o:?}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1402_test_ten_main_voi_hook() {
    let d = tam("ten-main");
    ghi(
        &d,
        "main_hook.vis",
        "var ok = 0\n\nfn before_each():\n    ok = 1\n\ntest fn main():\n    assert ok == 1\n",
    );
    let (c, o, e) = vis(&["test", "--no-strict-caps", d.to_str().unwrap()]);
    assert_eq!(c, 0, "{o} {e}");
    assert_eq!(o, "TAP version 13\n1..1\nok 1 - main\n", "{o:?}");
    let _ = std::fs::remove_dir_all(&d);
}
