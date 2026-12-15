// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-530a/b (#251)** — contextual typing cho HOF + lan `Unknown` qua toán tử:
//!
//! * **A**: `list`/`stream` `map`/`filter`/`any`/`all`/`find`/`each` truyền kiểu
//!   phần tử vào tham số lambda chưa chú thích, nên `xs.filter((a) => a.upper())`
//!   trên `list[int]` bị chối tĩnh (`VS0403`) thay vì xanh rồi trap.
//! * **B**: `==`/`!=`/so sánh thứ tự/`&&`/`||` với vế `Unknown` trả `Unknown`
//!   thay vì `bool` sạch, nên biên annot (`let w: int = x.upper() + 1`,
//!   `let r: bool = x.upper() == "hi"`) bị `VS0412` tĩnh.
//!
//! Free-use không biên vẫn giữ hợp đồng #242: `fn(x): print(x == 1)` chạy được.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st530-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-cache"]);
    if !vm {
        c.arg("--interp");
    }
    let o = c.arg(&f).output().expect("chạy vis run");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

fn chay_hai_loi(tag: &str, src: &str, ma: &str) {
    for (ten, vm) in [("interp", false), ("vm", true)] {
        let (code, _, err) = chay(tag, src, vm);
        assert_eq!(code, 2, "{tag} [{ten}]: phải exit 2, stderr: {err}");
        assert!(err.contains(ma), "{tag} [{ten}]: thiếu {ma}: {err}");
    }
}

fn chay_duoc(tag: &str, src: &str, mong: &str) {
    let (ci, oi, ei) = chay(tag, src, false);
    let (cv, ov, ev) = chay(tag, src, true);
    assert_eq!(ci, 0, "{tag} [interp]: exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "{tag} [vm]: exit {cv}, stderr: {ev}");
    assert_eq!(oi, mong, "{tag} [interp]: stdout khác kỳ vọng");
    assert_eq!(oi, ov, "{tag}: VM khác byte stdout");
}

#[test]
fn bin_so_hoc_unknown_bi_0412() {
    chay_hai_loi(
        "bin-add",
        r#"fn main():
    let f = fn(x):
        let w: int = x.upper() + 1
        print(w)
    f(123)
"#,
        "VS0412",
    );
}

#[test]
fn bin_so_sanh_unknown_bi_0412() {
    chay_hai_loi(
        "bin-eq",
        r#"fn main():
    let f = fn(x):
        let r: bool = x.upper() == "hi"
        print(r)
    f(123)
"#,
        "VS0412",
    );
}

#[test]
fn and_voi_unknown_cung_bi_0412() {
    chay_hai_loi(
        "and-unknown",
        r#"fn main():
    let f = fn(x):
        let r: bool = (x.upper() == "hi") and true
        print(r)
    f(123)
"#,
        "VS0412",
    );
}

#[test]
fn filter_list_int_bat_method_sai_kieu() {
    chay_hai_loi(
        "filter-upper",
        r#"fn main():
    let xs = [1, 2]
    print(xs.filter((a) => a.upper() == "x"))
"#,
        "VS0403",
    );
}

#[test]
fn filter_list_int_bat_toan_tu_sai_kieu() {
    chay_hai_loi(
        "filter-add-str",
        r#"fn main():
    let xs = [1, 2]
    print(xs.filter((a) => a + "s" > 0))
"#,
        "VS0414",
    );
}

/// Lambda trong HOF vẫn in đúng kiểu sau contextual typing (không hồi quy).
#[test]
fn filter_va_map_chay_dung() {
    chay_duoc(
        "filter-ok",
        r#"fn main():
    let xs = [1, 2, 3]
    print(xs.filter((a) => a > 1))
    let ss = ["a", "b"]
    print(ss.map((a) => a.upper()))
"#,
        "[2, 3]\n[A, B]\n",
    );
}

/// So sánh với `Unknown` không biên vẫn chạy được (hợp đồng #242).
#[test]
fn so_sanh_unknown_khong_bien_van_chay() {
    chay_duoc(
        "eq-free",
        r#"fn main():
    let f = fn(x): print(x == 1)
    f(1)
    f(2)
"#,
        "true\nfalse\n",
    );
}

/// Tham số lambda chưa chú thích dùng free-use vẫn chạy (không chặn oan).
#[test]
fn lambda_free_use_van_chay() {
    chay_duoc(
        "free-use",
        r#"fn main():
    let f = fn(x): print(x)
    f(123)
    f("s")
"#,
        "123\ns\n",
    );
}
