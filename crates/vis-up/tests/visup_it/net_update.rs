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
    let out = Command::new(visup_bin())
        .env("VISUP_HOME", home)
        .env_remove("VIS_TOOLCHAIN")
        .env_remove("VISUP_RECURSION_DEPTH")
        .env_remove("VISUP_DIST_SERVER")
        .env_remove("VISUP_DIST_KEY")
        .args(args)
        .output()
        .expect("chạy visup");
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

    // tamper archive on server -> update must reject
    let mut tampered = archive_bytes.clone();
    if !tampered.is_empty() {
        let idx = 10 % tampered.len();
        tampered[idx] ^= 0x01;
    }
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
    std::fs::copy(visup_bin(), &bin).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755));
    }

    let out = Command::new(&bin)
        .env("VISUP_HOME", &home)
        .arg("self")
        .arg("uninstall")
        .output()
        .unwrap();
    assert_eq!(
        out.status.code().unwrap_or(-1),
        2,
        "self uninstall thiếu --yes phải exit 2"
    );

    // self update --from-file
    let new_bin_src = visup_bin();
    let (c, o, e) = {
        let out = Command::new(&bin)
            .env("VISUP_HOME", &home)
            .arg("self")
            .arg("update")
            .arg("--from-file")
            .arg(&new_bin_src)
            .output()
            .unwrap();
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
    let out = Command::new(&bin)
        .env("VISUP_HOME", &home)
        .arg("self")
        .arg("uninstall")
        .arg("--yes")
        .output()
        .unwrap();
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
    std::fs::copy(visup_bin(), &bin).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755));
    }
    let src = visup_bin();
    let out = Command::new(&bin)
        .env("VISUP_HOME", &home)
        .arg("self")
        .arg("update")
        .arg("--from-file")
        .arg(&src)
        .arg("--sha256")
        .arg("00".repeat(32))
        .output()
        .unwrap();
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
