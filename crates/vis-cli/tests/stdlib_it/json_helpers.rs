// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 132 (VD-529)** — parity interp ≡ VM cho 8 helper `std.json`.

use std::path::PathBuf;
use std::process::Command;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-json-helpers");
    let p: PathBuf = d.0.join("json_helpers.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/json

fn lay(j: Json, p: str) -> Json:
    match json.get_path(j, p):
        Some(v): v
        None: panic("missing")

fn main():
    let r = match json.decode(r"""{"a": 7, "b": [10, true, null, "x"], "c": {"d": 2.5}, "0": "zero"}"""):
        Ok(v): v
        Err(e): panic("decode")
    match json.as_int(lay(r, "a")):
        Some(n): print(n)
        None: print("no int")
    match json.as_float(lay(r, "a")):
        Some(f): print(f == 7.0)
        None: print("no float")
    match json.as_float(lay(r, "c.d")):
        Some(f): print(f)
        None: print("no float")
    match json.as_int(lay(r, "c.d")):
        Some(n): print("bad")
        None: print("float not int")
    match json.as_str(lay(r, "b.3")):
        Some(s): print(s)
        None: print("no str")
    match json.as_bool(lay(r, "b.1")):
        Some(b): print(b)
        None: print("no bool")
    print(json.is_null(lay(r, "b.2")))
    print(json.is_null(lay(r, "a")))
    match json.as_list(lay(r, "b")):
        Some(xs): print(len(xs))
        None: print("no list")
    match json.as_map(lay(r, "c")):
        Some(m): print(len(m) == 1)
        None: print("no map")
    match json.get_path(r, "b.9"):
        Some(v): print("bad")
        None: print("missing")
    match json.get_path(r, "a.b"):
        Some(v): print("bad")
        None: print("wrong type")
    match json.get_path(r, "a..b"):
        Some(v): print("bad")
        None: print("empty segment")
    match json.get_path(r, ""):
        Some(v): print(json.is_null(v))
        None: print("bad root")
    match json.as_str(lay(r, "0")):
        Some(s): print(s)
        None: print("bad numeric obj")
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
fn json_tam_helper_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "7\ntrue\n2.5\nfloat not int\nx\ntrue\ntrue\nfalse\n4\ntrue\nmissing\nwrong type\nempty segment\nfalse\nzero\n",
        "stdout không khớp"
    );
}

#[test]
fn json_encode_lines_ndjson() {
    let d = super::TamDir::moi("vis-json-lines");
    let p: PathBuf = d.0.join("json_lines.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/json

fn main():
    match json.decode_lines(r"""{"a":1}
{"b":true}"""):
        Ok(xs):
            match json.encode_lines(xs):
                Ok(s): print(s)
                Err(e): print(e.show())
        Err(e): print("decode bad")
    match json.encode_lines([]):
        Ok(s): print(s == "")
        Err(e): print("empty bad")
"#,
    )
    .expect("ghi tệp");
    let chay = |engine: &str| {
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
    };
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(i.1, "{\"a\":1}\n{\"b\":true}\ntrue\n", "stdout không khớp");
}
