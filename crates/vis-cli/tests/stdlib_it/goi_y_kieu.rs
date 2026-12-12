// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-685 (VD-737)** — gợi ý cụ thể khi chỉ lệch `list[int]`→`list[float]` hoặc `int`→`float`:
//! câu `VS0412` phải nêu cách sửa (`xs.map(x => float(x))`, `math.abs_int`, `**`, `float(n)`)
//! thay vì chỉ "cần float, được int".

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st685-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn check(tag: &str, body: &str) -> String {
    let d = tam(tag);
    let p = d.join("main.vis");
    std::fs::write(
        &p,
        format!("use std.list\nuse std.math\nuse std.str\n\nfn main():\n    {body}\n"),
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let _ = std::fs::remove_dir_all(&d);
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn goi_y_list_int_sang_list_float() {
    for body in [
        "print(list.mean([1, 2, 3]))",
        "print(list.median([1, 2, 3]))",
        "print(list.stdev([1, 2]))",
        "print(list.sum_float([1, 2]))",
    ] {
        let out = check("list-float", body);
        assert!(out.contains("cần `list[float]`, được `list[int]`"), "{out}");
        assert!(out.contains("xs.map(x => float(x))"), "thiếu gợi ý: {out}");
    }
}

#[test]
fn goi_y_math_int_sang_float() {
    for (body, goi_y) in [
        ("print(math.abs(-3))", "math.abs_int"),
        ("print(math.min(1, 2.0))", "math.min_int"),
        ("print(math.max(1, 2.0))", "math.max_int"),
        ("print(math.pow(2, 10))", "toán tử `**`"),
        ("print(str.to_fixed(2, 0))", "`float(n)`"),
    ] {
        let out = check("math-float", body);
        assert!(out.contains("cần `float`, được `int`"), "{out}");
        assert!(out.contains(goi_y), "thiếu gợi ý {goi_y}: {out}");
    }
}

/// **ST-687 (VD-739)** — `//`/`%` trên `float` (phản xạ Python) phải gợi ý công thức `math`.
#[test]
fn goi_y_chia_nguyen_va_du_float() {
    for (body, goi_y) in [
        ("print(7.0 // 2)", "math.floor(a / b)"),
        ("print(7 % 2.0)", "a - math.floor(a / b) * b"),
    ] {
        let out = check("float-div", body);
        assert!(out.contains("VS0414"), "{out}");
        assert!(out.contains("chỉ cho `int`"), "thiếu giải thích: {out}");
        assert!(out.contains(goi_y), "thiếu gợi ý {goi_y}: {out}");
    }
}

/// **ST-691 (VD-743)** — đọc thuộc tính kiểu Java/JS trên map/str/list phải gợi ý method đúng.
#[test]
fn goi_y_thuoc_tinh_kieu_java_js() {
    for (body, goi_y) in [
        ("print({\"a\": 1}.isEmpty())", "is_empty()"),
        ("print({\"a\": 1}.containsKey(\"a\"))", "contains_key"),
        ("print({\"a\": 1}.put(\"b\", 2))", "insert"),
        ("print({\"a\": 1}.getOrDefault(\"z\", 0))", "get_or"),
        ("print(\"ab\".len)", "`len()`"),
        ("print([1, 2].len)", "`len()`"),
    ] {
        let out = check("field-hint", body);
        assert!(out.contains("VS0403"), "{out}");
        assert!(out.contains(goi_y), "thiếu gợi ý {goi_y}: {out}");
    }
}
