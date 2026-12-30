// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1706/ST-1707 (v0.91.0, VD-1207/VD-1208)** — parity interp ≡ VM: `std/decimal` (số thập
//! phân chính xác) và `http.parse_multipart_bytes`/`http.multipart_encode` (multipart nhị phân).

use std::path::Path;
use std::process::Command;

fn chay(cwd: &Path, src: &str, vm: bool, tag: &str) -> (i32, String, String) {
    let p = cwd.join(format!("{tag}.vis"));
    std::fs::write(&p, src).expect("ghi tệp");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache").arg("--no-strict-caps");
    if !vm {
        c.arg("--interp");
    }
    let o = c.arg(&p).output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st1706_decimal_parity() {
    let d = super::TamDir::moi("vis-st1706-decimal");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/decimal
use std/str

fn main():
    match decimal.parse("12.50"):
        Ok(a):
            print(decimal.to_str(a))
            print(decimal.mantissa(a))
            print(decimal.scale(a))
            print(decimal.is_zero(a))
            match decimal.parse("0.75"):
                Ok(b):
                    match decimal.add(a, b):
                        Ok(c): print(decimal.to_str(c))
                        Err(e): print("err-add")
                    match decimal.sub(a, b):
                        Ok(c): print(decimal.to_str(c))
                        Err(e): print("err-sub")
                    match decimal.mul(a, b):
                        Ok(c): print(decimal.to_str(c))
                        Err(e): print("err-mul")
                    match decimal.div(a, b, 4):
                        Ok(c): print(decimal.to_str(c))
                        Err(e): print("err-div")
                    print(decimal.cmp(a, b))
                    print(decimal.cmp(b, a))
                    print(decimal.cmp(a, a))
                    print(decimal.to_float(b) > 0.74)
                    print(decimal.to_float(b) < 0.76)
                Err(e): print("err-parse-b")
        Err(e): print("err-parse-a")
    let tay: Decimal = { mantissa: 123, scale: 2 }
    print(decimal.to_str(tay))
    print(decimal.to_str(decimal.from_int(-7)))
    match decimal.from_parts(5, 2):
        Ok(x): print(decimal.to_str(x))
        Err(e): print("err-parts")
    match decimal.from_parts(1, 19):
        Ok(x): print("bad")
        Err(e): print("err-scale")
    match decimal.parse("abc"):
        Ok(x): print("bad")
        Err(e): print("err-parse")
    match decimal.parse("1e100"):
        Ok(x): print("bad")
        Err(e): print("err-exp")
    match decimal.div(decimal.from_int(1), decimal.from_int(0), 2):
        Ok(x): print("bad")
        Err(e): print("err-div0")
    match decimal.from_parts(125, 2):
        Ok(r1):
            match decimal.round(r1, 1):
                Ok(x): print(decimal.to_str(x))
                Err(e): print("err-round")
        Err(e): print("err-r1")
    match decimal.from_parts(-125, 2):
        Ok(r2):
            match decimal.round(r2, 1):
                Ok(x): print(decimal.to_str(x))
                Err(e): print("err-round2")
        Err(e): print("err-r2")
    match decimal.from_parts(-15, 1):
        Ok(r3):
            match decimal.abs(r3):
                Ok(x): print(decimal.to_str(x))
                Err(e): print("err-abs")
        Err(e): print("err-r3")
    match decimal.from_parts(15, 1):
        Ok(r4):
            match decimal.neg(r4):
                Ok(x): print(decimal.to_str(x))
                Err(e): print("err-neg")
        Err(e): print("err-r4")
"#;
    let (ci, oi, ei) = chay(&d.0, src, false, "decimal-interp");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, true, "decimal-vm");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi,
        "12.5\n125\n1\nfalse\n13.25\n11.75\n9.375\n16.6667\n1\n-1\n0\ntrue\ntrue\n1.23\n-7\n0.05\nerr-scale\nerr-parse\nerr-exp\nerr-div0\n1.3\n-1.3\n1.5\n-1.5\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st1707_multipart_bytes_parity() {
    let d = super::TamDir::moi("vis-st1707-multipart");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/http
use std/bytes

fn main():
    let raw_a: bytes = b"\x00A"
    let raw_b: bytes = bytes.from_str("Tiếng Việt")
    let a: MultipartPart = { name: "tep", filename: "a.bin", content_type: "application/octet-stream", body: raw_a }
    let b: MultipartPart = { name: "ten", filename: "", content_type: "", body: raw_b }
    match http.multipart_encode([a, b], "BOUND"):
        Ok(body):
            print(bytes.len(body) > 0)
            match http.parse_multipart_bytes("multipart/form-data; boundary=\"BOUND\"", body):
                Ok(parts):
                    print(parts.len())
                    for p in parts:
                        print(p.name + "|" + p.filename + "|" + p.content_type + "|" + bytes.hex(p.body))
                    match bytes.to_str(parts[1].body):
                        Ok(s): print(s)
                        Err(e): print("err-utf8")
                Err(e): print("err-parse")
        Err(e): print("err-encode")
    match http.multipart_encode([], "X"):
        Ok(body):
            match http.parse_multipart_bytes("multipart/form-data; boundary=X", body):
                Ok(parts): print(parts.len())
                Err(e): print("err-empty-parse")
        Err(e): print("err-empty-enc")
    match http.multipart_encode([], "bad boundary "):
        Ok(x): print("bad")
        Err(e): print("err-boundary")
    match http.parse_multipart_bytes("multipart/form-data", bytes.from_str("xx")):
        Ok(x): print("bad")
        Err(e): print("err-ct")
"#;
    let (ci, oi, ei) = chay(&d.0, src, false, "multipart-interp");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, src, true, "multipart-vm");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi,
        "true\n2\ntep|a.bin|application/octet-stream|0041\nten|||5469e1babf6e67205669e1bb8774\nTiếng Việt\n0\nerr-boundary\nerr-ct\n",
        "stdout: {oi:?}"
    );
}
