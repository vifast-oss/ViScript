// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-270** — `vis test --json-out <path>` (TAP stdout + JSON report file).
//!
//! Red-before @ `580123b`: `--json-out` là cờ lạ ⇒ exit 2 (ghi trong doc test).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam() -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-vtj-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn chay(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn ghi_test(d: &Path, ten: &str, than: &str) -> PathBuf {
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(&p, format!("test fn {ten}():\n    {than}\n")).expect("ghi");
    p
}

#[test]
fn json_out_ghi_tep_stdout_van_tap() {
    let d = tam();
    ghi_test(&d, "mot", "assert true");
    let r = d.join("report.json");
    let ds = d.to_string_lossy().to_string();
    let rs = r.to_string_lossy().to_string();
    let (ma, out, err) = chay(&["test", "--no-strict-caps", "--json-out", &rs, &ds]);
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(out.starts_with("TAP version 13"), "stdout TAP: {out}");
    assert!(out.contains("ok 1 - mot"), "stdout: {out}");
    let body = std::fs::read_to_string(&r).expect("đọc report");
    assert!(body.starts_with("{\"total\":1"), "json: {body}");
    assert!(body.contains("\"name\":\"mot\""), "json: {body}");
    assert!(body.contains("\"failed\":0"), "json: {body}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn json_out_kem_json_stdout_va_tep_giong() {
    let d = tam();
    ghi_test(&d, "mot", "assert true");
    let r = d.join("r.json");
    let ds = d.to_string_lossy().to_string();
    let rs = r.to_string_lossy().to_string();
    let (ma, out, err) = chay(&["test", "--no-strict-caps", "--json", "--json-out", &rs, &ds]);
    let body = std::fs::read_to_string(&r).expect("đọc");
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, body, "stdout JSON phải bằng tệp");
}

#[test]
fn json_out_ca_hong_ghi_failed() {
    let d = tam();
    ghi_test(&d, "hong", "panic(\"no\")");
    let r = d.join("r.json");
    let ds = d.to_string_lossy().to_string();
    let rs = r.to_string_lossy().to_string();
    let (ma, out, err) = chay(&["test", "--no-strict-caps", "--json-out", &rs, &ds]);
    let body = std::fs::read_to_string(&r).expect("đọc");
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(ma, 1, "stderr: {err}");
    assert!(out.contains("not ok 1 - hong"), "stdout: {out}");
    assert!(body.contains("\"failed\":1"), "json: {body}");
}

#[test]
fn json_out_loc_va_repeat() {
    let d = tam();
    ghi_test(&d, "mot", "assert true");
    ghi_test(&d, "hai", "assert true");
    let r = d.join("r.json");
    let ds = d.to_string_lossy().to_string();
    let rs = r.to_string_lossy().to_string();
    let (ma, _out, err) = chay(&[
        "test",
        "--no-strict-caps",
        "--json-out",
        &rs,
        "--filter",
        "mo",
        &ds,
    ]);
    let body = std::fs::read_to_string(&r).expect("đọc");
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(body.contains("\"total\":1"), "json: {body}");
    let (ma, _out, err) = chay(&[
        "test",
        "--no-strict-caps",
        "--json-out",
        &rs,
        "--repeat",
        "2",
        &ds,
    ]);
    let body = std::fs::read_to_string(&r).expect("đọc");
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(body.contains("\"total\":4"), "json: {body}");
    assert!(body.contains("[1/2]"), "json: {body}");
}

#[test]
fn json_out_dung_sai_exit_2() {
    let d = tam();
    ghi_test(&d, "mot", "assert true");
    let ds = d.to_string_lossy().to_string();
    let r = d.join("r.json");
    let rs = r.to_string_lossy().to_string();
    for args in [
        &["test", "--no-strict-caps", "--json-out"][..],
        &["test", "--no-strict-caps", "--json-out=", &ds][..],
        &[
            "test",
            "--no-strict-caps",
            "--json-out",
            &rs,
            "--json-out",
            &rs,
            &ds,
        ][..],
        &["test", "--no-strict-caps", "--json-out", &rs, "--list", &ds][..],
        &["test", "--no-strict-caps", "--json-out", &ds, &ds][..], // đích là thư mục
    ] {
        let (ma, out, err) = chay(args);
        assert_eq!(ma, 2, "args {args:?} phải exit 2; stderr: {err}");
        assert_eq!(out, "", "args {args:?}");
        assert!(err.contains("vis test"), "args {args:?}: {err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1186** — `--filter` khớp **đường dẫn hiển thị** cho `test fn` như fixture/usage hứa.
#[test]
fn filter_khop_duong_dan_tep_test_fn() {
    let d = tam();
    let p = ghi_test(&d, "mot", "assert true");
    let ds = d.to_string_lossy().to_string();
    // Lọc theo chuỗi nằm trong đường dẫn tệp (không nằm trong tên test fn).
    let chim = ".vis";
    let (ma, out, err) = chay(&["test", "--no-strict-caps", "--list", "--filter", chim, &ds]);
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(
        out.contains("mot"),
        "filter theo đường dẫn phải chọn test fn `mot`: {out:?} (file {})",
        p.display()
    );
    // Chuỗi không khớp cả tên lẫn đường dẫn ⇒ 0 ca.
    let (ma, out, err) = chay(&[
        "test",
        "--no-strict-caps",
        "--list",
        "--filter",
        "khong-he-khop-xyz",
        &ds,
    ]);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out.trim(), "");
    // Đường dẫn tệp đơn (không thư mục): fallback full path vẫn khớp.
    let ps = p.to_string_lossy().to_string();
    let (ma, out, err) = chay(&[
        "test",
        "--no-strict-caps",
        "--list",
        "--filter",
        "mot.vis",
        &ps,
    ]);
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(out.contains("mot"), "filter file đơn: {out:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1186** — `--reporter json` byte-identical với `--json`; `--reporter tap` = mặc định;
/// giá trị lạ/lặp/xung đột `--json` ⇒ exit 2 stdout rỗng.
#[test]
fn reporter_tap_json_va_loi_dung() {
    let d = tam();
    ghi_test(&d, "mot", "assert true");
    let ds = d.to_string_lossy().to_string();
    let (c, o, e) = chay(&["test", "--no-strict-caps", &ds]);
    assert_eq!(c, 0, "{e}");
    let (c, o_tap, e) = chay(&["test", "--no-strict-caps", "--reporter", "tap", &ds]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o_tap, o);
    let (c, o_json, e) = chay(&["test", "--no-strict-caps", "--json", &ds]);
    assert_eq!(c, 0, "{e}");
    let (c, o_rep, e) = chay(&["test", "--no-strict-caps", "--reporter", "json", &ds]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o_rep, o_json);
    let (c, o_eq, e) = chay(&["test", "--no-strict-caps", "--reporter=json", &ds]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o_eq, o_json);
    for args in [
        vec!["test", "--no-strict-caps", "--reporter", "xml", &ds],
        vec![
            "test",
            "--no-strict-caps",
            "--reporter",
            "json",
            "--reporter",
            "tap",
            &ds,
        ],
        vec![
            "test",
            "--no-strict-caps",
            "--json",
            "--reporter",
            "tap",
            &ds,
        ],
        vec!["test", "--no-strict-caps", "--reporter"],
    ] {
        let (c, o, e) = chay(&args);
        assert_eq!(c, 2, "{args:?}: stdout={o} stderr={e}");
        assert!(o.is_empty(), "{args:?} lỗi dùng không in stdout: {o}");
        assert!(!e.is_empty(), "{args:?} thiếu thông điệp lỗi");
    }
    let _ = std::fs::remove_dir_all(&d);
}
