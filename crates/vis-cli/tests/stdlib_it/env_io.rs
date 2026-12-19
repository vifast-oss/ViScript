// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 118 (VD-515)** — parity interp ≡ VM cho `std.env` + `std.io` trên host native.
//!
//! Khoá hợp đồng quan sát được từ CLI: `env.get/has/vars/os/arch/home_dir/temp_dir`,
//! `io.eprint/eprintln/is_tty`. `is_tty` phải `false` khi stdout bị pipe (đúng ca test này);
//! `eprint*` đi **stderr** nên không lẫn vào stdout.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn chay(engine: &str) -> (i32, String, String) {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-envio-{engine}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let p: PathBuf = d.join("envio.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/env
use std/io
fn main(e: cap[Env] @ "*", t: cap[Term]):
    print(env.get("VIS_S118_X"))
    print(env.has("VIS_S118_X"))
    print(env.has("VIS_S118_EMPTY"))
    print(env.has("VIS_S118_KHONG_CO"))
    print(env.get("VIS_S118_KHONG_CO"))
    print(env.vars().contains_key("VIS_S118_X"))
    print(env.os())
    print(env.arch())
    print(env.home_dir())
    print(env.temp_dir())
    io.eprint("E1")
    io.eprintln("E2")
    print(io.is_tty())
"#,
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p)
        .env("VIS_S118_X", "xin-chao")
        .env("VIS_S118_EMPTY", "")
        .output()
        .expect("chạy vis");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn env_io_parity_interp_va_vm() {
    let a = chay("--interp");
    let b = chay("--vm");
    assert_eq!(a.0, 0, "interp exit; stderr={}", a.2);
    assert_eq!(b.0, 0, "vm exit; stderr={}", b.2);
    assert_eq!(a.1, b.1, "stdout interp ≠ VM");
    assert_eq!(a.2, b.2, "stderr interp ≠ VM");
    assert!(
        a.2.starts_with("E1E2\n"),
        "stderr phải bắt đầu E1E2\\n: {:?}",
        a.2
    );
    let dong: Vec<&str> = a.1.lines().collect();
    assert_eq!(dong.len(), 11, "stdout:\n{}", a.1);
    assert_eq!(dong[0], "Some(xin-chao)");
    assert_eq!(&dong[1..4], ["true", "true", "false"]);
    assert_eq!(dong[4], "None");
    assert_eq!(dong[5], "true");
    assert!(!dong[6].is_empty(), "env.os() rỗng");
    assert!(!dong[7].is_empty(), "env.arch() rỗng");
    assert_eq!(
        dong.last().copied(),
        Some("false"),
        "stdout bị pipe ⇒ is_tty=false"
    );
}
