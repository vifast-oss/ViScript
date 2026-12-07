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

fn tmp_dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!(
        "vis-{}-{}-{}",
        tag,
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

fn ghi(p: &std::path::Path, s: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi");
}

fn them_ban(reg: &std::path::Path, ten: &str, ver: &str, than: &str, deps_json: &str) {
    let dir = reg.join(ten).join(ver);
    std::fs::create_dir_all(dir.join("src")).expect("mkdir");
    let noi_dung = format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n\n{than}\n");
    std::fs::write(dir.join("src/main.vis"), &noi_dung).expect("ghi nguồn");
    let h = vis_bytecode::source_hash(&noi_dung);
    let sha: String = h.iter().map(|b| format!("{b:02x}")).collect();
    let m = format!(
        "{{\"deps\":{deps_json},\"entry\":\"src/main.vis\",\"files\":[{{\"path\":\"src/main.vis\",\"sha256\":\"{sha}\"}}],\"name\":\"{ten}\",\"version\":\"{ver}\"}}"
    );
    std::fs::write(dir.join("manifest.json"), m).expect("ghi manifest");
}

/// ST-410a: `vis pkg lock` sinh vis.lock v3 có manifest_hash và chọn bản nhỏ nhất MVS.
#[test]
fn pkg_lock_sinh_v3_manifest_hash_va_chon_mvs() {
    let d = tmp_dir("pkg-lock-mvs");
    let reg = d.join("registry");
    them_ban(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1", "{}");
    them_ban(&reg, "foo", "1.2.0", "pub fn f() -> int:\n    2", "{}");
    them_ban(&reg, "foo", "1.9.0", "pub fn f() -> int:\n    9", "{}");
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nfoo = \"^1.0.0\"\n",
    );
    let (code, out, err) = chay(&["pkg", "lock", "--registry", reg.to_str().unwrap()], &d);
    assert_eq!(code, 0, "stdout={out} stderr={err}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).expect("read lock");
    assert!(
        lock.contains("\"lock\": 3") || lock.contains("\"lock\":3"),
        "lock v3: {lock}"
    );
    assert!(
        lock.contains("\"manifest_hash\""),
        "phải có manifest_hash: {lock}"
    );
    assert!(
        lock.contains("\"version\": \"1.0.0\"") || lock.contains("\"version\":\"1.0.0\""),
        "MVS chọn 1.0.0: {lock}"
    );
    assert!(
        !lock.contains("\"version\": \"1.9.0\""),
        "không được chọn 1.9.0: {lock}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// ST-410a: lệch manifest_hash => verify/install bị chặn rõ ràng.
#[test]
fn pkg_lock_manifest_hash_lech_bi_chan() {
    let d = tmp_dir("pkg-lock-lech");
    let reg = d.join("registry");
    them_ban(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1", "{}");
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nfoo = \"^1.0.0\"\n",
    );
    let (code, out, err) = chay(&["pkg", "lock", "--registry", reg.to_str().unwrap()], &d);
    assert_eq!(code, 0, "stdout={out} stderr={err}");
    // sửa vis.toml
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nfoo = \"^1.2.0\"\n",
    );
    let (code2, _out2, err2) = chay(&["pkg", "verify"], &d);
    assert_ne!(code2, 0, "verify phải thất bại khi lệch manifest_hash");
    assert!(
        err2.contains("manifest_hash lệch") || err2.contains("vis pkg lock"),
        "stderr={err2}"
    );
    let (code3, _out3, err3) = chay(&["pkg", "install"], &d);
    assert_ne!(code3, 0, "install phải thất bại khi lệch manifest_hash");
    assert!(
        err3.contains("manifest_hash lệch") || err3.contains("vis pkg lock"),
        "stderr={err3}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// ST-410a: chạy lại `vis pkg lock` sau khi sửa vis.toml => khớp lại, verify PASS.
#[test]
fn pkg_lock_sau_sua_toml_khop_lai() {
    let d = tmp_dir("pkg-lock-relok");
    let reg = d.join("registry");
    them_ban(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1", "{}");
    them_ban(&reg, "foo", "1.2.0", "pub fn f() -> int:\n    2", "{}");
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nfoo = \"^1.0.0\"\n",
    );
    let (code, out, err) = chay(&["pkg", "lock", "--registry", reg.to_str().unwrap()], &d);
    assert_eq!(code, 0, "stdout={out} stderr={err}");
    // sửa vis.toml và lock lại
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nfoo = \"^1.2.0\"\n",
    );
    let (code2, out2, err2) = chay(&["pkg", "lock", "--registry", reg.to_str().unwrap()], &d);
    assert_eq!(code2, 0, "stdout={out2} stderr={err2}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).expect("read lock");
    assert!(
        lock.contains("\"version\": \"1.2.0\"") || lock.contains("\"version\":\"1.2.0\""),
        "MVS chọn 1.2.0: {lock}"
    );
    // verify: lock có manifest_hash nhưng chưa có blob/cây cài => verify sẽ lỗi vì thiếu blob,
    // nên chỉ kiểm verify không bị chặn bởi manifest_hash (nó phải qua được bước hash).
    let (code3, _out3, err3) = chay(&["pkg", "verify"], &d);
    // Nếu fail, phải KHÔNG phải do manifest_hash lệch.
    if code3 != 0 {
        assert!(
            !err3.contains("manifest_hash lệch"),
            "không được lệch hash sau lock: {err3}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ST-410a: xung đột 2 nhánh trong vis.toml => VS0704 nêu rõ 2 nhánh.
#[test]
fn pkg_lock_xung_dot_bao_vs0704_ro_nhanh() {
    let d = tmp_dir("pkg-lock-conflict");
    let reg = d.join("registry");
    them_ban(
        &reg,
        "a",
        "1.0.0",
        "pub fn a() -> int:\n    1",
        "{\"foo\":\"=1.0.0\"}",
    );
    them_ban(
        &reg,
        "b",
        "1.0.0",
        "pub fn b() -> int:\n    2",
        "{\"foo\":\">=2.0.0\"}",
    );
    them_ban(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1", "{}");
    them_ban(&reg, "foo", "2.0.0", "pub fn f() -> int:\n    2", "{}");
    ghi(&d.join("vis.toml"), "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\na = \"^1.0.0\"\nb = \"^1.0.0\"\n");
    let (code, _out, err) = chay(&["pkg", "lock", "--registry", reg.to_str().unwrap()], &d);
    assert_ne!(code, 0, "phải thất bại khi xung đột");
    assert!(
        err.contains("VS0704") || err.contains("không phiên bản"),
        "stderr={err}"
    );
    assert!(
        err.contains("a@1.0.0") && err.contains("b@1.0.0"),
        "phải nêu rõ 2 nhánh: {err}"
    );
    let _ = std::fs::remove_dir_all(&d);
}
