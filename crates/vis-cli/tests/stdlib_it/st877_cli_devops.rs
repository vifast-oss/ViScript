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
        "use std/str\nfn main():\n    print(str.repeat(\"a\", 9000000))\n",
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
        ei.contains("VS0501")
            && ei.contains("vượt trần")
            && ei.contains("proc.spawn")
            && ei.contains("[proc.spawn.output-limit]"),
        "stderr interp: {ei}"
    );
    let (cv, ov, ev) = chay(&d.0, &src, "--vm", "spawn-cap-v");
    assert_eq!(ov, "", "stdout vm phải rỗng: {ov:?}");
    assert_ne!(cv, 0, "phải trap: {ev}");
    assert!(
        ev.contains("VS0501")
            && ev.contains("vượt trần")
            && ev.contains("proc.spawn")
            && ev.contains("[proc.spawn.output-limit]"),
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

/// **ST-950b** (VD-927) — `proc.spawn_with`: bad-arg ⇒ Err dữ liệu (rc 0), hạn tổng/idle và
/// stderr 3 chế độ, parity interp ≡ VM.
#[test]
fn st950b_spawn_with_bad_arg_la_err() {
    let d = super::TamDir::moi("vis-st950b-badarg");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn_with("/bin/echo", [], "", -1, 0, "inherit"):
        Ok(_): print("bad-timeout")
        Err(e): print("timeout-err=" + (if e.message.contains("[proc.spawn.bad-arg]") and e.message.contains("timeout_ms"): "ok" else: "sai: " + e.message))
    match proc.spawn_with("/bin/echo", [], "", 0, -5, "inherit"):
        Ok(_): print("bad-idle")
        Err(e): print("idle-err=" + (if e.message.contains("[proc.spawn.bad-arg]") and e.message.contains("idle_timeout_ms"): "ok" else: "sai: " + e.message))
    match proc.spawn_with("/bin/echo", [], "", 0, 0, "la"):
        Ok(_): print("bad-stderr")
        Err(e): print("stderr-err=" + (if e.message.contains("[proc.spawn.bad-arg]") and e.message.contains("stderr"): "ok" else: "sai: " + e.message))
"#;
    let (ci, oi, ei) = chay(&d.0, src, "--interp", "badarg");
    let (cv, ov, ev) = chay(&d.0, src, "--vm", "badarg");
    assert_eq!((ci, cv), (0, 0), "interp: {ei}\nvm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi, "timeout-err=ok\nidle-err=ok\nstderr-err=ok\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st950b_spawn_idle_timeout_tong_va_stderr_ba_che_do() {
    let d = super::TamDir::moi("vis-st950b-modes");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let child = d.0.join("con_im.vis");
    let child_s = esc(child.to_str().expect("UTF-8"));
    // Con in stderr rồi ngủ; dùng timeout ngắn để trap trên cả hai engine.
    std::fs::write(
        &child,
        "use std/time\nuse std/io\nfn main():\n    let _ = io.eprint(\"err-danh-dau\")\n    let _ = time.sleep_ms(30000)\n",
    )
    .expect("ghi child im");
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn_with("{vis}", ["run", "--no-cache", "--no-strict-caps", "{child_s}"], "", 0, 1500, "inherit"):
        Ok(s): print("inherit-count={{s.count()}}")
        Err(e): print("bad-inherit=" + e.message)
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src, "--interp", "idle-i");
    let (cv, ov, ev) = chay(&d.0, &src, "--vm", "idle-v");
    assert_ne!(ci, 0, "interp phải trap: {ei}");
    assert_ne!(cv, 0, "vm phải trap: {ev}");
    for (eng, e) in [("interp", &ei), ("vm", &ev)] {
        assert!(
            e.contains("VS0501")
                && e.contains("[proc.spawn.idle-timeout]")
                && e.contains("quá thời gian chờ dòng stdout")
                && e.contains("proc.spawn"),
            "{eng} stderr: {e}"
        );
    }
    assert_eq!(oi, ov, "stdout rỗng cả hai");
    // inherit: marker có trong stderr tiến trình cha (gộp vào ei/ev).
    assert!(
        ei.contains("err-danh-dau") && ev.contains("err-danh-dau"),
        "inherit phải giữ stderr"
    );

    // discard: marker KHÔNG có trong stderr cha; pipe: marker nằm trong thông điệp trap.
    for mode in ["discard", "pipe"] {
        let src_m = format!(
            r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn_with("{vis}", ["run", "--no-cache", "--no-strict-caps", "{child_s}"], "", 0, 1500, "{mode}"):
        Ok(s): print("count={{s.count()}}")
        Err(e): print("bad=" + e.message)
"#
        );
        let (c, _o, e) = chay(&d.0, &src_m, "--interp", &format!("stderr-{mode}"));
        assert_ne!(c, 0, "{mode} phải trap: {e}");
        if mode == "discard" {
            assert!(!e.contains("err-danh-dau"), "discard lọt stderr: {e}");
        } else {
            assert!(
                e.contains("quá thời gian chờ dòng stdout")
                    && e.contains("stderr: ")
                    && e.contains("err-danh-dau"),
                "pipe phải đưa stderr vào thông điệp trap: {e}"
            );
        }
    }

    // Hạn tổng thắng idle khi ngắn hơn: con liên tục in dòng, tổng 900 ms ⇒ quá thời gian tổng.
    let child_deu = d.0.join("con_deu.vis");
    let child_deu_s = esc(child_deu.to_str().expect("UTF-8"));
    std::fs::write(
        &child_deu,
        "use std/time\nfn main():\n    var i = 0\n    while i < 100:\n        print(\"d-{i}\")\n        time.sleep_ms(150)\n        i = i + 1\n",
    )
    .expect("ghi child đều");
    let src_tong = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn_with("{vis}", ["run", "--no-cache", "--no-strict-caps", "{child_deu_s}"], "", 1500, 3000, "inherit"):
        Ok(s): print("count={{s.count()}}")
        Err(e): print("bad=" + e.message)
"#
    );
    let (c, _o, e) = chay(&d.0, &src_tong, "--interp", "tong");
    assert_ne!(c, 0, "tổng phải trap: {e}");
    assert!(
        e.contains("[proc.spawn.timeout]")
            && e.contains("quá thời gian tổng")
            && !e.contains("[proc.spawn.idle-timeout]")
            && !e.contains("chờ dòng stdout"),
        "tổng: {e}"
    );
}

/// **ST-950b** (VD-927) — kill cả process group: cháu `sleep` không được sống sót sau trap idle.
#[cfg(unix)]
#[test]
fn st950b_spawn_with_giet_ca_nhom() {
    let d = super::TamDir::moi("vis-st950b-pgid");
    let pidfile = d.0.join("pid.txt");
    let pid_s = pidfile.to_str().expect("UTF-8");
    let sh = "sleep 30 & echo $! > PIDFILE; wait";
    let sh = sh.replace("PIDFILE", pid_s);
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn_with("/bin/sh", ["-c", "{sh}"], "", 0, 700, "inherit"):
        Ok(s): print(s.count())
        Err(e): print("bad=" + e.message)
"#
    );
    let (c, o, e) = chay(&d.0, &src, "--interp", "pgid");
    assert_ne!(c, 0, "phải trap: {e}");
    assert_eq!(o, "", "stdout phải rỗng: {o:?}");
    assert!(e.contains("quá thời gian chờ dòng stdout"), "stderr: {e}");
    let han = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let pid = loop {
        if let Ok(t) = std::fs::read_to_string(&pidfile) {
            if let Ok(p) = t.trim().parse::<u32>() {
                break p;
            }
        }
        assert!(std::time::Instant::now() < han, "không thấy pidfile");
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let mut con_song = true;
    for _ in 0..40 {
        let alive = Command::new("/bin/sh")
            .args(["-c", &format!("kill -0 {pid} 2>/dev/null")])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !alive {
            con_song = false;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(!con_song, "cháu pid {pid} vẫn sống sau khi kill nhóm");
}

/// **ST-950b** (review) — EOF sớm + hạn tổng không được treo/nuốt timeout; idle overflow an toàn.
#[cfg(unix)]
#[test]
fn st950b_eof_som_va_tran_idle_va_phan_loai_timeout() {
    let d = super::TamDir::moi("vis-st950b-review");
    // (a) con đóng stdout ngay rồi ngủ: timeout tổng 300ms phải trả lỗi tổng, không Ok(None) treo.
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn_with("/bin/sh", ["-c", "exec >&-; sleep 30"], "", 300, 0, "inherit"):
        Ok(s): print("count={s.count()}")
        Err(e): print("bad=" + e.message)
"#;
    let t0 = std::time::Instant::now();
    let (c, _o, e) = chay(&d.0, src, "--interp", "eof-tong");
    let mat = t0.elapsed();
    assert_ne!(c, 0, "phải trap: {e}");
    assert!(
        e.contains("[proc.spawn.timeout]") && e.contains("quá thời gian tổng"),
        "phải báo hạn tổng có tag: {e}"
    );
    assert!(
        mat < std::time::Duration::from_secs(8),
        "không được treo: {mat:?}"
    );
    // (b) idle không tràn Instant với giá trị i64::MAX ms.
    let src2 = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn_with("/bin/sh", ["-c", "echo mot"], "", 0, 9223372036854775807, "inherit"):
        Ok(s): print("count={s.count()}")
        Err(e): print("bad=" + e.message)
"#;
    let (c2, o2, e2) = chay(&d.0, src2, "--interp", "idle-max");
    assert_eq!(c2, 0, "stderr: {e2}");
    assert_eq!(o2, "count=1\n");
    // (c) phân loại tổng vs idle trước khi giết: (1000, 980) phải là idle.
    let src3 = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn_with("/bin/sleep", ["5"], "", 1000, 980, "inherit"):
        Ok(s): print("count={s.count()}")
        Err(e): print("bad=" + e.message)
"#;
    let (c3, _o3, e3) = chay(&d.0, src3, "--interp", "phan-loai");
    assert_ne!(c3, 0, "phải trap: {e3}");
    assert!(
        e3.contains("[proc.spawn.idle-timeout]")
            && e3.contains("quá thời gian chờ dòng stdout")
            && !e3.contains("[proc.spawn.timeout]")
            && !e3.contains("quá thời gian tổng"),
        "phải báo idle 980ms có tag: {e3}"
    );
    // (d) con thoát 0 nhưng để cháu sống: nhóm cháu phải bị dọn sau EOF.
    let pidfile = d.0.join("pid2.txt");
    let pid_s = pidfile.to_str().expect("UTF-8");
    let sh = format!("sleep 30 >/dev/null 2>&1 & echo $! > {pid_s}; exit 0");
    let src4 = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    match proc.spawn_with("/bin/sh", ["-c", "{sh}"], "", 3000, 3000, "inherit"):
        Ok(s): print("count={{s.count()}}")
        Err(e): print("bad=" + e.message)
"#
    );
    let (c4, o4, e4) = chay(&d.0, &src4, "--interp", "chau-eof");
    assert_eq!(c4, 0, "stderr: {e4}");
    assert!(o4.contains("count="), "stdout: {o4:?}");
    let pid: u32 = std::fs::read_to_string(&pidfile)
        .expect("pidfile")
        .trim()
        .parse()
        .expect("pid");
    let mut con_song = true;
    for _ in 0..30 {
        let alive = Command::new("/bin/sh")
            .args(["-c", &format!("kill -0 {pid} 2>/dev/null")])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !alive {
            con_song = false;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(!con_song, "cháu pid {pid} vẫn sống sau EOF");
}
