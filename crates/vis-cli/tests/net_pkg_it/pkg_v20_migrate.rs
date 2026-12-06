// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-409c (VD-475, ADR-013 Pha 1): SemVer chặt #115, vis.toml parser, LOCK_PHIEN_BAN=3, migrate v2->v3.

use std::process::Command;

fn chay(args: &[&str], dir: &std::path::Path) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("chạy vis");
    let code = o.status.code().unwrap_or(-1);
    (
        code,
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn tam(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!(
        "vis-{}-{}-{}",
        name,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("mkdir");
    d
}

#[test]
fn semver_chat_tu_choi_thieu_thanh_phan() {
    // #115: thiếu thành phần bị từ chối
    assert!(vis_loader::semver::VersionReq::parse("^1.2").is_err());
    assert!(vis_loader::semver::VersionReq::parse("1").is_err());
    assert!(vis_loader::semver::Version::parse("1.2").is_err());
    // đủ 3 thành phần OK
    assert!(vis_loader::semver::VersionReq::parse("^1.2.0").is_ok());
    // prerelease được hỗ trợ có kiểm soát
    let v = vis_loader::semver::Version::parse("2.0.0-alpha.1").expect("alpha");
    assert_eq!(v.to_string(), "2.0.0-alpha.1");
    assert!(v < vis_loader::semver::Version::parse("2.0.0").unwrap());
}

#[test]
fn vis_toml_parse_toi_thieu() {
    let src = r#"
[package]
name = "demo"
version = "0.1.0"
entry = "src/main.vis"

[dependencies]
math = "^1.2.0"
"#;
    let t = vis_pkg::pkg::vis_toml::parse_vis_toml(src).expect("parse");
    assert_eq!(t.name, "demo");
    assert_eq!(t.version, "0.1.0");
    assert_eq!(t.entry.as_deref(), Some("src/main.vis"));
    assert_eq!(t.deps.get("math").map(|s| s.as_str()), Some("^1.2.0"));
    // #115: version thiếu thành phần bị từ chối
    let bad = "[package]\nname=\"a\"\nversion=\"1.0\"\n";
    assert!(vis_pkg::pkg::vis_toml::parse_vis_toml(bad).is_err());
}

/// **ST-409e (`ADR-013` §2.1)** — `vis.toml` nhận `edition`/`vis`, phụ thuộc dạng **bảng nội
/// tuyến** `{ version = "…", source = "…" }` và bảng `[caps]` dạng mảng chuỗi.
#[test]
fn vis_toml_v20_mo_rong() {
    let src = r#"
[package]
name = "demo2"
version = "2.0.0-alpha.1"
entry = "src/main.vis"
edition = "2.0"
vis = "^2.0.0"

[dependencies]
math = "^1.2.0"
util = { version = "^0.3.0", source = "https://example.invalid/util" }

[caps]
fs = ["/tmp", "/var"]
net = []
"#;
    let t = vis_pkg::pkg::vis_toml::parse_vis_toml(src).expect("parse mở rộng");
    assert_eq!(t.edition.as_deref(), Some("2.0"));
    assert_eq!(t.vis.as_deref(), Some("^2.0.0"));
    assert_eq!(t.deps.get("math").map(|s| s.as_str()), Some("^1.2.0"));
    assert_eq!(t.deps.get("util").map(|s| s.as_str()), Some("^0.3.0"));
    assert_eq!(
        t.dep_sources.get("util").map(|s| s.as_str()),
        Some("https://example.invalid/util")
    );
    assert_eq!(
        t.caps.get("fs").cloned().unwrap_or_default(),
        vec!["/tmp".to_string(), "/var".to_string()]
    );
    assert!(t.caps.get("net").is_some_and(|v| v.is_empty()));
    // Bảng nội tuyến thiếu `version` ⇒ từ chối (không đoán ý).
    let thieu =
        "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[dependencies]\nx = { source = \"s\" }\n";
    assert!(vis_pkg::pkg::vis_toml::parse_vis_toml(thieu).is_err());
    // `caps` phải là mảng chuỗi.
    let sai = "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[caps]\nfs = \"/tmp\"\n";
    assert!(vis_pkg::pkg::vis_toml::parse_vis_toml(sai).is_err());
}

#[test]
fn migrate_v2_sang_v3() {
    let d = tam("migrate-v3");
    // lock v2 tối giản hợp lệ
    let lock_v2 = r#"{
  "lock": 2,
  "roots": {},
  "packages": []
}
"#;
    std::fs::write(d.join("vis.lock"), lock_v2).expect("write");
    let (code, out, err) = chay(&["pkg", "migrate"], &d);
    assert_eq!(code, 0, "stdout={out} stderr={err}");
    assert!(
        out.contains("định dạng 3") || out.contains("đã nâng cấp"),
        "stdout={out} stderr={err}"
    );
    let s = std::fs::read_to_string(d.join("vis.lock")).expect("read");
    assert!(
        s.contains("\"lock\":3") || s.contains("\"lock\": 3"),
        "lock phải là v3: {s}"
    );
    // chạy lại: không đổi
    let (code2, out2, err2) = chay(&["pkg", "migrate"], &d);
    assert_eq!(code2, 0, "stdout={out2} stderr={err2}");
    assert!(
        out2.contains("không đổi") || out2.contains("định dạng 3"),
        "stdout={out2} stderr={err2}"
    );
    let _ = std::fs::remove_dir_all(&d);
}
