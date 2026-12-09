// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 120 (VD-517)** — parity interp ≡ VM cho `std.rand` với seed cố định.
//!
//! `rand.seeded(42)` đặt cùng state trên cả hai engine; mọi hàm sau phải cho **cùng byte**.
//! Chạy interp hai lần để khoá tính tất định giữa process (không phụ thuộc seed thời gian).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn chay(engine: &str) -> (i32, String, String) {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-rand-{engine}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let p: PathBuf = d.join("rand.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std.rand
fn main():
    rand.seeded(42)
    print(rand.int(0, 10))
    print(rand.float())
    print(rand.bool())
    print(rand.bytes(4))
    print(rand.uuid())
    print(rand.choice(["a", "b", "c"]))
    print(rand.shuffle([1, 2, 3, 4, 5]))
"#,
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg(engine)
        .arg(&p)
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
fn rand_seed_co_dinh_parity_va_tat_dinh() {
    let i1 = chay("--interp");
    let i2 = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i1.0, 0, "interp exit; stderr={}", i1.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i1.1, i2.1, "interp hai lần phải cùng dãy");
    assert_eq!(i1.1, v.1, "interp ≠ VM");
    let dong: Vec<&str> = i1.1.lines().collect();
    assert_eq!(dong.len(), 7, "stdout:\n{}", i1.1);
    let n: i64 = dong[0].parse().expect("rand.int phải int");
    assert!((0..=10).contains(&n));
    let f: f64 = dong[1].parse().expect("rand.float phải float");
    assert!((0.0..1.0).contains(&f));
    assert!(matches!(dong[2], "true" | "false"));
    assert!(dong[3].starts_with('[') && dong[3].ends_with(']'));
    assert_eq!(dong[4].len(), 36, "uuid: {}", dong[4]);
    assert!(matches!(dong[5], "a" | "b" | "c"));
    assert!(dong[6].starts_with("[1, 2, 3, 4, 5]") || dong[6].starts_with('['));
}
