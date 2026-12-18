// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-592 (VD-660)** — hai chẩn đoán UX: gọi tên module `std` như hàm (VS0301 sớm) và
//! gợi ý khi JSON inline trong chuỗi nội suy (VS0101, không đụng catalog 57 mã).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    // **ST-00**: tag có `(`, `"`, `:` (vd `s.strip()`, `m.get("z", 0)`) — Windows từ chối
    // tên tệp; thay ký tự lạ bằng `_` để test chạy được cả psvn.
    let tag: String = tag
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let d = std::env::temp_dir().join(format!("vis-st592-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, mode: &[&str]) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(mode);
    let o = c.arg(&f).output().expect("chạy vis");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

#[test]
fn module_goi_nhu_ham_bi_bat_som() {
    // **ST-1292**: `path` nay là builtin chuyển đổi `path(str) -> path`, nên ca chẩn đoán
    // "module std gọi như hàm" chuyển sang module khác (`fs`); `path("a/b")` chạy thật.
    let src = "use std/fs\nfn main():\n    print(fs(\"a/b\"))\n";
    let (c, o, e) = chay("module-bad", src, &["check"]);
    assert_eq!(c, 1, "phải là TAP not ok: {o} {e}");
    assert!(o.contains("VS0301"), "cần VS0301: {o}");
    assert!(
        o.contains("không phải hàm"),
        "cần gợi ý module-không-phải-hàm: {o}"
    );
    assert!(o.contains("fs.<tên>"), "cần chỉ cách gọi: {o}");
}

#[test]
fn path_join_van_chay() {
    let src = "use std/path\nfn main():\n    print(path.join(\"a\", \"b\"))\n";
    let (c, o, e) = chay("path-ok", src, &["run", "--no-cache"]);
    assert_eq!(c, 0, "path.join phải chạy: {o} {e}");
    // Windows dùng `\`; chuẩn hoá để cùng kỳ vọng.
    assert_eq!(o.replace('\\', "/"), "a/b\n");
}

/// **ST-945** — chẩn đoán trong mảnh nội suy (kể cả lồng cấp 2/3/collapse) trỏ đúng
/// `dòng:cột` trong tệp gốc, không lệch theo số byte escape bị nén.
#[test]
fn st945_chan_doan_noi_suy_long_dung_toa_do() {
    for (tag, src, want) in [
        (
            "s1-bare",
            r#"fn f(s: str) -> str:
    s + "!"

fn main():
    print("X{f("a\\", zzz)}Y")
"#,
            "VS0301 5:23",
        ),
        (
            "s2-esc",
            r#"fn f(s: str) -> str:
    s + "!"

fn main():
    print("X{f(\"a\\\\\", zzz)}Y")
"#,
            "VS0301 5:27",
        ),
        (
            "s4-nest2",
            r#"fn f(s: str) -> str:
    s + "!"

fn main():
    print("A{f(\"B{zzz}C\")}D")
"#,
            "VS0301 5:20",
        ),
        (
            "s4b-nest2-collapse",
            r#"fn f(s: str) -> str:
    s + "!"

fn main():
    print("A{f(\"B\\\\{zzz}C\")}D")
"#,
            "VS0301 5:24",
        ),
        (
            "s4c-nest3-collapse",
            r#"fn f(s: str) -> str:
    s + "!"

fn main():
    print("A{f(\"B\\\\{f(\\\"C\\\\\\\\{zzz}D\\\")}E\")}F")
"#,
            "VS0301 5:40",
        ),
        (
            "s7-type",
            r#"fn f(s: str) -> str:
    s + "!"

fn main():
    print("X{f(\"a\\\\\") + (1 + \"b\")}Y")
"#,
            "VS0414 5:30",
        ),
    ] {
        let (c, o, e) = chay(tag, src, &["check"]);
        let all = format!("{o}{e}");
        assert_eq!(c, 1, "[{tag}] phải đỏ check: {all}");
        assert!(all.contains(want), "[{tag}] cần `{want}`: {all}");
    }
}

#[test]
fn json_inline_co_goi_y() {
    let src = "fn main():\n    print(\"{\\\"a\\\":1}\")\n";
    let (c, o, e) = chay("json-bad", src, &["check"]);
    assert_eq!(c, 1, "phải là TAP not ok: {o} {e}");
    // **ST-784**: nội suy giải mã escape trước khi parse ⇒ `"a":1` thành expr-spec; mã là VS0412
    // nhưng **giữ nguyên** gợi ý JSON (`{{`/`}}` hoặc chuỗi thô).
    assert!(
        o.contains("VS0412") || o.contains("VS0101"),
        "cần VS0412/VS0101: {o}"
    );
    assert!(o.contains("nếu muốn in JSON"), "cần gợi ý JSON: {o}");
    assert!(o.contains("{{"), "cần gợi ý `{{`/`}}`: {o}");
    assert!(o.contains("r\"\"\""), "cần gợi ý chuỗi thô: {o}");
}

#[test]
fn json_escape_va_raw_chay() {
    let src = "fn main():\n    print(\"{{\\\"a\\\":1}}\")\n    print(r\"\"\"{\"a\":1}\"\"\")\n";
    let (c, o, e) = chay("json-ok", src, &["run", "--no-cache"]);
    assert_eq!(c, 0, "hai dạng gợi ý phải chạy: {o} {e}");
    assert_eq!(o, "{\"a\":1}\n{\"a\":1}\n");
}

#[test]
fn str_cong_int_goi_y_fstring() {
    let src = "fn main():\n    print(\"x\" + 1)\n";
    let (c, o, e) = chay("str-int", src, &["check"]);
    assert_eq!(c, 1, "phải not ok: {o} {e}");
    assert!(o.contains("VS0414"), "cần VS0414: {o}");
    assert!(
        o.contains("f-string") && o.contains("str(x)"),
        "cần gợi ý f-string/str(x): {o}"
    );
    // `int + int` và `str + str` hợp lệ, không gợi ý.
    for (tag, src) in [
        ("int-int", "fn main():\n    print(1 + 2)\n"),
        ("str-str", "fn main():\n    print(\"a\" + \"b\")\n"),
    ] {
        let (c2, o2, _e2) = chay(tag, src, &["check"]);
        assert_eq!(c2, 0, "[{tag}] phải xanh: {o2}");
        assert!(
            !o2.contains("gợi ý: ghép chuỗi"),
            "[{tag}] không được gợi ý: {o2}"
        );
    }
}

#[test]
fn str_index_goi_y_dung_ham_co_that() {
    // Gợi ý cũ nhắc `.graphemes()`/`.byte_at(i)?` — hai method **không tồn tại**.
    let src = "fn main():\n    let s = \"đ😀x\"\n    print(s[0])\n";
    let (c, out, err) = chay("str-index", src, &["check"]);
    assert_eq!(c, 1, "phải đỏ: {out}{err}");
    let all = format!("{out}{err}");
    assert!(all.contains("VS0412"), "cần VS0412: {all}");
    assert!(all.contains(".chars()"), "cần gợi ý .chars(): {all}");
    assert!(all.contains(".char_at(i)"), "cần gợi ý .char_at(i): {all}");
    assert!(all.contains(".slice("), "cần gợi ý .slice(: {all}");
    assert!(
        !all.contains("graphemes") && !all.contains("byte_at"),
        "không được gợi ý method không tồn tại: {all}"
    );

    // Ba hàm được gợi ý phải chạy thật và cho kết quả đúng.
    let ok = "use std/str\nfn main():\n    let s = \"đ😀x\"\n    print(s.chars())\n    print(s.char_at(1))\n    print(s.slice(1, 2))\n";
    let (c, out, err) = chay("str-index-ok", ok, &["run", "--no-cache"]);
    assert_eq!(c, 0, "phải chạy: {out}{err}");
    assert_eq!(out, "[đ, 😀, x]\nSome(😀)\n😀\n");
}

#[test]
fn assert_sai_kieu_bi_tu_choi_tinh() {
    // Trước đây `assert <không-bool>` check xanh rồi trap VS0501 lúc chạy.
    for (tag, src, ma, thong) in [
        (
            "assert-int",
            "fn main():\n    assert 1\n",
            "VS0412",
            "`assert` cần `bool`",
        ),
        (
            "assert-msg",
            "fn main():\n    assert true, 1\n",
            "VS0412",
            "thông điệp phải là `str`",
        ),
        (
            "assert-arity",
            "fn main():\n    assert()\n",
            "VS0401",
            "1 hoặc 2 đối số",
        ),
    ] {
        let (c, out, err) = chay(tag, src, &["check"]);
        assert_eq!(c, 1, "[{tag}] phải đỏ tĩnh: {out}{err}");
        let all = format!("{out}{err}");
        assert!(all.contains(ma), "[{tag}] cần {ma}: {all}");
        assert!(all.contains(thong), "[{tag}] cần `{thong}`: {all}");
    }

    // 1 đối số và 2 đối số hợp lệ vẫn qua check; chạy thật in đúng.
    let ok =
        "fn main():\n    assert 1 > 0\n    assert 2 > 1, \"phải lớn hơn\"\n    print(\"qua\")\n";
    let (c, out, err) = chay("assert-ok", ok, &["run", "--no-cache"]);
    assert_eq!(c, 0, "phải chạy: {out}{err}");
    assert_eq!(out, "qua\n");
}

#[test]
fn range_khong_int_bao_vs0416_de_hieu() {
    for (tag, src) in [
        (
            "range-float",
            "fn main():\n    for i in 1.5..3.0:\n        print(i)\n",
        ),
        (
            "range-mixed",
            "fn main():\n    for i in 1.5..3:\n        print(i)\n",
        ),
    ] {
        let (c, out, err) = chay(tag, src, &["check"]);
        assert_eq!(c, 1, "[{tag}] phải đỏ: {out}{err}");
        let all = format!("{out}{err}");
        assert!(all.contains("VS0416"), "[{tag}] cần VS0416: {all}");
        assert!(
            all.contains("chỉ hỗ trợ `int`"),
            "[{tag}] cần thông điệp range-int: {all}"
        );
        assert!(
            !all.contains("không cùng kiểu/đơn vị"),
            "[{tag}] không được dùng câu mismatch chung: {all}"
        );
    }
    // Range int vẫn xanh và chạy.
    let ok = "fn main():\n    for i in 0..3:\n        print(i)\n";
    let (c, out, err) = chay("range-ok", ok, &["run", "--no-cache"]);
    assert_eq!(c, 0, "phải chạy: {out}{err}");
    assert_eq!(out, "0\n1\n2\n");
}

#[test]
fn toan_tu_cung_kieu_khong_ho_tro_bao_ro() {
    for (tag, src, ma, thong, cam) in [
        (
            "bool-add",
            "fn main():\n    print(true + true)\n",
            "VS0414",
            "không hỗ trợ kiểu `bool`",
            "không cùng kiểu/đơn vị",
        ),
        (
            "str-sub",
            "fn main():\n    print(\"a\" - \"b\")\n",
            "VS0414",
            "không hỗ trợ kiểu `str`",
            "không cùng kiểu/đơn vị",
        ),
        (
            "float-rem",
            "fn main():\n    print(1.5 % 2.0)\n",
            "VS0414",
            "không hỗ trợ kiểu `float`",
            "không cùng kiểu/đơn vị",
        ),
        (
            "bool-lt",
            "fn main():\n    print(true < false)\n",
            "VS0412",
            "so sánh thứ tự không hỗ trợ `bool`",
            "cần cùng kiểu sắp được",
        ),
    ] {
        let (c, out, err) = chay(tag, src, &["check"]);
        assert_eq!(c, 1, "[{tag}] phải đỏ: {out}{err}");
        let all = format!("{out}{err}");
        assert!(all.contains(ma), "[{tag}] cần {ma}: {all}");
        assert!(all.contains(thong), "[{tag}] cần `{thong}`: {all}");
        assert!(!all.contains(cam), "[{tag}] không được còn `{cam}`: {all}");
    }

    // Trộn số vẫn promote bình thường.
    let ok = "fn main():\n    print(1 + 2.5)\n    print(1.0 < 2.0)\n";
    let (c, out, err) = chay("num-mix", ok, &["run", "--no-cache"]);
    assert_eq!(c, 0, "phải chạy: {out}{err}");
    assert_eq!(out, "3.5\ntrue\n");
}

#[test]
fn goi_y_not_va_elif() {
    // Người quen C/Rust/JS viết `!x`.
    let (c, out, err) = chay("not-hint", "fn main():\n    print(!true)\n", &["check"]);
    assert_eq!(c, 1, "phải đỏ: {out}{err}");
    let all = format!("{out}{err}");
    assert!(all.contains("VS0201"), "cần VS0201: {all}");
    assert!(all.contains("not expr"), "cần gợi ý `not`: {all}");

    // `else if` (câu lệnh và biểu thức) gợi ý `elif`.
    for (tag, src) in [
        (
            "else-if-stmt",
            "fn main():\n    if true:\n        print(1)\n    else if false:\n        print(2)\n",
        ),
        (
            "else-if-expr",
            "fn main():\n    let x = if true: 1 else if false: 2 else: 3\n    print(x)\n",
        ),
    ] {
        let (c, o, e) = chay(tag, src, &["check"]);
        assert_eq!(c, 1, "[{tag}] phải đỏ: {o}{e}");
        let all = format!("{o}{e}");
        assert!(all.contains("elif"), "[{tag}] cần gợi ý `elif`: {all}");
    }

    // `not` và `elif` hợp lệ vẫn chạy.
    let ok = "fn main():\n    print(not true)\n    if false:\n        print(1)\n    elif true:\n        print(2)\n    else:\n        print(3)\n";
    let (c, out, err) = chay("not-elif-ok", ok, &["run", "--no-cache"]);
    assert_eq!(c, 0, "phải chạy: {out}{err}");
    assert_eq!(out, "false\n2\n");
}

#[test]
fn ten_quen_thuoc_python_js_duoc_goi_y() {
    for (tag, src, thong) in [
        (
            "println",
            "fn main():\n    println(\"x\")\n",
            "dùng `print(...)`",
        ),
        (
            "null",
            "fn main():\n    let x = null\n    print(x)\n",
            "dùng `None`",
        ),
        (
            "range",
            "fn main():\n    for i in range(3):\n        print(i)\n",
            "range `0..n`",
        ),
    ] {
        let (c, out, err) = chay(tag, src, &["check"]);
        assert_eq!(c, 1, "[{tag}] phải đỏ: {out}{err}");
        let all = format!("{out}{err}");
        assert!(all.contains("VS0301"), "[{tag}] cần VS0301: {all}");
        assert!(all.contains(thong), "[{tag}] cần gợi ý `{thong}`: {all}");
    }
}

#[test]
fn tu_khoa_python_duoc_goi_y_cu_phap() {
    for (tag, src, thong) in [
        (
            "import",
            "import std.fs\nfn main():\n    print(1)\n",
            "`use std/<module>`",
        ),
        (
            "def",
            "def f():\n    print(1)\nfn main():\n    f()\n",
            "dùng `fn tên(...):`",
        ),
        (
            "class",
            "fn main():\n    class A:\n        print(1)\n",
            "không dùng `class`",
        ),
        (
            "fstring",
            "fn main():\n    print(f\"chào {1}\")\n",
            "không dùng tiền tố `f`",
        ),
    ] {
        let (c, out, err) = chay(tag, src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{tag}] phải đỏ: {all}");
        assert!(all.contains(thong), "[{tag}] cần gợi ý `{thong}`: {all}");
    }
}

#[test]
fn thoi_quen_c_js_python_duoc_goi_y() {
    let cases = [
        (
            "thieu-colon",
            "fn main():\n    if true\n        print(1)\n",
            "thiếu `:`",
        ),
        (
            "and",
            "fn main():\n    if true && false:\n        print(1)\n",
            "dùng `and`",
        ),
        (
            "or",
            "fn main():\n    if true || false:\n        print(1)\n",
            "dùng `or`",
        ),
        (
            "let-mut",
            "fn main():\n    let mut x = 1\n    x = 2\n",
            "`var x = …`",
        ),
        (
            "let-thieu-eq",
            "fn main():\n    let x\n    print(x)\n",
            "`let x = giá_trị`",
        ),
        (
            "elif-lac",
            "fn main():\n    print(1)\n    elif true:\n        print(2)\n",
            "chỉ đứng ngay sau",
        ),
        (
            "comment-c",
            "fn main():\n    // chú thích\n    print(1)\n",
            "chú thích dùng `#`",
        ),
        (
            "semicolon",
            "fn main():\n    let x = 1;\n    print(x)\n",
            "bỏ dấu `;`",
        ),
        (
            "tham-so-khong-kieu",
            "fn f(x):\n    print(x)\nfn main():\n    f(1)\n",
            "tham số cần kiểu",
        ),
        (
            "void",
            "fn f() -> void:\n    print(1)\nfn main():\n    f()\n",
            "dùng `-> ()`",
        ),
    ];
    for (tag, src, thong) in cases {
        let (c, out, err) = chay(tag, src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{tag}] phải đỏ: {all}");
        assert!(all.contains(thong), "[{tag}] cần gợi ý `{thong}`: {all}");
    }
}

#[test]
fn goi_y_tyck_option_arity_match() {
    // (1) so sánh Option với giá trị trần: nêu rõ vế + cách bóc.
    let (c, out, err) = chay(
        "option-eq",
        "fn main():\n    let x: int? = Some(1)\n    print(x == 1)\n",
        &["check"],
    );
    let all = format!("{out}{err}");
    assert_eq!(c, 1, "{all}");
    assert!(all.contains("VS0412"), "{all}");
    assert!(all.contains("vế trái là `Option`"), "{all}");
    assert!(all.contains("Some("), "{all}");

    // (2) so sánh thứ tự: Option không sắp được, gợi ý bóc trước.
    let (c, out, err) = chay(
        "option-lt",
        "fn main():\n    let x: int? = Some(1)\n    print(x < 1)\n",
        &["check"],
    );
    let all = format!("{out}{err}");
    assert_eq!(c, 1, "{all}");
    assert!(all.contains("vế trái là `Option`"), "{all}");
    assert!(all.contains("x ??"), "{all}");

    // (3) `??` vế trái không Option.
    let (c, out, err) = chay(
        "coalesce-sai",
        "fn main():\n    print(1 ?? 2)\n",
        &["check"],
    );
    let all = format!("{out}{err}");
    assert_eq!(c, 1, "{all}");
    assert!(all.contains("bỏ `??`"), "{all}");
    assert!(all.contains("bọc `Some(…)`"), "{all}");

    // (4) arity in chữ ký kỳ vọng.
    let (c, out, err) = chay(
        "arity-chu-ky",
        "fn cong(a: int, b: int) -> int:\n    a + b\nfn main():\n    print(cong(1))\n",
        &["check"],
    );
    let all = format!("{out}{err}");
    assert_eq!(c, 1, "{all}");
    assert!(all.contains("VS0401"), "{all}");
    assert!(all.contains("chữ ký"), "{all}");
    assert!(all.contains("cong(a: int, b: int) -> int"), "{all}");

    // (5) match thiếu nhánh: nêu ví dụ nhánh còn thiếu.
    let (c, out, err) = chay(
        "match-thieu-none",
        "fn main():\n    let x: int? = Some(1)\n    match x:\n        Some(v): print(v)\n",
        &["check"],
    );
    let all = format!("{out}{err}");
    assert_eq!(c, 1, "{all}");
    assert!(all.contains("VS0402"), "{all}");
    assert!(all.contains("`None: …`"), "{all}");

    // (6) âm: `None == Some(1)` là so sánh hợp lệ, không được chặn.
    let (c, out, err) = chay(
        "none-eq-some",
        "fn main():\n    print(None == Some(1))\n",
        &["check"],
    );
    assert_eq!(c, 0, "không được báo: {out}{err}");
}

#[test]
fn tang_giam_kieu_c_duoc_goi_y() {
    for (tag, src, dau, sua) in [
        (
            "cong",
            "fn main():\n    var x = 1\n    x++\n",
            "`x++`",
            "x = x + 1",
        ),
        (
            "tru",
            "fn main():\n    var x = 1\n    x--\n",
            "`x--`",
            "x = x - 1",
        ),
    ] {
        let (c, out, err) = chay(tag, src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{tag}] phải đỏ: {all}");
        assert!(all.contains(dau), "[{tag}] cần gợi ý {dau}: {all}");
        assert!(all.contains(sua), "[{tag}] cần ví dụ sửa: {all}");
    }
}

#[test]
fn ten_kieu_viet_hoa_duoc_goi_y() {
    for (ten, goi_y, gia_tri) in [
        ("String", "`str`", "\"a\""),
        ("Int", "`int`", "1"),
        ("Float", "`float`", "1.0"),
        ("Bool", "`bool`", "true"),
    ] {
        let src = format!("fn main():\n    let x: {ten} = {gia_tri}\n    print(x)\n");
        let (c, out, err) = chay(ten, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{ten}] phải đỏ: {all}");
        assert!(all.contains("VS0303"), "[{ten}] cần VS0303: {all}");
        assert!(all.contains(goi_y), "[{ten}] cần gợi ý {goi_y}: {all}");
    }
}

#[test]
fn ham_dung_san_python_duoc_goi_y() {
    for (ten, goi_y) in [
        ("sorted", "`list.sort(xs)`"),
        ("sum", "`list.sum(xs)`"),
        ("min", "`math.min(a, b)`"),
        ("max", "`math.max(a, b)`"),
        ("zip", "`list.zip(xs, ys)`"),
        ("enumerate", "`xs.enumerate()`"),
    ] {
        let src = format!("fn main():\n    print({ten}([1]))\n");
        let (c, out, err) = chay(ten, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{ten}] phải đỏ: {all}");
        assert!(all.contains(goi_y), "[{ten}] cần gợi ý {goi_y}: {all}");
    }
}

#[test]
fn st805_kieu_tham_so_thieu_doi_so_bao_ro() {
    for (tag, ann, goi_y) in [
        ("list-0", "list", "`list[T]`"),
        ("set-0", "set", "`set[T]`"),
        ("stream-0", "stream", "`stream[T]`"),
        ("map-0", "map", "`map[K, V]`"),
        ("map-1", "map[str]", "`map[K, V]`"),
        ("opt-0", "Option", "`Option[T]`"),
        ("res-1", "Result[int]", "`Result[T, E]`"),
        ("chan-0", "Chan", "`Chan[T]`"),
        ("task-0", "Task", "`Task[T]`"),
    ] {
        let src = format!("fn f(x: {ann}):\n    print(x)\n");
        let (c, out, err) = chay(tag, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{tag}] phải đỏ: {all}");
        assert!(all.contains("VS0303"), "[{tag}] cần VS0303: {all}");
        assert!(all.contains(goi_y), "[{tag}] cần gợi ý {goi_y}: {all}");
        assert!(
            !all.contains("chưa hỗ trợ"),
            "[{tag}] không được nói dối chưa hỗ trợ: {all}"
        );
    }
}

#[test]
fn tu_khoa_ngon_ngu_khac_duoc_goi_y() {
    for (tag, src, thong) in [
        (
            "switch",
            "fn main():\n    switch x:\n        case 1: print(1)\n",
            "dùng `match x:`",
        ),
        (
            "case",
            "fn main():\n    case 1:\n        print(1)\n",
            "không dùng `case`",
        ),
        (
            "try",
            "fn main():\n    try:\n        print(1)\n",
            "không có `try`/`catch`",
        ),
        ("throw", "fn main():\n    throw \"lỗi\"\n", "không ném lỗi"),
        ("raise", "fn main():\n    raise \"lỗi\"\n", "không ném lỗi"),
        (
            "lambda",
            "fn main():\n    let f = lambda x: x\n",
            "`fn(x): expr`",
        ),
        ("True", "fn main():\n    print(True)\n", "dùng `true`"),
        ("False", "fn main():\n    print(False)\n", "dùng `false`"),
        ("nil", "fn main():\n    let x = nil\n", "dùng `None`"),
    ] {
        let (c, out, err) = chay(tag, src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{tag}] phải đỏ: {all}");
        assert!(all.contains(thong), "[{tag}] cần gợi ý `{thong}`: {all}");
    }
}

#[test]
fn ten_container_kieu_khac_duoc_goi_y() {
    for (ten, goi_y, gia_tri) in [
        ("dict[str, int]", "`map`", "{\"a\": 1}"),
        ("Dict[str, int]", "`map`", "{\"a\": 1}"),
        ("Map[str, int]", "`map`", "{\"a\": 1}"),
        ("List[int]", "`list`", "[1]"),
        ("array[int]", "`list`", "[1]"),
        ("Set[int]", "`set`", "[1].to_set()"),
    ] {
        let src = format!("fn main():\n    let x: {ten} = {gia_tri}\n    print(x)\n");
        let (c, out, err) = chay(ten, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{ten}] phải đỏ: {all}");
        assert!(all.contains(goi_y), "[{ten}] cần gợi ý {goi_y}: {all}");
    }
}

#[test]
fn phuong_thuc_kieu_python_duoc_goi_y() {
    for (expr, goi_y) in [
        ("xs.append(3)", "dùng `push`"),
        ("xs.extend([3])", "`list.concat"),
        ("xs.remove(2)", "`list.remove_at"),
        ("xs.pop()", "`last()`"),
        ("xs.indexOf(2)", "`index_of`"),
        ("m.items()", "`m.entries()`"),
        ("xs.to_map()", "`map.from_entries"),
        ("m.update({\"b\": 2})", "`map.merge"),
    ] {
        let src = format!(
            "fn main():\n    var xs = [1, 2]\n    let m = {{\"a\": 1}}\n    print({expr})\n"
        );
        let (c, out, err) = chay(expr, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{expr}] phải đỏ: {all}");
        assert!(all.contains(goi_y), "[{expr}] cần gợi ý `{goi_y}`: {all}");
    }
}

#[test]
fn phuong_thuc_chuoi_kieu_python_duoc_goi_y() {
    for (expr, goi_y) in [
        ("s.strip()", "`trim`"),
        ("s.length()", "`len()`"),
        ("s.size()", "`char_count()`"),
        ("s.isEmpty()", "`is_empty()`"),
        ("s.startsWith(\"a\")", "`starts_with`"),
        ("s.endsWith(\"a\")", "`ends_with`"),
        ("s.indexOf(\"a\")", "`find`"),
        ("s.toUpperCase()", "`upper()`"),
        ("s.toLowerCase()", "`lower()`"),
        ("s.substring(1)", "`slice`"),
    ] {
        let src = format!("fn main():\n    let s = \"abc\"\n    print({expr})\n");
        let (c, out, err) = chay(expr, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{expr}] phải đỏ: {all}");
        assert!(all.contains(goi_y), "[{expr}] cần gợi ý `{goi_y}`: {all}");
    }
}

#[test]
fn set_contains_duoc_goi_y_has() {
    let src = "fn main():\n    let st = [1, 2].to_set()\n    print(st.contains(1))\n";
    let (c, out, err) = chay("set-contains", src, &["check"]);
    let all = format!("{out}{err}");
    assert_eq!(c, 1, "phải đỏ: {all}");
    assert!(all.contains("`has`"), "cần gợi ý `has`: {all}");
}

#[test]
fn thuoc_tinh_quen_kieu_js_duoc_goi_y() {
    for (expr, goi_y) in [
        ("s.length", "`len()`"),
        ("s.size", "`len()`"),
        ("s.chars", "`chars()`"),
        ("xs.length", "`len()`"),
        ("xs.size", "`len()`"),
        ("xs.first", "`first()`"),
        ("m.length", "`len()`"),
        ("m.size", "`len()`"),
        ("m.count", "`len()`"),
        ("m.keys", "`keys()`"),
        ("m.values", "`values()`"),
    ] {
        let src = format!(
            "fn main():\n    let s = \"abc\"\n    let xs = [1, 2]\n    let m = {{\"a\": 1}}\n    print({expr})\n"
        );
        let (c, out, err) = chay(expr, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{expr}] phải đỏ: {all}");
        assert!(all.contains(goi_y), "[{expr}] cần gợi ý `{goi_y}`: {all}");
        assert!(
            !all.contains("[\"length\"]") && !all.contains("[\"keys\"]"),
            "[{expr}] không được gợi ý truy cập map sai: {all}"
        );
    }
}

/// **ST-821**: `in`/`not in` nay là toán tử thật (ca dương ở `st821_toantu_in`); gợi ý Python
/// chỉ còn cho `is`.
#[test]
fn toan_tu_python_is_duoc_goi_y() {
    for (body, goi_y) in [
        ("if x is None:", "không có toán tử `is`"),
        ("if x is not None:", "không có toán tử `is`"),
    ] {
        let src = format!(
            "fn main():\n    let xs = [1, 2]\n    let s = \"abc\"\n    let x = None\n    {body}\n        print(1)\n"
        );
        let (c, out, err) = chay(body, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{body}] phải đỏ: {all}");
        assert!(all.contains(goi_y), "[{body}] cần gợi ý `{goi_y}`: {all}");
    }
}

#[test]
fn for_thieu_ngoac_mau_duoc_goi_y() {
    let src = "fn main():\n    let xs = [(1, 2)]\n    for i, v in xs:\n        print(i)\n";
    let (c, out, err) = chay("for-pattern", src, &["check"]);
    let all = format!("{out}{err}");
    assert_eq!(c, 1, "phải đỏ: {all}");
    assert!(all.contains("for (k, v) in"), "cần gợi ý ngoặc: {all}");
}

#[test]
fn get_hai_doi_so_duoc_goi_y() {
    for (expr, goi_y) in [
        ("m.get(\"z\", 0)", "`get_or(k, mặc_định)`"),
        ("m.get(\"a\", 9)", "`get_or(k, mặc_định)`"),
        ("xs.get(9, 0)", "`xs.get(i) ?? mặc_định`"),
    ] {
        let src = format!(
            "fn main():\n    let xs = [1, 2]\n    let m = {{\"a\": 1}}\n    print({expr})\n"
        );
        let (c, out, err) = chay(expr, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{expr}] phải đỏ: {all}");
        assert!(all.contains(goi_y), "[{expr}] cần gợi ý `{goi_y}`: {all}");
    }
}

#[test]
fn chuoi_python_co_tham_so_phu_duoc_goi_y() {
    for (expr, goi_y) in [
        (
            "s.replace(\"a\", \"b\", 1)",
            "`str.replace_n(s, cũ, mới, n)`",
        ),
        ("s.split(\",\", 2)", "`str.splitn(s, sep, n)`"),
        ("s.find(\"a\", 1)", "`str.slice` rồi `find`"),
    ] {
        let src = format!("fn main():\n    let s = \"a,b,c\"\n    print({expr})\n");
        let (c, out, err) = chay(expr, &src, &["check"]);
        let all = format!("{out}{err}");
        assert_eq!(c, 1, "[{expr}] phải đỏ: {all}");
        assert!(all.contains(goi_y), "[{expr}] cần gợi ý `{goi_y}`: {all}");
    }
}
