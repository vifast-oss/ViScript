// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1370 (0.13-1c)** — `defer <expr>`: LIFO khi rời khối lexical trên **mọi đường thoát**
//! (thường/`return`/`break`/`continue`/`?`); parity interp ↔ VM; không phá `defer` làm identifier.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-defer-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn ghi(d: &Path, ten: &str, src: &str) -> PathBuf {
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp tạm");
    p
}

fn chay_tep(p: &Path, vm: bool) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-strict-caps").arg("--no-cache");
    if !vm {
        c.arg("--interp");
    }
    let o = c.arg(p).output().expect("chạy `vis run`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn hai_duong(tag: &str, src: &str) -> [(i32, String, String); 2] {
    let d = tam(tag);
    let p = ghi(&d, tag, src);
    let a = chay_tep(&p, false);
    let b = chay_tep(&p, true);
    let _ = std::fs::remove_dir_all(&d);
    [a, b]
}

fn thanh_cong(tag: &str, src: &str, stdout: &str) {
    let [a, b] = hai_duong(tag, src);
    assert_eq!(
        (a.0, &a.1, &a.2),
        (b.0, &b.1, &b.2),
        "{tag}: interp ≠ VM (exit/stdout/stderr)\n  interp: {a:?}\n  vm: {b:?}"
    );
    assert_eq!(a.0, 0, "{tag}: phải chạy sạch, stderr: {}", a.2);
    assert_eq!(a.1, stdout, "{tag}: stdout");
    assert_eq!(a.2, "", "{tag}: stderr phải rỗng");
}

#[test]
fn defer_lifo_va_return_khoi_long() {
    thanh_cong(
        "lifo",
        r#"fn f():
    defer print("a")
    if true:
        defer print("b")
        if true:
            defer print("c")
            print("deep")
        print("after-inner")
    else:
        defer print("no")
    defer print("d")
    print("end")

fn g() -> int:
    defer print("g1")
    defer print("g2")
    return 42

fn main():
    f()
    print(g())
"#,
        "deep\nc\nafter-inner\nb\nend\nd\na\ng2\ng1\n42\n",
    );
}

#[test]
fn defer_snapshot_va_cap_te_p() {
    thanh_cong(
        "snapshot",
        r#"fn snap():
    var x = 1
    defer print("x={x}")
    x = 2
    print("now={x}")

fn main():
    snap()
"#,
        "now=2\nx=1\n",
    );
    thanh_cong(
        "top-defer",
        r#"var x = 1
defer print("x={x}")
x = 2
defer print("last")
print("body-{x}")
"#,
        "body-2\nlast\nx=1\n",
    );
}

#[test]
fn defer_vong_lap_break_continue() {
    thanh_cong(
        "loop",
        r#"fn main():
    for i in [1, 2, 3]:
        defer print("for-{i}")
        if i == 1:
            continue
        if i == 2:
            break
    var j = 0
    while j < 2:
        defer print("w{j}")
        j = j + 1
        if j == 1:
            continue
        print("w-body")
    loop:
        defer print("loop-def")
        break
"#,
        "for-1\nfor-2\nw0\nw-body\nw1\nloop-def\n",
    );
}

#[test]
fn defer_try_err_va_option() {
    thanh_cong(
        "try",
        r#"fn okfn(x: int) -> Result[int, str]:
    defer print("okfd")
    let y = Ok(x)?
    return Ok(y + 1)

fn errfn() -> Result[int, str]:
    defer print("errfd")
    if true:
        defer print("err-inner")
        let r: Result[int, str] = Err("bad")
        let y = r?
        return Ok(y)
    return Ok(0)

fn optfn() -> Option[int]:
    defer print("optfd")
    let o: Option[int] = None
    let y = o?
    return Some(y)

fn main():
    print(okfn(1))
    print(errfn())
    print(optfn())
"#,
        "okfd\nOk(2)\nerr-inner\nerrfd\nErr(bad)\noptfd\nNone\n",
    );
}

#[test]
fn defer_khong_pha_identifier() {
    thanh_cong(
        "ident",
        r#"fn f(defer: int) -> int:
    return defer + 1

type R:
    defer: int

fn main():
    var defer = 2
    defer = defer + 3
    print(f(defer))
    let g = fn(x): x * 2
    var r = {defer: 4}
    print(g(defer))
    print(r.defer)
    if true: defer print("stmt-ok")
"#,
        "6\n10\n4\nstmt-ok\n",
    );
}

#[test]
fn defer_bi_cam_return_break_try_trong_bieu_thuc() {
    for (tag, src) in [
        (
            "return",
            r#"fn f() -> int:
    defer if true: return 1 else: 2
    return 3
"#,
        ),
        (
            "try",
            r#"fn f() -> Result[int, str]:
    defer (Ok(1)?)
    return Ok(2)
"#,
        ),
    ] {
        let [a, b] = hai_duong(tag, src);
        assert_eq!((a.0, &a.1, &a.2), (b.0, &b.1, &b.2), "{tag}: interp ≠ VM");
        assert_eq!(a.0, 2, "{tag}: phải bị từ chối tĩnh, stderr: {}", a.2);
        assert!(
            a.2.contains("`defer`") || a.1.contains("`defer`"),
            "{tag}: thiếu thông điệp cấm defer: stdout={} stderr={}",
            a.1,
            a.2
        );
    }
}

#[test]
fn defer_fmt_check_va_check_sach() {
    let d = tam("fmt");
    let src = r#"fn f():
    defer print("bye")
    if true:
        defer print("in")
        print("body")

fn main():
    f()
"#;
    let p = ghi(&d, "fmt", src);
    let chk = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy `vis check`");
    assert_eq!(
        chk.status.code().unwrap_or(-1),
        0,
        "`check` phải sạch: {}",
        String::from_utf8_lossy(&chk.stderr)
    );
    let fmt = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("fmt")
        .arg("--check")
        .arg(&p)
        .output()
        .expect("chạy `vis fmt --check`");
    assert_eq!(
        fmt.status.code().unwrap_or(-1),
        0,
        "`fmt --check` phải xanh: {}",
        String::from_utf8_lossy(&fmt.stderr)
    );
    let _ = std::fs::remove_dir_all(&d);
}

fn trap_parity(tag: &str, src: &str, stdout: &str, err_contains: &str, err_khong: Option<&str>) {
    let [a, b] = hai_duong(tag, src);
    assert_eq!(
        (a.0, &a.1, &a.2),
        (b.0, &b.1, &b.2),
        "{tag}: interp ≠ VM (exit/stdout/stderr)\n  interp: {a:?}\n  vm: {b:?}"
    );
    assert_eq!(a.0, 101, "{tag}: trap phải exit 101, stderr: {}", a.2);
    assert_eq!(a.1, stdout, "{tag}: stdout");
    assert!(
        a.2.contains("VS0501") && a.2.contains(err_contains),
        "{tag}: stderr thiếu `{err_contains}`: {}",
        a.2
    );
    if let Some(xau) = err_khong {
        assert!(
            !a.2.contains(xau),
            "{tag}: stderr không được chứa `{xau}`: {}",
            a.2
        );
    }
}

/// **ST-1416 (0.15-1A)** — `defer` chạy LIFO cả khi trap: body trap giữ trap gốc, defer lỗi
/// vẫn chạy tiếp defer còn lại; defer lồng trong khối/hàm/vòng/`map`/`scope` đúng thứ tự;
/// top-level không `main` cũng chạy defer; interp ≡ VM byte-for-byte.
#[test]
fn defer_chay_khi_trap_lifo_va_giu_trap_goc() {
    trap_parity(
        "trap-fn",
        r#"fn g():
    defer print("g1")
    if true:
        defer print("g2")
        panic("boom")

fn main():
    defer print("m")
    g()
    defer print("never")
    print("no")
"#,
        "g2\ng1\nm\n",
        "boom",
        None,
    );
    trap_parity(
        "trap-top",
        r#"defer print("t1")
if true:
    defer print("t2")
    panic("top")
defer print("never")
"#,
        "t2\nt1\n",
        "top",
        None,
    );
    trap_parity(
        "trap-map",
        r#"fn g():
    defer print("g1")
    let xs = [1, 2, 3]
    let ys = xs.map(x => if x == 2: panic("in-map") else: x)
    print(ys)

fn main():
    defer print("m1")
    g()
    defer print("never")
    print("no")
"#,
        "g1\nm1\n",
        "in-map",
        None,
    );
    trap_parity(
        "trap-loop",
        r#"fn f():
    defer print("f1")
    for i in [1, 2, 3]:
        defer print("loop-{i}")
        if i == 2:
            print("trap-now")
            panic("in-loop")
    print("no")

fn main():
    f()
"#,
        "loop-1\ntrap-now\nloop-2\nf1\n",
        "in-loop",
        None,
    );
    trap_parity(
        "trap-scope",
        r#"fn main():
    defer print("m")
    scope:
        defer print("s1")
        if true:
            defer print("s2")
            panic("scoped")
"#,
        "s2\ns1\nm\n",
        "scoped",
        None,
    );
    // Body trap + defer trap: defer d2 trap bị bỏ qua, d1 vẫn chạy, chẩn đoán giữ "body".
    trap_parity(
        "trap-defer-kep",
        r#"fn f():
    defer print("d1")
    defer panic("d2")
    defer print("d3")
    panic("body")

fn main():
    f()
"#,
        "d3\nd1\n",
        "body",
        Some("d2"),
    );
    // Thoát thường: defer d2 trap thay kết quả, d1 vẫn chạy; lỗi đầu tiên theo LIFO thắng.
    trap_parity(
        "normal-defer-trap",
        r#"fn f() -> int:
    defer print("d1")
    defer panic("d2")
    defer print("d3")
    return 5

fn main():
    print(f())
"#,
        "d3\nd1\n",
        "d2",
        Some("body"),
    );
}

/// **ST-1416** — cùng ngữ nghĩa qua **frame evaluator** (cả interp lẫn VM): dùng `chan(0)` để
/// buộc chương trình đi đường frame (async/Pending), kiểm defer LIFO trên trap và trap gốc.
#[test]
fn defer_trap_duong_frame_parity() {
    trap_parity(
        "frame-trap",
        r#"fn g():
    defer print("g1")
    if true:
        defer print("g2")
        panic("boom")

fn main():
    let _c: Chan[int] = chan[int](0)
    defer print("m")
    g()
    defer print("never")
    print("no")
"#,
        "g2\ng1\nm\n",
        "boom",
        None,
    );
    trap_parity(
        "frame-defer-trap",
        r#"fn f() -> int:
    defer print("d1")
    defer panic("d2")
    defer print("d3")
    return 5

fn main():
    let _c: Chan[int] = chan[int](0)
    print(f())
"#,
        "d3\nd1\n",
        "d2",
        None,
    );
    trap_parity(
        "frame-scope",
        r#"fn main():
    let _c: Chan[int] = chan[int](0)
    defer print("m")
    scope:
        defer print("s1")
        if true:
            defer print("s2")
            panic("scoped")
"#,
        "s2\ns1\nm\n",
        "scoped",
        None,
    );
}
