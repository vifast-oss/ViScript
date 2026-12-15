// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 147 (VD-545)** — parity interp ≡ VM cho `math.gcd`/`lcm`/`is_prime`.

use std::path::Path;
use std::process::Command;

fn chay(p: &Path, engine: &str) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn hai_duong(src: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-math-int");
    let p = d.0.join("math_int.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp");
    let a = chay(&p, "--interp");
    let b = chay(&p, "--vm");
    assert_eq!(
        (a.0, &a.1, &a.2),
        (b.0, &b.1, &b.2),
        "interp ≠ VM (exit/stdout/stderr)\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

#[test]
fn gcd_lcm_is_prime_chay_hai_duong() {
    let src = r#"use std/math
fn main():
    print(math.gcd(12, 18))
    print(math.gcd(-12, 18))
    print(math.gcd(0, 0))
    print(math.lcm(4, 6))
    print(math.lcm(0, 5))
    print(math.is_prime(2))
    print(math.is_prime(97))
    print(math.is_prime(1))
    print(math.is_prime(341550071728321))
    print(math.is_prime(2305843009213693951))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(o, "6\n6\n0\n12\n0\ntrue\ntrue\nfalse\nfalse\ntrue\n");
}

#[test]
fn lcm_tran_la_trap_hai_duong() {
    let src = r#"use std/math
fn main():
    print(math.lcm(9223372036854775807, 2))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 101, "phải trap runtime; stdout: {o}");
    assert!(e.contains("tràn i64"), "stderr: {e}");
}
