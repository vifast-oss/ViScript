// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-395b** (Sóng 84, Track v1.2) — `vis run --audit-caps`: chỉ ghi nhận thiếu quyền,
//! không chặn thực thi (ADR-005 #33 pha 1).

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-audit-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn ghi(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi");
}

fn chay(d: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(crate::common::vis_bin())
        .current_dir(d)
        .args(args)
        .output()
        .expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn ca(d: &Path, them: &[&str]) -> (i32, String, String) {
    let mut a = vec!["run"];
    a.extend_from_slice(them);
    a.push("f.vis");
    let mut b = vec!["run", "--vm", "--no-cache"];
    b.extend_from_slice(them);
    b.push("f.vis");
    let r1 = chay(d, &a);
    let r2 = chay(d, &b);
    assert_eq!(r1.0, r2.0, "exit lệch: {r1:?} vs {r2:?}");
    assert_eq!(r1.1, r2.1, "stdout lệch: {r1:?} vs {r2:?}");
    r1
}

#[test]
fn audit_caps_fs_doc_ghi_log_nhung_khong_chan() {
    let d = tam("fs");
    ghi(&d.join("in.txt"), "xin chào\n");
    let src = "use std.fs\n\nfn main():\n    match fs.read(\"in.txt\"):\n        Ok(s):\n            print(s)\n        Err(e):\n            print(\"ERR\")\n";
    ghi(&d.join("f.vis"), src);
    let (c, o, e) = ca(&d, &["--audit-caps"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "xin chào\n\n", "stdout: {o}");
    assert!(e.contains("[audit-caps] thiếu cap[Dir]"), "stderr: {e}");
}

#[test]
fn audit_caps_fs_vm_parity() {
    let d = tam("fsp");
    ghi(&d.join("in.txt"), "par\n");
    let src = "use std.fs\n\nfn main():\n    match fs.read(\"in.txt\"):\n        Ok(s):\n            print(s)\n        Err(e):\n            print(\"ERR\")\n";
    ghi(&d.join("f.vis"), src);
    let (c, o, e) = ca(&d, &["--audit-caps"]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "par\n\n", "stdout: {o}");
    assert!(e.contains("[audit-caps] thiếu cap[Dir]"), "stderr: {e}");
}

#[test]
fn audit_caps_proc_log_nhung_khong_chan() {
    use std::env;
    let d = tam("proc");
    let tc = crate::common::test_child_bin();
    let tc_parent = std::path::Path::new(tc).parent().unwrap().to_path_buf();
    let mut muc = vec![tc_parent];
    for p in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
        muc.push(p);
    }
    let path_env = env::join_paths(muc).expect("join PATH");
    let src = format!("{} echo a\n", tc);
    ghi(&d.join("f.vish"), &src);
    let mut c = Command::new(crate::common::vis_bin());
    c.current_dir(&d)
        .env("PATH", &path_env)
        .args(["run", "--audit-caps", "f.vish"]);
    let o = c.output().expect("chạy");
    let code = o.status.code().unwrap_or(-1);
    let stderr = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(
        stderr.contains("[audit-caps] thiếu cap[Proc]"),
        "stderr: {stderr}"
    );
    let mut c2 = Command::new(crate::common::vis_bin());
    c2.current_dir(&d).env("PATH", &path_env).args([
        "run",
        "--vm",
        "--no-cache",
        "--audit-caps",
        "f.vish",
    ]);
    let o2 = c2.output().expect("chạy vm");
    assert_eq!(o2.status.code().unwrap_or(-1), 0);
    assert!(String::from_utf8_lossy(&o2.stderr).contains("[audit-caps] thiếu cap[Proc]"));
}

#[test]
fn audit_caps_mau_thuan_strict_caps_exit_2() {
    let d = tam("conflict");
    ghi(&d.join("f.vis"), "fn main():\n    print(\"x\")\n");
    let (c, _o, e) = chay(&d, &["run", "--audit-caps", "--strict-caps", "f.vis"]);
    assert_eq!(c, 2, "stderr: {e}");
    assert!(e.contains("mâu thuẫn"), "stderr: {e}");
}

#[test]
fn mac_dinh_khong_co_audit_caps_im_lang() {
    let d = tam("default");
    ghi(&d.join("in.txt"), "xin chào\n");
    let src = "use std.fs\n\nfn main():\n    match fs.read(\"in.txt\"):\n        Ok(s):\n            print(s)\n        Err(e):\n            print(\"ERR\")\n";
    ghi(&d.join("f.vis"), src);
    let (c, o, e) = ca(&d, &[]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "xin chào\n\n", "stdout: {o}");
    assert!(!e.contains("[audit-caps]"), "stderr: {e}");
}
