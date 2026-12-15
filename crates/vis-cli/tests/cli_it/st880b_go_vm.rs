// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §3)** — gỡ cờ legacy `--vm`: VM là mặc định, `--interp` giữ nguyên;
//! `run`/`test`/`bench` từ chối `--vm` như cờ lạ (exit 2) và help không còn liệt kê `--vm`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "vis-st880b-vm-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn chay(d: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(d)
        .args(args)
        .env_remove("VIS_HOME")
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn run_tu_choi_vm_va_interp_van_chay() {
    let d = tam("run");
    std::fs::write(d.join("main.vis"), "fn main():\n    print(7)\n").expect("ghi");
    let (c, o, e) = chay(&d, &["run", "--vm", "main.vis"]);
    assert_eq!(c, 2, "stdout={o} stderr={e}");
    assert!(e.contains("không hỗ trợ cờ `--vm`"), "{e}");
    let (c, o, e) = chay(&d, &["run", "--interp", "main.vis"]);
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o, "7\n");
    let (c, o, e) = chay(&d, &["run", "--no-cache", "main.vis"]);
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o, "7\n");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn test_va_bench_tu_choi_vm() {
    let d = tam("testbench");
    std::fs::write(d.join("t.vis"), "test fn ok():\n    assert.eq(1, 1)\n").expect("ghi");
    let (c, _o, e) = chay(&d, &["test", "--vm", "t.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("vis test: không hỗ trợ cờ `--vm`"), "{e}");
    let (c, _o, e) = chay(&d, &["bench", "--vm", "t.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("vis bench: cờ không hỗ trợ `--vm`"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn help_khong_lie_ke_vm() {
    let d = tam("help");
    for cmd in ["run", "test", "bench"] {
        let (c, o, e) = chay(&d, &[cmd, "--help"]);
        assert_eq!(c, 0, "{cmd}: {e}");
        assert!(o.contains("dùng: vis"), "{cmd}: {o}");
        assert!(!o.contains("--vm"), "{cmd} help còn --vm: {o}");
    }
    let (c, o, e) = chay(&d, &["--help"]);
    assert_eq!(c, 0, "{e}");
    assert!(!o.contains("--vm"), "usage còn --vm: {o}");
    let _ = std::fs::remove_dir_all(&d);
}
