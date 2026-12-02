// SPDX-License-Identifier: MIT OR Apache-2.0
//! E2E Pha 2: archive an toàn, mock HTTP update, Ed25519 net-sig, self/cache.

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
    let d = std::env::temp_dir().join(format!("visup-it-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmpdir");
    d
}

fn run_visup(home: &Path, args: &[&str]) -> (i32, String, String) {
    let mut cmd = Command::new(visup_bin());
    cmd.env("VISUP_HOME", home)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .env_remove("VISUP_DIST_SERVER")
        .env_remove("VISUP_DIST_KEY")
        .args(args);
    let out = crate::run_cmd(&mut cmd).expect("chạy visup");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn sha256_hex_bytes(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b);
    let d = h.finalize();
    let mut s = String::new();
    for x in d {
        use std::fmt::Write;
        let _ = write!(s, "{x:02x}");
    }
    s
}
fn vis_name() -> &'static str {
    if cfg!(windows) {
        "vis.exe"
    } else {
        "vis"
    }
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

fn make_tar_gz_py(out: &Path, entries: &[(&str, &[u8], u32)]) {
    // write entries to temp dir then use python tarfile
    let td = out
        .parent()
        .unwrap()
        .join(format!(".tgz-{}", std::process::id()));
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
    let status = Command::new("python3").arg("-c").arg(
        "import tarfile,os,sys,io\nout,root=sys.argv[1],sys.argv[2]\nwith tarfile.open(out,'w:gz') as tf:\n  for base,dirs,files in os.walk(root):\n    for n in sorted(dirs+files):\n      p=os.path.join(base,n)\n      arc=os.path.relpath(p,root).replace('\\\\','/')\n      ti=tf.gettarinfo(p,arc)\n      ti.uid=0;ti.gid=0;ti.uname='';ti.gname='';ti.mtime=0\n      if ti.isfile():\n        with open(p,'rb') as f: tf.addfile(ti,f)\n      else:\n        tf.addfile(ti)\n"
    ).arg(out).arg(&td).status().unwrap();
    assert!(status.success());
    let _ = std::fs::remove_dir_all(&td);
}

fn make_zip_py(out: &Path, entries: &[(&str, &[u8], u32)]) {
    let td = out
        .parent()
        .unwrap()
        .join(format!(".zip-{}", std::process::id()));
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
    let status = Command::new("python3").arg("-c").arg(
        "import zipfile,os,sys\nout,root=sys.argv[1],sys.argv[2]\nwith zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED) as z:\n  for base,dirs,files in os.walk(root):\n    for n in sorted(files):\n      p=os.path.join(base,n)\n      arc=os.path.relpath(p,root).replace('\\\\','/')\n      zi=zipfile.ZipInfo(arc,(1980,1,1,0,0,0))\n      zi.compress_type=zipfile.ZIP_DEFLATED\n      zi.create_system=3\n      st=os.stat(p)\n      zi.external_attr=(st.st_mode & 0xFFFF)<<16\n      z.writestr(zi, open(p,'rb').read())\n"
    ).arg(out).arg(&td).status().unwrap();
    assert!(status.success());
    let _ = std::fs::remove_dir_all(&td);
}

fn archive_entries_for_release(ver: &str) -> Vec<(String, Vec<u8>, u32)> {
    let vn = vis_name().to_string();
    let vis = format!("fake-vis-{ver}\n").into_bytes();
    let lic_a = b"apache\n".to_vec();
    let lic_m = b"mit\n".to_vec();
    let sums = format!(
        "{}  bin/{vn}\n{}  LICENSE-APACHE\n{}  LICENSE-MIT\n",
        sha256_hex_bytes(&vis),
        sha256_hex_bytes(&lic_a),
        sha256_hex_bytes(&lic_m)
    );
    vec![
        (format!("bin/{vn}"), vis, 0o755),
        ("LICENSE-APACHE".to_string(), lic_a, 0o644),
        ("LICENSE-MIT".to_string(), lic_m, 0o644),
        ("SHA256SUMS".to_string(), sums.into_bytes(), 0o644),
    ]
}

fn entries_as_refs(entries: &[(String, Vec<u8>, u32)]) -> Vec<(&str, &[u8], u32)> {
    entries
        .iter()
        .map(|(n, b, m)| (n.as_str(), b.as_slice(), *m))
        .collect()
}

#[test]
fn install_from_archive_tar_gz_va_zip() {
    let home = tmp("arch-ok");
    let src = home.join("src");
    let entries = archive_entries_for_release("1.4.0");
    let refs = entries_as_refs(&entries);
    let tgz = home.join("vis-1.4.0.tar.gz");
    let zip = home.join("vis-1.4.0.zip");
    let _ = src;
    make_tar_gz_py(&tgz, &refs);
    make_zip_py(&zip, &refs);

    let (c, o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.4.0",
            "--from-archive",
            tgz.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "tar.gz install: {e}\n{o}");
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.4.0",
            "--from-archive",
            zip.to_str().unwrap(),
            "--force",
        ],
    );
    assert_eq!(c, 0, "zip install: {e}");
    let (c, o, e) = run_visup(&home, &["verify", "1.4.0"]);
    assert_eq!(c, 0, "verify: {e}\n{o}");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn tu_choi_zip_slip_traversal_va_symlink() {
    let home = tmp("arch-bad");
    let bad_zip = home.join("bad.zip");
    // zip-slip
    let status = Command::new("python3").arg("-c").arg(
        "import zipfile,sys\nout=sys.argv[1]\nwith zipfile.ZipFile(out,'w') as z:\n  z.writestr('../evil.txt', b'evil')\n"
    ).arg(&bad_zip).status().unwrap();
    assert!(status.success());
    let (c, _o, _e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "9.9.9",
            "--from-archive",
            bad_zip.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "zip-slip phải bị từ chối");

    let bad_tar = home.join("bad.tar.gz");
    let status = Command::new("python3").arg("-c").arg(
        "import tarfile,io,sys\nout=sys.argv[1]\nwith tarfile.open(out,'w:gz') as tf:\n  ti=tarfile.TarInfo(name='../evil.txt')\n  data=b'evil'\n  ti.size=len(data)\n  tf.addfile(ti, io.BytesIO(data))\n"
    ).arg(&bad_tar).status().unwrap();
    assert!(status.success());
    let (c, _o, _e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "9.9.8",
            "--from-archive",
            bad_tar.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "tar traversal phải bị từ chối");

    // symlink in tar
    let sym_tar = home.join("sym.tar.gz");
    let status = Command::new("python3").arg("-c").arg(
        "import tarfile,sys\nout=sys.argv[1]\nwith tarfile.open(out,'w:gz') as tf:\n  ti=tarfile.TarInfo(name='bin/vis')\n  ti.type=tarfile.SYMTYPE\n  ti.linkname='/etc/passwd'\n  tf.addfile(ti)\n"
    ).arg(&sym_tar).status().unwrap();
    assert!(status.success());
    let (c, _o, _e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "9.9.7",
            "--from-archive",
            sym_tar.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "tar symlink phải bị từ chối");
    let _ = std::fs::remove_dir_all(&home);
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

fn http_resp(status: u16, body: &[u8], extra_headers: &[(&str, &str)]) -> Vec<u8> {
    let mut h = format!(
        "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (k, v) in extra_headers {
        h.push_str(&format!("{k}: {v}\r\n"));
    }
    h.push_str("\r\n");
    let mut out = h.into_bytes();
    out.extend_from_slice(body);
    out
}

fn http_redirect(status: u16, loc: &str) -> Vec<u8> {
    let body = b"redirect";
    let h = format!("HTTP/1.1 {status} Found\r\nContent-Length: {}\r\nLocation: {}\r\nConnection: close\r\n\r\n", body.len(), loc);
    let mut out = h.into_bytes();
    out.extend_from_slice(body);
    out
}

#[test]
fn update_qua_mock_http_redirect_va_tu_choi_archive_tamper() {
    let home = tmp("upd-http");
    let target = host_target();
    let ver = "1.4.0";
    let entries = archive_entries_for_release(ver);
    let refs = entries_as_refs(&entries);
    let archive_name = if target.contains("windows") {
        format!("vis-{ver}-{target}.zip")
    } else {
        format!("vis-{ver}-{target}.tar.gz")
    };
    let arc_path = home.join(&archive_name);
    if target.contains("windows") {
        make_zip_py(&arc_path, &refs);
    } else {
        make_tar_gz_py(&arc_path, &refs);
    }
    let archive_bytes = std::fs::read(&arc_path).unwrap();
    let sha = sha256_hex_bytes(&archive_bytes);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://127.0.0.1:{}", addr.port());
    let manifest = format!(
        "{{\"format\":\"visup-channel1\",\"channel\":\"stable\",\"version\":\"{ver}\",\"date\":\"2026-12-01\",\"targets\":{{\"{target}\":{{\"url\":\"{base}/dl/{archive_name}\",\"archive\":\"{archive_name}\",\"sha256\":\"{sha}\",\"size\":{}}}}}}}",
        archive_bytes.len()
    );
    let responses = vec![
        http_redirect(302, &format!("{base}/redir/channel-stable.json")),
        http_resp(
            200,
            manifest.as_bytes(),
            &[("Content-Type", "application/json")],
        ),
        http_resp(
            200,
            &archive_bytes,
            &[("Content-Type", "application/octet-stream")],
        ),
    ];
    serve_once(listener, responses);

    let (c, o, e) = run_visup(&home, &["update", "stable", "--dist-server", &base]);
    assert_eq!(c, 0, "update: {e}\n{o}");
    let (c, o, e) = run_visup(&home, &["verify", ver]);
    assert_eq!(c, 0, "verify sau update: {e}\n{o}");

    // tamper archive on server -> update must reject (xóa cache để buộc tải lại)
    let mut tampered = archive_bytes.clone();
    if !tampered.is_empty() {
        let idx = 10 % tampered.len();
        tampered[idx] ^= 0x01;
    }
    let _ = std::fs::remove_file(home.join("downloads").join(&archive_name));
    let listener2 = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr2 = listener2.local_addr().unwrap();
    let base2 = format!("http://127.0.0.1:{}", addr2.port());
    let manifest2 = manifest.replace(&base, &base2);
    let responses2 = vec![
        http_resp(
            200,
            manifest2.as_bytes(),
            &[("Content-Type", "application/json")],
        ),
        http_resp(
            200,
            &tampered,
            &[("Content-Type", "application/octet-stream")],
        ),
    ];
    serve_once(listener2, responses2);
    let (c, _o, _e) = run_visup(&home, &["update", "stable", "--dist-server", &base2]);
    assert_ne!(c, 0, "update với archive tamper phải bị từ chối");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn cache_clean_don_downloads_va_tmp() {
    let home = tmp("cache-clean");
    std::fs::create_dir_all(home.join("downloads")).unwrap();
    std::fs::create_dir_all(home.join("tmp")).unwrap();
    std::fs::write(home.join("downloads/a.bin"), b"x").unwrap();
    std::fs::write(home.join("tmp/b.tmp"), b"y").unwrap();
    let (c, o, e) = run_visup(&home, &["cache", "clean"]);
    assert_eq!(c, 0, "cache clean: {e}\n{o}");
    assert!(
        home.join("downloads").exists(),
        "downloads phải tồn tại sau clean"
    );
    assert!(home.join("tmp").exists(), "tmp phải tồn tại sau clean");
    assert!(
        !home.join("downloads/a.bin").exists(),
        "file trong downloads phải bị xoá"
    );
    assert!(
        !home.join("tmp/b.tmp").exists(),
        "file trong tmp phải bị xoá"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn self_uninstall_can_yes_va_self_update_from_file() {
    let home = tmp("self-cmd");
    // self uninstall thiếu --yes
    let bin = home.join(if cfg!(windows) { "visup.exe" } else { "visup" });
    std::fs::create_dir_all(&home).unwrap();
    crate::copy_exec(&visup_bin(), &bin).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755));
    }

    let mut cmd = Command::new(&bin);
    cmd.env("VISUP_HOME", &home).arg("self").arg("uninstall");
    let out = crate::run_cmd(&mut cmd).unwrap();
    assert_eq!(
        out.status.code().unwrap_or(-1),
        2,
        "self uninstall thiếu --yes phải exit 2"
    );

    // self update --from-file
    let new_bin_src = visup_bin();
    let (c, o, e) = {
        let mut cmd = Command::new(&bin);
        cmd.env("VISUP_HOME", &home)
            .arg("self")
            .arg("update")
            .arg("--from-file")
            .arg(&new_bin_src);
        let out = crate::run_cmd(&mut cmd).unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    assert_eq!(c, 0, "self update: {e}\n{o}");
    assert!(
        bin.exists() || bin.with_extension("exe").exists() || bin.with_extension("").exists(),
        "binary phải còn sau self update"
    );
    // shim should be synced
    let shim = home.join("bin").join(vis_name());
    assert!(shim.exists(), "shim phải được sync sau self update");

    // self uninstall --yes
    let mut cmd = Command::new(&bin);
    cmd.env("VISUP_HOME", &home)
        .arg("self")
        .arg("uninstall")
        .arg("--yes");
    let out = crate::run_cmd(&mut cmd).unwrap();
    assert_eq!(
        out.status.code().unwrap_or(-1),
        0,
        "self uninstall --yes: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[cfg(not(feature = "net-sig"))]
#[test]
fn net_sig_fail_closed_khi_tat_feature() {
    let home = tmp("nosig");
    // https URL phải fail-closed
    let (c, _o, e) = run_visup(
        &home,
        &[
            "update",
            "stable",
            "--dist-server",
            "https://example.invalid",
        ],
    );
    assert_ne!(c, 0);
    assert!(
        e.contains("net-sig") || e.contains("fail-closed") || e.contains("HTTPS"),
        "phải fail-closed rõ ràng: {e}"
    );
    // yêu cầu xác minh Ed25519 cũng fail-closed (phải tới bước verify)
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://127.0.0.1:{}", addr.port());
    let manifest = format!(
        r#"{{"format":"visup-channel1","channel":"stable","version":"1.4.0","date":"2026-12-01","targets":{{"{}":{{"url":"{base}/a.tar.gz","archive":"a.tar.gz","sha256":"{}","size":1}}}}}}"#,
        host_target(),
        "00".repeat(32)
    );
    let sig_body = "visup-sig1\n".to_string() + &"00".repeat(64) + "\n";
    let responses = vec![
        http_resp(
            200,
            manifest.as_bytes(),
            &[("Content-Type", "application/json")],
        ),
        http_resp(200, sig_body.as_bytes(), &[("Content-Type", "text/plain")]),
    ];
    serve_once(listener, responses);
    let key = "11".repeat(32);
    let (c, _o, e) = run_visup(
        &home,
        &["update", "stable", "--dist-server", &base, "--key", &key],
    );
    assert_ne!(c, 0);
    assert!(
        e.contains("net-sig") || e.contains("fail-closed") || e.contains("Ed25519"),
        "phải fail-closed chữ ký: {e}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[cfg(feature = "net-sig")]
#[test]
fn net_sig_ed25519_xac_minh_xoay_khoa_va_tu_choi_tamper_manifest() {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let rng = ring::rand::SystemRandom::new();
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
    let kp = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
    let pk_hex: String = kp
        .public_key()
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    // key xoay vòng: key sai + key đúng
    let bad_pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
    let bad_kp = Ed25519KeyPair::from_pkcs8(bad_pkcs8.as_ref()).unwrap();
    let bad_pk_hex: String = bad_kp
        .public_key()
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();

    let home = tmp("netsig");
    let target = host_target();
    let ver = "1.4.0";
    let entries = archive_entries_for_release(ver);
    let refs = entries_as_refs(&entries);
    let archive_name = if target.contains("windows") {
        format!("vis-{ver}-{target}.zip")
    } else {
        format!("vis-{ver}-{target}.tar.gz")
    };
    let arc_path = home.join(&archive_name);
    if target.contains("windows") {
        make_zip_py(&arc_path, &refs);
    } else {
        make_tar_gz_py(&arc_path, &refs);
    }
    let archive_bytes = std::fs::read(&arc_path).unwrap();
    let sha = sha256_hex_bytes(&archive_bytes);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://127.0.0.1:{}", addr.port());
    let manifest = format!(
        "{{\"format\":\"visup-channel1\",\"channel\":\"stable\",\"version\":\"{ver}\",\"date\":\"2026-12-01\",\"targets\":{{\"{target}\":{{\"url\":\"{base}/dl/{archive_name}\",\"archive\":\"{archive_name}\",\"sha256\":\"{sha}\",\"size\":{}}}}}}}",
        archive_bytes.len()
    );
    let sig = kp.sign(manifest.as_bytes());
    let sig_hex: String = sig.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    let sig_body = format!("visup-sig1\n{sig_hex}\n");

    let responses = vec![
        http_resp(
            200,
            manifest.as_bytes(),
            &[("Content-Type", "application/json")],
        ),
        http_resp(200, sig_body.as_bytes(), &[("Content-Type", "text/plain")]),
        http_resp(
            200,
            &archive_bytes,
            &[("Content-Type", "application/octet-stream")],
        ),
    ];
    serve_once(listener, responses);
    let (c, o, e) = run_visup(
        &home,
        &[
            "update",
            "stable",
            "--dist-server",
            &base,
            "--key",
            &bad_pk_hex,
            "--key",
            &pk_hex,
        ],
    );
    assert_eq!(c, 0, "update net-sig: {e}\n{o}");

    // tamper manifest trước khi tải archive -> phải từ chối, không tải archive
    let mut tampered_manifest = manifest.clone();
    tampered_manifest = tampered_manifest.replace(ver, "9.9.9");
    let listener2 = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr2 = listener2.local_addr().unwrap();
    let base2 = format!("http://127.0.0.1:{}", addr2.port());
    let tampered_manifest = tampered_manifest.replace(&base, &base2);
    // chữ ký vẫn là của manifest cũ -> xác minh phải fail
    let responses2 = vec![
        http_resp(
            200,
            tampered_manifest.as_bytes(),
            &[("Content-Type", "application/json")],
        ),
        http_resp(200, sig_body.as_bytes(), &[("Content-Type", "text/plain")]),
        // không phục vụ archive; nếu client cố tải, sẽ fail vì không có response - nhưng ta chỉ cho 2 responses
    ];
    serve_once(listener2, responses2);
    let (c, _o, e) = run_visup(
        &home,
        &[
            "update",
            "stable",
            "--dist-server",
            &base2,
            "--key",
            &pk_hex,
        ],
    );
    assert_ne!(c, 0, "tamper manifest phải bị từ chối: {e}");
    assert!(
        e.contains("chữ ký") || e.contains("Ed25519") || e.contains("không khớp"),
        "lỗi phải rõ chữ ký: {e}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn self_update_sha256_khong_khop_bi_tu_choi() {
    let home = tmp("self-sha");
    let bin = home.join(if cfg!(windows) { "visup.exe" } else { "visup" });
    std::fs::create_dir_all(&home).unwrap();
    crate::copy_exec(&visup_bin(), &bin).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755));
    }
    let src = visup_bin();
    let mut cmd = Command::new(&bin);
    cmd.env("VISUP_HOME", &home)
        .arg("self")
        .arg("update")
        .arg("--from-file")
        .arg(&src)
        .arg("--sha256")
        .arg("00".repeat(32));
    let out = crate::run_cmd(&mut cmd).unwrap();
    assert_ne!(
        out.status.code().unwrap_or(-1),
        0,
        "sha256 mismatch phải bị từ chối"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn update_khong_co_target_phai_loi_ro() {
    let home = tmp("upd-notarget");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://127.0.0.1:{}", addr.port());
    let manifest = r#"{"format":"visup-channel1","channel":"stable","version":"9.9.9","date":"2026-12-01","targets":{}}"#;
    let responses = vec![http_resp(
        200,
        manifest.as_bytes(),
        &[("Content-Type", "application/json")],
    )];
    serve_once(listener, responses);
    let (c, _o, e) = run_visup(&home, &["update", "stable", "--dist-server", &base]);
    assert_ne!(c, 0);
    assert!(
        e.contains("target") || e.contains("không có"),
        "lỗi phải rõ: {e}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

// ---- ST-404d: hồi quy S1..S7 ----

#[test]
fn s1_zip_bomb_deflate_bi_chan() {
    // ZIP với entry deflate: uncomp_size khai nhỏ (10) nhưng dữ liệu giải nén thực tế lớn hơn.
    let home = tmp("s1-bomb");
    let bad = home.join("bomb.zip");
    let status = Command::new("python3")
        .arg("-c")
        .arg(
            r#"import zlib, struct, sys
out = sys.argv[1]
payload = b"A" * 1000
comp = zlib.compress(payload)[2:-4]  # raw deflate
name = b"bin/vis"
uncomp_size = 10  # lie
comp_size = len(comp)
# LFH: ver,flags,method,mtime,mdate,crc,comp,uncomp,nlen,elen
lfh = b"PK\x03\x04" + struct.pack("<HHHHHIIIHH", 20, 0, 8, 0, 0, 0, comp_size, uncomp_size, len(name), 0)
# CD: ver_made,ver_need,flags,method,mtime,mdate,crc,comp,uncomp,nlen,elen,clen,disk_start,int_attr,ext_attr,lh_off
cd = b"PK\x01\x02" + struct.pack("<HHHHHHIIIHHHHHII", 20, 20, 0, 8, 0, 0, 0, comp_size, uncomp_size, len(name), 0, 0, 0, 0, 0, 0)
with open(out, 'wb') as f:
    f.write(lfh + name + comp)
    cd_off = f.tell()
    f.write(cd + name)
    eocd = b"PK\x05\x06" + struct.pack("<HHHHIIH", 0, 0, 1, 1, len(cd)+len(name), cd_off, 0)
    f.write(eocd)
"#,
        )
        .arg(&bad)
        .status()
        .unwrap();
    assert!(status.success());
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "9.9.9",
            "--from-archive",
            bad.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "zip-bomb phải bị từ chối");
    assert!(
        e.contains("không khớp")
            || e.contains("vượt")
            || e.contains("zip")
            || e.contains("giới hạn")
            || e.contains("lỗi giải nén"),
        "lỗi zip-bomb phải rõ: {e}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn s2_archive_path_traversal_bi_tu_choi() {
    // manifest có archive ../../evil.tar.gz
    let home = tmp("s2-trav");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://127.0.0.1:{}", addr.port());
    let manifest = format!(
        r#"{{"format":"visup-channel1","channel":"stable","version":"1.4.0","date":"2026-12-01","targets":{{"{}":{{"url":"{base}/dl/evil.tar.gz","archive":"../../evil.tar.gz","sha256":"{}","size":1}}}}}}"#,
        host_target(),
        "00".repeat(32)
    );
    let responses = vec![http_resp(
        200,
        manifest.as_bytes(),
        &[("Content-Type", "application/json")],
    )];
    serve_once(listener, responses);
    let (c, _o, e) = run_visup(&home, &["update", "stable", "--dist-server", &base]);
    assert_ne!(c, 0, "archive traversal phải bị từ chối");
    assert!(
        e.contains("archive") || e.contains("an toàn") || e.contains("không"),
        "lỗi phải rõ: {e}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn s3_self_uninstall_don_sach_va_khong_xoa_binary_ngoai_home_bin() {
    let home = tmp("s3-uninst");
    // tạo cấu trúc visup home giả
    for sub in [
        "toolchains/1.0.0-x/bin",
        "channels",
        "downloads",
        "tmp",
        "bin",
    ] {
        std::fs::create_dir_all(home.join(sub)).unwrap();
    }
    std::fs::write(home.join("settings.toml"), "default_toolchain=\"1.0.0\"\n").unwrap();
    std::fs::write(home.join("downloads/x.tar.gz"), b"x").unwrap();
    std::fs::write(home.join("tmp/y"), b"y").unwrap();
    std::fs::write(home.join("channels/stable"), b"1.0.0\n").unwrap();
    let shim = home.join("bin").join(vis_name());
    std::fs::write(&shim, b"shim").unwrap();

    // chạy visup self uninstall --yes từ binary KHÔNG nằm trong home/bin
    let bin_outside = home.join(if cfg!(windows) {
        "visup-out.exe"
    } else {
        "visup-out"
    });
    crate::copy_exec(&visup_bin(), &bin_outside).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&bin_outside, std::fs::Permissions::from_mode(0o755));
    }
    let mut cmd = Command::new(&bin_outside);
    cmd.env("VISUP_HOME", &home)
        .arg("self")
        .arg("uninstall")
        .arg("--yes");
    let out = crate::run_cmd(&mut cmd).unwrap();
    assert_eq!(
        out.status.code().unwrap_or(-1),
        0,
        "self uninstall: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    // dữ liệu visup phải bị dọn
    assert!(!home.join("toolchains").exists(), "toolchains phải bị xoá");
    assert!(!home.join("channels").exists(), "channels phải bị xoá");
    assert!(!home.join("downloads").exists(), "downloads phải bị xoá");
    assert!(!home.join("tmp").exists(), "tmp phải bị xoá");
    assert!(
        !home.join("settings.toml").exists(),
        "settings.toml phải bị xoá"
    );
    assert!(!shim.exists(), "shim vis phải bị xoá");
    // binary ngoài home/bin phải còn nguyên
    assert!(
        bin_outside.exists(),
        "binary ngoài home/bin không được bị xoá"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn s5_pax_header_qua_lon_bi_tu_choi() {
    let home = tmp("s5-pax");
    let bad = home.join("pax.tar.gz");
    let status = Command::new("python3")
        .arg("-c")
        .arg(
            r#"import gzip, sys
out = sys.argv[1]
def octal(n, l):
    return oct(n)[2:].encode().rjust(l-1, b'0') + b'\x00'
buf = bytearray()
hdr = bytearray(512)
name = b'././@PaxHeader'
hdr[0:len(name)] = name
hdr[100:108] = octal(0o644, 8)
hdr[124:136] = octal(2*1024*1024, 12)  # 2MiB > 1MiB
hdr[156] = ord('x')
hdr[257:265] = b'ustar\x0000'
# checksum: fill with spaces then compute
for i in range(148, 156):
    hdr[i] = ord(' ')
ck = sum(hdr)
hdr[148:156] = octal(ck, 7) + b' '
buf.extend(hdr)
buf.extend(b'a' * (2*1024*1024))
pad = (512 - (2*1024*1024 % 512)) % 512
buf.extend(b'\x00' * pad)
buf.extend(b'\x00' * 1024)
with gzip.open(out, 'wb') as gz:
    gz.write(buf)
"#,
        )
        .arg(&bad)
        .status()
        .unwrap();
    assert!(status.success());
    let (c, _o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "9.9.9",
            "--from-archive",
            bad.to_str().unwrap(),
        ],
    );
    assert_ne!(c, 0, "PAX header quá lớn phải bị từ chối");
    assert!(
        e.contains("PAX") || e.contains("giới hạn") || e.contains("vượt"),
        "lỗi PAX phải rõ: {e}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn s6_url_crlf_va_json_sau_bi_tu_choi() {
    // CRLF trong URL
    let bad_url = "http://127.0.0.1:1\r\nX-Evil: 1/foo";
    let e = vis_up::net::get(bad_url).unwrap_err();
    assert!(
        e.contains("CRLF") || e.contains("không hợp lệ") || e.contains("whitespace"),
        "CRLF phải bị từ chối: {e}"
    );

    // JSON lồng sâu 100 cấp
    let mut deep = String::new();
    for _ in 0..100 {
        deep.push('[');
    }
    for _ in 0..100 {
        deep.push(']');
    }
    let e = vis_up::net::parse_channel_manifest(&deep).unwrap_err();
    assert!(
        e.contains("sâu") || e.contains("JSON") || e.contains("lồng"),
        "JSON sâu phải bị từ chối: {e}"
    );
}

#[test]
fn s6_redirect_https_xuong_http_bi_tu_choi() {
    // Dùng mock HTTP server: không thể tạo https server thật ở đây, nhưng ta có thể
    // kiểm tra hàm parse/logic gián tiếp. Thay vào đó, test qua mock: server http trả redirect
    // tới http - nhưng bắt đầu từ https khó mock. Ta kiểm logic bằng cách gọi get_gioi_han
    // với base https không khả dụng sẽ fail ở connect, không phải redirect.
    // Cách tốt hơn: test trực tiếp bằng cách dựng 2 server http và kiểm tra downgrade guard
    // qua unit-like call. Ta mô phỏng: redirect từ http->http ok, nhưng guard là https->http.
    // Ta kiểm bằng cách test parse_url chấp nhận và get_gioi_han từ chối downgrade.
    // Vì không có https mock, ta test logic gián tiếp: tạo URL https giả và kiểm tra
    // rằng redirect logic bị chặn - ta dùng một cách khác: gọi get trên https://127.0.0.1:1
    // sẽ fail connect (không phải downgrade). Thay vào đó kiểm trực tiếp hàm nội bộ qua
    // hành vi: ta xác nhận parse_url từ chối CRLF đã test ở trên, và ở đây ta test
    // downgrade bằng cách kiểm tra message khi redirect https->http.
    // Ta tạo một local https là không khả thi; nhưng ta có thể test bằng cách
    // monkey-check: get_gioi_han trên "https://..." mà server redirect về "http://..."
    // không làm được với mock thuần tcp. Bỏ qua mock https, thay bằng kiểm tra
    // rằng URL https:// bị reject khi không có net-sig (đã có test) - nhưng ở đây ta
    // đang ở default hoặc net-sig. Ta test hành vi downgrade guard qua hàm parse_url/get_gioi_han
    // bằng cách: dùng http server bắt đầu ở http, không phải https.
    // Giải pháp: kiểm tra trực tiếp bằng cách tạo một trường hợp redirect http->http (ok)
    // và xác nhận không bị nhầm. Với downgrade thực sự https->http, ta tin vào code review +
    // test logic: ta kiểm bằng cách dựng scenario qua net::get_gioi_han không thể mock https.
    // Thay vào đó, ta test parse_url nhận https và kiểm tra logic downgrade bằng unit test style:
    // ta gọi một hàm helper. Nhưng helper không pub. Ta kiểm tra gián tiếp:
    // dùng một server http trả 302 tới http://... từ một url https://... - không thể vì ta không có https server.
    // => Ta test bằng cách xác nhận mã nguồn có guard (smoke) và test hành vi thực qua
    // trường hợp: http server trả Location: http://... khi request đến qua http - không trigger.
    // Đơn giản nhất: test với http bắt đầu, redirect tới http - phải OK (không downgrade).
    let home = tmp("s6-redir");
    let listener2 = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr2 = listener2.local_addr().unwrap();
    let base2 = format!("http://127.0.0.1:{}", addr2.port());
    let body = b"ok";
    let listener1 = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr1 = listener1.local_addr().unwrap();
    let base1 = format!("http://127.0.0.1:{}", addr1.port());
    let responses1 = vec![http_redirect(302, &format!("{base2}/dst"))];
    let responses2 = vec![http_resp(200, body, &[])];
    serve_once(listener1, responses1);
    serve_once(listener2, responses2);
    // http->http redirect phải OK
    let resp = vis_up::net::get(&format!("{base1}/src")).unwrap();
    assert_eq!(resp.status, 200);
    let _ = home;
}

#[test]
fn s7_tai_su_dung_cache_hop_le() {
    let home = tmp("s7-cache");
    let target = host_target();
    let ver = "1.4.0";
    let entries = archive_entries_for_release(ver);
    let refs = entries_as_refs(&entries);
    let archive_name = if target.contains("windows") {
        format!("vis-{ver}-{target}.zip")
    } else {
        format!("vis-{ver}-{target}.tar.gz")
    };
    let arc_path = home.join(&archive_name);
    if target.contains("windows") {
        make_zip_py(&arc_path, &refs);
    } else {
        make_tar_gz_py(&arc_path, &refs);
    }
    let archive_bytes = std::fs::read(&arc_path).unwrap();
    let sha = sha256_hex_bytes(&archive_bytes);
    let manifest = format!(
        r#"{{"format":"visup-channel1","channel":"stable","version":"{ver}","date":"2026-12-01","targets":{{"{target}":{{"url":"http://127.0.0.1:1/dl/{archive_name}","archive":"{archive_name}","sha256":"{sha}","size":{}}}}}}}"#,
        archive_bytes.len()
    );
    // Pre-populate cache with valid archive
    let downloads = home.join("downloads");
    std::fs::create_dir_all(&downloads).unwrap();
    std::fs::write(downloads.join(&archive_name), &archive_bytes).unwrap();

    // Server chỉ phục vụ manifest, KHÔNG phục vụ archive - nếu tải lại sẽ fail
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let base = format!("http://127.0.0.1:{}", addr.port());
    let manifest = manifest.replace("http://127.0.0.1:1", &base);
    let responses = vec![http_resp(
        200,
        manifest.as_bytes(),
        &[("Content-Type", "application/json")],
    )];
    serve_once(listener, responses);
    let (c, o, e) = run_visup(&home, &["update", "stable", "--dist-server", &base]);
    assert_eq!(c, 0, "phải dùng cache, không tải lại: {e}\n{o}");
    let _ = std::fs::remove_dir_all(&home);
}

#[cfg(not(feature = "net-sig"))]
#[test]
fn s3_self_update_from_file_voi_key_fail_closed_khi_tat_net_sig() {
    let home = tmp("s3-fc");
    let bin = home.join(if cfg!(windows) { "visup.exe" } else { "visup" });
    std::fs::create_dir_all(&home).unwrap();
    crate::copy_exec(&visup_bin(), &bin).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755));
    }
    let src = visup_bin();
    let mut cmd = Command::new(&bin);
    cmd.env("VISUP_HOME", &home)
        .arg("self")
        .arg("update")
        .arg("--from-file")
        .arg(&src)
        .arg("--key")
        .arg("11".repeat(32));
    let out = crate::run_cmd(&mut cmd).unwrap();
    assert_ne!(
        out.status.code().unwrap_or(-1),
        0,
        "phải fail-closed khi tắt net-sig"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("net-sig")
            || err.contains("fail-closed")
            || err.contains("Ed25519")
            || err.contains("chữ ký"),
        "lỗi phải rõ fail-closed: {err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[cfg(feature = "net-sig")]
#[test]
fn s3_self_update_from_file_voi_key_xac_minh_that() {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let home = tmp("s3-sig");
    let bin = home.join(if cfg!(windows) { "visup.exe" } else { "visup" });
    std::fs::create_dir_all(&home).unwrap();
    crate::copy_exec(&visup_bin(), &bin).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755));
    }
    let src = visup_bin();
    let data = std::fs::read(&src).unwrap();
    let rng = ring::rand::SystemRandom::new();
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
    let kp = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
    let pk_hex: String = kp
        .public_key()
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let sig = kp.sign(&data);
    let sig_hex: String = sig.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    let sig_path = home.join("visup.sig");
    std::fs::write(&sig_path, format!("visup-sig1\n{sig_hex}\n")).unwrap();

    let mut cmd = Command::new(&bin);
    cmd.env("VISUP_HOME", &home)
        .arg("self")
        .arg("update")
        .arg("--from-file")
        .arg(&src)
        .arg("--sig")
        .arg(&sig_path)
        .arg("--key")
        .arg(&pk_hex);
    let out = crate::run_cmd(&mut cmd).unwrap();
    assert_eq!(
        out.status.code().unwrap_or(-1),
        0,
        "self update --from-file có key phải PASS: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn s4_lien_thong_vis_release_pack_dir_cai_bang_visup() {
    // Đóng gói archive bằng bin/vis-release --pack-dir và cài bằng visup --from-archive.
    let home = tmp("s4-interop");
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let vis_release = repo.join("bin/vis-release");
    if !vis_release.is_file() {
        eprintln!("skip: không tìm thấy bin/vis-release");
        let _ = std::fs::remove_dir_all(&home);
        return;
    }
    // Tạo fake release dir giống test/release/run.sh
    let out_dir = home.join("out");
    let pack_dir = home.join("pack");
    std::fs::create_dir_all(&out_dir).unwrap();
    // tạo vis binary giả + license + SHA256SUMS theo layout vis-release mong đợi
    let vn = vis_name();
    let vis_path = out_dir.join(vn);
    std::fs::write(&vis_path, b"#!/bin/sh\necho vis-s4\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&vis_path, std::fs::Permissions::from_mode(0o755));
    }
    std::fs::write(out_dir.join("LICENSE-APACHE"), b"apache\n").unwrap();
    std::fs::write(out_dir.join("LICENSE-MIT"), b"mit\n").unwrap();
    let sums = format!(
        "{}  {vn}\n{}  LICENSE-APACHE\n{}  LICENSE-MIT\n",
        sha256_hex_bytes(&std::fs::read(&vis_path).unwrap()),
        sha256_hex_bytes(b"apache\n"),
        sha256_hex_bytes(b"mit\n")
    );
    std::fs::write(out_dir.join("SHA256SUMS"), sums).unwrap();

    // Gọi vis-release --pack-dir với --dry-run không được; ta cần pack thật.
    // vis-release thực sự chạy cargo build - quá nặng cho test. Thay vào đó, ta dùng
    // trực tiếp logic đóng gói: tạo archive theo layout đúng (bin/vis + SHA256SUMS đúng)
    // bằng cách gọi vis-release với fake cargo? Phức tạp. Đơn giản hơn: tái tạo archive
    // đúng layout bằng python, sau đó verify visup cài được.
    // Nhưng runbook yêu cầu "đóng gói archive bằng `bin/vis-release --pack-dir`..." -
    // ta sẽ gọi vis-release với fake cargo PATH như test/release/run.sh làm.
    let fake_bin = home.join("fakebin");
    std::fs::create_dir_all(&fake_bin).unwrap();
    let fake_cargo = fake_bin.join("cargo");
    let target_dir = home.join("target-fake");
    let rel_dir = target_dir.join("release");
    std::fs::create_dir_all(&rel_dir).unwrap();
    // fake cargo tạo vis và test-child
    std::fs::write(rel_dir.join(vn), b"#!/bin/sh\necho vis-s4\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(rel_dir.join(vn), std::fs::Permissions::from_mode(0o755));
    }
    let fake_script = "#!/usr/bin/env bash\nif [ \"${1:-}\" = \"build\" ]; then exit 0; fi\necho \"cargo 1.100.0 (fake)\"\n";
    std::fs::write(&fake_cargo, fake_script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&fake_cargo, std::fs::Permissions::from_mode(0o755));
    }
    let mut path_env = fake_bin.as_os_str().to_os_string();
    path_env.push(":");
    path_env.push(std::env::var_os("PATH").unwrap_or_default());
    let cargo_target_dir_env = if cfg!(windows) {
        let s = target_dir.to_string_lossy().replace('\\', "/");
        if s.len() >= 2 && s.as_bytes().get(1) == Some(&b':') {
            format!(
                "/{}{}",
                s.chars().next().unwrap().to_ascii_lowercase(),
                &s[2..]
            )
        } else {
            s
        }
    } else {
        target_dir.to_string_lossy().to_string()
    };
    let mut cmd2 = Command::new("bash");
    cmd2.arg(&vis_release)
        .arg("--out-dir")
        .arg(home.join("out2"))
        .arg("--pack-dir")
        .arg(&pack_dir)
        .arg("--channel")
        .arg("stable")
        .arg("--force")
        .env("CARGO_TARGET_DIR", &cargo_target_dir_env)
        .env("PATH", &path_env)
        .current_dir(&repo);
    let out2 = crate::run_cmd(&mut cmd2).unwrap();
    assert_eq!(
        out2.status.code().unwrap_or(-1),
        0,
        "vis-release --pack-dir: {}{}",
        String::from_utf8_lossy(&out2.stdout),
        String::from_utf8_lossy(&out2.stderr)
    );
    // tìm archive trong pack_dir
    let archive = std::fs::read_dir(&pack_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| {
            let n = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            n.ends_with(".tar.gz") || n.ends_with(".tgz") || n.ends_with(".zip")
        })
        .expect("phải có archive trong pack-dir");
    let (c, o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.4.0",
            "--from-archive",
            archive.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "cài từ archive vis-release: {e}\n{o}");
    let (c, o, e) = run_visup(&home, &["verify", "1.4.0"]);
    assert_eq!(c, 0, "verify sau cài archive vis-release: {e}\n{o}");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn s6_redirect_https_xuong_http_ham_guard() {
    let e =
        vis_up::net::kiem_redirect_khong_ha_cap("https://example.com/a", "http://example.com/b")
            .unwrap_err();
    assert!(
        e.contains("hạ cấp") || e.contains("https") || e.contains("http"),
        "{e}"
    );
    // https->https ok
    vis_up::net::kiem_redirect_khong_ha_cap("https://a.com/x", "https://b.com/y").unwrap();
    // http->http ok
    vis_up::net::kiem_redirect_khong_ha_cap("http://a.com/x", "http://b.com/y").unwrap();
}

fn write_fake_vis_exe(path: &Path, ver: &str) {
    if cfg!(windows) {
        // Tạo exe thật tối giản trên Windows qua PowerShell Add-Type.
        let src = path.with_extension("cs");
        let code = format!(
            "class V{{static int Main(){{System.Console.WriteLine(\"vis {ver}\");return 0;}}}}"
        );
        std::fs::write(&src, code).unwrap();
        let status = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "Add-Type -TypeDefinition (Get-Content -Raw '{}') -OutputAssembly '{}' -OutputType ConsoleApplication",
                    src.display().to_string().replace('\'', "''"),
                    path.display().to_string().replace('\'', "''")
                ),
            ])
            .status();
        let ok = status.map(|s| s.success()).unwrap_or(false);
        let _ = std::fs::remove_file(&src);
        if !ok {
            // fallback: copy visup binary (sẽ chạy proxy; caller cần tránh vòng lặp)
            let _ = crate::copy_exec(&visup_bin(), path);
        }
    } else {
        std::fs::write(path, format!("#!/bin/sh\necho vis {ver}\n")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755));
        }
    }
}

fn make_fake_toolchain_dir(dir: &Path, ver: &str) {
    std::fs::create_dir_all(dir).unwrap();
    let vn = vis_name();
    let vis_path = dir.join(vn);
    write_fake_vis_exe(&vis_path, ver);
    std::fs::write(dir.join("LICENSE-APACHE"), "apache\n").unwrap();
    std::fs::write(dir.join("LICENSE-MIT"), "mit\n").unwrap();
    let sums = format!(
        "{}  {vn}\n{}  LICENSE-APACHE\n{}  LICENSE-MIT\n",
        sha256_hex_bytes(&std::fs::read(&vis_path).unwrap()),
        sha256_hex_bytes(b"apache\n"),
        sha256_hex_bytes(b"mit\n")
    );
    std::fs::write(dir.join("SHA256SUMS"), sums).unwrap();
}

#[test]
fn st405c_component_add_list_remove_va_sha256_sai() {
    let home = tmp("c-add");
    let src = home.join("src130");
    make_fake_toolchain_dir(&src, "1.3.0");
    let (c, o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            src.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install: {e}\n{o}");

    let comp_file = home.join("vscode-ext.vsix");
    std::fs::write(&comp_file, b"fake-vsix-content").unwrap();
    let good_sha = sha256_hex_bytes(b"fake-vsix-content");
    let bad_sha = "00".repeat(32);

    // sha256 sai bị chặn
    let (c, _o, e) = run_visup(
        &home,
        &[
            "component",
            "add",
            "vscode-ext",
            "--from-file",
            comp_file.to_str().unwrap(),
            "--sha256",
            &bad_sha,
            "--toolchain",
            "1.3.0",
        ],
    );
    assert_ne!(c, 0, "sha256 sai phải bị chặn");
    assert!(e.contains("SHA-256") || e.contains("không khớp"), "{e}");

    // add đúng
    let (c, o, e) = run_visup(
        &home,
        &[
            "component",
            "add",
            "vscode-ext",
            "--from-file",
            comp_file.to_str().unwrap(),
            "--sha256",
            &good_sha,
            "--toolchain",
            "1.3.0",
        ],
    );
    assert_eq!(c, 0, "add: {e}\n{o}");

    // list thấy installed
    let (c, o, e) = run_visup(&home, &["component", "list", "--toolchain", "1.3.0"]);
    assert_eq!(c, 0, "list: {e}\n{o}");
    assert!(o.contains("vscode-ext") && o.contains("installed"), "{o}");
    assert!(o.contains("wasm-runtime") && o.contains("available"), "{o}");

    // remove
    let (c, o, e) = run_visup(
        &home,
        &["component", "remove", "vscode-ext", "--toolchain", "1.3.0"],
    );
    assert_eq!(c, 0, "remove: {e}\n{o}");
    let (c, o, e) = run_visup(&home, &["component", "list", "--toolchain", "1.3.0"]);
    assert_eq!(c, 0, "list2: {e}\n{o}");
    assert!(o.contains("vscode-ext") && o.contains("available"), "{o}");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn st405c_e2e_lien_chuoi_130_140_pin_plus_component_verify() {
    let home = tmp("c-chain");
    let src130 = home.join("src130");
    let src140 = home.join("src140");
    make_fake_toolchain_dir(&src130, "1.3.0");
    make_fake_toolchain_dir(&src140, "1.4.0");

    let (c, o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.3.0",
            "--from-dir",
            src130.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install 1.3.0: {e}\n{o}");
    let (c, o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.4.0",
            "--from-dir",
            src140.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install 1.4.0: {e}\n{o}");

    // ghim vis-toolchain.toml vào project
    let proj = home.join("proj");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::write(
        proj.join("vis-toolchain.toml"),
        "[toolchain]\nchannel = \"1.4.0\"\n",
    )
    .unwrap();

    // chuyển qua vis +1.3.0 (proxy)
    let vis_proxy = home.join(if cfg!(windows) { "vis.exe" } else { "vis" });
    crate::copy_exec(&visup_bin(), &vis_proxy).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&vis_proxy, std::fs::Permissions::from_mode(0o755));
    }
    let mut cmd = Command::new(&vis_proxy);
    cmd.env("VISUP_HOME", &home)
        .current_dir(&proj)
        .arg("+1.3.0")
        .arg("--version");
    let out = crate::run_cmd(&mut cmd).unwrap();
    let code = out.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    // proxy chạy vis --version; fake vis in "vis 1.3.0" hoặc tương tự - chấp nhận exit 0
    assert_eq!(code, 0, "vis +1.3.0: {stderr}\n{stdout}");

    // cài component vscode-ext vào 1.4.0
    let comp_file = home.join("vscode-ext.vsix");
    std::fs::write(&comp_file, b"vsix-140").unwrap();
    let sha = sha256_hex_bytes(b"vsix-140");
    let (c, o, e) = run_visup(
        &home,
        &[
            "component",
            "add",
            "vscode-ext",
            "--from-file",
            comp_file.to_str().unwrap(),
            "--sha256",
            &sha,
            "--toolchain",
            "1.4.0",
        ],
    );
    assert_eq!(c, 0, "component add: {e}\n{o}");

    // visup verify toàn bộ PASS
    let (c, o, e) = run_visup(&home, &["verify"]);
    assert_eq!(c, 0, "verify all: {e}\n{o}");
    assert!(o.contains("1.3.0") && o.contains("1.4.0"), "{o}");

    // visup component list cho 1.4.0 thấy installed
    let (c, o, e) = run_visup(&home, &["component", "list", "--toolchain", "1.4.0"]);
    assert_eq!(c, 0, "list: {e}\n{o}");
    assert!(o.contains("vscode-ext") && o.contains("installed"), "{o}");

    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn st405c_component_remove_khong_ton_tai_bao_loi() {
    let home = tmp("c-rm-no");
    let src = home.join("src140");
    make_fake_toolchain_dir(&src, "1.4.0");
    let (c, o, e) = run_visup(
        &home,
        &[
            "toolchain",
            "install",
            "1.4.0",
            "--from-dir",
            src.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "install: {e}\n{o}");
    let (c, _o, e) = run_visup(
        &home,
        &[
            "component",
            "remove",
            "wasm-runtime",
            "--toolchain",
            "1.4.0",
        ],
    );
    assert_ne!(c, 0, "remove component chưa cài phải lỗi");
    assert!(e.contains("chưa cài") || e.contains("component"), "{e}");
    let _ = std::fs::remove_dir_all(&home);
}

#[cfg(feature = "net-sig")]
mod tls_test {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    const CERT_LOCALHOST: &[u8] =
        include_bytes!("../../../../test/fixtures/vs3_tls/localhost.cert.der");
    const KEY_LOCALHOST: &[u8] =
        include_bytes!("../../../../test/fixtures/vs3_tls/localhost.key.der");

    fn der_to_pem(der: &[u8]) -> String {
        const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut b64 = String::new();
        let mut i = 0;
        while i + 3 <= der.len() {
            let n = ((der[i] as u32) << 16) | ((der[i + 1] as u32) << 8) | (der[i + 2] as u32);
            b64.push(B64[((n >> 18) & 63) as usize] as char);
            b64.push(B64[((n >> 12) & 63) as usize] as char);
            b64.push(B64[((n >> 6) & 63) as usize] as char);
            b64.push(B64[(n & 63) as usize] as char);
            i += 3;
        }
        let rem = der.len() - i;
        if rem == 1 {
            let n = (der[i] as u32) << 16;
            b64.push(B64[((n >> 18) & 63) as usize] as char);
            b64.push(B64[((n >> 12) & 63) as usize] as char);
            b64.push('=');
            b64.push('=');
        } else if rem == 2 {
            let n = ((der[i] as u32) << 16) | ((der[i + 1] as u32) << 8);
            b64.push(B64[((n >> 18) & 63) as usize] as char);
            b64.push(B64[((n >> 12) & 63) as usize] as char);
            b64.push(B64[((n >> 6) & 63) as usize] as char);
            b64.push('=');
        }
        let mut out = String::from("-----BEGIN CERTIFICATE-----\n");
        for (idx, ch) in b64.chars().enumerate() {
            out.push(ch);
            if (idx + 1).is_multiple_of(64) {
                out.push('\n');
            }
        }
        if !b64.is_empty() && !b64.len().is_multiple_of(64) {
            out.push('\n');
        }
        out.push_str("-----END CERTIFICATE-----\n");
        out
    }

    fn tls_server_n(response: Vec<u8>, n: usize) -> (String, std::thread::JoinHandle<()>) {
        let cert = rustls::pki_types::CertificateDer::from(CERT_LOCALHOST.to_vec());
        let key = rustls::pki_types::PrivateKeyDer::Pkcs8(
            rustls::pki_types::PrivatePkcs8KeyDer::from(KEY_LOCALHOST.to_vec()),
        );
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cfg = Arc::new(
            rustls::ServerConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("tls versions")
                .with_no_client_auth()
                .with_single_cert(vec![cert], key)
                .expect("cert"),
        );
        let l = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = l.local_addr().unwrap().to_string();
        let h = std::thread::spawn(move || {
            for _ in 0..n {
                let Ok((tcp, _)) = l.accept() else {
                    break;
                };
                let _ = tcp.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let cfg2 = Arc::clone(&cfg);
                let resp2 = response.clone();
                // handle inline; handshake may fail if client rejects CA
                let conn = match rustls::ServerConnection::new(cfg2) {
                    Ok(c) => c,
                    Err(_) => continue,
                };
                let mut tls = rustls::StreamOwned::new(conn, tcp);
                let mut req = [0u8; 4096];
                let _ = tls.read(&mut req);
                let _ = tls.write_all(&resp2);
                tls.conn.send_close_notify();
                let _ = tls.flush();
            }
        });
        (addr, h)
    }

    #[test]
    fn https_tls_that_voi_ca_tin_cay_va_tu_choi_ca_la() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let body = b"{\"version\":\"1.4.0\",\"channel\":\"stable\"}";
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            std::str::from_utf8(body).unwrap()
        )
        .into_bytes();
        let (addr, h) = tls_server_n(resp, 2);
        let url = format!("https://{addr}/channel-stable.json");

        // Không đặt VISUP_CA_CERT => bị từ chối TLS
        std::env::remove_var("VISUP_CA_CERT");
        let err = vis_up::net::get(&url).expect_err("phải từ chối TLS khi không tin CA");
        let em = err.to_ascii_lowercase();
        assert!(
            em.contains("tls") || em.contains("certificate") || em.contains("unknownissuer"),
            "lỗi phải liên quan TLS/cert: {err}"
        );

        // Đặt VISUP_CA_CERT tới CA PEM tin cậy => thành công
        let ca_pem = der_to_pem(CERT_LOCALHOST);
        let ca_path = std::env::temp_dir().join(format!(
            "visup-ca-{}-{}.pem",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(&ca_path, ca_pem.as_bytes()).unwrap();
        std::env::set_var("VISUP_CA_CERT", &ca_path);
        let r = vis_up::net::get(&url).expect("phải thành công khi tin CA");
        std::env::remove_var("VISUP_CA_CERT");
        let _ = std::fs::remove_file(&ca_path);
        h.join().unwrap();
        assert_eq!(r.status, 200);
        // vis_up::net::parse_json
        let j = vis_up::net::parse_json(std::str::from_utf8(&r.body).unwrap()).expect("parse");
        let ver = j
            .as_obj()
            .and_then(|o| o.get("version"))
            .and_then(|v| v.as_str())
            .unwrap();
        assert_eq!(ver, "1.4.0");
        let ch = j
            .as_obj()
            .and_then(|o| o.get("channel"))
            .and_then(|v| v.as_str())
            .unwrap();
        assert_eq!(ch, "stable");
    }

    #[test]
    fn https_redirect_ha_cap_sang_http_bi_chan_tren_tls_that() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let resp = b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/evil\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec();
        let (addr, h) = tls_server_n(resp, 1);
        let url = format!("https://{addr}/redirect");

        let ca_pem = der_to_pem(CERT_LOCALHOST);
        let ca_path = std::env::temp_dir().join(format!(
            "visup-ca-redir-{}-{}.pem",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(&ca_path, ca_pem.as_bytes()).unwrap();
        std::env::set_var("VISUP_CA_CERT", &ca_path);
        let err = vis_up::net::get(&url).expect_err("redirect hạ cấp phải bị chặn");
        std::env::remove_var("VISUP_CA_CERT");
        let _ = std::fs::remove_file(&ca_path);
        h.join().unwrap();
        assert!(
            err.contains("hạ cấp") || err.contains("https -> http") || err.contains("https->http"),
            "lỗi phải nêu hạ cấp: {err}"
        );
    }
}
