// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1386 (0.13-3b/ADR-036)** — adapter lười `stream[T]`: `flat_map`, `take_while`,
//! `drop_while`, `enumerate`, `chain`, `zip` + tiêu thụ `fold`/`any`/`all`/`find`/`last`/`nth`.
//! Test parity interp ≡ VM, tính lười thật (không gọi thừa), nguồn list/set/range/stream,
//! biên rỗng và chẩn đoán tĩnh callback/arity/kiểu.

use std::path::Path;
use std::process::Command;

fn chay(p: &Path, engine: &str) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn hai_duong(src: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-stream-adapters");
    let p = d.0.join("stream_adapters.vis");
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp");
    let a = chay(&p, "--interp");
    let b = chay(&p, "--vm");
    assert_eq!(
        (a.0, &a.1, &a.2),
        (b.0, &b.1, &b.2),
        "interp ≠ VM (exit/stdout/stderr)\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

fn check(tag: &str, body: &str) -> String {
    let d = super::TamDir::moi(tag);
    let p = d.0.join("main.vis");
    std::fs::write(&p, format!("fn main():\n    {body}\n")).expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn stream_adapter_luoi_va_parity() {
    let src = r#"fn main():
    print([1, 2, 3].stream().flat_map(x => [x, x * 10]).collect())
    print([1, 2, 3, 4].stream().take_while(x => x < 3).collect())
    print([1, 2, 3, 4, 1].stream().drop_while(x => x < 3).collect())
    print(["a", "b", "c"].stream().enumerate().collect())
    var en: list[str] = []
    for (i, x) in ["x", "y", "z"].stream().enumerate():
        en = en.push("{i}={x}")
    print(en)
    print([1, 2].stream().chain([3, 4]).collect())
    print([1, 2].stream().chain(stream(3..=4)).collect())
    print([1, 2, 3].stream().zip([10, 20]).collect())
    print([1, 2].stream().zip(stream(7..=9)).collect())
    print([1, 2, 3, 4].stream().fold(0, (acc, x) => acc + x))
    print(["a", "bb", "ccc"].stream().fold(0, (acc, s) => acc + str(s).len()))
    print(["a", "bb"].stream().fold("", (acc, s) => acc + s))
    print([1, 2, 3].stream().any(x => x == 2))
    print([1, 2, 3].stream().all(x => x > 0))
    print([1, 2, 3].stream().find(x => x > 1))
    print([1, 2, 3].stream().last())
    print([1, 2, 3].stream().nth(1))
    print(stream(1..=5).take_while(x => x < 4).collect())
    print(set{3, 1, 2}.stream().drop_while(x => x == 3).collect())
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    let mong = concat!(
        "[1, 10, 2, 20, 3, 30]\n",
        "[1, 2]\n",
        "[3, 4, 1]\n",
        "[[0, a], [1, b], [2, c]]\n",
        "[0=x, 1=y, 2=z]\n",
        "[1, 2, 3, 4]\n",
        "[1, 2, 3, 4]\n",
        "[[1, 10], [2, 20]]\n",
        "[[1, 7], [2, 8]]\n",
        "10\n",
        "6\n",
        "abb\n",
        "true\n",
        "true\n",
        "Some(2)\n",
        "Some(3)\n",
        "Some(2)\n",
        "[1, 2, 3]\n",
        "[1, 2]\n",
    );
    assert_eq!(o, mong);
}

#[test]
fn stream_adapter_luoi_khong_goi_thua_va_bien_rong() {
    let src = r#"fn main():
    print([1, 2, 3].stream().flat_map(x => if x == 3: panic("không được chạy") else: [x, x * 10]).take(4).collect())
    print([1, 2, 3, 4].stream().map(x => if x == 3: panic("không được chạy") else: x).take(2).collect())
    print([1, 2, 3, 4].stream().take_while(x => if x == 4: panic("không được chạy") else: x < 3).collect())
    print([1, 2, 3, 4].stream().drop_while(x => if x == 4: panic("không được chạy") else: x < 3).collect())
    print([1, 2, 3].stream().map(x => if x == 3: panic("không được chạy") else: x).zip([9, 8]).take(2).collect())
    print([1, 2, 3].stream().map(x => if x == 2: panic("không được chạy") else: x).any(x => x == 1))
    print([1, 2, 3].stream().map(x => if x == 2: panic("không được chạy") else: x).all(x => x > 1))
    print([1, 2, 3].stream().map(x => if x == 3: panic("không được chạy") else: x).find(x => x == 2))
    print([].stream().flat_map(x => [1 // (x - x)]).collect())
    print([].stream().take_while(x => (1 // (x - x)) == 0).collect())
    print([].stream().drop_while(x => (1 // (x - x)) == 0).collect())
    print([].stream().fold(7, (acc, x) => 1 // (x - x)))
    print([].stream().any(x => (1 // (x - x)) == 0))
    print([].stream().all(x => (1 // (x - x)) == 0))
    print([].stream().find(x => (1 // (x - x)) == 0))
    print([].stream().chain([].stream()).collect())
    print([1, 2].stream().take(0).chain([3, 4]).collect())
    print([].stream().zip([1, 2]).collect())
    print([1, 2].stream().zip([]).collect())
    print([].stream().last())
    print([].stream().nth(0))
    print([1, 2, 3].stream().nth(-1))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    let mong = concat!(
        "[1, 10, 2, 20]\n",
        "[1, 2]\n",
        "[1, 2]\n",
        "[3, 4]\n",
        "[[1, 9], [2, 8]]\n",
        "true\n",
        "false\n",
        "Some(2)\n",
        "[]\n",
        "[]\n",
        "[]\n",
        "7\n",
        "false\n",
        "true\n",
        "None\n",
        "[]\n",
        "[3, 4]\n",
        "[]\n",
        "[]\n",
        "None\n",
        "None\n",
        "None\n",
    );
    assert_eq!(o, mong);
}

#[test]
fn stream_adapter_chan_lambda_arity_kieu() {
    for (body, msg) in [
        (
            "print([1].stream().flat_map(x => x).collect())",
            "`flat_map` cần hàm trả `list` (hoặc `stream` cho stream), được `int`",
        ),
        (
            "print([1].stream().take_while((a, b) => true).collect())",
            "`take_while` cần hàm **1 tham số**",
        ),
        (
            "print([1].stream().take_while(x => x).collect())",
            "`take_while` cần hàm trả `bool`",
        ),
        (
            "print([1].stream().drop_while(x => x).collect())",
            "`drop_while` cần hàm trả `bool`",
        ),
        (
            "print([1].stream().any(x => x))",
            "`any` cần hàm trả `bool`",
        ),
        (
            "print([1].stream().all((a, b) => true))",
            "`all` cần hàm **1 tham số**",
        ),
        (
            "print([1].stream().find(123))",
            "`find` cần **hàm**, được `int`",
        ),
        (
            "print([1].stream().find(x => x))",
            "`find` cần hàm trả `bool`",
        ),
        (
            "print([1].stream().chain(123).collect())",
            "`chain` cần `stream[T]` hoặc `list[T]`, được `int`",
        ),
        (
            "print([1].stream().chain([\"a\"]).collect())",
            "đối số `chain`: cần `list[int]`, được `list[str]`",
        ),
        (
            "print([1].stream().zip([\"a\"]).collect())",
            "đối số `zip`: cần `list[int]`, được `list[str]`",
        ),
        (
            "print([1].stream().fold(0, 123))",
            "`fold` cần hàm, được `int`",
        ),
        (
            "print([1].stream().fold(0, (a) => a))",
            "`fold` cần hàm **2 tham số**, được 1",
        ),
        (
            "print([1].stream().fold(0, (acc, x) => str(x)))",
            "giá trị trả của `fold`: cần `int`, được `str`",
        ),
        (
            "print([1].stream().nth(\"x\"))",
            "đối số `nth`: cần `int`, được `str`",
        ),
        (
            "print([1].stream().enumerate(1).collect())",
            "`enumerate` cần 0 đối số, được 1",
        ),
    ] {
        let out = check("vis-stream-adapters-chan", body);
        assert!(out.contains(msg), "thiếu `{msg}` trong: {out}");
        assert!(
            out.contains("VS0412") || out.contains("VS0401"),
            "thiếu mã VS0412/VS0401 trong: {out}"
        );
    }
}

/// **ST-1415 (0.15-1B)** — `stream[Result[T, E]].try_collect`/`try_for_each` dừng sớm ở `Err`
/// (nguồn range vô hạn không bị kéo hết), parity interp ≡ VM, callback nhận `T` chứ không phải
/// `Result[T, E]`.
#[test]
fn stream_try_collect_va_try_for_each_parity() {
    let src = r#"fn f(x: int) -> Result[int, str]:
    if x == 3: return Err("boom")
    return Ok(x * 10)

fn main():
    print(stream(0..1000000000).map(f).try_collect())
    let xs: list[Result[int, str]] = [Ok(1), Ok(2)]
    print(xs.stream().try_collect())
    let ys: list[Result[int, str]] = [Ok(1), Err("dừng"), Ok(3)]
    print(ys.stream().try_collect())
    print([].stream().map(f).try_collect())
    let r = [1, 2, 3].stream().map(f).try_for_each(x => print("x={x}"))
    print(r)
    let r2 = [1, 2].stream().map(f).try_for_each(x => print("ok={x}"))
    print(r2)
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    assert_eq!(
        o,
        "Err(boom)\nOk([1, 2])\nErr(dừng)\nOk([])\nx=10\nx=20\nErr(boom)\nok=10\nok=20\nOk(())\n"
    );
}

/// **ST-1415** — chẩn đoán tĩnh: `try_collect` cần `stream[Result[T, E]]`; `try_for_each` kiểm
/// số đối số, callback 1 tham số trả `()`, và không nhận phần tử non-Result.
#[test]
fn stream_try_chan_doan_tinh() {
    let d = check("vis-stream-try-check", "print([1].stream().try_collect())");
    assert!(d.contains("VS0412"), "{d}");
    let d = check(
        "vis-stream-try-check2",
        "print([1].stream().try_for_each(x => print(x)))",
    );
    assert!(d.contains("VS0412"), "{d}");
    let d = check(
        "vis-stream-try-check3",
        "let r: list[Result[int, str]] = [Ok(1)]\n    print(r.stream().try_for_each(x => x + 1))",
    );
    assert!(d.contains("VS0412"), "{d}");
    let d = check(
        "vis-stream-try-check4",
        "let r: list[Result[int, str]] = [Ok(1)]\n    print(r.stream().try_collect(1))",
    );
    assert!(d.contains("VS0401"), "{d}");
}

/// **ST-1423 (VD-1020)** — `stream.flat_map` nhận cả callback trả `stream[U]`, bung lười
/// đúng từng phần tử; parity interp ≡ VM, rỗng/trộn list-stream, stream con dùng chung tiêu thụ
/// một lần, và callback không gọi thừa khi `take`.
#[test]
fn stream_flat_map_tra_stream_luoi_va_parity() {
    let src = r#"fn main():
    print([1, 2, 3].stream().flat_map(x => stream(x..=x + 1)).collect())
    print([1, 2].stream().flat_map(x => [x, x * 10]).flat_map(x => stream([x, x + 1])).collect())
    print([1, 2, 3].stream().flat_map(x => stream(0..0)).collect())
    print([1, 2, 3].stream().flat_map((x: int) => if x == 2: stream(0..0) else: stream(x..=x)).collect())
    print([1].stream().flat_map(x => stream(["a", "b"])).collect())
    let f = fn(x: int) -> stream[int]:
        print("g" + str(x))
        stream(x..=x + 10)
    print([1, 2, 3].stream().flat_map(f).take(4).collect())
    let inner = stream(7..=9)
    print([1, 2].stream().flat_map((x: int) => inner).collect())
    let xs: stream[int] = [1, 2].stream().flat_map(x => stream(x..=x + 1))
    print(xs.collect())
    print([1, 2, 3].stream().flat_map(x => stream(x..=x)).chain([9]).collect())
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "phải xanh, stderr: {e}");
    let mong = concat!(
        "[1, 2, 2, 3, 3, 4]\n",
        "[1, 2, 10, 11, 2, 3, 20, 21]\n",
        "[]\n",
        "[1, 3]\n",
        "[a, b]\n",
        "g1\n",
        "[1, 2, 3, 4]\n",
        "[7, 8, 9]\n",
        "[1, 2, 2, 3]\n",
        "[1, 2, 3, 9]\n",
    );
    assert_eq!(o, mong);
}

/// **ST-1450 (0.16-4A/VD-1044)** — đường `TinyLambda` 2 tham số cho `stream.fold` (Add/Sub/Mul
/// Int checked) và fallback không đổi ngữ nghĩa: tràn số/khác kiểu/closure không khớp mẫu đi
/// đường chuẩn, trap/thông điệp/exit byte-identical giữa interp và VM.
#[test]
fn stream_fold_tiny_checked_va_float_fallback_parity() {
    let src = r#"fn main():
    print([1, 2, 3, 4].stream().fold(0, (a, x) => a + x))
    print([1, 2, 3, 4].stream().fold(10, (a, x) => a - x))
    print([1, 2, 3, 4].stream().fold(1, (a, x) => a * x))
    print(stream(1..=100).fold(0, (a, x) => a + x))
    print([1.5, 2.5].stream().fold(0.5, (a, x) => a + x))
    print(["a", "b"].stream().fold("", (a, x) => a + x))
    print([1, 2].stream().fold(7, (a, x) => a + x * 0))
"#;
    let (c, o, e) = hai_duong(src);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "10\n0\n24\n5050\n4.5\nab\n7\n");

    let over = "fn main():\n    print([1].stream().fold(9223372036854775807, (a, x) => a + x))\n";
    let (c, _o, e) = hai_duong(over);
    assert_ne!(c, 0, "tràn i64 phải trap");
    assert!(!e.is_empty(), "phải có thông điệp trap");
    let under = "fn main():\n    print([1].stream().fold(-9223372036854775808, (a, x) => a - 1))\n";
    let (c, _o, e) = hai_duong(under);
    assert_ne!(c, 0, "tràn dưới i64 phải trap");
    assert!(!e.is_empty(), "phải có thông điệp trap");
}
