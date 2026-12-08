// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-395a** (Sóng 84, Track v1.2) — `--strict-caps` cho `--sandbox-check`, `--dry`, `usage vis test`.

use std::path::PathBuf;
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-sc12-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn chay(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn sandbox_check_voi_strict_caps() {
    let d = tam("sc");
    let f = d.join("a.vis");
    std::fs::write(&f, "fn main():\n    print(\"x\")\n").expect("ghi");
    let (c, o, e) = chay(&[
        "run",
        "--sandbox-check",
        "--strict-caps",
        f.to_str().unwrap(),
    ]);
    assert!(o.contains("cưỡng chế runtime: bật"), "stdout: {o}");
    assert!(o.contains("strict-caps: bật"), "stdout: {o}");
    assert!(c == 0 || c == 3, "exit: {c}, stderr: {e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn sandbox_check_voi_no_strict_caps() {
    let d = tam("scn");
    let f = d.join("a.vis");
    std::fs::write(&f, "fn main():\n    print(\"x\")\n").expect("ghi");
    let (c, o, e) = chay(&[
        "run",
        "--sandbox-check",
        "--no-strict-caps",
        f.to_str().unwrap(),
    ]);
    assert!(o.contains("strict-caps: tắt"), "stdout: {o}");
    let _ = c;
    let _ = e;
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dry_voi_strict_caps_va_mac_dinh() {
    let d = tam("dry");
    let f = d.join("a.vis");
    std::fs::write(&f, "fn main():\n    print(\"x\")\n").expect("ghi");
    let (c, o, e) = chay(&["run", "--dry", "--strict-caps", f.to_str().unwrap()]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.is_empty(), "stdout phải rỗng: {o}");
    assert!(e.contains("(không khai báo quyền)"), "stderr: {e}");
    assert!(e.contains("strict-caps: bật"), "stderr: {e}");
    // **ST-409e (`ADR-014` #33)**: mặc định `track/v2.0` **đã siết** ⇒ `--dry` in `bật`;
    // `--no-strict-caps` mới là đường tắt cưỡng chế.
    let (c2, o2, e2) = chay(&["run", "--dry", f.to_str().unwrap()]);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert!(o2.is_empty(), "stdout phải rỗng: {o2}");
    assert_eq!(
        e2, "(không khai báo quyền)\nstrict-caps: bật\n",
        "stderr: {e2:?}"
    );
    let (c3, o3, e3) = chay(&["run", "--dry", "--no-strict-caps", f.to_str().unwrap()]);
    assert_eq!(c3, 0, "stderr: {e3}");
    assert!(o3.is_empty(), "stdout phải rỗng: {o3}");
    assert_eq!(
        e3, "(không khai báo quyền)\nstrict-caps: tắt\n",
        "stderr: {e3:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn usage_liet_ke_vis_test_strict_caps() {
    let (c, _o, e) = chay(&[]);
    assert_eq!(c, 2);
    assert!(e.contains("vis test"), "stderr: {e}");
    assert!(e.contains("[--strict-caps]"), "stderr: {e}");
}

#[test]
fn vis_test_strict_caps_conformance_mau() {
    let d = tam("vt");
    let data = d.join("in.txt");
    std::fs::write(&data, "ok").expect("ghi");
    let path = data.to_string_lossy().replace('\\', "/");
    let clean = d.join("clean.vis");
    std::fs::write(&clean, "test fn ok():\n    assert true\n").expect("ghi");
    let (c, _o, e) = chay(&["test", "--strict-caps", clean.to_str().unwrap()]);
    assert_eq!(c, 0, "stderr: {e}");
    let dirty = d.join("dirty.vis");
    let src = format!(
        "use std.fs\n\ntest fn bad():\n    match fs.read(\"{}\"):\n        Ok(s):\n            assert s == \"ok\"\n        Err(_):\n            assert false\n",
        path
    );
    std::fs::write(&dirty, src).expect("ghi");
    // 1. (ST-409b / VD-475, ADR-014 #33, v2.0.0-alpha.1) mặc định strict-caps BẬT toàn cục
    //    ⇒ `vis test` không --cap cũng bị từ chối quyền.
    let (c0, o0, e0) = chay(&["test", dirty.to_str().unwrap()]);
    assert_ne!(c0, 0, "mặc định phải strict: stderr: {e0}");
    let hop0 = format!("{o0}{e0}");
    assert!(
        hop0.contains("quyền") || hop0.contains("cap[Dir]") || hop0.contains("VS0604"),
        "output: {hop0}"
    );
    // 2. --no-strict-caps là cờ thoát hiểm alpha ⇒ chạy được (đọc file thật).
    let (c1, _o1, e1) = chay(&["test", "--no-strict-caps", dirty.to_str().unwrap()]);
    assert_eq!(c1, 0, "no-strict-caps phải thoát hiểm: stderr: {e1}");
    // 3. --strict-caps tường minh ⇒ cũng bị từ chối như mặc định.
    let (c2, o2, e2) = chay(&["test", "--strict-caps", dirty.to_str().unwrap()]);
    assert_ne!(c2, 0, "stderr: {e2}");
    let hop = format!("{o2}{e2}");
    assert!(
        hop.contains("quyền") || hop.contains("cap[Dir]") || hop.contains("VS0604"),
        "output: {hop}"
    );
    let _ = std::fs::remove_dir_all(&d);
}
