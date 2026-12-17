// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880c** — E2E `visup` v2: `$VIS_HOME`, `visup-channel2`, `install` online,
//! `check`, `update` idempotent, `self update`, `doctor`, `auto_install`.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn visup_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_visup"))
}

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("visup-st880c-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmpdir");
    d
}

fn host_target() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        ("windows", "aarch64") => "aarch64-pc-windows-msvc",
        _ => "unknown-unknown-unknown",
    }
}

fn vis_name() -> &'static str {
    if cfg!(windows) {
        "vis.exe"
    } else {
        "vis"
    }
}

fn visup_name() -> &'static str {
    if cfg!(windows) {
        "visup.exe"
    } else {
        "visup"
    }
}

fn sha256_hex_bytes(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    let mut h = Sha256::new();
    h.update(b);
    let d = h.finalize();
    let mut s = String::new();
    for x in d {
        let _ = write!(s, "{x:02x}");
    }
    s
}

fn run_visup(home: &Path, cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let mut cmd = Command::new(visup_bin());
    cmd.env("VIS_HOME", home)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .env_remove("VISUP_DIST_SERVER")
        .env_remove("VISUP_DIST_KEY")
        .env_remove("VISUP_ALLOW_UNSIGNED")
        .env_remove("VIS_AUTO_INSTALL")
        .current_dir(cwd)
        .args(args);
    let out = crate::run_cmd(&mut cmd).expect("chạy visup");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn compile_vis_stub(dir: &Path, version: &str) -> PathBuf {
    std::fs::create_dir_all(dir).expect("mkdir stub");
    let src = dir.join("stub.rs");
    let bin = dir.join(vis_name());
    let code = format!(
        r#"fn main() {{
    println!("vis-stub {version}");
}}"#
    );
    std::fs::write(&src, code).expect("write stub");
    let mut rustc = Command::new("rustc");
    rustc.arg("-O").arg("-o").arg(&bin).arg(&src);
    let out = crate::run_cmd(&mut rustc).expect("chạy rustc");
    assert!(
        out.status.success(),
        "rustc stub thất bại: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    bin
}

fn make_tar_gz_py(out: &Path, entries: &[(&str, &[u8], u32)]) {
    let td = out
        .parent()
        .unwrap()
        .join(format!(".tgz-st880c-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&td);
    for (name, data, _mode) in entries {
        let p = td.join(name);
        if let Some(par) = p.parent() {
            std::fs::create_dir_all(par).unwrap();
        }
        std::fs::write(&p, data).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(*_mode));
        }
    }
    let status = Command::new("python3")
        .arg("-c")
        .arg(
            "import tarfile,os,sys\nout,root=sys.argv[1],sys.argv[2]\nwith tarfile.open(out,'w:gz') as tf:\n  for base,dirs,files in os.walk(root):\n    for n in sorted(dirs+files):\n      p=os.path.join(base,n)\n      arc=os.path.relpath(p,root).replace('\\\\','/')\n      ti=tf.gettarinfo(p,arc)\n      ti.uid=0;ti.gid=0;ti.uname='';ti.gname='';ti.mtime=0\n      if ti.isfile():\n        with open(p,'rb') as f: tf.addfile(ti,f)\n      else:\n        tf.addfile(ti)\n",
        )
        .arg(out)
        .arg(&td)
        .status()
        .unwrap();
    assert!(status.success());
    let _ = std::fs::remove_dir_all(&td);
}

/// Tạo archive `vis-<ver>-<target>.tar.gz` chứa stub `bin/vis` in kết quả.
fn make_release_archive(root: &Path, tag: &str, ver: &str) -> (PathBuf, String, String) {
    let target = host_target();
    let stub = compile_vis_stub(&root.join(format!("stub-{tag}-{ver}")), ver);
    let stub_bytes = std::fs::read(&stub).unwrap();
    let archive_name = format!("vis-{ver}-{target}.tar.gz");
    let archive_path = root.join(&archive_name);
    let sums = format!("{}  bin/{}\n", sha256_hex_bytes(&stub_bytes), vis_name());
    make_tar_gz_py(
        &archive_path,
        &[
            (&format!("bin/{}", vis_name()), &stub_bytes, 0o755),
            ("SHA256SUMS", sums.as_bytes(), 0o644),
        ],
    );
    let bytes = std::fs::read(&archive_path).unwrap();
    let sha = sha256_hex_bytes(&bytes);
    (archive_path, archive_name, sha)
}

/// Manifest channel2 với URL trỏ về `base` (mock server).
fn manifest2(base: &str, ver: &str, archive_name: &str, sha: &str, size: usize) -> String {
    let target = host_target();
    let visup_file = visup_name();
    format!(
        r#"{{"format":"visup-channel2","channel":"stable","version":"{ver}","targets":{{"{target}":{{"vis":{{"url":"{base}/dl/{archive_name}","archive":"{archive_name}","sha256":"{sha}","size":{size}}},"visup":{{"url":"{base}/dl/{visup_file}","file":"{visup_file}","sha256":"{zeros}","size":1}}}}}}}}"#,
        zeros = "00".repeat(32)
    )
}

fn serve_once(listener: TcpListener, responses: Vec<Vec<u8>>) {
    thread::spawn(move || {
        for resp in responses {
            if let Ok((mut s, _)) = listener.accept() {
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                let _ = s.write_all(&resp);
                let _ = s.flush();
            }
        }
    });
}

fn http_resp(status: u16, body: &[u8], ctype: &str) -> Vec<u8> {
    let mut h = format!(
        "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nContent-Type: {ctype}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    h.push_str("");
    let mut out = h.into_bytes();
    out.extend_from_slice(body);
    out
}

#[test]
fn install_online_version_va_channel_tu_channel2() {
    let home = tmp("install");
    let cwd = tmp("install-cwd");
    let (archive_path, archive_name, sha) = make_release_archive(&home, "a", "1.4.0");
    let arch_bytes = std::fs::read(&archive_path).unwrap();

    // 1) `visup install 1.4.0` → /v1.4.0/channel-stable.json + archive
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let manifest = manifest2(
        &format!("{base}/v1.4.0"),
        "1.4.0",
        &archive_name,
        &sha,
        arch_bytes.len(),
    );
    serve_once(
        listener,
        vec![
            http_resp(200, manifest.as_bytes(), "application/json"),
            http_resp(200, &arch_bytes, "application/octet-stream"),
        ],
    );
    let (c, o, e) = run_visup(
        &home,
        &cwd,
        &[
            "install",
            "1.4.0",
            "--dist-server",
            &base,
            "--allow-unsigned",
        ],
    );
    assert_eq!(c, 0, "install 1.4.0: {e}\n{o}");
    assert!(
        o.contains("đã cài") && o.contains("1.4.0"),
        "thông báo cài: {o}"
    );
    let (c, o, e) = run_visup(&home, &cwd, &["verify", "1.4.0"]);
    assert_eq!(c, 0, "verify 1.4.0: {e}\n{o}");
    let (c, o, _e) = run_visup(&home, &cwd, &["default"]);
    assert_eq!(c, 0);
    assert_eq!(o.trim(), "1.4.0", "install tự đặt default: {o}");

    // 2) `visup install stable` khi đã có đúng bản → idempotent, ghi channels/stable
    let listener2 = TcpListener::bind("127.0.0.1:0").unwrap();
    let base2 = format!(
        "http://127.0.0.1:{}",
        listener2.local_addr().unwrap().port()
    );
    let manifest2_s = manifest2(&base2, "1.4.0", &archive_name, &sha, arch_bytes.len());
    serve_once(
        listener2,
        vec![http_resp(200, manifest2_s.as_bytes(), "application/json")],
    );
    let (c, o, e) = run_visup(
        &home,
        &cwd,
        &[
            "install",
            "stable",
            "--dist-server",
            &base2,
            "--allow-unsigned",
        ],
    );
    assert_eq!(c, 0, "install stable idempotent: {e}\n{o}");
    assert_eq!(
        std::fs::read_to_string(home.join("channels").join("stable"))
            .unwrap_or_default()
            .trim(),
        "1.4.0"
    );
    let (c, o, _e) = run_visup(&home, &cwd, &["default"]);
    assert_eq!(c, 0);
    assert_eq!(o.trim(), "1.4.0");

    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&cwd);
}

#[test]
fn check_va_update_idempotent_khong_404() {
    let home = tmp("check");
    let cwd = tmp("check-cwd");
    let (archive_path, archive_name, sha) = make_release_archive(&home, "b", "1.4.0");
    let arch_bytes = std::fs::read(&archive_path).unwrap();

    // cài 1.4.0 từ mock
    let l0 = TcpListener::bind("127.0.0.1:0").unwrap();
    let base0 = format!("http://127.0.0.1:{}", l0.local_addr().unwrap().port());
    let m0 = manifest2(
        &format!("{base0}/v1.4.0"),
        "1.4.0",
        &archive_name,
        &sha,
        arch_bytes.len(),
    );
    serve_once(
        l0,
        vec![
            http_resp(200, m0.as_bytes(), "application/json"),
            http_resp(200, &arch_bytes, "application/octet-stream"),
        ],
    );
    let (c, _o, e) = run_visup(
        &home,
        &cwd,
        &[
            "install",
            "1.4.0",
            "--dist-server",
            &base0,
            "--allow-unsigned",
        ],
    );
    assert_eq!(c, 0, "install: {e}");

    // `visup check stable` → báo đã cài
    let l1 = TcpListener::bind("127.0.0.1:0").unwrap();
    let base1 = format!("http://127.0.0.1:{}", l1.local_addr().unwrap().port());
    let m1 = manifest2(&base1, "1.4.0", &archive_name, &sha, arch_bytes.len());
    serve_once(l1, vec![http_resp(200, m1.as_bytes(), "application/json")]);
    let (c, o, e) = run_visup(
        &home,
        &cwd,
        &[
            "check",
            "stable",
            "--dist-server",
            &base1,
            "--allow-unsigned",
        ],
    );
    assert_eq!(c, 0, "check: {e}\n{o}");
    assert!(o.contains("đã cài"), "check báo đã cài: {o}");

    // `visup update stable` → idempotent exit 0, không 404
    let l2 = TcpListener::bind("127.0.0.1:0").unwrap();
    let base2 = format!("http://127.0.0.1:{}", l2.local_addr().unwrap().port());
    let m2 = manifest2(&base2, "1.4.0", &archive_name, &sha, arch_bytes.len());
    serve_once(l2, vec![http_resp(200, m2.as_bytes(), "application/json")]);
    let (c, o, e) = run_visup(
        &home,
        &cwd,
        &[
            "update",
            "stable",
            "--dist-server",
            &base2,
            "--allow-unsigned",
        ],
    );
    assert_eq!(c, 0, "update idempotent: {e}\n{o}");
    assert!(
        o.contains("bản mới nhất") || o.contains("đã là"),
        "update idempotent thông báo: {o}"
    );

    // `visup update` không tham số khi default là số version đã cài → idempotent, không 404
    let (c, o, e) = run_visup(&home, &cwd, &["update"]);
    assert_eq!(c, 0, "update default version idempotent: {e}\n{o}");
    assert!(
        o.contains("idempotent") || o.contains("đã cài"),
        "thông báo idempotent: {o}"
    );

    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&cwd);
}

#[test]
fn self_update_tu_channel2() {
    let home = tmp("self-ch2");
    let cwd = tmp("self-cwd");
    let bin = home.join("bin").join(visup_name());
    std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
    crate::copy_exec(&visup_bin(), &bin).unwrap();
    let bin_bytes = std::fs::read(&bin).unwrap();
    let bin_sha = sha256_hex_bytes(&bin_bytes);
    let target = host_target();
    let archive_name = format!("vis-1.4.0-{target}.tar.gz");

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let visup_file = visup_name();
    let manifest = format!(
        r#"{{"format":"visup-channel2","channel":"stable","version":"1.4.0","targets":{{"{target}":{{"vis":{{"url":"{base}/dl/{archive_name}","archive":"{archive_name}","sha256":"{zeros}","size":1}},"visup":{{"url":"{base}/dl/{visup_file}","file":"{visup_file}","sha256":"{bin_sha}","size":{bin_len}}}}}}}}}"#,
        zeros = "00".repeat(32),
        bin_len = bin_bytes.len()
    );
    serve_once(
        listener,
        vec![
            http_resp(200, manifest.as_bytes(), "application/json"),
            http_resp(200, &bin_bytes, "application/octet-stream"),
        ],
    );
    let mut cmd = Command::new(&bin);
    cmd.env("VIS_HOME", &home)
        .env_remove("VISUP_DIST_SERVER")
        .env_remove("VISUP_DIST_KEY")
        .env_remove("VISUP_ALLOW_UNSIGNED")
        .current_dir(&cwd)
        .args(["self", "update", "--dist-server", &base, "--allow-unsigned"]);
    let out = crate::run_cmd(&mut cmd).expect("self update");
    assert_eq!(
        out.status.code().unwrap_or(-1),
        0,
        "self update channel2: {}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(bin.is_file(), "binary visup vẫn tồn tại sau self update");
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&cwd);
}

#[test]
fn doctor_va_version_net_sig() {
    let home = tmp("doctor");
    let cwd = tmp("doctor-cwd");
    let (c, o, e) = run_visup(&home, &cwd, &["--version"]);
    assert_eq!(c, 0, "--version: {e}");
    assert!(o.contains("visup "), "version phải in visup: {o}");
    if cfg!(feature = "net-sig") {
        assert!(o.contains("+net-sig"), "feature net-sig phải hiện: {o}");
    }

    let (c, o, e) = run_visup(&home, &cwd, &["doctor"]);
    assert_eq!(c, 0, "doctor: {e}\n{o}");
    assert!(o.contains("VIS_HOME="), "doctor in VIS_HOME: {o}");
    assert!(o.contains("shim:"), "doctor in shim: {o}");
    assert!(o.contains("toolchain:"), "doctor in toolchain: {o}");

    let (c, o, e) = run_visup(&home, &cwd, &["doctor", "--json"]);
    assert_eq!(c, 0, "doctor --json: {e}\n{o}");
    let o = o.trim();
    assert!(o.starts_with('{') && o.ends_with('}'), "doctor json: {o}");
    assert!(
        o.contains(&format!(
            "\"vis_home\":\"{}\"",
            home.to_string_lossy().replace('\\', "\\\\")
        )),
        "doctor json thiếu vis_home: {o}"
    );
    assert!(o.contains("\"net_sig\":"), "doctor json thiếu net_sig: {o}");
    assert!(o.contains("\"shim\":"), "doctor json thiếu shim: {o}");
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&cwd);
}

#[test]
fn auto_install_proxy_tu_vis_toml_channel() {
    let root = tmp("auto-ch");
    let home = root.join("vis-home");
    let proj = root.join("proj");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&proj).unwrap();
    let (archive_path, archive_name, sha) = make_release_archive(&root, "d", "1.4.0");
    let arch_bytes = std::fs::read(&archive_path).unwrap();
    std::fs::write(proj.join("vis.toml"), "[toolchain]\nvis = \"stable\"\n").unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::fs::write(
        home.join("settings.toml"),
        format!("auto_install = true\ndist_server = \"{base}\"\n"),
    )
    .unwrap();
    let manifest = manifest2(&base, "1.4.0", &archive_name, &sha, arch_bytes.len());
    serve_once(
        listener,
        vec![
            http_resp(200, manifest.as_bytes(), "application/json"),
            http_resp(200, &arch_bytes, "application/octet-stream"),
        ],
    );
    let shim_dir = root.join("shim");
    std::fs::create_dir_all(&shim_dir).unwrap();
    let shim = shim_dir.join(vis_name());
    if std::fs::hard_link(visup_bin(), &shim).is_err() {
        crate::copy_exec(&visup_bin(), &shim).expect("copy shim");
    }
    let mut cmd = Command::new(&shim);
    cmd.env("VIS_HOME", &home)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .env_remove("VISUP_DIST_SERVER")
        .env_remove("VIS_AUTO_INSTALL")
        .env("VISUP_ALLOW_UNSIGNED", "1")
        .current_dir(&proj)
        .arg("--version");
    let out = crate::run_cmd(&mut cmd).expect("chạy proxy");
    let code = out.status.code().unwrap_or(-1);
    let o = String::from_utf8_lossy(&out.stdout).to_string();
    let e = String::from_utf8_lossy(&out.stderr).to_string();
    assert_eq!(code, 0, "auto_install channel proxy: {e}\n{o}");
    assert!(
        o.contains("vis-stub 1.4.0"),
        "channel spec phải chạy được: {o}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn auto_install_proxy_tu_vis_toml() {
    let root = tmp("auto");
    let home = root.join("vis-home");
    let proj = root.join("proj");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&proj).unwrap();
    let (archive_path, archive_name, sha) = make_release_archive(&root, "c", "1.4.0");
    let arch_bytes = std::fs::read(&archive_path).unwrap();

    // vis.toml [toolchain] ghim 1.4.0 + settings auto_install = true
    std::fs::write(proj.join("vis.toml"), "[toolchain]\nvis = \"1.4.0\"\n").unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::fs::write(
        home.join("settings.toml"),
        format!("auto_install = true\ndist_server = \"{base}\"\n"),
    )
    .unwrap();
    let manifest = manifest2(
        &format!("{base}/v1.4.0"),
        "1.4.0",
        &archive_name,
        &sha,
        arch_bytes.len(),
    );
    serve_once(
        listener,
        vec![
            http_resp(200, manifest.as_bytes(), "application/json"),
            http_resp(200, &arch_bytes, "application/octet-stream"),
        ],
    );

    // proxy shim: hardlink/copy visup → vis
    let shim_dir = root.join("shim");
    std::fs::create_dir_all(&shim_dir).unwrap();
    let shim = shim_dir.join(vis_name());
    if std::fs::hard_link(visup_bin(), &shim).is_err() {
        crate::copy_exec(&visup_bin(), &shim).expect("copy shim");
    }
    let mut cmd = Command::new(&shim);
    cmd.env("VIS_HOME", &home)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .env_remove("VISUP_DIST_SERVER")
        .env_remove("VIS_AUTO_INSTALL")
        .env("VISUP_ALLOW_UNSIGNED", "1")
        .current_dir(&proj)
        .arg("--version");
    let out = crate::run_cmd(&mut cmd).expect("chạy proxy");
    let code = out.status.code().unwrap_or(-1);
    let o = String::from_utf8_lossy(&out.stdout).to_string();
    let e = String::from_utf8_lossy(&out.stderr).to_string();
    assert_eq!(code, 0, "auto_install proxy: {e}\n{o}");
    assert!(
        o.contains("vis-stub 1.4.0"),
        "proxy chạy toolchain tự tải: {o}"
    );
    assert!(e.contains("auto_install"), "thông báo auto_install: {e}");

    // Tắt auto_install ⇒ proxy từ chối với thông báo cài
    let home2 = root.join("vis-home2");
    std::fs::create_dir_all(&home2).unwrap();
    let mut cmd = Command::new(&shim);
    cmd.env("VIS_HOME", &home2)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .env_remove("VISUP_DIST_SERVER")
        .env_remove("VIS_AUTO_INSTALL")
        .env("VISUP_ALLOW_UNSIGNED", "1")
        .current_dir(&proj)
        .arg("--version");
    let out = crate::run_cmd(&mut cmd).expect("chạy proxy no-auto");
    let code = out.status.code().unwrap_or(-1);
    let e = String::from_utf8_lossy(&out.stderr).to_string();
    assert_eq!(
        code, 2,
        "thiếu toolchain không auto_install phải exit 2: {e}"
    );
    assert!(e.contains("visup install"), "gợi ý cài: {e}");

    let _ = std::fs::remove_dir_all(&root);
}

/// **ST-1264** — cache archive là symlink không được ghi xuyên sang nạn nhân.
#[cfg(unix)]
#[test]
fn st1264_cache_symlink_khong_ghi_de_nan_nhan() {
    let home = tmp("s7-symlink");
    let target = host_target();
    let ver = "1.4.0";
    let entries = super::net_update::archive_entries_for_release(ver);
    let refs = super::net_update::entries_as_refs(&entries);
    let archive_name = if target.contains("windows") {
        format!("vis-{ver}-{target}.zip")
    } else {
        format!("vis-{ver}-{target}.tar.gz")
    };
    let arc_path = home.join(&archive_name);
    if target.contains("windows") {
        super::net_update::make_zip_py(&arc_path, &refs);
    } else {
        super::net_update::make_tar_gz_py(&arc_path, &refs);
    }
    let archive_bytes = std::fs::read(&arc_path).unwrap();
    let sha = sha256_hex_bytes(&archive_bytes);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://127.0.0.1:{}", addr.port());
    let manifest = format!(
        r#"{{"format":"visup-channel2","channel":"stable","version":"{ver}","targets":{{"{target}":{{"vis":{{"url":"{base}/dl/{archive_name}","archive":"{archive_name}","sha256":"{sha}","size":{}}},"visup":{{"url":"{base}/dl/visup","file":"visup","sha256":"{zeros}","size":1}}}}}}}}"#,
        archive_bytes.len(),
        zeros = "00".repeat(32)
    );
    let responses = vec![
        super::net_update::http_resp(
            200,
            manifest.as_bytes(),
            &[("Content-Type", "application/json")],
        ),
        super::net_update::http_resp(
            200,
            &archive_bytes,
            &[("Content-Type", "application/octet-stream")],
        ),
    ];
    super::net_update::serve_once(listener, responses);
    let downloads = home.join("downloads");
    std::fs::create_dir_all(&downloads).unwrap();
    let victim = home.join("victim.txt");
    std::fs::write(&victim, b"VICTIM").unwrap();
    std::os::unix::fs::symlink(&victim, downloads.join(&archive_name)).unwrap();
    let (c, o, e) = crate::net_update::run_visup(
        &home,
        &[
            "update",
            "stable",
            "--dist-server",
            &base,
            "--allow-unsigned",
        ],
    );
    assert_ne!(c, 0, "ghi xuyên symlink phải bị từ chối: {o}{e}");
    assert_eq!(std::fs::read(&victim).unwrap(), b"VICTIM");
    assert!(
        std::fs::symlink_metadata(downloads.join(&archive_name))
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false),
        "symlink gốc phải nguyên vẹn"
    );
    let _ = std::fs::remove_dir_all(&home);
}
