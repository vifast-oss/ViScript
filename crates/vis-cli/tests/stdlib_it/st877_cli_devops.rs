// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-877 (VD-901)** — `fs.temp_dir`/`fs.temp_file`, `proc.spawn` streaming, `std/term`.

use std::path::Path;
use std::process::Command;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn chay(cwd: &Path, src: &str, engine: &str, tag: &str) -> (i32, String, String) {
    chay_env(cwd, src, engine, tag, &[])
}

fn chay_env(
    cwd: &Path,
    src: &str,
    engine: &str,
    tag: &str,
    env: &[(&str, Option<&str>)],
) -> (i32, String, String) {
    let p = cwd.join(format!("{tag}.vis"));
    std::fs::write(&p, src).expect("ghi tệp");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run")
        .arg("--no-cache")
        .arg("--no-strict-caps")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p);
    for (k, v) in env {
        match v {
            Some(v) => {
                c.env(k, v);
            }
            None => {
                c.env_remove(k);
            }
        }
    }
    let o = c.output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st877_temp_dir_file_parity() {
    let d = super::TamDir::moi("vis-st877-temp");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/fs

fn main():
    let d1 = match fs.temp_dir("vis-st877"):
        Ok(p): p
        Err(e): panic(e.message)
    let d2 = match fs.temp_dir("vis-st877"):
        Ok(p): p
        Err(e): panic(e.message)
    let f1 = match fs.temp_file("vis-st877"):
        Ok(p): p
        Err(e): panic(e.message)
    print("dir-dir={fs.is_dir(d1)}")
    print("dir-dir2={fs.is_dir(d2)}")
    print("dir-uniq={d1 != d2}")
    print("file-file={fs.is_file(f1)}")
    match fs.size(f1):
        Ok(n): print("file-size={n}")
        Err(e): print("size-err")
    match fs.write(f1, "hi"):
        Ok(_): print("write=ok")
        Err(e): print("write-err=" + e.message)
    match fs.read(f1):
        Ok(s): print("read={s}")
        Err(e): print("read-err=" + e.message)
    match fs.temp_dir("../thoat"):
        Ok(_): print("bad-prefix")
        Err(e): print("prefix-err=true")
    match fs.temp_file("a/b"):
        Ok(_): print("bad-prefix2")
        Err(e): print("prefix-err2=true")
    match fs.temp_dir(""):
        Ok(p):
            print("empty-dir={fs.is_dir(p)}")
            let _ = fs.remove_all(p)
        Err(e): print("empty-err=" + e.message)
    let _ = fs.remove_all(d1)
    let _ = fs.remove_all(d2)
    let _ = fs.remove(f1)
    print("cleanup={fs.exists(d1) == false}")
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "temp");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "temp");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi,
        "dir-dir=Ok(true)\ndir-dir2=Ok(true)\ndir-uniq=true\nfile-file=Ok(true)\nfile-size=0\nwrite=ok\nread=hi\nprefix-err=true\nprefix-err2=true\nempty-dir=Ok(true)\ncleanup=true\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st877_proc_spawn_streaming_parity() {
    let d = super::TamDir::moi("vis-st877-spawn");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let child = d.0.join("con.vis");
    let child_s = esc(child.to_str().expect("UTF-8"));
    std::fs::write(
        &child,
        "fn main():\n    var i = 0\n    while i < 2000:\n        print(\"dong-{i}\")\n        i = i + 1\n",
    )
    .expect("ghi child");
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn("{vis}", ["run", "--no-cache", "--no-strict-caps", "{child_s}"], ""):
        Ok(s):
            print("take={{s.take(2).collect()}}")
        Err(e): print("spawn-err=" + e.message)
    match proc.spawn("{vis}", ["run", "--no-cache", "--no-strict-caps", "{child_s}"], ""):
        Ok(s):
            print("count={{s.count()}}")
        Err(e): print("spawn-err2=" + e.message)
    match proc.spawn("lenh-khong-ton-tai-xyz-987", [], ""):
        Ok(_): print("bad-missing")
        Err(e): print("missing-err=true")
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src, "--interp", "spawn");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, &src, "--vm", "spawn");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi, "take=[dong-0, dong-1]\ncount=2000\nmissing-err=true\n",
        "stdout: {oi:?}"
    );

    let strict = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc
fn main():
    match proc.spawn("/bin/echo", [], ""):
        Ok(_): print("bad")
        Err(e): print("err=" + e.message)
"#;
    let p = d.0.join("strict.vis");
    std::fs::write(&p, strict).expect("ghi strict");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .arg(&p)
        .output()
        .expect("chạy strict");
    assert_ne!(
        o.status.code().unwrap_or(-1),
        0,
        "thiếu cap[Proc] phải trap"
    );
    let se = String::from_utf8_lossy(&o.stderr);
    assert!(se.contains("VS0604"), "stderr: {se}");
}

/// **ST-888** — `proc.spawn` cũng áp trần dòng 8 MiB: con in một dòng khổng lồ ⇒ cha trap
/// `VS0501` nhãn `proc.spawn` ở cả hai engine.
#[test]
fn st888_proc_spawn_tran_dong_8mib() {
    let d = super::TamDir::moi("vis-st888-spawn-cap");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let child = d.0.join("con_to.vis");
    let child_s = esc(child.to_str().expect("UTF-8"));
    std::fs::write(
        &child,
        "fn main():\n    var s = \"abcdefghijklmnop\"\n    while len(s) < 9000000:\n        s = s + s\n    print(s)\n",
    )
    .expect("ghi child");
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn("{vis}", ["run", "--no-cache", "--no-strict-caps", "{child_s}"], ""):
        Ok(s): print(s.collect().len())
        Err(e): print("spawn-err=" + e.message)
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src, "--interp", "spawn-cap-i");
    assert_eq!(oi, "", "stdout interp phải rỗng: {oi:?}");
    assert_ne!(ci, 0, "phải trap: {ei}");
    assert!(
        ei.contains("VS0501") && ei.contains("vượt trần") && ei.contains("proc.spawn"),
        "stderr interp: {ei}"
    );
    let (cv, ov, ev) = chay(&d.0, &src, "--vm", "spawn-cap-v");
    assert_eq!(ov, "", "stdout vm phải rỗng: {ov:?}");
    assert_ne!(cv, 0, "phải trap: {ev}");
    assert!(
        ev.contains("VS0501") && ev.contains("vượt trần") && ev.contains("proc.spawn"),
        "stderr vm: {ev}"
    );
}

#[test]
fn st877_term_color_va_no_color_parity() {
    let d = super::TamDir::moi("vis-st877-term");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/term

fn main():
    print("color={term.supports_color()}")
    print("width={term.width(\"Việt\")}")
    match term.paint("xin chao", "red,bold"):
        Ok(s): print("paint=" + s)
        Err(e): print("paint-err=" + e.message)
    print("table=" + term.table(["ten", "diem"], [["An", "9"], ["Bình", "10"]]))
    match term.paint("x", "bg_blue,underline"):
        Ok(s): print("bg=" + s)
        Err(e): print("bg-err")
    match term.paint("x", "mau-la-khong-co"):
        Ok(_): print("bad-spec")
        Err(e): print("spec-err=true")
"#;
    let env_color = [
        ("NO_COLOR", None),
        ("CLICOLOR", None),
        ("TERM", Some("xterm-256color")),
        ("COLORTERM", None),
    ];
    let env_none = [("NO_COLOR", Some("1")), ("TERM", Some("xterm-256color"))];
    let (ci, oi, ei) = chay_env(&d.0, src, "--interp", "term-color", &env_color);
    assert_eq!(ci, 0, "interp color: {ei}");
    let (cv, ov, ev) = chay_env(&d.0, src, "--vm", "term-color", &env_color);
    assert_eq!(cv, 0, "vm color: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm (color)");
    assert!(oi.contains("color=true\n"), "stdout: {oi:?}");
    assert!(oi.contains("\u{1b}["), "phải phát ANSI khi bật màu: {oi:?}");
    assert!(
        oi.contains("paint=\u{1b}[") || oi.contains("paint=\u{1b}"),
        "paint ANSI: {oi:?}"
    );
    assert!(oi.contains("width=4\n"), "width: {oi:?}");
    assert!(oi.contains("spec-err=true\n"), "spec: {oi:?}");

    let (ni, noi, nei) = chay_env(&d.0, src, "--interp", "term-none", &env_none);
    assert_eq!(ni, 0, "interp no color: {nei}");
    let (nv, nov, nev) = chay_env(&d.0, src, "--vm", "term-none", &env_none);
    assert_eq!(nv, 0, "vm no color: {nev}");
    assert_eq!(noi, nov, "interp ≢ vm (NO_COLOR)");
    assert!(
        noi.contains("color=false\n"),
        "NO_COLOR phải tắt màu: {noi:?}"
    );
    assert!(
        !noi.contains("\u{1b}["),
        "NO_COLOR không được có ANSI: {noi:?}"
    );
    assert!(noi.contains("paint=xin chao\n"), "paint plain: {noi:?}");
    assert!(noi.contains("table=ten   diem\n"), "table plain: {noi:?}");
    assert!(noi.contains("An    9\n"), "table row: {noi:?}");
}
