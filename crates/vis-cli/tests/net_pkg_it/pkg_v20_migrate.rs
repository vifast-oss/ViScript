// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026)** — parser `vis.toml` v2 đầy đủ, `vis.lock` v4 + `manifest_hash`, bỏ hẳn
//! v1–v3/JSON/`migrate`/chữ ký kiểu cũ.

use std::path::{Path, PathBuf};
use std::process::Command;

fn chay(args: &[&str], dir: &Path) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .current_dir(dir)
        .env("VIS_HOME", vis_home(dir))
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn vis_home(cwd: &Path) -> PathBuf {
    let c = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    for a in c.ancestors() {
        if a.join(".vis_home_root").is_file() {
            return a.join(".vis-home");
        }
    }
    c.join(".vis-home")
}

fn tam(name: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-v20-{name}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("mkdir");
    std::fs::write(d.join(".vis_home_root"), "").expect("marker");
    d
}

fn ghi(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi");
}

fn them_ban(reg: &Path, ten: &str, ver: &str, than: &str, deps: &[(&str, &str)]) {
    let dir = reg.join(ten).join(ver);
    ghi(&dir.join("src/main.vis"), than);
    let mut toml = format!(
        "# SPDX-License-Identifier: MIT OR Apache-2.0\n[package]\nname = \"{ten}\"\nversion = \"{ver}\"\nentry = \"src/main.vis\"\n"
    );
    if !deps.is_empty() {
        toml.push_str("\n[dependencies]\n");
        for (n, r) in deps {
            toml.push_str(&format!("{n} = \"{r}\"\n"));
        }
    }
    ghi(&dir.join("vis.toml"), &toml);
}

fn du_an(d: &Path, deps: &str) {
    ghi(
        &d.join("vis.toml"),
        &format!(
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\n{deps}"
        ),
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
}

#[test]
fn semver_chat_tu_choi_thieu_thanh_phan() {
    assert!(vis_loader::semver::VersionReq::parse("^1.2").is_err());
    assert!(vis_loader::semver::VersionReq::parse("1").is_err());
    assert!(vis_loader::semver::Version::parse("1.2").is_err());
    assert!(vis_loader::semver::VersionReq::parse("^1.2.0").is_ok());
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
    let bad = "[package]\nname=\"a\"\nversion=\"1.0\"\n";
    assert!(vis_pkg::pkg::vis_toml::parse_vis_toml(bad).is_err());
}

#[test]
fn vis_toml_v2_mo_rong_day_du() {
    let key = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let src = format!(
        r#"
[package]
name = "demo2"
version = "2.0.0-alpha.1"
entry = "src/main.vis"
license = "MIT OR Apache-2.0"
description = "Ứng dụng, có dấu phẩy"
include = ["src/**", "README.md"]
exclude = ["test/**"]

[toolchain]
vis = "0.7.0"

[dependencies]
math = "^1.2.0"
mylib = {{ path = "../mylib" }}
csv = {{ version = "=1.0.3", registry = "https://pkg.vifast.org" }}
jsonrpc = {{ url = "https://example.invalid/x.tar.gz" }}
web2 = {{ package = "web", version = "^2.0.0" }}
wsdep = {{ workspace = true }}

[dev-dependencies]
mock_http = "^0.3.0"

[caps]
dir = ["./data:read"]
net = ["api.example.com:443"]

[trust]
keys = ["{key}"]

[diagnostics]
lang = "zh"

[workspace]
members = ["app", "libs/core"]

[workspace.dependencies]
web = "^1.2.0"
"#
    );
    let t = vis_pkg::pkg::vis_toml::parse_vis_toml(&src).expect("parse v2");
    assert_eq!(t.name, "demo2");
    assert_eq!(t.version, "2.0.0-alpha.1");
    assert_eq!(t.license.as_deref(), Some("MIT OR Apache-2.0"));
    assert!(t.description.as_deref().unwrap().contains("dấu phẩy"));
    assert_eq!(t.include, vec!["src/**", "README.md"]);
    assert_eq!(t.exclude, vec!["test/**"]);
    assert_eq!(t.toolchain_vis.as_deref(), Some("0.7.0"));
    assert_eq!(t.deps.get("math").map(String::as_str), Some("^1.2.0"));
    assert_eq!(t.dep_specs["mylib"].path.as_deref(), Some("../mylib"));
    assert_eq!(
        t.dep_specs["csv"].registry.as_deref(),
        Some("https://pkg.vifast.org")
    );
    assert_eq!(
        t.dep_specs["jsonrpc"].url.as_deref(),
        Some("https://example.invalid/x.tar.gz")
    );
    assert_eq!(t.dep_specs["web2"].package.as_deref(), Some("web"));
    assert!(t.dep_specs["wsdep"].workspace);
    assert_eq!(
        t.dev_deps.get("mock_http").map(String::as_str),
        Some("^0.3.0")
    );
    assert_eq!(t.caps["dir"], vec!["./data:read"]);
    assert_eq!(t.caps["net"], vec!["api.example.com:443"]);
    assert_eq!(t.trust_keys, vec![key.to_string()]);
    assert_eq!(t.diag_lang.as_deref(), Some("zh"));
    let ws = t.workspace.expect("workspace");
    assert_eq!(ws.members, vec!["app", "libs/core"]);
    assert_eq!(ws.dependencies["web"].version.as_deref(), Some("^1.2.0"));

    // lỗi bảng/khoá lạ, caps sai kiểu, trust key sai, workspace=true kèm version.
    for bad in [
        "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[caps]\ndir = \"/tmp\"\n",
        "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[trust]\nkeys = [\"1234\"]\n",
        "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[dependencies]\nx = { workspace = true, version = \"^1.0.0\" }\n",
        "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[la]\nx = 1\n",
        "[package]\nname=\"STD\"\nversion=\"1.0.0\"\n",
        "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[dependencies]\nx = {}\n",
    ] {
        assert!(
            vis_pkg::pkg::vis_toml::parse_vis_toml(bad).is_err(),
            "phải từ chối: {bad}"
        );
    }
}

#[test]
fn vis_toml_diagnostics_lang_5_ngu() {
    for lang in ["vi", "en", "ja", "zh", "ko"] {
        let ok =
            format!("[package]\nname=\"a\"\nversion=\"1.0.0\"\n[diagnostics]\nlang=\"{lang}\"\n");
        let t = vis_pkg::pkg::vis_toml::parse_vis_toml(&ok).expect("parse diagnostics");
        assert_eq!(t.diag_lang.as_deref(), Some(lang));
    }
    let bad = "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[diagnostics]\nlang=\"fr\"\n";
    let err = vis_pkg::pkg::vis_toml::parse_vis_toml(bad).expect_err("phải từ chối fr");
    for l in ["vi", "en", "ja", "zh", "ko"] {
        assert!(err.contains(l), "thiếu ngôn ngữ `{l}` trong lỗi: {err}");
    }
    let bad_key = "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[diagnostics]\nfoo=\"x\"\n";
    assert!(vis_pkg::pkg::vis_toml::parse_vis_toml(bad_key).is_err());
}

#[test]
fn lock_v3_json_bi_tu_choi_va_migrate_cac_lenh_da_go() {
    let d = tam("lock-cu");
    du_an(&d, "");
    ghi(
        &d.join("vis.lock"),
        "{\"lock\":3,\"roots\":{},\"packages\":[]}\n",
    );
    for args in [
        &["sync", "--offline"][..],
        &["sync", "--locked"][..],
        &["pkg", "verify"][..],
        &["pkg", "list"][..],
    ] {
        let (c, o, e) = chay(args, &d);
        let all = format!("{o}{e}");
        assert_eq!(c, 2, "{args:?}: {all}");
        assert!(
            all.contains("VS0706") && all.contains("vis sync"),
            "{args:?}: {all}"
        );
    }
    let (c, _o, e) = chay(&["pkg", "migrate"], &d);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("đã gỡ"), "{e}");
    for lenh in ["pack", "publish", "vendor", "outdated", "keygen"] {
        let (c, _o, e) = chay(&["pkg", lenh], &d);
        assert_eq!(c, 2, "{lenh}: {e}");
        assert!(e.contains("ST-880b"), "{lenh}: {e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_lock_sinh_v4_manifest_hash_va_chon_mvs() {
    let d = tam("lock-mvs");
    let reg = d.join("registry");
    them_ban(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1\n", &[]);
    them_ban(&reg, "foo", "1.2.0", "pub fn f() -> int:\n    2\n", &[]);
    them_ban(&reg, "foo", "1.9.0", "pub fn f() -> int:\n    9\n", &[]);
    du_an(&d, "foo = \"^1.0.0\"\n");
    let (code, out, err) = chay(&["pkg", "lock", "--registry", reg.to_str().unwrap()], &d);
    assert_eq!(code, 0, "stdout={out} stderr={err}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).unwrap();
    assert!(lock.contains("lock_version = 4"), "lock v4: {lock}");
    assert!(
        lock.contains("manifest_hash = \""),
        "phải có manifest_hash: {lock}"
    );
    assert!(
        lock.contains("version = \"1.0.0\""),
        "MVS chọn 1.0.0: {lock}"
    );
    assert!(!lock.contains("1.9.0"), "không chọn 1.9.0: {lock}");
    assert!(!lock.contains("files"), "{lock}");
    let (code, out, err) = chay(&["pkg", "verify"], &d);
    assert_eq!(code, 0, "{out}{err}");
    let (code, _o, err) = chay(&["sync", "--locked"], &d);
    assert_eq!(code, 0, "{err}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_lock_manifest_hash_lech_bi_chan_va_khop_lai() {
    let d = tam("lock-lech");
    let reg = d.join("registry");
    them_ban(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1\n", &[]);
    them_ban(&reg, "foo", "1.2.0", "pub fn f() -> int:\n    2\n", &[]);
    du_an(&d, "foo = \"^1.0.0\"\n");
    let (code, out, err) = chay(&["pkg", "lock", "--registry", reg.to_str().unwrap()], &d);
    assert_eq!(code, 0, "{out}{err}");
    du_an(&d, "foo = \"^1.2.0\"\n");
    let (code, _o, err) = chay(&["pkg", "verify"], &d);
    assert_ne!(code, 0, "verify phải thất bại khi lệch manifest_hash");
    assert!(err.contains("manifest_hash"), "{err}");
    let (code, _o, err) = chay(&["sync", "--locked"], &d);
    assert_ne!(code, 0, "{err}");
    assert!(err.contains("VS0706"), "{err}");
    let (code, out, err) = chay(&["pkg", "lock", "--registry", reg.to_str().unwrap()], &d);
    assert_eq!(code, 0, "{out}{err}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).unwrap();
    assert!(
        lock.contains("version = \"1.2.0\""),
        "MVS chọn 1.2.0: {lock}"
    );
    let (code, out, err) = chay(&["pkg", "verify"], &d);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("OK"), "{out}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_lock_xung_dot_cung_compat_major_bao_vs0704_ro_nhanh() {
    let d = tam("lock-conflict");
    let reg = d.join("registry");
    them_ban(
        &reg,
        "a",
        "1.0.0",
        "pub fn a() -> int:\n    1\n",
        &[("foo", "=1.0.0")],
    );
    them_ban(
        &reg,
        "b",
        "1.0.0",
        "pub fn b() -> int:\n    2\n",
        &[("foo", "^1.1.0")],
    );
    them_ban(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1\n", &[]);
    them_ban(&reg, "foo", "1.2.0", "pub fn f() -> int:\n    2\n", &[]);
    du_an(&d, "a = \"^1.0.0\"\nb = \"^1.0.0\"\n");
    let (code, _out, err) = chay(&["pkg", "lock", "--registry", reg.to_str().unwrap()], &d);
    assert_ne!(code, 0, "phải thất bại khi xung đột cùng compat major");
    assert!(err.contains("VS0704"), "stderr={err}");
    assert!(err.contains("foo"), "{err}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn local_registry_khong_can_chu_ky_ghi_checksum_db_offline() {
    let d = tam("offline-db");
    let reg = d.join("registry");
    them_ban(&reg, "u", "0.1.0", "pub fn u() -> int:\n    1\n", &[]);
    du_an(&d, "u = \"^0.1.0\"\n");
    let (code, out, err) = chay(&["sync", "--registry", reg.to_str().unwrap()], &d);
    assert_eq!(code, 0, "{out}{err}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).unwrap();
    assert!(lock.contains("checksum_db = \"offline\""), "{lock}");
    assert!(lock.contains("source = \"registry+"), "{lock}");
    assert!(lock.contains("tree_sha256 = \""), "{lock}");
    let (code, out, err) = chay(&["pkg", "verify"], &d);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("OK"), "{out}");
    let _ = std::fs::remove_dir_all(&d);
}
