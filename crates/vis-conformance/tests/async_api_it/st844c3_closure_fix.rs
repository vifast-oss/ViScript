// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844c3 (ADR-022 §4)** — hồi quy audit sau R169: shadow closure/VM, thứ tự `--tên`,
//! closure task không ghi xuyên global (frame ≡ VM), closure bị gán lại.

use super::st317b_worker_orchestrate::{
    anh, frame_1, frame_vm_1, frame_vm_w, frame_w, interp, so_khop, vm,
};

const SHADOW: &str = r#"async fn f(n: int) -> int:
    n + 100

fn main():
    let f = fn(n: int) -> int: n + 1
    print(f(41))
    print(await spawn f(41))
"#;

/// **ST-844c3** — closure cục bộ trùng tên hàm cấp tệp: VM phải chọn theo `sym` như interp.
#[test]
fn st844c3_shadow_closure_khong_goi_nham_ham_cap_te() {
    let a = anh(SHADOW);
    for (i, v, nhan) in [
        (interp(SHADOW, &a, 1), vm(SHADOW, &a, 1), "phẳng"),
        (frame_1(SHADOW, &a), frame_vm_1(SHADOW, &a), "frame"),
    ] {
        so_khop(&i, &v, &format!("shadow closure ({nhan})"));
        assert_eq!(i.stdout, "42\n42\n", "{nhan}: {:?}", i.diagnostics);
    }
}

const ORDER: &str = r#"fn danh(n: int) -> int:
    print(n)
    n

fn main():
    let f = fn(xx: int, yy: int) -> int: xx * 10 + yy
    print(f(--yy: danh(2), --xx: danh(1)))
    print(await spawn f(--yy: danh(4), --xx: danh(3)))
"#;

/// **ST-844c3** — `--tên` closure đánh giá theo **thứ tự nguồn** (SPEC §4.6) rồi xếp theo
/// tham số khai báo; parity interp (frame + phẳng) ≡ VM, kể cả gọi trực tiếp.
#[test]
fn st844c3_ten_closure_theo_thu_tu_nguon() {
    let a = anh(ORDER);
    for (i, v, nhan) in [
        (interp(ORDER, &a, 1), vm(ORDER, &a, 1), "phẳng"),
        (frame_1(ORDER, &a), frame_vm_1(ORDER, &a), "frame"),
    ] {
        so_khop(&i, &v, &format!("thứ tự --tên ({nhan})"));
        assert_eq!(
            i.stdout, "2\n1\n12\n4\n3\n34\n",
            "{nhan}: {:?}",
            i.diagnostics
        );
        assert!(i.diagnostics.is_empty(), "{nhan}: {:?}", i.diagnostics);
    }
}

const REASSIGN: &str = r#"fn main():
    var f = fn(x: int, y: int) -> int: x * 10 + y
    f = fn(a: int, b: int) -> int: a * 100 + b
    print(await spawn f(--b: 2, --a: 1))
"#;

/// **ST-844c3** — closure bị gán lại: bảng `lam_params` theo lần gán cuối, không chặn oan
/// `--tên` bằng tham số cũ.
#[test]
fn st844c3_closure_gan_lai_ten_moi() {
    let a = anh(REASSIGN);
    for (i, v, nhan) in [
        (interp(REASSIGN, &a, 1), vm(REASSIGN, &a, 1), "phẳng"),
        (frame_1(REASSIGN, &a), frame_vm_1(REASSIGN, &a), "frame"),
    ] {
        so_khop(&i, &v, &format!("closure gán lại ({nhan})"));
        assert_eq!(i.stdout, "102\n", "{nhan}: {:?}", i.diagnostics);
    }
}

const GLOBAL: &str = r#"type F = fn() -> int

var x = 0

fn tao() -> F:
    fn() -> int:
        x = 1
        0

fn main():
    let f = tao()
    await spawn f()
    print(x)
"#;

/// **ST-844c3** — task closure bắt biến theo giá trị: ghi `var` cấp tệp trong closure **không**
/// xuyên ra ngoài; frame interp phải khớp VM (trước đây frame in `1`, VM in `0`).
#[test]
fn st844c3_task_closure_khong_ghi_xuyen_global() {
    let a = anh(GLOBAL);
    for (i, v, nhan) in [
        (interp(GLOBAL, &a, 1), vm(GLOBAL, &a, 1), "phẳng"),
        (frame_1(GLOBAL, &a), frame_vm_1(GLOBAL, &a), "frame"),
    ] {
        so_khop(&i, &v, &format!("closure task global ({nhan})"));
        assert_eq!(i.stdout, "0\n", "{nhan}: {:?}", i.diagnostics);
    }
    // **ST-844c3**: closure cấp chương trình không Sendable ⇒ `VS0508` khi W>1.
    for w in [2, 4] {
        let i = frame_w(GLOBAL, &a, w);
        let v = frame_vm_w(GLOBAL, &a, w);
        so_khop(&i, &v, &format!("closure task global W={w}"));
        assert_eq!(i.exit, 1, "W={w}: {:?}", i.diagnostics);
        assert!(i.codes().contains(&"VS0508"), "W={w}: {:?}", i.diagnostics);
    }
}
