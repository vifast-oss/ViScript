// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844c3 (ADR-022 §2/§3)** — hồi quy audit `scope:`: scope trong thân worker (B1),
//! `?` huỷ scope ở frame (B2), `t.cancel()` worker có hiệu lực (B3), await handle bị scope
//! huỷ không trả `()` (B4).

use super::st317b_worker_orchestrate::{anh, frame_1, frame_vm_1, frame_vm_w, frame_w, so_khop};

const B1_RETURN: &str = r#"async fn noi(n: int) -> int:
    print(n)
    n

async fn me() -> int:
    scope:
        spawn noi(1)
        return 7
    0

fn main():
    print(await spawn me())
"#;

/// **B1** — `scope:` + `return` trong thân task worker: sibling bị huỷ im lặng, không
/// `VS0506` giả; W=1/2/4, frame interp ≡ VM.
#[test]
fn st844c3_scope_return_trong_task_worker() {
    let a = anh(B1_RETURN);
    for w in [1, 2, 4] {
        let (i, v) = if w == 1 {
            (frame_1(B1_RETURN, &a), frame_vm_1(B1_RETURN, &a))
        } else {
            (frame_w(B1_RETURN, &a, w), frame_vm_w(B1_RETURN, &a, w))
        };
        so_khop(&i, &v, &format!("scope return trong task W={w}"));
        assert_eq!(i.stdout, "7\n", "W={w}: {:?}", i.diagnostics);
        assert_eq!(i.exit, 0, "W={w}: {:?}", i.diagnostics);
    }
}

const B2_TRY: &str = r#"async fn noi(n: int) -> int:
    print(n)
    n

fn f(r: Result[int, str]) -> Result[int, str]:
    scope:
        spawn noi(1)
        let x = r?
    Ok(0)

fn main():
    scope:
        print(f(Err("am")))
    print("het")
"#;

/// **B2** — `?` trả sớm trong `scope:` phải huỷ scope ở frame interp như VM.
#[test]
fn st844c3_try_huy_scope_frame() {
    let a = anh(B2_TRY);
    for w in [1, 2, 4] {
        let (i, v) = if w == 1 {
            (frame_1(B2_TRY, &a), frame_vm_1(B2_TRY, &a))
        } else {
            (frame_w(B2_TRY, &a, w), frame_vm_w(B2_TRY, &a, w))
        };
        so_khop(&i, &v, &format!("? trong scope W={w}"));
        assert_eq!(i.stdout, "Err(am)\nhet\n", "W={w}: {:?}", i.diagnostics);
        assert_eq!(i.exit, 0, "W={w}: {:?}", i.diagnostics);
    }
}

const B3_CANCEL: &str = r#"async fn cham() -> int:
    var s = 0
    var i = 0
    while i < 1000:
        s = s + i
        i = i + 1
    print("cham-xong")
    7

fn main():
    let t = spawn cham()
    print(t.cancel())
    print(await t)
"#;

/// **B3** — `t.cancel()` trên task worker phải có hiệu lực: `await` trap `VS0506`, task
/// không chạy tiếp; W=1/2/4, hai engine.
#[test]
fn st844c3_cancel_worker_await_trap() {
    let a = anh(B3_CANCEL);
    for w in [1, 2, 4] {
        let (i, v) = if w == 1 {
            (frame_1(B3_CANCEL, &a), frame_vm_1(B3_CANCEL, &a))
        } else {
            (frame_w(B3_CANCEL, &a, w), frame_vm_w(B3_CANCEL, &a, w))
        };
        so_khop(&i, &v, &format!("cancel worker W={w}"));
        assert_eq!(i.exit, 1, "W={w}: {:?}", i.diagnostics);
        assert!(i.codes().contains(&"VS0506"), "W={w}: {:?}", i.diagnostics);
        assert!(!i.stdout.contains("cham-xong"), "W={w}: {:?}", i.stdout);
    }
}

// **ST-1467**: task `cham` cố ý không in side effect — W=2 có thể huỷ trước khi task kịp chạy,
// làm `stdout` lệch interp ↔ VM một cách không tất định.
const B4_ESCAPED: &str = r#"var ds: list[Task[int]] = []

async fn cham() -> int:
    7

fn f() -> int:
    scope:
        ds.push(spawn cham())
        return 5
    0

fn main():
    print(f())
    print(await ds[0])
"#;

/// **B4** — handle task bị scope huỷ còn sống: `await` trap `VS0506`, không trả `()`.
#[test]
fn st844c3_await_handle_scope_huy_van_trap() {
    let a = anh(B4_ESCAPED);
    for w in [2, 4] {
        let i = frame_w(B4_ESCAPED, &a, w);
        let v = frame_vm_w(B4_ESCAPED, &a, w);
        so_khop(&i, &v, &format!("handle scope huy W={w}"));
        assert_eq!(i.exit, 1, "W={w}: {:?}", i.diagnostics);
        assert!(i.codes().contains(&"VS0506"), "W={w}: {:?}", i.diagnostics);
        assert!(!i.stdout.contains("()"), "W={w}: {:?}", i.stdout);
    }
}
