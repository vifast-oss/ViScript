// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 134 (VD-532)** — parity interp ≡ VM cho `std.args`.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-args");
    let p: PathBuf = d.0.join("args.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/args
use std/json

fn lay(j: Json, p: str) -> Json:
    match json.get_path(j, p):
        Some(v): v
        None: panic("missing")

fn main():
    let spec = ["verbose|v:flag", "port|p:int=8080", "out|o:str", "mode:str=fast"]
    let argv = ["-v", "in.txt", "--port=9090", "-ofile.txt", "--", "--mode", "x"]
    let r = match args.parse(argv, spec):
        Ok(v): v
        Err(e): panic("parse")
    match json.as_int(lay(r, "values.port")):
        Some(n): print(n)
        None: print("no port")
    match json.as_bool(lay(r, "flags.verbose")):
        Some(b): print(b)
        None: print("no flag")
    match json.as_str(lay(r, "values.out")):
        Some(s): print(s)
        None: print("no out")
    match json.as_list(lay(r, "positionals")):
        Some(xs): print(len(xs))
        None: print("no pos")
    match json.as_str(lay(r, "values.mode")):
        Some(s): print(s)
        None: print("no mode")
    match args.parse(["a", "--zzz"], spec):
        Ok(v): print("bad")
        Err(e): print("unknown")
    match args.parse(["-p", "x"], spec):
        Ok(v): print("bad")
        Err(e): print("bad int")
    let h = args.help("vis", spec)
    print(h.contains("--port <số nguyên>"))
    print(h.contains("(mặc định: 8080)"))
    print(h.contains("--mode <chuỗi>"))
    print(h.starts_with("Cách dùng: vis "))
"#,
    )
    .expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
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
fn args_parse_help_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1, "9090\ntrue\nfile.txt\n3\nfast\nunknown\nbad int\ntrue\ntrue\ntrue\ntrue\n",
        "stdout không khớp"
    );
}
