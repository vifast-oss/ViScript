// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 135 (VD-533)** — parity interp ≡ VM cho `std.log` (text/json/lọc mức).

use std::path::PathBuf;
use std::process::Command;

const CHUONG_TRINH: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/log

fn main():
    match log.debug("bỏ"):
        Ok(_): print("ok")
        Err(e): print("err")
    match log.info("xin chào"):
        Ok(_): print("ok")
        Err(e): print("err")
    match log.with_fields("warn", "có trường", {"b": "2", "a": "x y"}):
        Ok(_): print("ok")
        Err(e): print("err")
    match log.error("lỗi"):
        Ok(_): print("ok")
        Err(e): print("err")
    match log.with_fields("bogus", "x", {"k": "v"}):
        Ok(_): print("bad")
        Err(e): print("bad level")
"#;

fn chay(engine: &str, level: Option<&str>, format: Option<&str>) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-log");
    let p: PathBuf = d.0.join("log.vis");
    std::fs::write(&p, CHUONG_TRINH).expect("ghi tệp");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run")
        .arg("--no-cache")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p);
    c.env_remove("VIS_LOG_LEVEL").env_remove("VIS_LOG_FORMAT");
    if let Some(v) = level {
        c.env("VIS_LOG_LEVEL", v);
    }
    if let Some(v) = format {
        c.env("VIS_LOG_FORMAT", v);
    }
    let o = c.output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn khop(level: Option<&str>, format: Option<&str>, stdout: &str, stderr: &str) {
    let i = chay("--interp", level, format);
    let v = chay("--vm", level, format);
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM (stdout)");
    assert_eq!(i.2, v.2, "interp ≠ VM (stderr)");
    assert_eq!(i.1, stdout, "stdout không khớp");
    assert_eq!(i.2, stderr, "stderr không khớp");
}

#[test]
fn log_text_mac_dinh_va_loc() {
    khop(
        None,
        None,
        "ok\nok\nok\nok\nbad level\n",
        "[info] xin chào\n[warn] có trường a=\"x y\" b=2\n[error] lỗi\n",
    );
    khop(
        Some("error"),
        None,
        "ok\nok\nok\nok\nbad level\n",
        "[error] lỗi\n",
    );
}

#[test]
fn log_json_va_env_sai() {
    khop(
        None,
        Some("json"),
        "ok\nok\nok\nok\nbad level\n",
        "{\"level\":\"info\",\"msg\":\"xin chào\",\"fields\":{}}\n{\"level\":\"warn\",\"msg\":\"có trường\",\"fields\":{\"a\":\"x y\",\"b\":\"2\"}}\n{\"level\":\"error\",\"msg\":\"lỗi\",\"fields\":{}}\n",
    );
    khop(Some("bogus"), None, "err\nerr\nerr\nerr\nbad level\n", "");
}
