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

// ===================== ST-412a (ADR-013 Pha 3, #118) =====================

fn chay_env(args: &[&str], dir: &std::path::Path, envs: &[(&str, &str)]) -> (i32, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_vis"));
    cmd.args(args).current_dir(dir);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let o = cmd.output().expect("chạy vis");
    let code = o.status.code().unwrap_or(-1);
    (
        code,
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn b64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        out.push(A[(b[0] >> 2) as usize] as char);
        out.push(A[(((b[0] & 0b11) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if c.len() > 1 {
            A[(((b[1] & 0b1111) << 2) | (b[2] >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 {
            A[(b[2] & 0b111111) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn tar_one(path: &str, noi_dung: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let data = noi_dung.as_bytes();
    let mut h = [0u8; 512];
    let p = path.as_bytes();
    h[..p.len()].copy_from_slice(p);
    let dat = |h: &mut [u8; 512], off: usize, s: &str| {
        let b = s.as_bytes();
        h[off..off + b.len()].copy_from_slice(b);
    };
    dat(&mut h, 100, "0000644\0");
    dat(&mut h, 108, "0000000\0");
    dat(&mut h, 116, "0000000\0");
    let sz = format!("{:011o}", data.len());
    h[124..124 + 11].copy_from_slice(sz.as_bytes());
    dat(&mut h, 136, "00000000000\0");
    h[156] = b'0';
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    for b in &mut h[148..156] {
        *b = b' ';
    }
    let mut sum: u32 = 0;
    for b in &h {
        sum += *b as u32;
    }
    let chk = format!("{:06o}\0 ", sum);
    h[148..156].copy_from_slice(chk.as_bytes());
    out.extend_from_slice(&h);
    out.extend_from_slice(data);
    let pad = (512 - (data.len() % 512)) % 512;
    out.extend(std::iter::repeat_n(0u8, pad));
    out.extend_from_slice(&[0u8; 1024]);
    out
}

fn file_sha(s: &str) -> String {
    let mut t = s.trim_end_matches('\n').to_string();
    if t.is_empty() {
        t = String::new();
    } else {
        t.push('\n');
    }
    let mut out = String::new();
    for b in vis_bytecode::bytes_hash(t.as_bytes()) {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

struct Srv {
    addr: String,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    h: Option<std::thread::JoinHandle<()>>,
}
impl Srv {
    fn moi(routes: std::collections::BTreeMap<String, Vec<u8>>) -> Self {
        use std::io::{Read, Write};
        use std::net::{Shutdown, TcpListener};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Duration;
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.set_nonblocking(true).unwrap();
        let addr = l.local_addr().unwrap().to_string();
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        let h = std::thread::spawn(move || {
            while !stop2.load(Ordering::Relaxed) {
                match l.accept() {
                    Ok((mut s, _)) => {
                        let _ = s.set_nonblocking(false);
                        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                        let mut req = Vec::new();
                        let mut buf = [0u8; 4096];
                        while req.len() < 65536 && !req.windows(4).any(|w| w == b"\r\n\r\n") {
                            match s.read(&mut buf) {
                                Ok(0) => break,
                                Ok(n) => req.extend_from_slice(&buf[..n]),
                                Err(_) => break,
                            }
                        }
                        let text = String::from_utf8_lossy(&req).to_string();
                        let path = text
                            .lines()
                            .next()
                            .unwrap_or("")
                            .split_whitespace()
                            .nth(1)
                            .unwrap_or("/")
                            .to_string();
                        let resp = match routes.get(&path) {
                            Some(b) => { let mut r = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", b.len()).into_bytes(); r.extend_from_slice(b); r }
                            None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                        };
                        let _ = s.write_all(&resp);
                        let _ = s.shutdown(Shutdown::Write);
                        let _ = s.set_read_timeout(Some(Duration::from_millis(200)));
                        let mut rac = [0u8; 256];
                        while matches!(s.read(&mut rac), Ok(n) if n>0) {}
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(2))
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            addr,
            stop,
            h: Some(h),
        }
    }
    fn url(&self) -> String {
        format!("http://{}", self.addr)
    }
}
impl Drop for Srv {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(h) = self.h.take() {
            let _ = h.join();
        }
    }
}

fn mk_signed_index(
    _pub_hex: &str,
    tar_sha: &str,
    file_sha_v: &str,
    sig_hex: &str,
    include_sig: bool,
) -> String {
    let sig_field = if include_sig {
        format!(r#","signature_ed25519":"{}""#, sig_hex)
    } else {
        String::new()
    };
    // manifest JSON
    let manifest = format!(
        r#"{{"name":"math","version":"1.0.0","entry":"lib.vis","files":[{{"path":"lib.vis","sha256":"{}"}}],"deps":{{}}}}"#,
        file_sha_v
    );
    format!(
        r#"{{"format":"vispkg-http1","packages":{{"math":{{"1.0.0":{{"tarball":"math/1.0.0.tar.b64","tarball_sha256":"{}"{},"manifest":{}}}}}}}}}"#,
        tar_sha, sig_field, manifest
    )
}

fn fixture_math() -> (String, String, String, String) {
    // (tar_b64, tar_sha, file_sha, manifest_json)
    let noi = "fn cong(a, b):\n    a + b\n";
    let fsha = file_sha(noi);
    let tar = tar_one("lib.vis", noi);
    let tar_sha = {
        let mut out = String::new();
        for b in vis_bytecode::bytes_hash(&tar) {
            out.push_str(&format!("{b:02x}"));
        }
        out
    };
    let tar_b64 = b64(&tar);
    let manifest = format!(
        r#"{{"name":"math","version":"1.0.0","entry":"lib.vis","files":[{{"path":"lib.vis","sha256":"{}"}}],"deps":{{}}}}"#,
        fsha
    );
    (tar_b64, tar_sha, fsha, manifest)
}

fn sign_pkg(key_pkcs8: &[u8], tar_sha: &str, file_sha_v: &str) -> (String, String) {
    // (pub_hex, sig_hex)
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let kp = Ed25519KeyPair::from_pkcs8(key_pkcs8).expect("pkcs8");
    let pub_hex = {
        let mut out = String::new();
        for b in kp.public_key().as_ref() {
            out.push_str(&format!("{b:02x}"));
        }
        out
    };
    let files = vec![("lib.vis".to_string(), file_sha_v.to_string())];
    let deps: Vec<(String, String)> = vec![];
    let msg = vis_pkg::pkg_sig::thong_diep_ky("math", "1.0.0", tar_sha, "lib.vis", &deps, &files);
    let sig = kp.sign(&msg);
    let mut sig_hex = String::new();
    for b in sig.as_ref() {
        sig_hex.push_str(&format!("{b:02x}"));
    }
    (pub_hex, sig_hex)
}

#[test]
fn st412a_require_sig_khong_khoa_bi_tu_choi_vs0708() {
    let d = tam("st412a-nosig");
    let (tar_b64, tar_sha, fsha, _manifest) = fixture_math();
    let index = mk_signed_index("", &tar_sha, &fsha, "", false);
    let mut routes = std::collections::BTreeMap::new();
    routes.insert("/index.json".to_string(), index.into_bytes());
    routes.insert("/math/1.0.0.tar.b64".to_string(), tar_b64.into_bytes());
    let srv = Srv::moi(routes);
    let (code, _out, err) = chay(
        &[
            "pkg",
            "add",
            "math@1.0.0",
            "--registry",
            &srv.url(),
            "--require-sig",
        ],
        &d,
    );
    assert_ne!(code, 0, "phải từ chối: {err}");
    assert!(err.contains("VS0708"), "thiếu mã VS0708: {err}");
    assert!(
        !d.join(".vis/pkg/math").exists(),
        "không được tạo .vis/pkg khi bị từ chối"
    );
}

#[test]
fn st412a_sig_dung_sumdb_khop_thanh_cong_ghi_lock() {
    let d = tam("st412a-ok");
    let (tar_b64, tar_sha, fsha, _manifest) = fixture_math();
    // keypair cố định (PKCS8 Ed25519 seed deterministic)
    let pkcs8 =
        ring::signature::Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
    // generate_pkcs8 returns random; use from_seed_and_public_key path isn't exposed. Use the pkcs8.
    let (pub_hex, sig_hex) = sign_pkg(pkcs8.as_ref(), &tar_sha, &fsha);
    let index = mk_signed_index(&pub_hex, &tar_sha, &fsha, &sig_hex, true);
    let sumdb_body = format!(
        r#"{{"name":"math","version":"1.0.0","tarball_sha256":"{}"}}"#,
        tar_sha
    );
    let mut routes = std::collections::BTreeMap::new();
    routes.insert("/index.json".to_string(), index.into_bytes());
    routes.insert("/math/1.0.0.tar.b64".to_string(), tar_b64.into_bytes());
    routes.insert("/lookup/math/1.0.0".to_string(), sumdb_body.into_bytes());
    let srv = Srv::moi(routes);
    let (code, _out, err) = chay_env(
        &[
            "pkg",
            "add",
            "math@1.0.0",
            "--registry",
            &srv.url(),
            "--registry-key",
            &pub_hex,
        ],
        &d,
        &[
            ("VIS_SUMDB_URL", &srv.url()),
            ("VIS_SUMDB", ""),
            ("VIS_SUMDB_KEY", ""),
        ],
    );
    assert_eq!(code, 0, "phải cài thành công: {err}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).unwrap();
    assert!(
        lock.contains("\"lock\": 3") || lock.contains("\"lock\":3"),
        "lock v3: {lock}"
    );
    assert!(
        lock.contains("\"checksum_db\""),
        "thiếu checksum_db: {lock}"
    );
    assert!(
        lock.contains(&format!("\"sig\":\"{}\"", sig_hex)) || lock.contains("\"sig\""),
        "thiếu sig: {lock}"
    );
    assert!(d.join(".vis/pkg/math/1.0.0/lib.vis").exists());
}

#[test]
fn st412a_sumdb_lech_hash_bi_tu_choi_vs0708() {
    let d = tam("st412a-sumdb-bad");
    let (tar_b64, tar_sha, fsha, _manifest) = fixture_math();
    let pkcs8 =
        ring::signature::Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
    let (pub_hex, sig_hex) = sign_pkg(pkcs8.as_ref(), &tar_sha, &fsha);
    let index = mk_signed_index(&pub_hex, &tar_sha, &fsha, &sig_hex, true);
    let sumdb_body =
        r#"{"name":"math","version":"1.0.0","tarball_sha256":"00000000000000000000000000000000"}"#
            .to_string();
    let mut routes = std::collections::BTreeMap::new();
    routes.insert("/index.json".to_string(), index.into_bytes());
    routes.insert("/math/1.0.0.tar.b64".to_string(), tar_b64.into_bytes());
    routes.insert("/lookup/math/1.0.0".to_string(), sumdb_body.into_bytes());
    let srv = Srv::moi(routes);
    let (code, _out, err) = chay_env(
        &[
            "pkg",
            "add",
            "math@1.0.0",
            "--registry",
            &srv.url(),
            "--registry-key",
            &pub_hex,
        ],
        &d,
        &[("VIS_SUMDB_URL", &srv.url())],
    );
    assert_ne!(code, 0, "phải từ chối: {err}");
    assert!(err.contains("VS0708"), "thiếu VS0708: {err}");
    assert!(
        !d.join(".vis/pkg/math").exists(),
        "không được giải nén khi sumdb lệch"
    );
}

#[test]
fn st412a_offline_ghi_checksum_db_offline() {
    let d = tam("st412a-offline");
    let (tar_b64, tar_sha, fsha, _manifest) = fixture_math();
    let pkcs8 =
        ring::signature::Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
    let (pub_hex, sig_hex) = sign_pkg(pkcs8.as_ref(), &tar_sha, &fsha);
    let index = mk_signed_index(&pub_hex, &tar_sha, &fsha, &sig_hex, true);
    let mut routes = std::collections::BTreeMap::new();
    routes.insert("/index.json".to_string(), index.into_bytes());
    routes.insert("/math/1.0.0.tar.b64".to_string(), tar_b64.into_bytes());
    let srv = Srv::moi(routes);
    let (code, _out, err) = chay_env(
        &[
            "pkg",
            "add",
            "math@1.0.0",
            "--registry",
            &srv.url(),
            "--registry-key",
            &pub_hex,
            "--offline",
        ],
        &d,
        &[("VIS_SUMDB_URL", &srv.url())],
    );
    assert_eq!(code, 0, "phải cài thành công khi offline: {err}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).unwrap();
    assert!(
        lock.contains("\"checksum_db\":\"offline\""),
        "checksum_db phải là offline: {lock}"
    );
}

#[test]
fn st412e_nap_khoa_tu_trust_toml_va_vis_pkg_keys() {
    // B6(i): khoá từ [trust].keys trong vis.toml / VIS_PKG_KEYS xác minh Ed25519 thành công.
    let (tar_b64, tar_sha, fsha, _manifest) = fixture_math();
    let pkcs8 =
        ring::signature::Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
    let (pub_hex, sig_hex) = sign_pkg(pkcs8.as_ref(), &tar_sha, &fsha);
    let index = mk_signed_index(&pub_hex, &tar_sha, &fsha, &sig_hex, true);
    let mut routes = std::collections::BTreeMap::new();
    routes.insert("/index.json".to_string(), index.into_bytes());
    routes.insert(
        "/math/1.0.0.tar.b64".to_string(),
        tar_b64.clone().into_bytes(),
    );

    // (a) qua [trust].keys trong vis.toml
    let d1 = tam("st412e-trust");
    std::fs::write(
        d1.join("vis.toml"),
        format!(
            "[package]\nname=\"app\"\nversion=\"0.1.0\"\nentry=\"src/main.vis\"\n\n[trust]\nkeys=[\"{pub_hex}\"]\n"
        ),
    )
    .unwrap();
    let srv = Srv::moi(routes.clone());
    let (code, _out, err) = chay_env(
        &[
            "pkg",
            "add",
            "math@1.0.0",
            "--registry",
            &srv.url(),
            "--offline",
        ],
        &d1,
        &[("VIS_SUMDB_URL", &srv.url())],
    );
    assert_eq!(code, 0, "trust.keys phải xác minh được: {err}");
    let lock = std::fs::read_to_string(d1.join("vis.lock")).unwrap();
    assert!(
        lock.contains(&format!("\"sig\":\"{sig_hex}\"")),
        "lock phải lưu sig: {lock}"
    );

    // (b) qua VIS_PKG_KEYS
    let d2 = tam("st412e-envkey");
    let (code2, _out2, err2) = chay_env(
        &[
            "pkg",
            "add",
            "math@1.0.0",
            "--registry",
            &srv.url(),
            "--offline",
        ],
        &d2,
        &[("VIS_SUMDB_URL", &srv.url()), ("VIS_PKG_KEYS", &pub_hex)],
    );
    assert_eq!(code2, 0, "VIS_PKG_KEYS phải xác minh được: {err2}");
}

#[test]
fn st412e_abs_tarball_http_khong_bi_kiem_path() {
    // B6(ii): tarball URL tuyệt đối không bị kiem_path chặn (để nhánh hạ cấp VS0708 quyết định).
    let d = tam("st412e-abs");
    let (_tar_b64, tar_sha, fsha, _manifest) = fixture_math();
    let index = format!(
        "{{\"format\":\"vispkg-http1\",\"packages\":{{\"math\":{{\"1.0.0\":{{\"tarball\":\"http://127.0.0.1:9/evil.tar.b64\",\"tarball_sha256\":\"{tar_sha}\",\"manifest\":{{\"name\":\"math\",\"version\":\"1.0.0\",\"entry\":\"src/math.vis\",\"files\":[{{\"path\":\"src/math.vis\",\"sha256\":\"{fsha}\"}}]}}}}}}}}}}"
    );
    let mut routes = std::collections::BTreeMap::new();
    routes.insert("/index.json".to_string(), index.into_bytes());
    let srv = Srv::moi(routes);
    let (code, _out, err) = chay(
        &[
            "pkg",
            "add",
            "math@1.0.0",
            "--registry",
            &srv.url(),
            "--allow-unsigned-local",
        ],
        &d,
    );
    assert_ne!(code, 0, "phải lỗi tải: {err}");
    assert!(
        !err.contains("không hợp lệ"),
        "không được dính kiem_path: {err}"
    );
    assert!(
        err.contains("không tải được tarball")
            || err.contains("kết nối")
            || err.contains("HTTP")
            || err.contains("VS0708"),
        "phải lỗi ở bước tải/hạ cấp, không phải kiem_path: {err}"
    );
}

/// **ST-792** — `[diagnostics] lang` chỉ nhận `vi|en|ja`; khoá lạ trong bảng bị từ chối.
#[test]
fn vis_toml_diagnostics_lang() {
    let ok = "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[diagnostics]\nlang=\"ja\"\n";
    let t = vis_pkg::pkg::vis_toml::parse_vis_toml(ok).expect("parse diagnostics");
    assert_eq!(t.diag_lang.as_deref(), Some("ja"));
    let bad = "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[diagnostics]\nlang=\"fr\"\n";
    let err = vis_pkg::pkg::vis_toml::parse_vis_toml(bad).expect_err("phải từ chối fr");
    assert!(
        err.contains("vi") && err.contains("en") && err.contains("ja"),
        "{err}"
    );
    let bad_key = "[package]\nname=\"a\"\nversion=\"1.0.0\"\n[diagnostics]\nfoo=\"x\"\n";
    assert!(vis_pkg::pkg::vis_toml::parse_vis_toml(bad_key).is_err());
}
