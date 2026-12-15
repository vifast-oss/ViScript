// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-874 (VD-898)** — streaming O(1) RAM: `fs.read_lines_stream`, `csv.stream`,
//! `json.decode_lines_stream` — parity interp ≡ VM, lazy `take`, lỗi giữa luồng.

use std::path::Path;
use std::process::Command;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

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
fn st874_read_lines_stream_parity_va_luoi() {
    let d = super::TamDir::moi("vis-st874-lines");
    let dir = esc(d.0.to_str().expect("UTF-8"));
    std::fs::write(d.0.join("lines.txt"), "a\r\n\r\nb\nc").expect("ghi lines");
    std::fs::write(d.0.join("empty.txt"), "").expect("ghi rỗng");
    let mut big = String::new();
    for i in 0..20000 {
        big.push_str(&format!("dong-{i}\n"));
    }
    std::fs::write(d.0.join("big.txt"), big).expect("ghi big");
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/fs

fn main():
    match fs.read_lines_stream("{dir}/lines.txt"):
        Ok(s):
            let xs = s.collect()
            print(xs.len())
            for x in xs: print("[" + x + "]")
        Err(e): print("err1")
    match fs.read_lines_stream("{dir}/empty.txt"):
        Ok(s):
            print(s.collect().len())
        Err(e): print("err2")
    match fs.read_lines_stream("{dir}/missing.txt"):
        Ok(_): print("bad")
        Err(e): print("missing")
    match fs.read_lines_stream("{dir}/big.txt"):
        Ok(s):
            print(s.take(3).collect())
        Err(e): print("err3")
    match fs.read_lines_stream("{dir}/big.txt"):
        Ok(s):
            print(s.count())
        Err(e): print("err4")
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src, "--interp", "lines");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, &src, "--vm", "lines");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi, "4\n[a]\n[]\n[b]\n[c]\n0\nmissing\n[dong-0, dong-1, dong-2]\n20000\n",
        "stdout: {oi:?}"
    );
}

/// **ST-888** — trần dòng 8 MiB cho `fs.read_lines_stream`: dòng đúng trần (kể cả `\n`) chạy,
/// vượt trần trap `VS0501` ở cả hai engine (parity stderr).
#[test]
fn st888_tran_dong_8mib_va_parity_trap() {
    const MAX_DONG: usize = 8 * 1024 * 1024;
    let d = super::TamDir::moi("vis-st888-lines-cap");
    let dir = esc(d.0.to_str().expect("UTF-8"));
    let mut vua = vec![b'a'; MAX_DONG - 1];
    vua.push(b'\n');
    std::fs::write(d.0.join("vua.txt"), vua).expect("ghi vua");
    let qua = vec![b'b'; MAX_DONG + 5];
    std::fs::write(d.0.join("qua.txt"), qua).expect("ghi qua");
    let src_ok = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/fs

fn main():
    match fs.read_lines_stream("{dir}/vua.txt"):
        Ok(s): print(s.take(1).collect().len())
        Err(e): print("open-err")
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src_ok, "--interp", "cap-ok-i");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, &src_ok, "--vm", "cap-ok-v");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(oi, "1\n");

    let src_bad = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/fs

fn main():
    match fs.read_lines_stream("{dir}/qua.txt"):
        Ok(s): print(s.collect().len())
        Err(e): print("open-err")
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src_bad, "--interp", "cap-bad-i");
    assert_eq!(oi, "", "stdout interp phải rỗng: {oi:?}");
    assert_ne!(ci, 0, "phải trap: {ei}");
    assert!(
        ei.contains("VS0501") && ei.contains("vượt trần"),
        "stderr interp: {ei}"
    );
    let (cv, ov, ev) = chay(&d.0, &src_bad, "--vm", "cap-bad-v");
    assert_eq!(ov, "", "stdout vm phải rỗng: {ov:?}");
    assert_ne!(cv, 0, "phải trap: {ev}");
    assert!(
        ev.contains("VS0501") && ev.contains("vượt trần"),
        "stderr vm: {ev}"
    );
}

#[test]
fn st874_csv_stream_parity() {
    let d = super::TamDir::moi("vis-st874-csv");
    let dir = esc(d.0.to_str().expect("UTF-8"));
    std::fs::write(
        d.0.join("data.csv"),
        "ten,ghi_chu\r\nMinh,\"xin chao, ban\"\r\nLan,\"dong 1\ndong 2\"\r\nAn,\"a \"\"b\"\" c\"\r\n",
    )
    .expect("ghi csv");
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/csv

fn main():
    match csv.stream("{dir}/data.csv"):
        Ok(s):
            let rows = s.collect()
            print(rows.len())
            for r in rows:
                print(r.len())
                for c in r: print("[" + c + "]")
        Err(e): print("err")
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src, "--interp", "csvs");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, &src, "--vm", "csvs");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi,
        "4\n2\n[ten]\n[ghi_chu]\n2\n[Minh]\n[xin chao, ban]\n2\n[Lan]\n[dong 1\ndong 2]\n2\n[An]\n[a \"b\" c]\n",
        "stdout: {oi:?}"
    );
}

#[test]
fn st874_json_decode_lines_stream_parity_va_loi() {
    let d = super::TamDir::moi("vis-st874-jsonl");
    let dir = esc(d.0.to_str().expect("UTF-8"));
    std::fs::write(
        d.0.join("data.ndjson"),
        "{\"n\":1}\n\n   \n{\"n\":\"hai\"}\n{\"n\":true}\n",
    )
    .expect("ghi ndjson");
    std::fs::write(d.0.join("bad.ndjson"), "{\"n\":1}\nkhong-json\n").expect("ghi bad");
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/json

fn main():
    match json.decode_lines_stream("{dir}/data.ndjson"):
        Ok(s):
            let xs = s.collect()
            print(xs.len())
            for v in xs:
                match json.encode(v):
                    Ok(t): print(t)
                    Err(e): print("enc-err")
        Err(e): print("err")
    match json.decode_lines_stream("{dir}/bad.ndjson"):
        Ok(s):
            print(s.take(1).collect().len())
        Err(e): print("err2")
"#
    );
    let (ci, oi, ei) = chay(&d.0, &src, "--interp", "jsonl");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d.0, &src, "--vm", "jsonl");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi, "3\n{\"n\":1}\n{\"n\":\"hai\"}\n{\"n\":true}\n1\n",
        "stdout: {oi:?}"
    );

    let bad = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/json
fn main():
    match json.decode_lines_stream("{dir}/bad.ndjson"):
        Ok(s):
            for v in s: print("x")
        Err(e): print("err")
"#
    );
    let (cb, _ob, eb) = chay(&d.0, &bad, "--vm", "bad");
    assert_ne!(cb, 0, "phải trap lỗi giữa luồng");
    assert!(eb.contains("dòng 2"), "stderr thiếu số dòng: {eb}");
}

#[test]
fn st874_read_lines_stream_giu_cap_va_chan_symlink() {
    let d = super::TamDir::moi("vis-st874-cap");
    let dir = esc(d.0.to_str().expect("UTF-8"));
    let ngoai =
        d.0.parent()
            .expect("cha")
            .join(format!("vis-st874-ngoai-{}.txt", std::process::id()));
    std::fs::write(&ngoai, "bi-mat\n").expect("ghi ngoai");
    #[cfg(unix)]
    {
        let link = d.0.join("link.txt");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&ngoai, &link).expect("symlink");
    }
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/fs
fn main(r: cap[Dir] @ p"{dir}"):
    match fs.read_lines_stream("{dir}/link.txt"):
        Ok(s): print(s.collect())
        Err(e): print("err")
"#
    );
    let (c, _o, e) = chay(&d.0, &src, "--vm", "cap");
    let _ = std::fs::remove_file(&ngoai);
    #[cfg(unix)]
    {
        assert_ne!(c, 0, "phải chặn symlink bằng VS0604");
        assert!(e.contains("VS0604"), "stderr: {e}");
    }
    #[cfg(not(unix))]
    let _ = (c, e);
}
