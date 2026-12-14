// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844c (ADR-022 §4)** — `spawn <closure>`: parity interp ↔ VM, `VS0508` khi
//! `--workers > 1`, và task closure là con của `scope:` (ST-844b).
//!
//! Tách khỏi `st317b_worker_orchestrate.rs` để giữ luật R1 (≤1.500 dòng/tệp).

use super::st317b_worker_orchestrate::{
    anh, frame_1, frame_vm_1, frame_vm_w, frame_w, interp, so_khop, vm,
};

/// **ST-844c (ADR-022 §4)** — `spawn <closure>`: parity interp ↔ VM ở đường phẳng/Local,
/// frame W=1 và Local W=1; capture chỉ đọc thấy **snapshot** lúc tạo closure.
#[test]
fn st844c_spawn_closure_parity_local_va_frame() {
    const SRC: &str = r#"fn main():
    var base = 1
    let f = fn(x: int) -> int: x + base
    base = 9
    print(await spawn f(5))
    let g = fn() -> int: base
    print(await spawn g())
    for i in 0..2:
        let h = fn(n: int) -> int: n * 10
        print(await spawn h(i))
"#;
    let a = anh(SRC);
    // Đường phẳng Off/Local (API) + frame W=1 (production).
    let i_local = interp(SRC, &a, 1);
    let v_local = vm(SRC, &a, 1);
    so_khop(&i_local, &v_local, "spawn closure Local W=1");
    assert_eq!(i_local.stdout, "6\n9\n0\n10\n");
    assert!(i_local.diagnostics.is_empty(), "{:?}", i_local.diagnostics);

    let i_frame = frame_1(SRC, &a);
    let v_frame = frame_vm_1(SRC, &a);
    so_khop(&i_frame, &v_frame, "spawn closure frame W=1");
    assert_eq!(i_frame.stdout, "6\n9\n0\n10\n");
}

/// **ST-844c** — `--workers > 1`: closure/Vm không Sendable ⇒ `VS0508` ở cả hai engine,
/// cả frame lẫn đường phẳng; task async tên vẫn chạy được (không hồi quy).
#[test]
fn st844c_spawn_closure_workers_lon_vs0508() {
    const SRC: &str = r#"fn main():
    let f = fn(x: int) -> int: x + 1
    print(await spawn f(1))
"#;
    let a = anh(SRC);
    for w in [2, 4] {
        let i = interp(SRC, &a, w);
        let v = vm(SRC, &a, w);
        so_khop(&i, &v, "spawn closure W>1");
        assert_eq!(i.exit, 1, "interp W={w}: {:?}", i.diagnostics);
        assert!(i.codes().contains(&"VS0508"), "{:?}", i.diagnostics);
        let fi = frame_w(SRC, &a, w);
        let fv = frame_vm_w(SRC, &a, w);
        assert_eq!(fi.exit, 1, "frame interp W={w}: {:?}", fi.diagnostics);
        assert!(fi.codes().contains(&"VS0508"), "{:?}", fi.diagnostics);
        assert_eq!(fv.exit, 1, "frame VM W={w}: {:?}", fv.diagnostics);
        assert!(fv.codes().contains(&"VS0508"), "{:?}", fv.diagnostics);
    }
}

/// **ST-844c + ST-844b** — task closure là **con của `scope:`**: join khi ra bình thường,
/// huỷ khi `return` xuyên khối.
#[test]
fn st844c_closure_task_trong_scope() {
    const SRC: &str = r#"async fn noi(n: int) -> int:
    print(n)
    n

fn main():
    let f = fn(x: int) -> int: x + 1
    scope:
        spawn noi(1)
        spawn f(2)
    print("sau")
"#;
    let a = anh(SRC);
    for (i, v, nhan) in [
        (interp(SRC, &a, 1), vm(SRC, &a, 1), "phẳng"),
        (frame_1(SRC, &a), frame_vm_1(SRC, &a), "frame"),
    ] {
        so_khop(&i, &v, &format!("closure trong scope ({nhan})"));
        assert_eq!(i.stdout, "1\nsau\n", "{nhan}: {:?}", i.diagnostics);
        assert!(i.diagnostics.is_empty(), "{nhan}: {:?}", i.diagnostics);
    }
}
