// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 131 (VD-528)** — parity interp ≡ VM cho `std.bytes` (kiểu `bytes` thật).

use std::path::PathBuf;
use std::process::Command;

#[path = "bytes/st1559.rs"]
mod st1559;
#[path = "bytes/st1562.rs"]
mod st1562;

fn chay(engine: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-bytes");
    let p: PathBuf = d.0.join("bytes.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.len(b"a\x00\xff"))
    print(bytes.hex(b"\x00\x0f\xff"))
    match bytes.to_str(bytes.from_str("a😀")):
        Ok(s): print(s == "a😀")
        Err(e): print("err")
    match bytes.to_str(b"\xff"):
        Ok(s): print("bad")
        Err(e): print("utf8 err")
    print(bytes.hex(bytes.slice(b"abcd", 1, 3)))
    print(bytes.hex(bytes.slice(b"abcd", -2, 99)))
    print(bytes.hex(bytes.slice(b"abcd", 2, 1)) == "")
    print(bytes.hex(bytes.concat(b"ab", b"cd")))
    print(bytes.starts_with(b"abc", b"ab"))
    print(bytes.ends_with(b"abc", b"bc"))
    match bytes.index_of(b"abab", b"ab"):
        Some(i): print(i)
        None: print(-1)
    match bytes.index_of(b"abc", b"zz"):
        Some(i): print(i)
        None: print(-1)
    match bytes.index_of(b"abc", b""):
        Some(i): print(i)
        None: print(-1)
    print(bytes.list(b"\x00\xff") == [0, 255])
    print(bytes.hex(b"") == "")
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
fn bytes_from_hex_parity() {
    let d = super::TamDir::moi("vis-bytes-hex");
    let p: PathBuf = d.0.join("bytes_hex.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    match bytes.from_hex("00ffAB"):
        Ok(b): print(bytes.hex(b))
        Err(e): print("bad")
    match bytes.from_hex(""):
        Ok(b): print(bytes.len(b))
        Err(e): print("bad")
    match bytes.from_hex("0g"):
        Ok(b): print("bad")
        Err(e): print(e.message)
    match bytes.from_hex("abc"):
        Ok(b): print("bad")
        Err(e): print(e.message)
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
    assert_eq!(
        i.1,
        "00ffab\n0\n`bytes.from_hex`: ký tự hex không hợp lệ tại vị trí byte 1\n`bytes.from_hex`: chuỗi hex có độ dài lẻ tại vị trí byte 3\n",
        "stdout không khớp"
    );
}

#[test]
fn bytes_muoi_ham_parity() {
    let i = chay("--interp");
    let v = chay("--vm");
    assert_eq!(i.0, 0, "interp exit; stderr={}", i.2);
    assert_eq!(v.0, 0, "vm exit; stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "3\n000fff\ntrue\nutf8 err\n6263\n6364\ntrue\n61626364\ntrue\ntrue\n0\n-1\n0\ntrue\ntrue\n",
        "stdout không khớp"
    );
}

#[test]
fn st975_apigaps_bytes_list_base64_parity() {
    let d = super::TamDir::moi("vis-st975-api");
    let p: PathBuf = d.0.join("api.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes
use std/list
use std/base64

fn main():
    print(bytes.get(b"abc", 0))
    print(bytes.get(b"abc", 2))
    print(bytes.get(b"abc", 3))
    let bb = b"abc"
    print(bb.get(1))
    print(list.get_or([1, 2], 1, 9))
    print(list.get_or([1, 2], 5, 9))
    print(list.get_or([1, 2], -1, 9))
    let xs = [1, 2]
    print(xs.get_or(0, 7))
    print(base64.encode_bytes(b"\x00\xff"))
    match base64.decode_bytes(base64.encode_bytes(b"\x00\xff")):
        Ok(b): print(bytes.hex(b))
        Err(e): print("err")
    match base64.decode_bytes("!!"):
        Ok(b): print("bad")
        Err(e): print("err")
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "Some(97)\nSome(99)\nNone\nSome(98)\n2\n9\n9\n1\nAP8=\n00ff\nerr\n"
    );
}

/// **ST-984** — `list.get_or` lệch kiểu phần tử/mặc định bị tyck từ chối `VS0412` ở cả hai dạng
/// hàm lẫn sugar method (hành vi đã probe ở st980 §3.2 nhưng chưa có chốt hồi quy trong repo).
#[test]
fn st984_list_get_or_sai_kieu_mac_dinh_vs0412() {
    let cases: [(&str, &str); 2] = [
        (
            "ham",
            "use std/list\nfn main():\n    print(list.get_or([1, 2], 0, \"x\"))\n",
        ),
        (
            "method",
            "use std/list\nfn main():\n    let xs = [1, 2]\n    print(xs.get_or(0, \"x\"))\n",
        ),
    ];
    for (ten, src) in cases {
        let d = super::TamDir::moi(&format!("vis-getor-{ten}"));
        let p: PathBuf = d.0.join("x.vis");
        std::fs::write(
            &p,
            format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
        )
        .expect("ghi tệp");
        for args in [&["check"][..], &["run", "--no-cache"][..]] {
            let o = Command::new(env!("CARGO_BIN_EXE_vis"))
                .args(args)
                .arg(&p)
                .output()
                .expect("chạy vis");
            let so = String::from_utf8_lossy(&o.stdout).to_string();
            let se = String::from_utf8_lossy(&o.stderr).to_string();
            assert_ne!(
                o.status.code().unwrap_or(-1),
                0,
                "{ten} {args:?}: phải đỏ\n{so}{se}"
            );
            assert!(
                so.contains("VS0412") || se.contains("VS0412"),
                "{ten} {args:?}: thiếu VS0412\n{so}{se}"
            );
        }
    }
}

/// **ST-1489 (0.19-1/VD-1062/ADR-050)** — E2E `base64.encode_url_bytes`/`decode_url_bytes`:
/// URL-safe không padding cho `bytes`, khớp `encode_url`/`decode_url` (list[int]), lỗi giữ
/// thông điệp; parity interp ≡ VM.
#[test]
fn st1489_base64_url_bytes_parity() {
    let d = super::TamDir::moi("vis-st1489-b64url");
    let p: PathBuf = d.0.join("b64url.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/base64
use std/bytes

fn main():
    match bytes.from_list([251, 255, 0, 1, 254]):
        Ok(b):
            let s = base64.encode_url_bytes(b)
            print(s)
            match base64.decode_url_bytes(s):
                Ok(r): print(bytes.hex(r))
                Err(e): print("err " + e.message)
            match base64.encode_url([251, 255, 0, 1, 254]):
                Ok(t): print("khop=" + str(s == t))
                Err(e): print("enc-url-err " + e.message)
            match base64.decode_url("-_8") :
                Ok(xs): print("list=" + str(xs.len()))
                Err(e): print("dec-url-err " + e.message)
            match base64.decode_url_bytes("!!"):
                Ok(_): print("bad")
                Err(e): print("err:" + e.message)
            print("empty=" + str(base64.encode_url_bytes(b"").len()))
        Err(e): print("bytes-err " + e.message)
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "-_8AAf4\nfbff0001fe\nkhop=true\nlist=2\nerr:base64: ký tự không hợp lệ `!`\nempty=0\n"
    );
}

/// **ST-1499 (0.22-1/VD-1068/ADR-053)** — E2E `base64.encode_url_str`/`decode_url_str`:
/// URL-safe không padding cho `str`, khớp `encode_url_bytes(bytes.from_str(s))`, lỗi
/// ký tự/padding/UTF-8 ⇒ `Err(Error)`, parity interp ≡ VM.
#[test]
fn st1499_base64_url_str_parity() {
    let d = super::TamDir::moi("vis-st1499-b64url-str");
    let p: PathBuf = d.0.join("b64url-str.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/base64
use std/bytes

fn main():
    let goc = "ViScript URL-safe tiếng Việt 🇻🇳"
    let enc = base64.encode_url_str(goc)
    print(enc)
    match base64.decode_url_str(enc):
        Ok(s): print(str(s == goc))
        Err(e): print("err-dec " + e.message)
    print(str(enc == base64.encode_url_bytes(bytes.from_str(goc))))
    match base64.decode_url_str("!!"):
        Ok(_): print("bad")
        Err(e): print("err-char")
    match base64.decode_url_str("_w"):
        Ok(_): print("bad")
        Err(e): print("err-utf8")
    match base64.decode_url_str("Zg=="):
        Ok(x): print(x)
        Err(e): print("err-pad")
    print(base64.encode_url_str(""))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "VmlTY3JpcHQgVVJMLXNhZmUgdGnhur9uZyBWaeG7h3Qg8J-Hu_Cfh7M\ntrue\ntrue\nerr-char\nerr-utf8\nf\n\n"
    );
}

/// **ST-1502 (0.23-1/VD-1070/ADR-054)** — E2E `bytes.split`/`bytes.replace`:
/// tách/thay nhị phân (0x00/0xFF), phần rỗng, sep/old rỗng, chồng lấn, parity interp ≡ VM.
#[test]
fn st1502_bytes_split_replace_parity() {
    let d = super::TamDir::moi("vis-st1502-bytes-split");
    let p: PathBuf = d.0.join("split.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    let data = b"a\x00,,b\xff,a"
    let parts = bytes.split(data, b",")
    print(str(parts.len()))
    for x in parts:
        print(bytes.hex(x))
    let empty_sep = bytes.split(b"abc", b"")
    print(str(empty_sep.len()))
    for x in empty_sep:
        print(bytes.hex(x))
    print(str(bytes.split(b"", b",").len()))
    print(bytes.hex(bytes.replace(data, b",,", b"XX")))
    print(bytes.hex(bytes.replace(b"aaa", b"aa", b"b")))
    print(bytes.hex(bytes.replace(b"ab", b"z", b"Y")))
    print(bytes.hex(bytes.replace(b"ab", b"", b"-")))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "4\n6100\n\n62ff\n61\n3\n61\n62\n63\n1\n6100585862ff2c61\n6261\n6162\n2d612d622d\n"
    );
}

/// **ST-1505 (0.24-1/VD-1072/ADR-055)** — E2E `bytes.join`/`split_once`/`rsplit_once`:
/// nối list[bytes], tách một lần đầu/cuối (Some/None, sep rỗng, data rỗng), parity interp ≡ VM.
#[test]
fn st1505_bytes_join_split_once_parity() {
    let d = super::TamDir::moi("vis-st1505-bytes-join");
    let p: PathBuf = d.0.join("join.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    let parts = bytes.split(b"a,,b", b",")
    print(bytes.hex(bytes.join(parts, b"-")))
    print(bytes.hex(bytes.join([], b",")))
    print(bytes.hex(bytes.join([b"\x00\xff"], b",")))
    match bytes.split_once(b"a\x00,,b\xff,,c", b",,"):
        Some(p): print(bytes.hex(p[0]) + "|" + bytes.hex(p[1]))
        None: print("none")
    match bytes.split_once(b"abc", b"x"):
        Some(_): print("bad")
        None: print("none")
    match bytes.split_once(b"abc", b""):
        Some(p): print(bytes.hex(p[0]) + "|" + bytes.hex(p[1]))
        None: print("none")
    match bytes.rsplit_once(b"a,,b,,c", b",,"):
        Some(p): print(bytes.hex(p[0]) + "|" + bytes.hex(p[1]))
        None: print("none")
    match bytes.rsplit_once(b"abc", b""):
        Some(p): print(bytes.hex(p[0]) + "|" + bytes.hex(p[1]))
        None: print("none")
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "612d2d62\n\n00ff\n6100|62ff2c2c63\nnone\n|616263\n612c2c62|63\n616263|\n"
    );
}

/// **ST-1508 (0.25-1/VD-1074/ADR-056)** — E2E `bytes.rsplit`/`replace_first`/`replace_last`:
/// tách phải→trái thứ tự ngược (kể cả sep rỗng), thay lần khớp đầu/cuối, old rỗng chèn đầu/nối cuối,
/// parity interp ≡ VM.
#[test]
fn st1508_bytes_rsplit_replace_ends_parity() {
    let d = super::TamDir::moi("vis-st1508-bytes-rsplit");
    let p: PathBuf = d.0.join("rsplit.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    for x in bytes.rsplit(b"a\x00,,b\xff,,c", b",,"):
        print(bytes.hex(x))
    let r = bytes.rsplit(b"abc", b"")
    print(bytes.hex(r[0]) + "|" + bytes.hex(r[1]))
    print(bytes.hex(bytes.replace_first(b"banana", b"na", b"X")))
    print(bytes.hex(bytes.replace_last(b"banana", b"na", b"X")))
    print(bytes.hex(bytes.replace_first(b"ab", b"", b"-")))
    print(bytes.hex(bytes.replace_last(b"ab", b"", b"-")))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "63\n62ff\n6100\n|63\n6261586e61\n62616e6158\n2d6162\n61622d\n"
    );
}

/// **ST-1511 (0.26-1/VD-1076/ADR-057)** — E2E `bytes.trim`/`trim_start`/`trim_end`: cắt đầu/cuối theo tập byte
/// (kể cả 0x00/0xFF), cutset rỗng giữ nguyên, mọi byte thuộc tập ⇒ rỗng, parity interp ≡ VM.
#[test]
fn st1511_bytes_trim_parity() {
    let d = super::TamDir::moi("vis-st1511-bytes-trim");
    let p: PathBuf = d.0.join("trim.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    let cut = b"\x20\x09\x0d\x0a\x00\xff"
    print(bytes.hex(bytes.trim(b"\x20\x09\x00ab\xff\x0d\x0a ", cut)))
    print(bytes.hex(bytes.trim_start(b"\x20\x09\x00ab\xff\x0d\x0a ", cut)))
    print(bytes.hex(bytes.trim_end(b"\x20\x09\x00ab\xff\x0d\x0a ", cut)))
    print(bytes.hex(bytes.trim(b"abc", b"")))
    print(bytes.hex(bytes.trim(b"\xff\x00", b"\xff\x00")))
    print(bytes.hex(bytes.trim_start(b"xbanana", b"na")))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "6162\n6162ff0d0a20\n2009006162\n616263\n\n7862616e616e61\n"
    );
}

/// **ST-1514 (0.27-1/VD-1078/ADR-058)** — E2E `bytes.last_index_of`/`contains`/`count`: tìm cuối (offset byte), dãy con,
/// đếm không chồng (needle rỗng theo nghĩa Rust), nhị phân thật, parity interp ≡ VM.
#[test]
fn st1514_bytes_search_parity() {
    let d = super::TamDir::moi("vis-st1514-bytes-search");
    let p: PathBuf = d.0.join("search.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    match bytes.last_index_of(b"banana", b"na"):
        Some(i): print(i)
        None: print(-1)
    match bytes.last_index_of(b"aaaa", b"aa"):
        Some(i): print(i)
        None: print(-1)
    match bytes.last_index_of(b"\x00\xffab\xff", b"\xff"):
        Some(i): print(i)
        None: print(-1)
    match bytes.last_index_of(b"abc", b""):
        Some(i): print(i)
        None: print(-1)
    match bytes.last_index_of(b"abc", b"z"):
        Some(i): print(i)
        None: print(-1)
    print(bytes.contains(b"banana", b"nan"))
    print(bytes.contains(b"abc", b""))
    print(bytes.contains(b"abc", b"z"))
    print(bytes.count(b"aaaa", b"aa"))
    print(bytes.count(b"aaa", b"aa"))
    print(bytes.count(b"\x00\xff\x00\xff\x00", b"\x00\xff"))
    print(bytes.count(b"abc", b""))
    print(bytes.count(b"", b""))
    print(bytes.count(b"banana", b"x"))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(i.1, "4\n2\n4\n3\n-1\ntrue\ntrue\nfalse\n2\n1\n2\n4\n1\n0\n");
}

/// **ST-1517 (0.28-1/VD-1080/ADR-059)** — E2E `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches`: cắt lặp mẫu
/// dãy byte ở đầu/cuối, pattern rỗng giữ nguyên, chồng lấn không cắt chéo, nhị phân thật, parity interp ≡ VM.
#[test]
fn st1517_bytes_trim_matches_parity() {
    let d = super::TamDir::moi("vis-st1517-bytes-trim-matches");
    let p: PathBuf = d.0.join("trim_matches.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.hex(bytes.trim_matches(b"ababhelloabab", b"ab")))
    print(bytes.hex(bytes.trim_start_matches(b"ababx", b"ab")))
    print(bytes.hex(bytes.trim_end_matches(b"xabab", b"ab")))
    print(bytes.hex(bytes.trim_matches(b"aaa", b"aa")))
    print(bytes.hex(bytes.trim_matches(b"ababa", b"aba")))
    print(bytes.hex(bytes.trim_matches(b"\x00\xff\x00\xffz\x00\xff", b"\x00\xff")))
    print(bytes.hex(bytes.trim_matches(b"abc", b"")))
    print(bytes.hex(bytes.trim_start_matches(b"abc", b"abcd")))
    print(bytes.hex(bytes.trim_matches(b"abab", b"ab")))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(i.1, "68656c6c6f\n78\n78\n61\n6261\n7a\n616263\n616263\n\n");
}

/// **ST-1520 (0.29-1/VD-1082/ADR-060)** — E2E `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`:
/// khoảng trắng ASCII đúng tập Rust (space/0x09/0x0A/0x0C/0x0D), không cắt 0x0B/0x00/0x85/0xA0/0xFF, parity interp ≡ VM.
#[test]
fn st1520_bytes_trim_ascii_parity() {
    let d = super::TamDir::moi("vis-st1520-bytes-trim-ascii");
    let p: PathBuf = d.0.join("trim_ascii.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.hex(bytes.trim_ascii(b" \x09\x0a\x0c\x0dab\xff \x09\x0a\x0c\x0d")))
    print(bytes.hex(bytes.trim_ascii_start(b" \x09\x0a\x0c\x0dab\xff \x09\x0a\x0c\x0d")))
    print(bytes.hex(bytes.trim_ascii_end(b" \x09\x0a\x0c\x0dab\xff \x09\x0a\x0c\x0d")))
    print(bytes.hex(bytes.trim_ascii(b" \x09\x0a\x0c\x0d")))
    print(bytes.hex(bytes.trim_ascii(b" \x0bab\x00\x0b ")))
    print(bytes.hex(bytes.trim_ascii(b"\x85\xa0x\x85\xa0")))
    print(bytes.hex(bytes.trim_ascii(b"")))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "6162ff\n6162ff20090a0c0d\n20090a0c0d6162ff\n\n0b6162000b\n85a07885a0\n\n"
    );
}

/// **ST-1523 (0.30-1/VD-1084/ADR-061)** — E2E `bytes.splitn`/`bytes.replace_n`:
/// tách tối đa `n` phần (phần cuối giữ nguyên), `sep` rỗng theo bảng Rust `str::splitn` trên byte,
/// thay tối đa `n` lần khớp không chồng, `old` rỗng theo bảng Rust `replacen`, nhị phân thật, parity interp ≡ VM.
#[test]
fn st1523_bytes_splitn_replace_n_parity() {
    let d = super::TamDir::moi("vis-st1523-bytes-splitn");
    let p: PathBuf = d.0.join("splitn.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn in_hex(parts: list[bytes]):
    var out = ""
    var i = 0
    for x in parts:
        if i > 0:
            out = out + "|"
        out = out + bytes.hex(x)
        i = i + 1
    print(out)

fn main():
    in_hex(bytes.splitn(b"a,b,c", b",", 2))
    in_hex(bytes.splitn(b"a,b,c", b",", 1))
    in_hex(bytes.splitn(b"a,b,c", b",", 4))
    in_hex(bytes.splitn(b"a,b,c", b",", 0))
    in_hex(bytes.splitn(b"a,b,", b",", 3))
    in_hex(bytes.splitn(b"a::b::c", b"::", 2))
    in_hex(bytes.splitn(b"abc", b"", 2))
    in_hex(bytes.splitn(b"abc", b"", 3))
    in_hex(bytes.splitn(b"abc", b"", 1))
    in_hex(bytes.splitn(b"", b"", 2))
    in_hex(bytes.splitn(b"\x00\xff\x00", b"\x00", 3))
    print(bytes.hex(bytes.replace_n(b"aaaa", b"a", b"b", 0)))
    print(bytes.hex(bytes.replace_n(b"aaaa", b"a", b"b", 2)))
    print(bytes.hex(bytes.replace_n(b"banana", b"na", b"X", 1)))
    print(bytes.hex(bytes.replace_n(b"aaaa", b"aa", b"b", 2)))
    print(bytes.hex(bytes.replace_n(b"abc", b"", b"-", 1)))
    print(bytes.hex(bytes.replace_n(b"abc", b"", b"-", 2)))
    print(bytes.hex(bytes.replace_n(b"abc", b"", b"-", 9)))
    print(bytes.hex(bytes.replace_n(b"\x00\xff\x00\xff", b"\x00\xff", b"\xfe", 2)))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "61|622c63\n612c622c63\n61|62|63\n\n61|62|\n61|623a3a63\n|616263\n|61|6263\n616263\n|\n|ff|\n61616161\n62626161\n6261586e61\n6262\n2d616263\n2d612d6263\n2d612d622d632d\nfefe\n"
    );
}

/// **ST-1523** — `n < 0` là trap `VS0501` nêu `bytes.splitn`/`bytes.replace_n`, exit 101 ở cả hai engine.
#[test]
fn st1523_bytes_splitn_replace_n_trap() {
    let d = super::TamDir::moi("vis-st1523-bytes-splitn-trap");
    for (ten, src, needle) in [
        (
            "splitn.vis",
            "use std/bytes\nfn main():\n    print(bytes.splitn(b\"a,b\", b\",\", -1).len())\n",
            "bytes.splitn",
        ),
        (
            "replace_n.vis",
            "use std/bytes\nfn main():\n    print(bytes.hex(bytes.replace_n(b\"a\", b\"a\", b\"b\", -1)))\n",
            "bytes.replace_n",
        ),
    ] {
        let p: PathBuf = d.0.join(ten);
        std::fs::write(&p, src).expect("ghi tệp");
        for engine in ["--interp", "--vm"] {
            let o = Command::new(env!("CARGO_BIN_EXE_vis"))
                .arg("run")
                .arg("--no-cache")
                .args(if engine == "--vm" { None } else { Some(engine) })
                .arg(&p)
                .output()
                .expect("chạy vis");
            assert_eq!(o.status.code(), Some(101), "{ten} {engine}");
            let err = String::from_utf8_lossy(&o.stderr);
            assert!(err.contains("VS0501"), "{ten} {engine}: {err}");
            assert!(err.contains(needle), "{ten} {engine}: {err}");
        }
    }
}

/// **ST-1526 (0.31-1/VD-1086/ADR-062)** — E2E `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`:
/// chỉ tác động chữ cái ASCII A-Z/a-z, giữ nguyên 0x00/0x7F/0x80..=0xFF và ký tự không phải chữ cái, parity interp ≡ VM.
#[test]
fn st1526_bytes_ascii_case_parity() {
    let d = super::TamDir::moi("vis-st1526-bytes-ascii-case");
    let p: PathBuf = d.0.join("ascii_case.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.hex(bytes.to_ascii_lowercase(b"AbC\x00\x7f\x80\xffZz@[")))
    print(bytes.hex(bytes.to_ascii_uppercase(b"AbC\x00\x7f\x80\xffzZ`{")))
    print(bytes.eq_ignore_ascii_case(b"AbC", b"aBc"))
    print(bytes.eq_ignore_ascii_case(b"abc", b"abd"))
    print(bytes.eq_ignore_ascii_case(b"\x00\xff", b"\x00\xfe"))
    print(bytes.eq_ignore_ascii_case(b"", b""))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "616263007f80ff7a7a405b\n414243007f80ff5a5a607b\ntrue\nfalse\nfalse\ntrue\n"
    );
}

/// **ST-1529 (0.32-1/VD-1088/ADR-063)** — E2E `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`:
/// so khớp đầu/cuối không phân biệt hoa-thường ASCII, byte khác giữ nguyên, rỗng ⇒ `true`, parity interp ≡ VM.
#[test]
fn st1529_bytes_ignore_case_ends_parity() {
    let d = super::TamDir::moi("vis-st1529-bytes-ignore-case-ends");
    let p: PathBuf = d.0.join("ignore_case_ends.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.starts_with_ignore_ascii_case(b"Content-Type", b"content-type"))
    print(bytes.starts_with_ignore_ascii_case(b"Content-Type", b"contents"))
    print(bytes.starts_with_ignore_ascii_case(b"abc", b""))
    print(bytes.ends_with_ignore_ascii_case(b"text/plain; charset=UTF-8", b"charset=utf-8"))
    print(bytes.ends_with_ignore_ascii_case(b"text/plain", b"plains"))
    print(bytes.ends_with_ignore_ascii_case(b"abc", b""))
    print(bytes.starts_with_ignore_ascii_case(b"\x00\xffAb", b"\x00\xffaB"))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(i.1, "true\nfalse\ntrue\ntrue\nfalse\ntrue\ntrue\n");
}

/// **ST-1532 (0.33-1/VD-1090/ADR-064)** — E2E `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`:
/// vị trí đầu tiên/dãy con không phân biệt hoa-thường ASCII, rỗng/dài hơn/nhị phân, parity interp ≡ VM.
#[test]
fn st1532_bytes_find_contains_ignore_case_parity() {
    let d = super::TamDir::moi("vis-st1532-bytes-find-ignore-case");
    let p: PathBuf = d.0.join("find_ignore_case.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    match bytes.find_ignore_ascii_case(b"Content-Type: text/plain", b"content-type"):
        Some(i): print(str(i))
        None: print("none")
    match bytes.find_ignore_ascii_case(b"abcXYZdef", b"xyz"):
        Some(i): print(str(i))
        None: print("none")
    match bytes.find_ignore_ascii_case(b"abc", b"z"):
        Some(_): print("bad")
        None: print("none")
    print(bytes.contains_ignore_ascii_case(b"Hello World", b"WORLD"))
    print(bytes.contains_ignore_ascii_case(b"Hello", b"xyz"))
    print(bytes.contains_ignore_ascii_case(b"abc", b""))
    print(bytes.contains_ignore_ascii_case(b"\x00\xffab", b"\xffAB"))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(i.1, "0\n3\nnone\ntrue\nfalse\ntrue\ntrue\n");
}

/// **ST-1535 (0.34-1/VD-1092/ADR-065)** — E2E `bytes.count_ignore_ascii_case`:
/// đếm không chồng trái→phải theo ASCII ignore-case, rỗng/dài hơn/nhị phân, parity interp ≡ VM.
#[test]
fn st1535_bytes_count_ignore_case_parity() {
    let d = super::TamDir::moi("vis-st1535-bytes-count-ignore-case");
    let p: PathBuf = d.0.join("count_ignore_case.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.count_ignore_ascii_case(b"Banana", b"an"))
    print(bytes.count_ignore_ascii_case(b"aaaa", b"AA"))
    print(bytes.count_ignore_ascii_case(b"aaa", b"aa"))
    print(bytes.count_ignore_ascii_case(b"abc", b""))
    print(bytes.count_ignore_ascii_case(b"", b""))
    print(bytes.count_ignore_ascii_case(b"abc", b"abcd"))
    print(bytes.count_ignore_ascii_case(b"abc", b"z"))
    print(bytes.count_ignore_ascii_case(b"\x00\xffAb\x00\xffaB", b"\xffAB"))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(i.1, "2\n2\n1\n4\n1\n0\n0\n2\n");
}

/// **ST-1538 (0.35-1/VD-1094/ADR-066)** — E2E `bytes.rsplitn`:
/// tách phải→trái tối đa `n` phần, trả thứ tự phải→trái (bảng Rust `str::rsplitn` trên byte),
/// `sep` rỗng, nhị phân thật, parity interp ≡ VM.
#[test]
fn st1538_bytes_rsplitn_parity() {
    let d = super::TamDir::moi("vis-st1538-bytes-rsplitn");
    let p: PathBuf = d.0.join("rsplitn.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn in_hex(parts: list[bytes]):
    var out = ""
    var i = 0
    for x in parts:
        if i > 0:
            out = out + "|"
        out = out + bytes.hex(x)
        i = i + 1
    print(out)

fn main():
    in_hex(bytes.rsplitn(b"a--b--", b"--", 1))
    in_hex(bytes.rsplitn(b"a--b--", b"--", 2))
    in_hex(bytes.rsplitn(b"a--b--", b"--", 3))
    in_hex(bytes.rsplitn(b"a--b--", b"--", 4))
    in_hex(bytes.rsplitn(b"a--b--", b"--", 0))
    in_hex(bytes.rsplitn(b"a::b::c", b"::", 2))
    in_hex(bytes.rsplitn(b"abc", b",", 2))
    in_hex(bytes.rsplitn(b"abc", b"", 1))
    in_hex(bytes.rsplitn(b"abc", b"", 2))
    in_hex(bytes.rsplitn(b"abc", b"", 3))
    in_hex(bytes.rsplitn(b"abc", b"", 4))
    in_hex(bytes.rsplitn(b"abc", b"", 5))
    in_hex(bytes.rsplitn(b"", b"", 2))
    in_hex(bytes.rsplitn(b"\x00\xff\x00", b"\x00", 3))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "612d2d622d2d\n|612d2d62\n|62|61\n|62|61\n\n63|613a3a62\n616263\n616263\n|616263\n|63|6162\n|63|62|61\n|63|62|61|\n|\n|ff|\n"
    );
}

/// **ST-1541 (0.36-1/VD-1096/ADR-067)** — E2E `bytes.split_inclusive`:
/// tách trái→phải theo khớp không chồng, giữ `sep` cuối mỗi phần (trừ phần cuối), `sep` rỗng
/// theo bảng Rust `str::split_inclusive`, nhị phân thật, parity interp ≡ VM.
#[test]
fn st1541_bytes_split_inclusive_parity() {
    let d = super::TamDir::moi("vis-st1541-bytes-split-inclusive");
    let p: PathBuf = d.0.join("split_inclusive.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn in_hex(parts: list[bytes]):
    var out = ""
    var i = 0
    for x in parts:
        if i > 0:
            out = out + "|"
        out = out + bytes.hex(x)
        i = i + 1
    print(out)

fn main():
    in_hex(bytes.split_inclusive(b"a,b,c", b","))
    in_hex(bytes.split_inclusive(b"a,b,", b","))
    in_hex(bytes.split_inclusive(b",", b","))
    in_hex(bytes.split_inclusive(b"a--b--", b"--"))
    in_hex(bytes.split_inclusive(b"abc", b","))
    in_hex(bytes.split_inclusive(b"", b","))
    in_hex(bytes.split_inclusive(b"abc", b""))
    in_hex(bytes.split_inclusive(b"", b""))
    in_hex(bytes.split_inclusive(b"abc", b"abcd"))
    in_hex(bytes.split_inclusive(b"\x00\xff\x00", b"\xff"))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "612c|622c|63\n612c|622c\n2c\n612d2d|622d2d\n616263\n\n|61|62|63\n\n616263\n00ff|00\n"
    );
}

/// **ST-1544 (0.37-1/VD-1098/ADR-068)** — E2E `bytes.split_terminator`:
/// tách trái→phải theo khớp không chồng, bỏ phần rỗng cuối khi kết thúc bằng `sep`,
/// `sep` rỗng theo bảng Rust `str::split_terminator`, nhị phân thật, parity interp ≡ VM.
#[test]
fn st1544_bytes_split_terminator_parity() {
    let d = super::TamDir::moi("vis-st1544-bytes-split-terminator");
    let p: PathBuf = d.0.join("split_terminator.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn in_hex(parts: list[bytes]):
    var out = ""
    var i = 0
    for x in parts:
        if i > 0:
            out = out + "|"
        out = out + bytes.hex(x)
        i = i + 1
    print(out)

fn main():
    in_hex(bytes.split_terminator(b"a,b,c", b","))
    in_hex(bytes.split_terminator(b"a,b,", b","))
    in_hex(bytes.split_terminator(b",", b","))
    in_hex(bytes.split_terminator(b",,", b","))
    in_hex(bytes.split_terminator(b"a--b--", b"--"))
    in_hex(bytes.split_terminator(b"abc", b","))
    in_hex(bytes.split_terminator(b"", b","))
    in_hex(bytes.split_terminator(b"abc", b""))
    in_hex(bytes.split_terminator(b"", b""))
    in_hex(bytes.split_terminator(b"\x00\xff\x00", b"\xff"))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "61|62|63\n61|62\n\n|\n61|62\n616263\n\n|61|62|63\n\n00|00\n"
    );
}

/// **ST-1547 (0.38-1/VD-1100/ADR-069)** — E2E `bytes.is_ascii*` 5 vị từ:
/// `is_ascii` rỗng ⇒ true, bốn vị từ nhóm rỗng ⇒ false; bảng Rust `u8::is_ascii*`,
/// whitespace không gồm VT 0x0B; nhị phân thật kể cả 0x80/0xFF; parity interp ≡ VM.
#[test]
fn st1547_bytes_is_ascii_parity() {
    let d = super::TamDir::moi("vis-st1547-bytes-is-ascii");
    let p: PathBuf = d.0.join("is_ascii.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.is_ascii(b""))
    print(bytes.is_ascii(b"abc"))
    print(bytes.is_ascii(b"abc\x80"))
    print(bytes.is_ascii_digit(b"123"))
    print(bytes.is_ascii_digit(b""))
    print(bytes.is_ascii_digit(b"12a"))
    print(bytes.is_ascii_alphabetic(b"aZ"))
    print(bytes.is_ascii_alphanumeric(b"aZ0"))
    print(bytes.is_ascii_whitespace(b" \x09\x0a\x0d\x0c"))
    print(bytes.is_ascii_whitespace(b"\x0b"))
    print(bytes.is_ascii_alphanumeric(b"aZ0\xff"))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "true\ntrue\nfalse\ntrue\nfalse\nfalse\ntrue\ntrue\ntrue\nfalse\nfalse\n"
    );
}

/// **ST-1550 (0.39-1/VD-1102/ADR-070)** — E2E `bytes.is_ascii_*` lớp phân loại 6 vị từ:
/// bảng Rust `u8::is_ascii_*` trên toàn bộ 256 byte, rỗng ⇒ false, biên 0x20/0x21/0x7E/0x7F/0x80;
/// parity interp ≡ VM.
#[test]
fn st1550_bytes_is_ascii_class_parity() {
    let d = super::TamDir::moi("vis-st1550-bytes-is-ascii-class");
    let p: PathBuf = d.0.join("is_ascii_class.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.is_ascii_hexdigit(b"0aF"))
    print(bytes.is_ascii_hexdigit(b""))
    print(bytes.is_ascii_lowercase(b"abc"))
    print(bytes.is_ascii_uppercase(b"ABC"))
    print(bytes.is_ascii_control(b"\x00\x1f\x7f"))
    print(bytes.is_ascii_control(b"\x20"))
    print(bytes.is_ascii_graphic(b"!~"))
    print(bytes.is_ascii_graphic(b" "))
    print(bytes.is_ascii_punctuation(b"!@#"))
    print(bytes.is_ascii_punctuation(b"a"))
    print(bytes.is_ascii_hexdigit(b"0aF\x80"))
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "true\nfalse\ntrue\ntrue\ntrue\nfalse\ntrue\nfalse\ntrue\nfalse\nfalse\n"
    );
}

/// **ST-1553 (0.40-1/VD-1104/ADR-071)** — E2E `bytes.is_empty`/`repeat`/`reverse`:
/// rỗng ⇔ true; repeat 0/nhiều/rỗng với n lớn; reverse rỗng/thường/nhị phân; parity interp ≡ VM;
/// repeat với n âm trap `VS0501` nêu tên hàm ở cả hai engine.
#[test]
fn st1553_bytes_is_empty_repeat_reverse_parity() {
    let d = super::TamDir::moi("vis-st1553-bytes-ops");
    let p: PathBuf = d.0.join("ops.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.is_empty(b""))
    print(bytes.is_empty(b"a"))
    print(bytes.hex(bytes.repeat(b"ab", 0)))
    print(bytes.hex(bytes.repeat(b"ab", 3)))
    print(bytes.hex(bytes.repeat(b"", 999999999999)))
    print(bytes.hex(bytes.reverse(b"")))
    print(bytes.hex(bytes.reverse(b"abc")))
    print(bytes.hex(bytes.reverse(b"\x00\x80\xff")))
"#,
    )
    .expect("ghi tệp");
    let chay = |engine: &str, p: &PathBuf| {
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("run")
            .arg("--no-cache")
            .args(if engine == "--vm" { None } else { Some(engine) })
            .arg(p)
            .output()
            .expect("chạy vis");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let i = chay("--interp", &p);
    let v = chay("--vm", &p);
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(i.1, "true\nfalse\n\n616261626162\n\n\n636261\nff8000\n");
    let pt: PathBuf = d.0.join("repeat_trap.vis");
    std::fs::write(
        &pt,
        "use std/bytes\nfn main():\n    print(bytes.repeat(b\"a\", -1).len())\n",
    )
    .expect("ghi tệp");
    for engine in ["--interp", "--vm"] {
        let o = chay(engine, &pt);
        assert_eq!(o.0, 101, "{engine}");
        assert!(o.2.contains("VS0501"), "{engine}: {}", o.2);
        assert!(o.2.contains("bytes.repeat"), "{engine}: {}", o.2);
    }
}

/// **ST-1556 (0.41-1/VD-1106/ADR-072)** — E2E `bytes.remove_prefix`/`remove_suffix`/
/// `strip_prefix`/`strip_suffix`: khớp/không khớp/rỗng/data rỗng/nhị phân; parity interp ≡ VM.
#[test]
fn st1556_bytes_affix_parity() {
    let d = super::TamDir::moi("vis-st1556-bytes-affix");
    let p: PathBuf = d.0.join("affix.vis");
    std::fs::write(
        &p,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/bytes

fn main():
    print(bytes.hex(bytes.remove_prefix(b"abcdef", b"ab")))
    print(bytes.hex(bytes.remove_prefix(b"abcdef", b"zz")))
    print(bytes.hex(bytes.remove_prefix(b"abcdef", b"")))
    print(bytes.hex(bytes.remove_suffix(b"abcdef", b"ef")))
    print(bytes.hex(bytes.remove_suffix(b"abcdef", b"zz")))
    match bytes.strip_prefix(b"abcdef", b"ab"):
        Some(x): print(bytes.hex(x))
        None: print("none")
    match bytes.strip_prefix(b"abcdef", b"zz"):
        Some(x): print(bytes.hex(x))
        None: print("none")
    match bytes.strip_suffix(b"abcdef", b"ef"):
        Some(x): print(bytes.hex(x))
        None: print("none")
    match bytes.strip_suffix(b"abcdef", b""):
        Some(x): print(bytes.hex(x))
        None: print("none")
    match bytes.strip_prefix(b"", b""):
        Some(x): print(bytes.hex(x))
        None: print("none")
    match bytes.strip_suffix(b"\x00\xff", b"\xff"):
        Some(x): print(bytes.hex(x))
        None: print("none")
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
    assert_eq!(i.0, 0, "interp stderr={}", i.2);
    assert_eq!(v.0, 0, "vm stderr={}", v.2);
    assert_eq!(i.1, v.1, "interp ≠ VM");
    assert_eq!(
        i.1,
        "63646566\n616263646566\n616263646566\n61626364\n616263646566\n63646566\nnone\n61626364\n616263646566\n\n00\n"
    );
}

/// **ST-1538** — `n < 0` là trap `VS0501` nêu `bytes.rsplitn`, exit 101 ở cả hai engine.
#[test]
fn st1538_bytes_rsplitn_trap() {
    let d = super::TamDir::moi("vis-st1538-bytes-rsplitn-trap");
    let p: PathBuf = d.0.join("rsplitn_trap.vis");
    std::fs::write(
        &p,
        "use std/bytes\nfn main():\n    print(bytes.rsplitn(b\"a,b\", b\",\", -1).len())\n",
    )
    .expect("ghi tệp");
    for engine in ["--interp", "--vm"] {
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("run")
            .arg("--no-cache")
            .args(if engine == "--vm" { None } else { Some(engine) })
            .arg(&p)
            .output()
            .expect("chạy vis");
        assert_eq!(o.status.code(), Some(101), "{engine}");
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(err.contains("VS0501"), "{engine}: {err}");
        assert!(err.contains("bytes.rsplitn"), "{engine}: {err}");
    }
}
