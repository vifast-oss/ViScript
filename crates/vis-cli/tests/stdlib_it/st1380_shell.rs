// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1380 (ADR-039/ADR-041)** — `std/shell`: quoting/join/split POSIX + Windows thuần Rust,
//! chống injection/quoting biên, parity interp ≡ VM qua `vis run`/`vis test`, chẩn đoán kiểu/arity.

use std::path::Path;
use std::process::Command;

fn chay(cwd: &Path, src: &str, engine: &str, tag: &str) -> (i32, String, String) {
    let p = cwd.join(format!("{tag}.vis"));
    std::fs::write(&p, src).expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st1380_shell_quoting_va_split_parity() {
    let d = super::TamDir::moi("vis-st1380-shell");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/shell
use std/str

fn main():
    match shell.quote_posix(""):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.quote_posix("abc_123-@%+=:,./"):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.quote_posix("a b"):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.quote_posix("it's"):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.quote_posix("$(id) `id` ;|&"):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.quote_posix("Tiếng Việt"):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.quote_posix("a\0b"):
        Ok(s): print("bad")
        Err(e): print("err-nul-posix")
    match shell.quote_windows("a\"b"):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.quote_windows("a b\\"):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.quote_windows(""):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.quote_windows("a\0b"):
        Ok(s): print("bad")
        Err(e): print("err-nul-win")
    match shell.join_posix(["echo", "a b", "it's"]):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.join_posix([]):
        Ok(s): print(s == "")
        Err(e): print("err")
    match shell.join_posix(["ok", "a\0b"]):
        Ok(s): print("bad")
        Err(e): print("err-nul-join")
    match shell.join_windows(["a", "b c"]):
        Ok(s): print(s)
        Err(e): print("err")
    match shell.join_windows([]):
        Ok(s): print(s == "")
        Err(e): print("err")
    match shell.split_posix("'a b' \"c d\" e"):
        Ok(xs): print(str.join(xs, "|"))
        Err(e): print("err")
    match shell.split_posix("a\\ b $x `id` $(whoami)"):
        Ok(xs): print(str.join(xs, "|"))
        Err(e): print("err")
    match shell.split_posix("a;b|c&d"):
        Ok(xs): print(str.join(xs, "|"))
        Err(e): print("err")
    match shell.split_posix("'chua-dong"):
        Ok(xs): print("bad")
        Err(e): print("err-quote")
    match shell.split_posix("a\0b"):
        Ok(xs): print("bad")
        Err(e): print("err-nul-split")
    match shell.split_windows("\"a b\" c"):
        Ok(xs): print(str.join(xs, "|"))
        Err(e): print("err")
    match shell.split_windows("\"a\\\"b\" \"c d\""):
        Ok(xs): print(str.join(xs, "|"))
        Err(e): print("err")
    match shell.split_windows("\"chua-dong"):
        Ok(xs): print("bad")
        Err(e): print("err-wquote")
    match shell.split_windows("a\0b"):
        Ok(xs): print("bad")
        Err(e): print("err-nul-wsplit")
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "shell");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "shell");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    let mong = concat!(
        "''\n",
        "abc_123-@%+=:,./\n",
        "'a b'\n",
        "'it'\\''s'\n",
        "'$(id) `id` ;|&'\n",
        "'Tiếng Việt'\n",
        "err-nul-posix\n",
        "\"a\\\"b\"\n",
        "\"a b\\\\\"\n",
        "\"\"\n",
        "err-nul-win\n",
        "echo 'a b' 'it'\\''s'\n",
        "true\n",
        "err-nul-join\n",
        "a \"b c\"\n",
        "true\n",
        "a b|c d|e\n",
        "a b|$x|`id`|$(whoami)\n",
        "a;b|c&d\n",
        "err-quote\n",
        "err-nul-split\n",
        "a b|c\n",
        "a\"b|c d\n",
        "err-wquote\n",
        "err-nul-wsplit\n",
    );
    assert_eq!(oi, mong, "stdout: {oi:?}");
}

#[test]
fn st1380_shell_vis_test_dung_use_std_shell() {
    let d = super::TamDir::moi("vis-st1380-vistest");
    let p = d.0.join("shell_test.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/shell

test fn quote_posix_va_split():
    match shell.join_posix(["echo", "a b"]):
        Ok(line):
            assert_eq(line, "echo 'a b'")
            match shell.split_posix(line):
                Ok(xs):
                    assert_eq(xs.len(), 2)
                    assert_eq(xs[0], "echo")
                    assert_eq(xs[1], "a b")
                Err(e): assert(false, "split lỗi")
        Err(e): assert(false, "join lỗi")

test fn windows_roundtrip():
    match shell.join_windows(["a\"b", "c d"]):
        Ok(line):
            match shell.split_windows(line):
                Ok(xs):
                    assert_eq(xs.len(), 2)
                    assert_eq(xs[0], "a\"b")
                    assert_eq(xs[1], "c d")
                Err(e): assert(false, "split windows lỗi")
        Err(e): assert(false, "join windows lỗi")
"#,
    )
    .expect("ghi tệp test");
    let run = |engine: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.arg("test").arg("--no-strict-caps");
        if !engine.is_empty() {
            c.arg(engine);
        }
        let o = c.arg(&p).output().expect("chạy vis test");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let (ci, oi, ei) = run("--interp");
    assert_eq!(ci, 0, "interp: {oi}\n{ei}");
    let (cv, ov, ev) = run("");
    assert_eq!(cv, 0, "vm: {ov}\n{ev}");
    assert_eq!(oi, ov, "TAP interp ≢ VM");
    assert!(oi.contains("ok 1 - quote_posix_va_split"), "{oi}");
    assert!(oi.contains("ok 2 - windows_roundtrip"), "{oi}");
}

#[test]
fn st1380_chan_sai_kieu_va_arity() {
    let d = super::TamDir::moi("vis-st1380-type");
    for (tag, src, can) in [
        (
            "kieu-quote",
            "use std/shell\n\nfn main():\n    print(shell.quote_posix(1))\n",
            "`str`",
        ),
        (
            "kieu-join",
            "use std/shell\n\nfn main():\n    print(shell.join_posix([\"a\", 1]))\n",
            "cần `str`",
        ),
        (
            "arity-quote",
            "use std/shell\n\nfn main():\n    print(shell.quote_posix(\"a\", \"b\"))\n",
            "VS0401",
        ),
        (
            "arity-split",
            "use std/shell\n\nfn main():\n    print(shell.split_posix())\n",
            "VS0401",
        ),
    ] {
        let p = d.0.join(format!("sai-{tag}.vis"));
        std::fs::write(&p, src).expect("ghi tệp");
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("check")
            .arg(&p)
            .output()
            .expect("chạy vis check");
        let out = format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(!o.status.success(), "{tag}: phải báo lỗi kiểu/arity: {out}");
        assert!(out.contains(can), "{tag}: thiếu chẩn đoán `{can}`: {out}");
    }
}
