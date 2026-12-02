// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-402a..c (Sóng 92, Track v1.3, ADR-010)** — E2E v2-compat, dogfooding đa module, đóng gói .vsix.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

fn tmp_dir(tag: &str) -> PathBuf {
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-v13e2e-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn vis(cwd: &PathBuf, args: &[&str]) -> (i32, String, String) {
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

fn vis_stdin(cwd: &PathBuf, args: &[&str], stdin: &str) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn vis");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let o = child.wait_with_output().expect("wait");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn v2_compat_tap_stderr_khong_doi_exit() {
    let d = tmp_dir("v2tap");
    let f = d.join("a.vis");
    // V2-CAPS: dùng std.fs nhưng không khai cap[...] — tệp vẫn hợp lệ 1.x.
    std::fs::write(&f, "use std.fs\nfn main() -> int:\n    return 0\n").unwrap();
    let (c, o, e) = vis(&d, &["check", "--v2-compat", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "exit phải giữ 0: stdout={o} stderr={e}");
    assert!(o.contains("ok 1"), "TAP stdout phải giữ: {o}");
    assert!(e.contains("[v2-compat]"), "thiếu cảnh báo stderr: {e}");
    assert!(e.contains("V2-CAPS"), "thiếu rule V2-CAPS: {e}");
}

#[test]
fn v2_compat_json_co_truong_va_stderr_rong() {
    let d = tmp_dir("v2json");
    let f = d.join("a.vis");
    std::fs::write(&f, "use std.fs\nfn main() -> int:\n    return 0\n").unwrap();
    let (c, o, e) = vis(&d, &["check", "--json", "--v2-compat", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "exit phải giữ 0: stdout={o} stderr={e}");
    assert!(o.contains("\"v2_compat\""), "thiếu v2_compat: {o}");
    assert!(o.contains("\"V2-CAPS\""), "thiếu rule: {o}");
    assert!(e.trim().is_empty(), "json mode stderr phải rỗng: {e}");
}

#[test]
fn v2_compat_stdin() {
    let d = tmp_dir("v2stdin");
    let src = "use std.fs\nfn main() -> int:\n    return 0\n";
    let (c, o, e) = vis_stdin(&d, &["check", "--stdin", "--v2-compat"], src);
    let (c2, o2, e2) = vis_stdin(&d, &["check", "--stdin", "--json", "--v2-compat"], src);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "stdin tap exit: {o} {e}");
    assert!(o.contains("ok 1"), "stdin tap: {o}");
    assert!(e.contains("[v2-compat]"), "stdin tap stderr: {e}");
    assert_eq!(c2, 0, "stdin json exit: {o2} {e2}");
    assert!(o2.contains("\"v2_compat\""), "stdin json: {o2}");
    assert!(e2.trim().is_empty(), "stdin json stderr: {e2}");
}

#[test]
fn v2_compat_khong_bat_mac_dinh() {
    let d = tmp_dir("v2off");
    let f = d.join("a.vis");
    std::fs::write(&f, "use std.fs\nfn main() -> int:\n    return 0\n").unwrap();
    let (c, _o, e) = vis(&d, &["check", f.to_str().unwrap()]);
    let (c2, o2, e2) = vis(&d, &["check", "--json", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(!e.contains("[v2-compat]"), "mặc định không in v2-compat: {e}");
    assert_eq!(c2, 0, "stderr: {e2}");
    assert!(!o2.contains("v2_compat"), "mặc định json không có v2_compat: {o2}");
    assert!(e2.trim().is_empty(), "stderr: {e2}");
}

#[test]
fn v2_compat_khong_bao_nham_trong_chuoi_va_comment() {
    let d = tmp_dir("v2skip");
    let f = d.join("a.vis");
    // chan(0) và .span chỉ xuất hiện trong chuỗi/comment — không được báo.
    let src = "fn main() -> int:\n    let s = \"chan(0) e.span\"\n    # chan(0) .span\n    return 0\n";
    std::fs::write(&f, src).unwrap();
    let (c, o, e) = vis(&d, &["check", "--v2-compat", f.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "stderr: {e}\nstdout: {o}");
    assert!(!e.contains("V2-CHAN0"), "không được báo nhầm V2-CHAN0: {e}");
    assert!(!e.contains("V2-ERRSPAN"), "không được báo nhầm V2-ERRSPAN: {e}");
}
