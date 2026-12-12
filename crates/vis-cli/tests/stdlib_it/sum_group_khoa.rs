// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-682 (VD-732)** — `list.sum_by` chỉ nhận khoá `int`, `list.group_by` chỉ nhận khoá `str`:
//! chối tại `check` (`VS0412`) thay vì `check` xanh rồi trap `VS0501` ở tầng chạy.
//! Ca dương giữ nguyên (khoá `int`/`str` hợp lệ).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st682-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn check(tag: &str, body: &str) -> (i32, String) {
    let d = tam(tag);
    let p = d.join("main.vis");
    std::fs::write(&p, format!("use std.list\n\nfn main():\n    {body}\n")).expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
    )
}

#[test]
fn sum_by_khoa_float_bi_choli_tai_check() {
    for body in [
        "print(list.sum_by([1.5, 2.5], x => x))",
        "print([1.5, 2.5].sum_by(x => x))",
    ] {
        let (c, out) = check("sum-float", body);
        assert_eq!(c, 1, "phải là lỗi tĩnh, được {c}: {out}");
        assert!(out.contains("VS0412"), "{out}");
        assert!(out.contains("khoá phải `int`"), "{out}");
        assert!(out.contains("list.sum_float"), "thiếu gợi ý: {out}");
    }
}

#[test]
fn group_by_khoa_int_bi_choli_tai_check() {
    for body in [
        "print(list.group_by([1, 2], x => x))",
        "print([1, 2].group_by(x => x))",
    ] {
        let (c, out) = check("group-int", body);
        assert_eq!(c, 1, "phải là lỗi tĩnh, được {c}: {out}");
        assert!(out.contains("VS0412"), "{out}");
        assert!(out.contains("khoá phải `str`"), "{out}");
    }
}

#[test]
fn khoa_hop_le_van_qua_check() {
    for body in [
        "print(list.sum_by([1, 2], x => x))",
        "print(list.sum_by([\"a\"], s => s.len()))",
        "print(list.group_by([\"a\"], s => s))",
        "print(list.group_by([{ten: \"A\"}, {ten: \"B\"}], r => r.ten))",
    ] {
        let (c, out) = check("hop-le", body);
        assert_eq!(c, 0, "khoá hợp lệ phải qua check: {out}");
    }
}
