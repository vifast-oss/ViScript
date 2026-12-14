// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844c2 (ADR-022 §4)** — lambda inline `spawn (fn…)(…)`, đối số `--tên` cho closure
//! (`spawn f(--x: …)`), và closure spawn trong thân task worker.
//!
//! Bổ sung cho `st844c_spawn_closure.rs` (đường cơ bản + `VS0508`).

use super::st317b_worker_orchestrate::{
    anh, frame_1, frame_vm_1, frame_vm_w, frame_w, interp, so_khop, vm,
};

const TEN: &str = r#"fn main():
    let t = spawn (fn(y: int, x: int) -> int:
        x * 10 + y
    )(--x: 3, --y: 4)
    print(await t)
    let f = fn(y: int, x: int) -> int: x * 100 + y
    let t2 = spawn f(--y: 5, --x: 6)
    print(await t2)
    print(await spawn (fn(a: int) -> int: a + 1)(1))
"#;

/// **ST-844c2** — lambda inline + closure biến nhận `--tên`: xếp theo khai báo, parity
/// interp ↔ VM ở đường phẳng và frame W=1.
#[test]
fn st844c2_ten_closure_parity() {
    let a = anh(TEN);
    for (i, v, nhan) in [
        (interp(TEN, &a, 1), vm(TEN, &a, 1), "phẳng"),
        (frame_1(TEN, &a), frame_vm_1(TEN, &a), "frame"),
    ] {
        so_khop(&i, &v, &format!("spawn closure --tên ({nhan})"));
        assert_eq!(i.stdout, "34\n605\n2\n", "{nhan}: {:?}", i.diagnostics);
        assert!(i.diagnostics.is_empty(), "{nhan}: {:?}", i.diagnostics);
    }
}

/// **ST-844c2** — closure spawn **trong thân task worker**: W=1 và W>1 chạy đúng (closure
/// cục bộ của task không đi qua pool nên không phải `VS0508`).
#[test]
fn st844c2_closure_trong_task_worker() {
    const SRC: &str = r#"async fn me(n: int) -> int:
    let f = fn(x: int) -> int: x + n
    await spawn f(10)

fn main():
    print(await spawn me(5))
"#;
    let a = anh(SRC);
    for w in [1, 2, 4] {
        let i = if w == 1 {
            frame_1(SRC, &a)
        } else {
            frame_w(SRC, &a, w)
        };
        let v = if w == 1 {
            frame_vm_1(SRC, &a)
        } else {
            frame_vm_w(SRC, &a, w)
        };
        so_khop(&i, &v, &format!("closure trong task W={w}"));
        assert_eq!(i.stdout, "15\n", "W={w}: {:?}", i.diagnostics);
        assert!(i.diagnostics.is_empty(), "W={w}: {:?}", i.diagnostics);
    }
}
