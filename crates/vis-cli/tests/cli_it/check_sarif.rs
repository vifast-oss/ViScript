// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1378 (0.13-6d)** — `vis check --format sarif` / `--format json|text`: SARIF 2.1.0 một
//! dòng JSON, exit như TAP/`--json`, hỗ trợ `--stdin`, từ chối cờ xung đột bằng exit 2.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn ps(p: &Path) -> String {
    let s = p.display().to_string();
    #[cfg(windows)]
    {
        s.replace('\\', "/")
    }
    #[cfg(not(windows))]
    {
        s
    }
}

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-sarif-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn ghi(d: &Path, ten: &str, src: &str) -> PathBuf {
    let p = d.join(ten);
    std::fs::write(&p, src).expect("ghi");
    p
}

fn vis(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn vis_stdin(args: &[&str], input: &str) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("chạy vis");
    c.stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let o = c.wait_with_output().expect("đợi vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// (1) Tệp sạch ⇒ SARIF 2.1.0 một dòng, `rules`/`results` rỗng, exit 0, stderr rỗng.
#[test]
fn sarif_tep_sach_hop_le() {
    let d = tam("sach");
    let p = ghi(&d, "ok.vis", "fn main():\n    print(1)\n");
    let f = ps(&p);
    let (c, o, e) = vis(&["check", "--format", "sarif", &f]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(e, "");
    assert_eq!(o.matches('\n').count(), 1, "phải đúng một dòng JSON: {o}");
    assert!(
        o.starts_with(
            "{\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\"version\":\"2.1.0\","
        ),
        "{o}"
    );
    assert!(o.contains("\"rules\":[]"), "{o}");
    assert!(o.contains("\"results\":[]"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (2) Tệp lỗi kiểu ⇒ exit 1, `results` có `ruleId`, `level`, `message`, `locations` và
/// `rules` có mô tả (không rơi về chính mã); `--format=json` tương đương `--json`; `--format text`
/// tương đương TAP.
#[test]
fn sarif_loi_va_dinh_dang_tuong_duong() {
    let d = tam("loi");
    let p = ghi(&d, "bad.vis", "let x: int = \"s\"\n");
    let f = ps(&p);
    let (c, o, e) = vis(&["check", "--format=sarif", &f]);
    assert_eq!(c, 1, "{e}");
    assert_eq!(e, "");
    assert!(o.contains("\"ruleId\":\"VS0412\""), "{o}");
    assert!(o.contains("\"level\":\"error\""), "{o}");
    assert!(o.contains("\"startLine\":1,\"startColumn\":14"), "{o}");
    assert!(
        o.contains("\"shortDescription\":{\"text\":\"kiểu không khớp\"}"),
        "{o}"
    );
    let (cj, oj, _) = vis(&["check", "--format", "json", &f]);
    let (cx, ox, _) = vis(&["check", "--json", &f]);
    assert_eq!(cj, cx);
    assert_eq!(oj, ox, "--format json phải trùng --json");
    let (ct, ot, _) = vis(&["check", "--format", "text", &f]);
    assert_eq!(ct, 1);
    assert!(ot.starts_with("TAP version 13\n"), "{ot}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (3) `--stdin --format sarif` xuất cùng khuôn cho tệp ảo `-`; rỗng sạch exit 0.
#[test]
fn sarif_stdin_sach_va_loi() {
    let (c, o, e) = vis_stdin(&["check", "--format", "sarif", "--stdin"], "let x = 1\n");
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("\"results\":[]"), "{o}");
    let (c2, o2, _) = vis_stdin(
        &["check", "--stdin", "--format=sarif"],
        "let x: int = \"s\"\n",
    );
    assert_eq!(c2, 1);
    assert!(o2.contains("\"ruleId\":\"VS0412\""), "{o2}");
    assert!(o2.contains("\"uri\":\"-\""), "{o2}");
}

/// (4) Cờ sai/xung đột ⇒ exit 2, stdout rỗng.
#[test]
fn sarif_co_flag_loi_dung() {
    let d = tam("err");
    let p = ghi(&d, "bad.vis", "let x = 1\n");
    let f = ps(&p);
    for args in [
        vec!["check", "--format", "xml", f.as_str()],
        vec!["check", "--format=sarif", "--json", f.as_str()],
        vec!["check", "--format", "text", "--json", f.as_str()],
        vec!["check", "--format", "sarif", "--with-help", f.as_str()],
        vec!["check", "--format", "sarif", "--fix", f.as_str()],
        vec!["check", "--format", "sarif", "--format", "json", f.as_str()],
    ] {
        let (c, o, e) = vis(&args);
        assert_eq!(c, 2, "args={args:?} stderr={e}");
        assert!(o.is_empty(), "stdout phải rỗng: {o}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
