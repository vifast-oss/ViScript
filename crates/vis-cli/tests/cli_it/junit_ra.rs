// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1377 (0.13-6d)** — đầu ra JUnit XML của `vis test`: `--reporter junit`, `--junit`,
//! `--junit-out <path>`; kết hợp cờ xung đột trả exit 2; ca đỏ có `<failure>`.

use std::path::{Path, PathBuf};
use std::process::Command;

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
        "vis-junit-{tag}-{}-{}",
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

fn cap_hai(d: &Path) {
    ghi(d, "ok.vis", "print(\"ok\")\n");
    ghi(d, "ok.out", "ok\n");
    ghi(d, "bad.vis", "print(\"hi\")\n");
    ghi(d, "bad.out", "khac\n");
}

/// (1) `--reporter junit`: stdout là một `testsuite` XML với 2 ca (1 đỏ, có `<failure>`), exit 1.
#[test]
fn reporter_junit_xml_co_failure() {
    let d = tam("red");
    cap_hai(&d);
    let dp = ps(&d);
    let (c, o, e) = vis(&["test", "--no-strict-caps", "--reporter", "junit", &dp]);
    assert_eq!(c, 1, "stderr={e}\n{o}");
    assert!(
        o.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuite "),
        "{o}"
    );
    assert!(
        o.contains("tests=\"2\" failures=\"1\" errors=\"0\" skipped=\"0\""),
        "{o}"
    );
    assert!(o.contains("<testcase name=\"ok.vis\""), "{o}");
    assert!(o.contains("<testcase name=\"bad.vis\""), "{o}");
    assert!(o.contains("<failure message="), "{o}");
    assert!(o.ends_with("</testsuite>\n"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (2) `--junit` bí danh tương đương `--reporter junit`; `--junit-out` ghi XML ra tệp còn stdout
/// vẫn là TAP; `--junit-out=<path>` tương đương dạng tách.
#[test]
fn junit_alias_va_junit_out() {
    let d = tam("out");
    cap_hai(&d);
    let dp = ps(&d);
    let (c1, o1, _) = vis(&["test", "--no-strict-caps", "--junit", &dp]);
    let (_c2, o2, _) = vis(&["test", "--no-strict-caps", "--reporter", "junit", &dp]);
    assert_eq!(c1, 1);
    fn bo_thoi_gian(s: &str) -> String {
        let mut out = String::new();
        let mut rest = s;
        while let Some(i) = rest.find(" time=\"") {
            out.push_str(&rest[..i]);
            rest = &rest[i + 7..];
            if let Some(j) = rest.find('"') {
                rest = &rest[j + 1..];
            }
        }
        out.push_str(rest);
        out
    }
    assert_eq!(
        bo_thoi_gian(&o1),
        bo_thoi_gian(&o2),
        "--junit phải trùng --reporter junit"
    );
    let f = d.join("ket-qua.xml");
    let fp = ps(&f);
    let (c3, o3, e3) = vis(&["test", "--no-strict-caps", "--junit-out", &fp, &dp]);
    assert_eq!(c3, 1, "{e3}");
    assert!(o3.starts_with("TAP version 13\n"), "stdout vẫn TAP: {o3}");
    let xml = std::fs::read_to_string(&f).expect("phải ghi tệp JUnit");
    assert!(
        xml.contains("<testsuite name=\"viscript\" tests=\"2\" failures=\"1\""),
        "{xml}"
    );
    let f2 = d.join("ket-qua2.xml");
    let fp2 = ps(&f2);
    let (c4, _o4, _e4) = vis(&[
        "test",
        "--no-strict-caps",
        &format!("--junit-out={fp2}"),
        &dp,
    ]);
    assert_eq!(c4, 1);
    assert!(std::fs::read_to_string(&f2).is_ok());
    let _ = std::fs::remove_dir_all(&d);
}

/// (3) Tổ hợp xung đột/lặp/sai giá trị trả exit 2 (không chạy ca).
#[test]
fn junit_co_flag_loi_dung() {
    let d = tam("err");
    cap_hai(&d);
    let dp = ps(&d);
    for args in [
        vec!["test", "--no-strict-caps", "--junit", "--json", dp.as_str()],
        vec![
            "test",
            "--no-strict-caps",
            "--reporter",
            "tap",
            "--junit",
            dp.as_str(),
        ],
        vec!["test", "--no-strict-caps", "--junit", "--list", dp.as_str()],
        vec!["test", "--no-strict-caps", "--junit-out", "", dp.as_str()],
        vec!["test", "--no-strict-caps", "--reporter", "xml", dp.as_str()],
    ] {
        let (c, _o, e) = vis(&args);
        assert_eq!(c, 2, "args={args:?} stderr={e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
