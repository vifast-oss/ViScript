// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-844b2 (ADR-022 §6b)** — `scope:` chạy đúng với `--workers > 1`: join theo thứ tự tạo,
//! huỷ anh em khi `return`/`break` không surface `VS0506` ở final join, con trap vẫn trap,
//! task bị `cancel()` tường minh rồi bỏ không bị final join biến thành lỗi.
//!
//! Dùng harness chung `st317b_worker_orchestrate` (frame W1/W2/W4 interp ↔ VM).

use super::st317b_worker_orchestrate::{anh, frame_1, frame_vm_1, frame_vm_w, frame_w, so_khop};

const JOIN: &str = r#"async fn noi(n: int) -> int:
    print(n)
    n

fn main():
    scope:
        spawn noi(1)
        spawn noi(2)
        print("trong")
    print("sau")
"#;

#[test]
fn st844b2_scope_join_worker_parity() {
    let a = anh(JOIN);
    let base_i = frame_1(JOIN, &a);
    let base_v = frame_vm_1(JOIN, &a);
    so_khop(&base_i, &base_v, "scope join W=1");
    assert_eq!(
        base_i.stdout, "trong\n1\n2\nsau\n",
        "{:?}",
        base_i.diagnostics
    );
    for w in [2, 4] {
        let i = frame_w(JOIN, &a, w);
        let v = frame_vm_w(JOIN, &a, w);
        so_khop(&i, &v, &format!("scope join W={w}"));
        assert_eq!(i.stdout, "trong\n1\n2\nsau\n", "W={w}: {:?}", i.diagnostics);
        assert!(i.diagnostics.is_empty(), "W={w}: {:?}", i.diagnostics);
    }
}

const RETURN: &str = r#"async fn noi(n: int) -> int:
    print(n)
    n

fn f() -> int:
    scope:
        spawn noi(9)
        return 5

fn main():
    print(f())
    for i in 0..2:
        scope:
            spawn noi(7)
            break
    let t = noi(8)
    print(t.cancel())
    print("xong")
"#;

#[test]
fn st844b2_scope_huy_anh_em_khong_loi_final_join() {
    let a = anh(RETURN);
    for w in [1, 2, 4] {
        let i = if w == 1 {
            frame_1(RETURN, &a)
        } else {
            frame_w(RETURN, &a, w)
        };
        let v = if w == 1 {
            frame_vm_1(RETURN, &a)
        } else {
            frame_vm_w(RETURN, &a, w)
        };
        // **ST-1246b**: `noi(7)` đua với huỷ của `break` — kịp in hay không tuỳ lịch chạy
        // (từng lệch interp/VM dưới tải gate). Ý đồ khoá là exit/diagnostics, không phải
        // việc bản in của anh em bị huỷ có kịp thoát ra hay không.
        for (nhan, o) in [("interp", &i), ("vm", &v)] {
            assert_eq!(o.exit, 0, "{nhan} W={w}: {:?}", o.diagnostics);
            assert!(
                o.diagnostics.is_empty(),
                "{nhan} W={w}: {:?}",
                o.diagnostics
            );
            assert!(
                o.stdout == "5\ntrue\nxong\n"
                    || o.stdout == "5\ntrue\nxong\n7\n"
                    || o.stdout == "5\n7\ntrue\nxong\n",
                "{nhan} W={w} stdout: {o:?}"
            );
        }
    }
}

const TRAP: &str = r#"async fn noi(n: int) -> int:
    print(n)
    n

async fn hong() -> int:
    let z = 0
    1 // z

fn main():
    scope:
        spawn noi(1)
        spawn hong()
        spawn noi(3)
    print("sau")
"#;

#[test]
fn st844b2_scope_con_trap_van_trap() {
    let a = anh(TRAP);
    for w in [2, 4] {
        let i = frame_w(TRAP, &a, w);
        let v = frame_vm_w(TRAP, &a, w);
        so_khop(&i, &v, &format!("scope con trap W={w}"));
        assert_eq!(i.exit, 1, "W={w}: {:?}", i.diagnostics);
        assert!(i.codes().contains(&"VS0506"), "W={w}: {:?}", i.diagnostics);
        assert!(!i.stdout.contains("sau"), "W={w}: {:?}", i.stdout);
    }
}

const TRONG_TASK: &str = r#"async fn noi(n: int) -> int:
    print(n)
    n

async fn me() -> int:
    scope:
        spawn noi(1)
        spawn noi(2)
    7

fn main():
    print(await spawn me())
"#;

#[test]
fn st844b2_scope_trong_than_worker() {
    let a = anh(TRONG_TASK);
    for w in [2, 4] {
        let i = frame_w(TRONG_TASK, &a, w);
        let v = frame_vm_w(TRONG_TASK, &a, w);
        so_khop(&i, &v, &format!("scope trong task W={w}"));
        assert_eq!(i.stdout, "1\n2\n7\n", "W={w}: {:?}", i.diagnostics);
        assert!(i.diagnostics.is_empty(), "W={w}: {:?}", i.diagnostics);
    }
}
