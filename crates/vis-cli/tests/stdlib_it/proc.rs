// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 126 (VD-523)** — parity interp ≡ VM cho `std/proc.run` qua host native.

use std::path::PathBuf;
use std::process::Command;
fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn chay_voi(engine: &str, strict: bool) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-proc");
    let p: PathBuf = d.0.join("proc.vis");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc
use std/str

fn main():
    match proc.run("{vis}", ["--version"], ""):
        Ok(m):
            print(m["ok"])
            print(m["code"])
            print(str.starts_with(m["stdout"], "vis "))
        Err(e): print("err")
    match proc.run("{vis}", ["--khong-co-tham-so-nay"], ""):
        Ok(m):
            print(m["ok"])
            print(m["code"] != "0")
            print(m["stderr"] != "")
        Err(e): print("err2")
"#
    );
    std::fs::write(&p, src).expect("ghi tệp");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache");
    if strict {
        c.arg("--strict-caps");
    } else {
        c.arg("--no-strict-caps");
    }
    let o = c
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
fn proc_run_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "true\n0\ntrue\nfalse\ntrue\ntrue\n",
        "stdout không khớp"
    );
}

fn chay(engine: &str) -> (i32, String, String) {
    chay_voi(engine, false)
}

#[test]
fn proc_strict_caps_tu_choi() {
    {
        let engine = "--interp";
        let (code, _out, err) = chay_voi(engine, true);
        assert_ne!(code, 0, "{engine}: strict-caps phải chặn");
        assert!(
            err.contains("VS0604") || err.contains("[quyền]") || err.contains("quyền"),
            "{engine}: stderr={err}"
        );
    }
}

/// **ST-731a (VD-765)** — `proc.exit` dừng **ngay** với mã thoát đã cho, xả stdout đã đệm;
/// mã ngoài `0..=255` là trap `VS0501` (không thoát), và `proc.pid` trả số dương trên cả engine.
#[test]
fn proc_exit_va_pid_tren_hai_engine() {
    {
        let engine = "--interp";
        let d = super::TamDir::moi("vis-proc-exit");
        let p: PathBuf = d.0.join("proc_exit.vis");
        std::fs::write(
            &p,
            r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc

fn main():
    print("truoc")
    print(proc.pid() > 0)
    proc.exit(7)
    print("sau")
"#,
        )
        .expect("ghi tệp");
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .args(if engine == "--vm" { None } else { Some(engine) })
            .arg(&p)
            .output()
            .expect("chạy vis");
        assert_eq!(
            o.status.code(),
            Some(7),
            "{engine}: phải thoát 7; stderr={}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&o.stdout),
            "truoc\ntrue\n",
            "{engine}: stdout phải được xả trước khi thoát, không chạy dòng sau"
        );

        let p2: PathBuf = d.0.join("proc_exit_ngoai_dai.vis");
        std::fs::write(
            &p2,
            "# SPDX-License-Identifier: MIT OR Apache-2.0\nuse std/proc\n\nfn main():\n    proc.exit(256)\n",
        )
        .expect("ghi tệp");
        let o2 = Command::new(env!("CARGO_BIN_EXE_vis"))
            .args(if engine == "--vm" { None } else { Some(engine) })
            .arg(&p2)
            .output()
            .expect("chạy vis");
        assert_ne!(o2.status.code(), Some(0), "{engine}: 256 phải là lỗi");
        assert!(
            String::from_utf8_lossy(&o2.stderr).contains("VS0501"),
            "{engine}: phải trap VS0501; stderr={}",
            String::from_utf8_lossy(&o2.stderr)
        );
    }
}

/// **ST-950 (Part A)** — `proc.run` đọc stdout/stderr song song: đầu ra > dung lượng ống
/// (khoảng 330 KiB) vẫn thành công thay vì deadlock/timeout.
#[test]
fn st950_proc_run_dau_ra_lon_khong_deadlock() {
    let d = super::TamDir::moi("vis-proc-bigout");
    let con_p: PathBuf = d.0.join("in.vis");
    std::fs::write(
        &con_p,
        "fn main():\n    for i in 0..30000:\n        print(\"1234567890\")\n",
    )
    .expect("ghi con");
    let p: PathBuf = d.0.join("cha.vis");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let con = esc(con_p.to_str().unwrap());
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc
use std/str

fn main():
    match proc.run("{vis}", ["run", "--no-cache", "--no-strict-caps", "{con}"], ""):
        Ok(m):
            print(m["ok"])
            print(m["code"])
            print(m["stdout"] != "")
        Err(e): print("err:" + e.message)
"#
    );
    std::fs::write(&p, src).expect("ghi cha");
    for engine in ["--interp", ""] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.args(["run", "--no-cache", "--no-strict-caps"]);
        if !engine.is_empty() {
            c.arg(engine);
        }
        let o = c.arg(&p).output().expect("chạy vis");
        assert_eq!(
            o.status.code(),
            Some(0),
            "{engine}: stderr={}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&o.stdout),
            "true\n0\ntrue\n",
            "{engine}"
        );
    }
}

/// **ST-984** — vượt trần 8 MiB một chiều: `proc.run` trả `Err` dữ liệu nêu chiều + trần
/// (đọc trọn tới EOF rồi mới báo — st950/st976-T2a), cha không trap/deadlock.
#[test]
fn st984_proc_run_vuot_tran_8mib_la_err() {
    let d = super::TamDir::moi("vis-proc-overcap");
    let con_p: PathBuf = d.0.join("in.vis");
    std::fs::write(
        &con_p,
        "use std/str\nfn main():\n    print(str.repeat(\"a\", 9000000))\n",
    )
    .expect("ghi con");
    let p: PathBuf = d.0.join("cha.vis");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let con = esc(con_p.to_str().unwrap());
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc
fn main():
    match proc.run("{vis}", ["run", "--no-cache", "--no-strict-caps", "{con}"], ""):
        Ok(m): print("ok:" + m["ok"])
        Err(e): print(e.message)
"#
    );
    std::fs::write(&p, src).expect("ghi cha");
    for engine in ["--interp", ""] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.args(["run", "--no-cache", "--no-strict-caps"]);
        if !engine.is_empty() {
            c.arg(engine);
        }
        let o = c.arg(&p).output().expect("chạy vis");
        assert_eq!(
            o.status.code(),
            Some(0),
            "{engine}: stderr={}",
            String::from_utf8_lossy(&o.stderr)
        );
        let out = String::from_utf8_lossy(&o.stdout);
        assert!(
            out.contains("stdout") && out.contains("vượt quá trần") && out.contains("8 MiB"),
            "{engine}: {out}"
        );
    }
}

/// **ST-984** — stdout+stderr đồng thời lớn nhưng dưới trần: cả hai chiều được rút trọn thành
/// công (st976-T2b; kiểm trần stdout trước stderr chỉ áp cho đường vượt trần).
#[test]
fn st984_proc_run_hai_chieu_dong_thoi() {
    let d = super::TamDir::moi("vis-proc-bothdir");
    let con_p: PathBuf = d.0.join("in.vis");
    std::fs::write(
        &con_p,
        "use std/io\nfn main():\n    for i in 0..30000:\n        print(\"1234567890\")\n        io.eprint(\"1234567890\")\n",
    )
    .expect("ghi con");
    let p: PathBuf = d.0.join("cha.vis");
    let vis = esc(env!("CARGO_BIN_EXE_vis"));
    let con = esc(con_p.to_str().unwrap());
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/proc
fn main():
    match proc.run("{vis}", ["run", "--no-cache", "--no-strict-caps", "{con}"], ""):
        Ok(m):
            print(m["ok"])
            print(m["stdout"].len())
            print(m["stderr"].len())
        Err(e): print("err:" + e.message)
"#
    );
    std::fs::write(&p, src).expect("ghi cha");
    for engine in ["--interp", ""] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.args(["run", "--no-cache", "--no-strict-caps"]);
        if !engine.is_empty() {
            c.arg(engine);
        }
        let o = c.arg(&p).output().expect("chạy vis");
        assert_eq!(
            o.status.code(),
            Some(0),
            "{engine}: stderr={}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&o.stdout),
            "true\n330000\n300000\n",
            "{engine}"
        );
    }
}
