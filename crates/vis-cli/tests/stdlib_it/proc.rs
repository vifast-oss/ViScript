// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 126 (VD-523)** — parity interp ≡ VM cho `std.proc.run` qua host native.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn chay_voi(engine: &str, strict: bool) -> (i32, String, String) {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-proc-{engine}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let p: PathBuf = d.join("proc.vis");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std.proc
use std.str

fn main():
    match proc.run("{vis}", ["--version"], ""):
        Ok(m):
            print(m["ok"])
            print(m["code"])
            print(str.starts_with(m["stdout"], "vis "))
        Err(e): print("err")
    match proc.run("{vis}", ["--khong-co-tham-so-nay"], ""):
        Ok(m):
            print(m["ok"])
            print(m["code"] != "0")
            print(m["stderr"] != "")
        Err(e): print("err2")
"#
    );
    std::fs::write(&p, src).expect("ghi tệp");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache");
    if strict {
        c.arg("--strict-caps");
    } else {
        c.arg("--no-strict-caps");
    }
    let o = c.arg(engine).arg(&p).output().expect("chạy vis");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn proc_run_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "true\n0\ntrue\nfalse\ntrue\ntrue\n",
        "stdout không khớp"
    );
}

fn chay(engine: &str) -> (i32, String, String) {
    chay_voi(engine, false)
}

#[test]
fn proc_strict_caps_tu_choi() {
    for engine in ["--interp", "--vm"] {
        let (code, _out, err) = chay_voi(engine, true);
        assert_ne!(code, 0, "{engine}: strict-caps phải chặn");
        assert!(
            err.contains("VS0604") || err.contains("[quyền]") || err.contains("quyền"),
            "{engine}: stderr={err}"
        );
    }
}
