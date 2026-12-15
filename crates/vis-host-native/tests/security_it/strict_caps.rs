// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-81 (VD-108)** — `--strict-caps`: mọi truy cập `std.fs`/`net` phải nằm trong `cap` đã khai.
//! **ST-409e (`ADR-014` #33, `track/v2.0`)**: `--strict-caps` là **mặc định**; `--no-strict-caps`
//! mới là cờ thoát hiểm. Mỗi ca chạy **cả** interp và `--vm --no-cache`, so **cùng** stdout/exit/mã.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-strict-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn ghi(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi");
}

fn chay(d: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(crate::common::vis_bin())
        .current_dir(d)
        .args(args)
        .output()
        .expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chạy interp và `--vm --no-cache` với cùng cờ; khẳng định cùng exit/stdout; trả interp.
fn ca(d: &Path, them: &[&str]) -> (i32, String, String) {
    let mut a = vec!["run"];
    a.extend_from_slice(them);
    a.push("f.vis");
    let mut b = vec!["run", "--no-cache"];
    b.extend_from_slice(them);
    b.push("f.vis");
    let r1 = chay(d, &a);
    let r2 = chay(d, &b);
    assert_eq!(r1.0, r2.0, "exit lệch: {r1:?} vs {r2:?}");
    assert_eq!(r1.1, r2.1, "stdout lệch: {r1:?} vs {r2:?}");
    r1
}

const DOC: &str = "use std/fs\n\nfn main():\n    match fs.read(\"in.txt\"):\n        Ok(s):\n            print(s)\n        Err(e):\n            print(\"ERR\")\n";

/// (a) **Không** cờ, **không** `cap` ⇒ **siết mặc định** `VS0604` exit 2; `--no-strict-caps` mới chạy.
#[test]
fn mac_dinh_siet_tren_v20() {
    let d = tam("mac-dinh");
    ghi(&d.join("in.txt"), "xin chào\n");
    ghi(&d.join("f.vis"), DOC);
    let (c, out, err) = ca(&d, &[]);
    assert_eq!(c, 2, "mặc định v2.0 phải siết: {err}");
    assert!(err.contains("VS0604") && err.contains("cap[Dir]"), "{err}");
    assert_eq!(out, "", "không được in kết quả");
    let (c2, out2, err2) = ca(&d, &["--no-strict-caps"]);
    assert_eq!(c2, 0, "stderr: {err2}");
    assert_eq!(out2, "xin chào\n\n", "fs.read giữ newline + print thêm một");
    let _ = std::fs::remove_dir_all(&d);
}

/// (b) `--strict-caps`, **không** `cap` ⇒ `VS0604` nêu **cần khai `cap[Dir]`** + đường dẫn, exit 2.
#[test]
fn strict_khong_cap_doc_thi_vs0604() {
    let d = tam("strict-doc");
    ghi(&d.join("in.txt"), "xin chào\n");
    ghi(&d.join("f.vis"), DOC);
    let (c, out, err) = ca(&d, &["--strict-caps"]);
    assert_eq!(c, 2, "stderr: {err}");
    assert!(err.contains("VS0604"), "stderr: {err}");
    assert!(err.contains("cần khai `cap[Dir]`"), "stderr: {err}");
    assert!(err.contains("in.txt"), "phải nêu đường dẫn: {err}");
    assert_eq!(out, "", "không được in kết quả");
    let _ = std::fs::remove_dir_all(&d);
}

/// (c) `cap[Dir]` đúng root + đọc **trong** root + `--strict-caps` ⇒ chạy.
#[test]
fn strict_cap_dir_trong_root() {
    let d = tam("cap-trong");
    let root = d.join("root");
    ghi(&root.join("a.txt"), "trong\n");
    let r = root.canonicalize().expect("canonical root");
    ghi(
        &d.join("f.vis"),
        &format!(
            "use std/fs\n\nfn main(d: cap[Dir] @ p\"{}\"):\n    match fs.read(\"{}/a.txt\"):\n        Ok(s):\n            print(s)\n        Err(e):\n            print(\"ERR\")\n",
            r.display().to_string().replace('\\', "/"),
            r.display().to_string().replace('\\', "/")
        ),
    );
    let (c, out, err) = ca(&d, &["--strict-caps"]);
    assert_eq!(c, 0, "stderr: {err}");
    assert_eq!(out, "trong\n\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (d) `cap[Dir]` root + đọc **ngoài** root + `--strict-caps` ⇒ `VS0604`.
#[test]
fn strict_cap_dir_ngoai_root() {
    let d = tam("cap-ngoai");
    let root = d.join("root");
    ghi(&root.join("a.txt"), "trong\n");
    ghi(&d.join("ngoai.txt"), "ngoai\n");
    let r = root.canonicalize().expect("canonical root");
    ghi(
        &d.join("f.vis"),
        &format!(
            "use std/fs\n\nfn main(d: cap[Dir] @ p\"{}\"):\n    match fs.read(\"{}/../ngoai.txt\"):\n        Ok(s):\n            print(s)\n        Err(e):\n            print(\"ERR\")\n",
            r.display().to_string().replace('\\', "/"),
            r.display().to_string().replace('\\', "/")
        ),
    );
    let (c, out, err) = ca(&d, &["--strict-caps"]);
    assert_eq!(c, 2, "stderr: {err}");
    assert!(err.contains("VS0604") && err.contains("cap[Dir]"), "{err}");
    assert_eq!(out, "", "không được in kết quả");
    let _ = std::fs::remove_dir_all(&d);
}

/// (d2) **ST-939**: `fs.temp_dir/temp_file` là thao tác ghi ⇒ strict không cap ⇒ `VS0604`;
/// có `cap[Dir](write)` phủ thư mục tạm OS ⇒ chạy; cap chỉ-đọc ⇒ `VS0604` đòi `(write)`.
#[test]
fn strict_temp_dir_can_cap_dir_write() {
    let d = tam("strict-temp");
    let src = "use std/fs\n\nfn main():\n    match fs.temp_dir(\"vis-st939\"):\n        Ok(p):\n            print(\"OK\")\n        Err(e):\n            print(\"ERR\")\n";
    ghi(&d.join("f.vis"), src);
    let (c, out, err) = ca(&d, &["--strict-caps"]);
    assert_eq!(c, 2, "stderr: {err}");
    assert!(err.contains("VS0604"), "{err}");
    assert!(err.contains("cap[Dir]"), "{err}");
    let tmp_s = std::env::temp_dir().to_string_lossy().to_string();
    assert!(
        err.contains(&tmp_s),
        "lỗi phải nêu đường dẫn thư mục tạm: {err}"
    );
    assert_eq!(out, "");

    let root = std::env::temp_dir()
        .canonicalize()
        .unwrap_or_else(|_| std::env::temp_dir());
    let root_s = root.display().to_string().replace('\\', "/");
    ghi(
        &d.join("f.vis"),
        &format!(
            "use std/fs\n\nfn main(tmp: cap[Dir] @ p\"{root_s}\" (write)):\n    match fs.temp_dir(\"vis-st939\"):\n        Ok(p):\n            let _ = fs.remove_all(p)\n            print(\"OK\")\n        Err(e):\n            print(\"ERR\")\n"
        ),
    );
    let (c, out, err) = ca(&d, &["--strict-caps"]);
    assert_eq!(c, 0, "stderr: {err}");
    assert_eq!(out, "OK\n");

    ghi(
        &d.join("f.vis"),
        &format!(
            "use std/fs\n\nfn main(tmp: cap[Dir] @ p\"{root_s}\"):\n    match fs.temp_file(\"vis-st939\"):\n        Ok(p):\n            print(\"OK\")\n        Err(e):\n            print(\"ERR\")\n"
        ),
    );
    let (c, out, err) = ca(&d, &["--strict-caps"]);
    assert_eq!(c, 2, "stderr: {err}");
    assert!(err.contains("VS0604") && err.contains("(write)"), "{err}");
    assert_eq!(out, "");
    let _ = std::fs::remove_dir_all(&d);
}

/// (e) `--strict-caps`, không cap, `net.connect` loopback ⇒ `VS0604` **cần `cap[Net]`**.
#[test]
fn strict_khong_cap_net_thi_vs0604() {
    let d = tam("strict-net");
    ghi(
        &d.join("f.vis"),
        "use std/net\n\nfn main():\n    match net.connect(\"127.0.0.1:9\"):\n        Ok(_):\n            print(\"OK\")\n        Err(e):\n            print(\"ERR\")\n",
    );
    let (c, out, err) = ca(&d, &["--strict-caps"]);
    assert_eq!(c, 2, "stderr: {err}");
    assert!(err.contains("VS0604"), "{err}");
    assert!(err.contains("cần khai `cap[Net]`"), "{err}");
    assert_eq!(out, "");
    let _ = std::fs::remove_dir_all(&d);
}

/// (f) `--strict-caps` + `--fs-mock` ⇒ **vẫn** kiểm quyền trên đường mock (khoá lựa chọn).
#[test]
fn strict_van_kiem_tren_fs_mock() {
    let d = tam("strict-mock");
    ghi(
        &d.join("mock.json"),
        r#"{ "files": { "a.txt": "noi dung" } }"#,
    );
    ghi(
        &d.join("f.vis"),
        "use std/fs\n\nfn main():\n    match fs.read(\"a.txt\"):\n        Ok(s):\n            print(s)\n        Err(e):\n            print(\"ERR\")\n",
    );
    let (c, out, err) = ca(&d, &["--strict-caps", "--fs-mock", "mock.json"]);
    assert_eq!(c, 2, "stderr: {err}");
    assert!(err.contains("VS0604") && err.contains("cap[Dir]"), "{err}");
    assert_eq!(out, "", "mock **không** được miễn kiểm");
    let _ = std::fs::remove_dir_all(&d);
}

/// (g) `vis test --strict-caps` — truyền cờ xuống `vis run`, TAP `not ok` + `VS0604`.
#[test]
fn vis_test_strict_caps_truyen_co() {
    let d = tam("test-strict");
    ghi(&d.join("in.txt"), "xin chào\n");
    ghi(
        &d.join("t.vis"),
        "use std/fs\n\ntest fn t_doc():\n    match fs.read(\"in.txt\"):\n        Ok(s):\n            print(s)\n        Err(e):\n            print(\"ERR\")\n",
    );
    let (c1, o1, e1) = chay(&d, &["test", "--strict-caps", "t.vis"]);
    let (c2, o2, e2) = chay(&d, &["test", "--strict-caps", "t.vis"]);
    assert_eq!(o1, o2, "TAP lệch interp/VM: {o1} vs {o2}");
    assert_eq!(c1, c2, "exit lệch: {e1} / {e2}");
    assert_eq!(c1, 1, "{e1}");
    assert!(o1.contains("not ok 1 - t_doc"), "{o1}");
    assert!(o1.contains("VS0604"), "{o1}");
    let _ = std::fs::remove_dir_all(&d);
}
