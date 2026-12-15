// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 117 (VD-514)** — parity interp ≡ VM cho `std.math` cơ bản.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn chay(src: &str, engine: &str) -> (i32, String, String) {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-math-{engine}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let p: PathBuf = d.join("math.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn ca(src: &str, mong: &str) {
    let a = chay(src, "--interp");
    let b = chay(src, "--vm");
    assert_eq!(a.0, 0, "interp exit; stderr={}", a.2);
    assert_eq!(b.0, 0, "vm exit; stderr={}", b.2);
    assert_eq!(a.1, b.1, "stdout interp ≠ VM");
    assert_eq!(a.1, mong, "stdout khác mong đợi");
}

#[test]
fn math_co_ban_parity() {
    ca(
        r#"use std/math
fn main():
    print(math.sqrt(9.0) == 3.0)
    print(math.pow(2.0, 10.0) == 1024.0)
    print(math.floor(2.9) == 2.0)
    print(math.ceil(2.1) == 3.0)
    print(math.round(2.5) == 3.0)
    print(math.abs_int(-7) == 7)
    print(math.clamp(5.0, 1.0, 3.0) == 3.0)
    print(math.is_nan(0.0 / 0.0))
    print(math.is_inf(1.0 / 0.0))
    print(math.pi() > 3.14)
    print(math.sin(0.0) == 0.0)
"#,
        "true\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\n",
    );
}

#[test]
fn math_signum_va_is_finite() {
    ca(
        r#"use std/math
fn main():
    print(math.signum(-3.5) == -1.0)
    print(math.signum(3.5) == 1.0)
    print(math.signum(0.0) == 0.0)
    print(math.signum(-0.0) == 0.0)
    print(1.0 / math.signum(-0.0) < 0.0)
    print(math.signum(1.0 / 0.0) == 1.0)
    print(math.signum(-1.0 / 0.0) == -1.0)
    print(math.is_finite(1.5))
    print(math.is_finite(0.0 / 0.0) == false)
    print(math.is_finite(1.0 / 0.0) == false)
"#,
        "true\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\n",
    );
}

#[test]
fn math_atan_cbrt_tanh() {
    ca(
        r#"use std/math
fn main():
    print(math.atan(0.0) == 0.0)
    print(math.atan(1.0) > 0.78)
    print(math.atan(1.0 / 0.0) > 1.57)
    print(math.cbrt(-8.0) == -2.0)
    print(math.cbrt(0.0) == 0.0)
    print(math.tanh(0.0) == 0.0)
    print(math.tanh(1.0 / 0.0) == 1.0)
    print(math.is_nan(math.tanh(0.0 / 0.0)))
"#,
        "true\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\n",
    );
}

#[test]
fn math_goc_va_tran_abs_int() {
    ca(
        r#"use std/math
fn main():
    print(math.abs(-2.5) == 2.5)
    print(math.trunc(-2.9) == -2.0)
    print(math.log2(8.0) == 3.0)
    print(math.hypot(3.0, 4.0) == 5.0)
    print(math.atan2(0.0, 1.0) == 0.0)
"#,
        "true\ntrue\ntrue\ntrue\ntrue\n",
    );
}

#[test]
fn math_abs_int_tran_trap() {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-math-trap-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let p = d.join("trap.vis");
    std::fs::write(
        &p,
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/math\nfn main():\n    print(math.abs_int(-9223372036854775808))\n",
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg(&p)
        .output()
        .expect("chạy vis");
    assert_ne!(o.status.code(), Some(0), "abs_int(i64::MIN) phải trap");
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("tràn số"), "stderr: {err}");
}

#[allow(dead_code)]
fn _giu_path(_p: &Path) {}

#[test]
fn base64_encode_parity() {
    ca(
        r#"use std/base64
fn main():
    print(base64.encode_str("foo"))
    print(base64.encode([251, 255]))
    print(base64.encode_url([251, 255]))
"#,
        "Zm9v\nOk(+/8=)\nOk(-_8)\n",
    );
}

/// **ST-536 (VD-627)** — 6 hàm hyperbolic/exp2: giữ dấu `-0.0`, miền IEEE
/// (`acosh(<1)`/`atanh(|x|>1)` ⇒ `NaN`), `±inf` đúng, `exp2` tràn ⇒ `inf`.
#[test]
fn math_hyperbolic_va_exp2() {
    ca(
        r#"use std/math
fn main():
    print(math.sinh(0.0) == 0.0)
    print(1.0 / math.sinh(-0.0) < 0.0)
    print(math.sinh(1.0 / 0.0) == 1.0 / 0.0)
    print(math.is_nan(math.sinh(0.0 / 0.0)))
    print(math.cosh(0.0) == 1.0)
    print(math.cosh(1.0 / 0.0) == 1.0 / 0.0)
    print(math.asinh(-0.0) == 0.0)
    print(1.0 / math.asinh(-0.0) < 0.0)
    print(math.acosh(1.0) == 0.0)
    print(math.is_nan(math.acosh(0.5)))
    print(math.acosh(1.0 / 0.0) == 1.0 / 0.0)
    print(math.atanh(1.0) == 1.0 / 0.0)
    print(math.atanh(-1.0) == -1.0 / 0.0)
    print(math.is_nan(math.atanh(2.0)))
    print(math.exp2(10.0) == 1024.0)
    print(math.exp2(1024.0) == 1.0 / 0.0)
    print(math.exp2(0.0 - 1.0 / 0.0) == 0.0)
    print(math.cosh(0.0 - 1.0 / 0.0) == 1.0 / 0.0)
    print(math.asinh(1.0 / 0.0) == 1.0 / 0.0)
    print(math.asinh(0.0 - 1.0 / 0.0) == 0.0 - 1.0 / 0.0)
"#,
        "true\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\n",
    );
}
