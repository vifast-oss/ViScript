// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-260** — ba lỗ hổng còn lại của checker (đo trên main `6e26836`):
//!
//! 1. **Pattern bác được trong `let`/`for`**: `let Some(a) = None` từng xanh ở `vis check`,
//!    interp trap còn VM in `()`; `for Some(a) in list[int?]` bỏ qua phần tử không khớp và
//!    (ở interp) dùng lại binding cũ. Nay phải từ chối tĩnh `VS0412` trừ `let … else`,
//!    `if let`/`while let`, hoặc pattern **phủ hết** (`_`, tên trần, tuple/bản ghi toàn `_`).
//! 2. **Rò phạm vi + tên chưa phân giải**: binding `if let` không được sống ngoài nhánh;
//!    tên giá trị chưa khai (`nope`) phải `VS0301` thay vì im lặng `Type::Error`.
//!    Tên dựng sẵn/module/tiền tố kiểu vẫn được miễn.
//! 3. **Luật bản ghi**: ctor trường lạ (`U(a: 1, zzz: 2)`), ctor vị trí/rỗng (`U(1)`, `U()`),
//!    pattern trùng trường (`{a, a, b}`), `with` trùng trường, khai báo trùng trường/biến thể
//!    ⇒ từ chối tĩnh. Trường mặc định vẫn phải chạy.
//!
//! Mọi ca hợp lệ chạy cả `vis run` (interp) và `vis run --vm`, so byte stdout/stderr/exit.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-vd260-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn ghi_tep(tag: &str, src: &str) -> (PathBuf, PathBuf) {
    let d = tam(tag);
    let p = d.join(format!("{tag}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp tạm");
    (d, p)
}

fn chay_tep(p: &Path, extra: &[&str]) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-strict-caps").arg("--no-cache");
    c.args(extra);
    c.arg(p);
    let o = c.output().expect("chạy vis run");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chạy interp + VM, đã assert hai engine giống **byte** stdout/stderr/exit.
fn chay_ca_hai(tag: &str, src: &str) -> [(i32, String, String); 2] {
    let (d, p) = ghi_tep(tag, src);
    let a = chay_tep(&p, &["--interp"]);
    let b = chay_tep(&p, &[]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(a.0, b.0, "{tag}: exit interp↔VM lệch");
    assert_eq!(a.1, b.1, "{tag}: stdout interp↔VM lệch");
    assert_eq!(a.2, b.2, "{tag}: stderr interp↔VM lệch");
    [a, b]
}

fn check_src(tag: &str, src: &str) -> (i32, String, String) {
    let (d, p) = ghi_tep(tag, src);
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chương trình **không hợp lệ**: `vis check` đỏ + đúng mã, và **cả hai engine** `vis run`
/// cũng từ chối tĩnh (exit 2) với cùng mã — không engine nào chạy tiếp.
fn tu_choi(tag: &str, src: &str, ma: &str) {
    let (c, out, err) = check_src(tag, src);
    assert_ne!(
        c, 0,
        "{tag}: `vis check` phải đỏ\nstdout: {out}\nstderr: {err}"
    );
    assert!(
        out.contains(ma) || err.contains(ma),
        "{tag}: thiếu mã `{ma}`\nstdout: {out}\nstderr: {err}"
    );
    let (d, p) = ghi_tep(&format!("{tag}-run"), src);
    for (i, extra) in [&[][..], &["--interp"][..]].iter().enumerate() {
        let (code, so, se) = chay_tep(&p, extra);
        assert_eq!(
            code, 2,
            "{tag} engine={i}: phải từ chối tĩnh (exit 2), được {code}\nstdout: {so}\nstderr: {se}"
        );
        assert!(
            so.contains(ma) || se.contains(ma),
            "{tag} engine={i}: thiếu mã `{ma}`\nstdout: {so}\nstderr: {se}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Chạy hợp lệ trên cả hai engine và so stdout.
fn chay_duoc(tag: &str, src: &str, muon: &str) {
    let [a, b] = chay_ca_hai(tag, src);
    for (name, o) in [("interp", &a), ("vm", &b)] {
        assert_eq!(o.0, 0, "{name}: {:?}", o.2);
        assert_eq!(o.1, muon, "{name}: stdout sai\nstderr: {}", o.2);
    }
}

// ===========================================================================
// 1 — pattern bác được trong `let`/`for`
// ===========================================================================

/// `let Some(a) = o` (không `else`) là refutable ⇒ `VS0412`; hai engine không được chạy tiếp.
#[test]
fn let_some_refutable_bi_tu_choi() {
    tu_choi(
        "let_some",
        r#"fn main():
    let o: int? = None
    let Some(a) = o
    print(a)
"#,
        "VS0412",
    );
}

/// `for Some(a) in list[int?]` — phần tử `None` không bind được ⇒ phải từ chối tĩnh.
#[test]
fn for_some_refutable_bi_tu_choi() {
    tu_choi(
        "for_some",
        r#"fn main():
    let xs: list[int?] = [Some(1), None]
    for Some(a) in xs:
        print(a)
"#,
        "VS0412",
    );
}

/// `let Ok(v) = r` không `else` là refutable ⇒ `VS0412`.
#[test]
fn let_ok_refutable_bi_tu_choi() {
    tu_choi(
        "let_ok",
        r#"fn main():
    let r: Result[int, str] = Ok(1)
    let Ok(v) = r
    print(v)
"#,
        "VS0412",
    );
}

/// `let … else` vẫn hợp lệ (đây là đường thoát cho pattern bác được), cả nhánh khớp và `else`.
#[test]
fn let_else_some_van_chay_hai_engine() {
    chay_duoc(
        "let_else",
        r#"fn lay(o: int?) -> int:
    let Some(a) = o else:
        return 0
    a

fn main():
    print(lay(Some(5)))
    print(lay(None))
"#,
        "5\n0\n",
    );
}

/// `let Ok(v) = r else err:` — nhánh khớp bind `v`, nhánh lỗi bind `err` đúng payload.
#[test]
fn let_else_ok_van_chay_hai_engine() {
    chay_duoc(
        "let_else_ok",
        r#"fn mo(r: Result[int, str]) -> str:
    let Ok(v) = r else err:
        return "loi: {err}"
    "ok: {v}"

fn main():
    print(mo(Ok(7)))
    print(mo(Err("hong")))
"#,
        "ok: 7\nloi: hong\n",
    );
}

/// `if let` vẫn hợp lệ.
#[test]
fn if_let_some_van_chay_hai_engine() {
    chay_duoc(
        "if_let",
        r#"fn main():
    let o: int? = Some(6)
    if let Some(v) = o:
        print(v)
"#,
        "6\n",
    );
}

/// Pattern **phủ hết** trong `let`: `_`, tên trần, tuple và bản ghi toàn pattern phủ hết.
#[test]
fn let_pattern_phu_het_van_chay_hai_engine() {
    chay_duoc(
        "let_total",
        r#"type P:
    a: int
    b: int

fn main():
    let _ = 1
    let pair = (2, 3)
    let (x, y) = pair
    let p = P(a: 4, b: 5)
    let {a, b} = p
    print(x, y)
    print(a, b)
"#,
        "2 3\n4 5\n",
    );
}

/// Pattern tuple phủ hết trong `for` vẫn chạy đúng trên hai engine.
#[test]
fn for_pattern_phu_het_van_chay_hai_engine() {
    chay_duoc(
        "for_total",
        r#"fn main():
    for (i, v) in [10, 20].enumerate():
        print(i, v)
"#,
        "0 10\n1 20\n",
    );
}

// ===========================================================================
// 2 — phạm vi checker + tên chưa phân giải
// ===========================================================================

/// Binding `if let` không được rò ra câu sau ⇒ `VS0301`, không để runtime `VS0501`.
#[test]
fn if_let_binding_khong_ro_ra_ngoai() {
    tu_choi(
        "iflet_leak",
        r#"fn main():
    let o: int? = Some(1)
    if let Some(v) = o:
        print(v)
    print(v)
"#,
        "VS0301",
    );
}

/// Binding `while let` cũng không rò ra ngoài vòng.
#[test]
fn while_let_binding_khong_ro_ra_ngoai() {
    tu_choi(
        "whilelet_leak",
        r#"fn main():
    var o: int? = Some(1)
    while let Some(v) = o:
        print(v)
        o = None
    print(v)
"#,
        "VS0301",
    );
}

/// Tên giá trị chưa khai trong `let` phải `VS0301` tĩnh, không để runtime `VS0501`.
#[test]
fn ten_chua_phan_giai_bi_tu_choi() {
    tu_choi(
        "free_name",
        r#"fn main():
    let x: int = nope
    print(x)
"#,
        "VS0301",
    );
}

/// Tên chưa khai trong lời gọi cũng phải `VS0301`.
#[test]
fn ten_chua_phan_giai_trong_loi_goi_bi_tu_choi() {
    tu_choi(
        "free_call",
        r#"fn main():
    print(nope)
"#,
        "VS0301",
    );
}

/// Tên dựng sẵn và hàm `std.*` vẫn được miễn `VS0301`.
#[test]
fn builtin_va_std_khong_bi_bao_oan() {
    chay_duoc(
        "builtin_ok",
        r#"use std/str

fn main():
    print(len("ab"))
    print(Some(1))
    print(None)
    print(str(3))
    print(str.split("a,b", ","))
"#,
        "2\nSome(1)\nNone\n3\n[a, b]\n",
    );
}

// ===========================================================================
// 3 — luật bản ghi
// ===========================================================================

/// Ctor trường lạ: `U(a: 1, zzz: 2)` ⇒ `VS0403`, cả hai engine dừng tĩnh.
#[test]
fn record_ctor_truong_la_bi_tu_choi() {
    tu_choi(
        "rec_unknown",
        r#"type U:
    a: int

fn main():
    let u = U(a: 1, zzz: 2)
    print(u)
"#,
        "VS0403",
    );
}

/// Ctor **vị trí** `U(1)` không được lặng lẽ dựng `U()` ⇒ `VS0412`.
#[test]
fn record_ctor_vi_tri_bi_tu_choi() {
    tu_choi(
        "rec_positional",
        r#"type U:
    a: int

fn main():
    let u = U(1)
    print(u)
"#,
        "VS0412",
    );
}

/// Ctor **rỗng** `U()` thiếu trường bắt buộc ⇒ `VS0412`.
#[test]
fn record_ctor_rong_bi_tu_choi() {
    tu_choi(
        "rec_empty",
        r#"type U:
    a: int

fn main():
    let u = U()
    print(u)
"#,
        "VS0412",
    );
}

/// Pattern bản ghi trùng trường `{a, a, b}` ⇒ `VS0412`.
#[test]
fn record_pattern_trung_truong_bi_tu_choi() {
    tu_choi(
        "rec_pat_dup",
        r#"type P:
    a: int
    b: int

fn main():
    let p = P(a: 1, b: 2)
    let {a, a, b} = p
    print(a, b)
"#,
        "VS0412",
    );
}

/// Pattern bản ghi trên **không phải** bản ghi (`let {a} = 5`) ⇒ `VS0412` (trước: runtime lệch).
#[test]
fn record_pattern_tren_khong_phai_ban_ghi_bi_tu_choi() {
    tu_choi(
        "rec_pat_not_rec",
        r#"fn main():
    let {a} = 5
    print(a)
"#,
        "VS0412",
    );
}

/// `with` trùng trường ⇒ `VS0412`, không lặng lẽ last-wins.
#[test]
fn with_trung_truong_bi_tu_choi() {
    tu_choi(
        "with_dup",
        r#"type P:
    a: int
    b: int

fn main():
    let p = P(a: 1, b: 2)
    let q = p with a: 3, a: 4
    print(q)
"#,
        "VS0412",
    );
}

/// Khai báo bản ghi trùng trường ⇒ `VS0412`.
#[test]
fn khai_bao_record_trung_truong_bi_tu_choi() {
    tu_choi(
        "rec_decl_dup",
        r#"type U:
    a: int
    a: str

fn main():
    print("ok")
"#,
        "VS0412",
    );
}

/// Khai báo enum trùng biến thể ⇒ `VS0412`.
#[test]
fn khai_bao_enum_trung_bien_the_bi_tu_choi() {
    tu_choi(
        "enum_decl_dup",
        r#"enum E:
    A(x: int)
    A(y: str)

fn main():
    print("ok")
"#,
        "VS0412",
    );
}

/// Khai báo biến thể trùng tên trường ⇒ `VS0412`.
#[test]
fn khai_bao_bien_the_trung_truong_bi_tu_choi() {
    tu_choi(
        "enum_field_dup",
        r#"enum E:
    A(x: int, x: str)

fn main():
    print("ok")
"#,
        "VS0412",
    );
}

/// **ST-783** — range pattern không chỉ `int`: `char`/`str`/`float`/`size`/`percent` phải khớp
/// **cùng kết quả** trên hai engine (trước đây VM chỉ hỗ trợ `int`, mọi kiểu khác luôn `false`).
#[test]
fn st783_range_pattern_phi_int_hai_engine() {
    chay_duoc(
        "range_phi_int",
        r#"fn main():
    match 'm':
        'a'..='z': print("char in")
        _: print("char out")
    match "m":
        "a".."z": print("str in")
        _: print("str out")
    match 1.5:
        1.0..2.0: print("float in")
        _: print("float out")
    match 5kb:
        1kb..10kb: print("size in")
        _: print("size out")
    match 50pct:
        10pct..90pct: print("pct in")
        _: print("pct out")
    match 'M':
        'a'..='z': print("bad")
        _: print("char out ok")
"#,
        "char in\nstr in\nfloat in\nsize in\npct in\nchar out ok\n",
    );
}

/// **ST-783** — `_` giữa chữ số hợp lệ trong literal `percent` (`1_0pct` ⇒ `10pct`).
#[test]
fn st783_percent_co_gach_duoi() {
    chay_duoc(
        "pct_underscore",
        "fn main():\n    print(1_0pct)\n",
        "10pct\n",
    );
}

/// **ST-783** — literal tràn là **lỗi lúc chạy** `VS0501`, exit **101**, giống nhau hai engine.
#[test]
fn st783_literal_tran_vs0501_exit_101() {
    let [a, b] = chay_ca_hai(
        "lit_overflow",
        "fn main():\n    print(9223372036854775807kb)\n",
    );
    for (name, o) in [("interp", &a), ("vm", &b)] {
        assert_eq!(o.0, 101, "{name}: exit sai: {:?}\n{}", o.0, o.2);
        assert!(o.2.contains("VS0501"), "{name}: thiếu VS0501:\n{}", o.2);
    }
}

/// **ST-784** — range **mở** `18..` (thiết kế `{name, age: 18..}`) khớp đúng hai engine.
#[test]
fn st784_range_mo_hai_engine() {
    chay_duoc(
        "range_open",
        r#"fn main():
    match 20:
        18..: print("open")
        _: print("no")
    match 5:
        18..: print("no")
        _: print("small")
    match 'm':
        'a'..: print("char open")
        _: print("char no")
"#,
        "open\nsmall\nchar open\n",
    );
}

/// **ST-784** — lambda trả **record** `(x: int) -> {a: int} => …` (trước đây `VS0201`).
#[test]
fn st784_lambda_tra_record() {
    chay_duoc(
        "lambda_record",
        "fn main():\n    let f = (x: int) -> {a: int} => {a: x}\n    print(f(1))\n",
        "{a: 1}\n",
    );
}

/// **ST-784** — nội suy chứa lời gọi có chuỗi escape `\"…\"` và `:` trong chuỗi.
#[test]
fn st784_noi_suy_chuoi_escape() {
    chay_duoc(
        "interp_escape",
        r#"fn f(s: str) -> str:
    s + "!"

fn main():
    print("x{f(\"abc\")}y")
    print("x{f(\"a:b\")}y")
"#,
        "xabc!y\nxa:b!y\n",
    );
}

/// **ST-786** — `}` bên trong literal chuỗi lồng không đóng nội suy (`{f("a}b")}`).
#[test]
fn st786_noi_suy_ngoac_trong_chuoi() {
    chay_duoc(
        "interp_brace",
        r#"fn f(s: str) -> str:
    s + "!"

fn main():
    print("x{f("a}b")}y")
"#,
        "xa}b!y\n",
    );
}

/// **ST-786** — `:` của `if` trong nội suy không bị cắt thành `:spec`; spec `.N` vẫn chạy.
#[test]
fn st786_noi_suy_if_va_spec() {
    chay_duoc(
        "interp_if",
        "fn main():\n    print(\"{if true: 1 else: 2}\")\n    let x = 1.2345\n    print(\"{x:.2}\")\n",
        "1\n1.23\n",
    );
}

/// **ST-788** — rest phải **ba** chấm: `..xs` là `VS0201` (không lặng lẽ thành tham số thường).
#[test]
fn st788_rest_hai_cham_bao_loi() {
    let (c, out, err) = check_src("rest_dots", "fn f(..xs: str) -> int:\n    1\n");
    assert_ne!(c, 0, "phải đỏ: {out} {err}");
    assert!(
        out.contains("VS0201") || err.contains("VS0201"),
        "{out} {err}"
    );
    assert!(
        out.contains("...rest") || err.contains("...rest"),
        "cần gợi ý ba chấm: {out} {err}"
    );
    // Hai engine cũng từ chối tĩnh.
    tu_choi(
        "rest_dots_run",
        "fn f(..xs: str) -> int:\n    1\n\nfn main():\n    print(f(\"a\"))\n",
        "VS0201",
    );
}

/// **ST-788** — `...rest: T` vẫn là variadic: tham số nhận `list[T]` trên cả hai engine.
#[test]
fn st788_variadic_ba_cham_chay() {
    chay_duoc(
        "variadic",
        "fn f(...xs: str) -> int:\n    xs.len()\n\nfn main():\n    print(f(\"a\", \"b\"))\n",
        "2\n",
    );
}

/// **ST-788** — `spawn 1` báo đúng luật `spawn f(…)`, không phải “mong xuống dòng”.
#[test]
fn st788_spawn_literal_bao_loi_ro() {
    let (c, out, err) = check_src("spawn_lit", "fn main():\n    let x = spawn 1\n");
    assert_ne!(c, 0, "phải đỏ: {out} {err}");
    let ca = format!("{out}{err}");
    assert!(
        ca.contains("`spawn` cần lời gọi hàm/phương thức"),
        "cần thông điệp spawn rõ: {ca}"
    );
}

/// **ST-789** — `recv?.show()` (`Show` phổ quát) chạy cả hai engine; `None` đoản mạch.
#[test]
fn st789_optional_show_hai_engine() {
    chay_duoc(
        "opt_show",
        "fn f(o: int?) -> str?:\n    o?.show()\n\nfn main():\n    print(f(Some(3)))\n    print(f(None))\n    let c: char? = Some('x')\n    print(c?.show())\n",
        "Some(3)\nNone\nSome('x')\n",
    );
}

/// **ST-789** — `json.encode` nghiêm từ chối handle (`chan`/`stream`) thay vì `null` im lặng.
#[test]
fn st789_json_encode_handle_tra_err() {
    chay_duoc(
        "json_handle",
        "use std/json\n\nfn main():\n    let c = chan[int](1)\n    match json.encode(c):\n        Ok(s): print(\"unexpected \" + s)\n        Err(e): print(e.message)\n    let xs = [1, 2].stream()\n    match json.encode(xs):\n        Ok(s): print(\"unexpected \" + s)\n        Err(e): print(e.message)\n",
        "json.encode: không mã hoá được giá trị handle (chan/stream/task)\njson.encode: không mã hoá được giá trị handle (chan/stream/task)\n",
    );
}

/// **ST-790** — `float.nan`/`float.inf` là hằng đặc biệt (SPEC-lex §2), cả hai engine.
#[test]
fn st790_float_hang_dac_biet_hai_engine() {
    chay_duoc(
        "float_hang",
        "fn main():\n    print(float.inf)\n    print(-float.inf)\n    print(float.nan)\n    print(float.nan == float.nan)\n    print(float.inf > 1.0e308)\n",
        "inf\n-inf\nNaN\nfalse\ntrue\n",
    );
}

/// **ST-790** — literal float tràn (`1e999`) là `VS0104` tĩnh, không lặng lẽ thành `inf`.
#[test]
fn st790_float_literal_tran_vs0104() {
    let (c, out, err) = check_src("float_tran", "fn main():\n    print(1e999)\n");
    assert_ne!(c, 0, "phải đỏ: {out} {err}");
    assert!(
        out.contains("VS0104") || err.contains("VS0104"),
        "{out} {err}"
    );
    assert!(
        out.contains("float.inf") || err.contains("float.inf"),
        "cần gợi ý float.inf: {out} {err}"
    );
    tu_choi("float_tran_run", "fn main():\n    print(1e999)\n", "VS0104");
}

/// **ST-791** — `int`/`float` là giá trị dựng sẵn trên **cả hai** engine (trước đây VM trap).
#[test]
fn st791_builtin_int_float_hai_engine() {
    chay_duoc(
        "builtin_int_float",
        "fn main():\n    print(int)\n    print(float)\n",
        "<builtin int>\n<builtin float>\n",
    );
}

/// **ST-791** — trường trên giá trị dựng sẵn (`int.xyz`, `str.xyz`) bị chặn tĩnh `VS0405`.
#[test]
fn st791_truong_tren_gia_tri_dung_san_bi_chan() {
    for (tag, src) in [
        ("int_field", "fn main():\n    print(int.xyz)\n"),
        ("str_field", "fn main():\n    print(str.xyz)\n"),
    ] {
        tu_choi(tag, src, "VS0405");
    }
    // Sugar `<module>.<hàm>(…)` vẫn chạy.
    chay_duoc(
        "str_sugar",
        "use std/str\n\nfn main():\n    print(str.upper(\"ab\"))\n    print(\"ab\".upper())\n",
        "AB\nAB\n",
    );
}

/// **ST-795** — nội suy dạng **escape** `\"…\"` trong `{…}`: `}` bên trong không đóng sớm.
/// (Escape lồng sâu hơn — `f(\"a\\\"b\")` — đã xử lý ở ST-797.)
#[test]
fn st795_noi_suy_chuoi_escape_trong_ngoac() {
    chay_duoc(
        "interp_esc_quote",
        "fn f(s: str) -> str:\n    s + \"!\"\n\nfn main():\n    print(\"x{f(\\\"a}b\\\")}y\")\n    print(\"x{\\\"lit}eral\\\"}y\")\n",
        "xa}b!y\nxlit}eraly\n",
    );
}

/// **ST-797** — nội suy escape **lồng**: `\"…\n…\"`, `\\\"` (nháy trong chuỗi), `\\\\` (backslash);
/// chỉ giải escape **mức ngoài** trước khi parse fragment.
#[test]
fn st797_noi_suy_escape_long() {
    chay_duoc(
        "interp_esc_long",
        "fn f(s: str) -> str:\n    s + \"!\"\n\nfn main():\n    print(\"1:{f(\\\"a}b\\\")}\")\n    print(\"3:{f(\\\"a\\nb\\\")}\")\n    print(\"4:{f(\\\"a\\\\\\\"b\\\")}\")\n    print(\"5:{f(\\\"a\\\\\\\\b\\\")}\")\n    print(\"6:{\\\"a}b\\\"}\")\n",
        "1:a}b!\n3:a\nb!\n4:a\"b!\n5:a\\b!\n6:a}b\n",
    );
}

/// **ST-945** — quote bare trong nội suy đóng theo cụm `\` chẵn (k=2, k=4), không theo
/// công thức escaped; vùng bare không collapse `\\`.
#[test]
fn st945_noi_suy_bare_cum_chan() {
    chay_duoc(
        "interp_bare_k",
        r#"fn id(s: str) -> str:
    s

fn main():
    print("x{id("a\\")}y")
    print("x{id("a\\\\")}y")
"#,
        "xa\\y\nxa\\\\y\n",
    );
}

/// **ST-945** — ma trận nội suy lồng cấp 2/3, collapse và trộn vùng bare/escaped
/// (giá trị C đúng sau khi giải escape mức ngoài theo vùng).
#[test]
fn st945_noi_suy_long_va_tron_vung() {
    chay_duoc(
        "interp_nested_mixed",
        r#"fn f(s: str) -> str:
    s + "!"

fn g(x: int) -> int:
    x + 1

fn main():
    print("A{f("B{g(1)}C")}D")
    print("A{f(\"B{g(1)}C\")}D")
    print("A{f(\"B{f(\\\"C{g(1)}D\\\")}E\")}F")
    print("A{f(\"B\\\\{f(\\\"C\\\\\\\\{g(1)}D\\\")}E\")}F")
    print("X{f("a\"b")}Y")
    print("X{f("a\\\"b")}Y")
    print("X{f("a\\\\\"b")}Y")
    print("X{f("a\\") + f(\"b\\\\\")}Y")
    print("X{f(\"a\\\\\") + f("b\\")}Y")
"#,
        "AB2C!D\nAB2C!D\nABC2D!E!F\nAB\\C\\2D!E!F\nXa\"b!Y\nXa\\\"b!Y\nXa\\\\\"b!Y\nXa\\!b\\!Y\nXa\\!b\\!Y\n",
    );
}

/// **ST-945** — quote bare k=1 cuối không đóng nội suy ⇒ `VS0108` (không im lặng mất `Y`).
#[test]
fn st945_noi_suy_bare_k1_khong_dong() {
    tu_choi(
        "interp_bare_k1_unclosed",
        r#"fn f(s: str) -> str:
    s

fn main():
    print("X{f("a\")}")
"#,
        "VS0108",
    );
}

/// Trường có giá trị mặc định vẫn dựng đúng ở cả hai engine (không bị luật mới làm hỏng).
#[test]
fn record_default_van_chay_hai_engine() {
    chay_duoc(
        "rec_default",
        r#"type U:
    a: int
    b: int = 7

fn main():
    let u = U(a: 1)
    print(u)
"#,
        "U(a: 1, b: 7)\n",
    );
}

/// **ST-805** — fuzz parser bắt panic khi chuỗi lồng trong `{…}` có ký tự UTF-8 ngay sau
/// escape `\"`: bộ quét nhảy qua escape rồi cộng thêm một bước, dừng giữa ký tự nhiều byte.
/// `m[\"ưa\"]` phải chạy hai engine, không panic.
#[test]
fn st805_noi_suy_chuoi_long_unicode_sau_escape() {
    chay_duoc(
        "interp_unicode_escape",
        "fn main():\n    let m = {\"ưa\": 7, \"ư\": 9}\n    print(\"a = {m[\\\"ưa\\\"]}\")\n    print(\"b = {m[\\\"ư\\\"]}\")\n",
        "a = 7\nb = 9\n",
    );
}
