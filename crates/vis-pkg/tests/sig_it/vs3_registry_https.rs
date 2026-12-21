// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §2.4)** — Sparse Index HTTPS `vispkg-sparse2` + `.tar.gz` + Ed25519 +
//! ETag 304 cache; nguồn `url`/`github:` qua mock HTTPS (strip root + ghim hash).

#![cfg(all(feature = "pkg-sig", not(target_arch = "wasm32")))]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};

const CERT_LOCALHOST: &[u8] =
    include_bytes!("../../../../test/fixtures/vs3_tls/localhost.cert.der");
const KEY_LOCALHOST: &[u8] = include_bytes!("../../../../test/fixtures/vs3_tls/localhost.key.der");

fn cert_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures/vs3_tls/localhost.cert.der")
}

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering as O};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, O::Relaxed);
    // **ST-1475**: thêm timestamp nanos vào tên — PID trên macOS bị tái sử dụng giữa các
    // lần gate, thư mục cũ còn `pkg-repo/keys` (quyền hạn chế) làm `keygen` đỏ VS0708 dù
    // `tmp_dir` đã cố remove. Tên duy nhất tránh đụng thư mục của tiến trình cũ.
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let d = std::env::temp_dir().join(format!(
        "vis-https2-{tag}-{}-{stamp}-{n}",
        std::process::id()
    ));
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

fn doc(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()))
}

fn vis_env(cwd: &Path, home: &Path, args: &[&str], envs: &[(&str, &str)]) -> (i32, String, String) {
    let mut c = Command::new(crate::common::vis_bin());
    c.current_dir(cwd)
        .args(args)
        .env("VIS_HOME", home)
        .env_remove("VIS_REGISTRY")
        .env_remove("VIS_REGISTRY_KEY")
        .env_remove("VIS_TLS_TEST_ROOT_DER")
        .env_remove("VIS_GITHUB_BASE");
    for (k, v) in envs {
        c.env(k, v);
    }
    let o = c.output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn cau_hinh_server() -> Arc<ServerConfig> {
    let nha = Arc::new(rustls::crypto::ring::default_provider());
    let cert = CertificateDer::from(CERT_LOCALHOST.to_vec());
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(KEY_LOCALHOST.to_vec()));
    Arc::new(
        ServerConfig::builder_with_provider(nha)
            .with_safe_default_protocol_versions()
            .expect("TLS")
            .with_no_client_auth()
            .with_single_cert(vec![cert], key)
            .expect("cert"),
    )
}

struct Server {
    addr: String,
    stop: Arc<AtomicBool>,
    log: Arc<Mutex<Vec<String>>>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Server {
    fn moi(files: BTreeMap<String, Vec<u8>>, etags: BTreeMap<String, String>) -> Self {
        let l = TcpListener::bind("127.0.0.1:0").expect("bind");
        l.set_nonblocking(true).expect("nonblocking");
        let addr = l.local_addr().unwrap().to_string();
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = Arc::clone(&stop);
        let log = Arc::new(Mutex::new(Vec::new()));
        let log2 = Arc::clone(&log);
        let cfg = cau_hinh_server();
        let files = Arc::new(files);
        let etags = Arc::new(etags);
        let handle = std::thread::spawn(move || {
            while !stop2.load(Ordering::Relaxed) {
                match l.accept() {
                    Ok((tcp, _)) => {
                        let _ = tcp.set_nonblocking(false);
                        let _ = tcp.set_read_timeout(Some(Duration::from_secs(5)));
                        let Ok(conn) = ServerConnection::new(Arc::clone(&cfg)) else {
                            continue;
                        };
                        let mut s = StreamOwned::new(conn, tcp);
                        let mut req = Vec::new();
                        let mut buf = [0u8; 4096];
                        while req.len() < 65_536 && !req.windows(4).any(|w| w == b"\r\n\r\n") {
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
                            .and_then(|l| l.split_whitespace().nth(1))
                            .unwrap_or("/")
                            .to_string();
                        log2.lock().unwrap().push(text.clone());
                        let inm = text.lines().find_map(|l| {
                            let l = l.trim();
                            if l.to_ascii_lowercase().starts_with("if-none-match:") {
                                Some(
                                    l.split_once(':')
                                        .map(|(_, v)| v.trim().to_string())
                                        .unwrap_or_default(),
                                )
                            } else {
                                None
                            }
                        });
                        let et = etags.get(&path);
                        let resp = if let (Some(e), Some(i)) = (et, &inm) {
                            if i == e {
                                format!(
                                    "HTTP/1.1 304 Not Modified\r\nETag: {e}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                                )
                                .into_bytes()
                            } else {
                                match files.get(&path) {
                                    Some(b) => {
                                        let mut r = format!(
                                            "HTTP/1.1 200 OK\r\nETag: {e}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                            b.len()
                                        )
                                        .into_bytes();
                                        r.extend_from_slice(b);
                                        r
                                    }
                                    None => not_found(),
                                }
                            }
                        } else if let Some(b) = files.get(&path) {
                            let et_line = et.map(|e| format!("ETag: {e}\r\n")).unwrap_or_default();
                            let mut r = format!(
                                "HTTP/1.1 200 OK\r\n{et_line}Content-Length: {}\r\nConnection: close\r\n\r\n",
                                b.len()
                            )
                            .into_bytes();
                            r.extend_from_slice(b);
                            r
                        } else {
                            not_found()
                        };
                        let _ = s.write_all(&resp);
                        s.conn.send_close_notify();
                        let _ = s.flush();
                        let _ = s.sock.shutdown(Shutdown::Both);
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            addr,
            stop,
            log,
            handle: Some(handle),
        }
    }

    fn url(&self) -> String {
        format!("https://{}", self.addr)
    }
}

fn not_found() -> Vec<u8> {
    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn gom_thu_muc(dir: &Path, base: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                gom_thu_muc(&p, base, out);
            } else if p.is_file() {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(format!("/{rel}"), std::fs::read(&p).unwrap());
            }
        }
    }
}

fn chep_cay(from: &Path, to: &Path) {
    if from.is_dir() {
        let _ = std::fs::create_dir_all(to);
        if let Ok(rd) = std::fs::read_dir(from) {
            for e in rd.flatten() {
                chep_cay(&e.path(), &to.join(e.file_name()));
            }
        }
    } else if let Some(d) = to.parent() {
        let _ = std::fs::create_dir_all(d);
        let _ = std::fs::copy(from, to);
    }
}

fn setup_pkg(root: &Path, home: &Path, ten: &str, ver: &str, val: i32) -> (PathBuf, String) {
    let pkg = root.join(format!("pkg-{ten}"));
    ghi(
        &pkg.join("vis.toml"),
        &format!(
            "[package]\nname = \"{ten}\"\nversion = \"{ver}\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n"
        ),
    );
    ghi(
        &pkg.join("src/lib.vis"),
        &format!("pub fn gia_tri() -> int:\n    {val}\n"),
    );
    let (c, o, e) = vis_env(&pkg, home, &["pkg", "keygen", "-o", "keys"], &[]);
    assert_eq!(c, 0, "{o}{e}");
    let pub_hex = doc(&pkg.join("keys/ed25519.pub")).trim().to_string();
    (pkg, pub_hex)
}

fn skip_release() -> bool {
    if !cfg!(debug_assertions) {
        eprintln!("bỏ qua test HTTPS hermetic: VIS_TLS_TEST_ROOT_DER chỉ có ở debug build");
        true
    } else {
        false
    }
}

#[test]
fn sparse_https_etag_304_va_chu_ky_ed25519() {
    if skip_release() {
        return;
    }
    let d = tmp_dir("sparse");
    let home = d.join(".vis-home");
    let (pkg, pub_hex) = setup_pkg(&d, &home, "foo", "1.0.0", 42);
    let reg = d.join("reg");
    let (c, o, e) = vis_env(
        &pkg,
        &home,
        &[
            "pkg",
            "publish",
            "--registry",
            reg.to_str().unwrap(),
            "--sign-key",
            "keys/ed25519.key",
        ],
        &[],
    );
    assert_eq!(c, 0, "{o}{e}");
    let mut files = BTreeMap::new();
    gom_thu_muc(&reg, &reg, &mut files);
    let mut etags = BTreeMap::new();
    etags.insert("/index/3/f/foo.json".to_string(), "\"etag-1\"".to_string());
    let srv = Server::moi(files, etags);
    let trust = cert_path();
    let trust_s = trust.to_str().unwrap();
    let addr = srv.url();
    let app = d.join("app");
    let toml_truoc = "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n";
    ghi(&app.join("vis.toml"), toml_truoc);
    ghi(
        &app.join("src/main.vis"),
        "use pkg/foo as f\nfn main():\n    print(f.gia_tri())\n",
    );
    let (c, o, e) = vis_env(
        &app,
        &home,
        &[
            "add",
            "foo",
            "--registry",
            &addr,
            "--registry-key",
            &pub_hex,
        ],
        &[("VIS_TLS_TEST_ROOT_DER", trust_s)],
    );
    assert_eq!(c, 0, "{o}{e}");
    let lock = doc(&app.join("vis.lock"));
    assert!(lock.contains("registry+https://"), "{lock}");
    assert!(lock.contains("sig = "), "{lock}");
    let (c, o, e) = vis_env(&app, &home, &["run"], &[("VIS_TLS_TEST_ROOT_DER", trust_s)]);
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o.trim(), "42");
    // update lần nữa phải gửi If-None-Match và nhận 304 dùng cache.
    assert!(doc(&app.join("vis.toml")).contains(&pub_hex));
    let (c, o, e) = vis_env(
        &app,
        &home,
        &["update"],
        &[("VIS_TLS_TEST_ROOT_DER", trust_s)],
    );
    assert_eq!(c, 0, "{o}{e}");
    let log = srv.log.lock().unwrap().clone();
    assert!(
        log.iter().any(|r| {
            let lo = r.to_ascii_lowercase();
            lo.contains("if-none-match: \"etag-1\"")
        }),
        "phải gửi If-None-Match: {log:?}"
    );
    // **ST-896**: --offline dùng cache Sparse Index + archive HTTPS hợp lệ, không gửi request.
    let home_off = d.join("home-off");
    chep_cay(&home.join("cache"), &home_off.join("cache"));
    let app_off = d.join("app-off");
    ghi(&app_off.join("vis.toml"), toml_truoc);
    ghi(&app_off.join("src/main.vis"), "fn main():\n    pass\n");
    let truoc = srv.log.lock().unwrap().len();
    let (c, o, e) = vis_env(
        &app_off,
        &home_off,
        &[
            "add",
            "foo",
            "--registry",
            &addr,
            "--registry-key",
            &pub_hex,
            "--offline",
        ],
        &[("VIS_TLS_TEST_ROOT_DER", trust_s)],
    );
    assert_eq!(c, 0, "offline phải dùng cache: {o}{e}");
    assert_eq!(
        srv.log.lock().unwrap().len(),
        truoc,
        "--offline không được gửi request mạng"
    );
    let app_trong = d.join("app-trong");
    ghi(&app_trong.join("vis.toml"), toml_truoc);
    ghi(&app_trong.join("src/main.vis"), "fn main():\n    pass\n");
    let home_trong = d.join("home-trong");
    let (c, _o, e) = vis_env(
        &app_trong,
        &home_trong,
        &[
            "add",
            "foo",
            "--registry",
            &addr,
            "--registry-key",
            &pub_hex,
            "--offline",
        ],
        &[("VIS_TLS_TEST_ROOT_DER", trust_s)],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("--offline") && e.contains("cache"), "{e}");
    // key sai ⇒ VS0708
    let app2 = d.join("app2");
    ghi(
        &app2.join("vis.toml"),
        "[package]\nname = \"app2\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app2.join("src/main.vis"), "fn main():\n    pass\n");
    let bad = "00".repeat(32);
    let (c, _o, e) = vis_env(
        &app2,
        &home,
        &["add", "foo", "--registry", &addr, "--registry-key", &bad],
        &[("VIS_TLS_TEST_ROOT_DER", trust_s)],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0708"), "{e}");
    // **ST-1243**: HTTPS sparse mặc định bắt buộc Ed25519 — không cần --require-sig;
    // thiếu --registry-key/khoá ⇒ VS0708 (không lưu cache index hỏng).
    let app3 = d.join("app3");
    ghi(
        &app3.join("vis.toml"),
        "[package]\nname = \"app3\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app3.join("src/main.vis"), "fn main():\n    pass\n");
    let home3 = d.join("home3");
    let (c, _o, e) = vis_env(
        &app3,
        &home3,
        &["add", "foo", "--registry", &addr],
        &[("VIS_TLS_TEST_ROOT_DER", trust_s)],
    );
    assert_eq!(c, 2, "HTTPS thiếu khoá/sig phải bị chặn: {e}");
    assert!(e.contains("VS0708"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn url_github_mock_strip_root_va_ghim_hash() {
    if skip_release() {
        return;
    }
    let d = tmp_dir("github");
    let home = d.join(".vis-home");
    let (pkg, _pub_hex) = setup_pkg(&d, &home, "repo", "0.1.0", 99);
    let (c, o, e) = vis_env(
        &pkg,
        &home,
        &["pkg", "pack", "-o", "dist/repo-0.1.0.tar.gz"],
        &[],
    );
    assert_eq!(c, 0, "{o}{e}");
    let arc = std::fs::read(pkg.join("dist/repo-0.1.0.tar.gz")).unwrap();
    let mut files = BTreeMap::new();
    files.insert(
        "/alice/repo/archive/refs/tags/v0.1.0.tar.gz".to_string(),
        arc,
    );
    let srv = Server::moi(files, BTreeMap::new());
    let trust = cert_path();
    let trust_s = trust.to_str().unwrap();
    let addr = srv.url();
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/repo as r\nfn main():\n    print(r.gia_tri())\n",
    );
    let (c, o, e) = vis_env(
        &app,
        &home,
        &["add", "github:alice/repo@v0.1.0"],
        &[
            ("VIS_TLS_TEST_ROOT_DER", trust_s),
            ("VIS_GITHUB_BASE", &addr),
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    let lock = doc(&app.join("vis.lock"));
    assert!(
        lock.contains(&format!(
            "source = \"url+{addr}/alice/repo/archive/refs/tags/v0.1.0.tar.gz\""
        )),
        "{lock}"
    );
    assert!(lock.contains("archive_sha256 = "), "{lock}");
    assert!(lock.contains("tree_sha256 = "), "{lock}");
    let (c, o, e) = vis_env(
        &app,
        &home,
        &["run"],
        &[
            ("VIS_TLS_TEST_ROOT_DER", trust_s),
            ("VIS_GITHUB_BASE", &addr),
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o.trim(), "99");
    // lock giữ nguồn url và hash; sync --offline phải tìm cache download
    let (c, o, e) = vis_env(&app, &home, &["sync", "--offline"], &[]);
    assert_eq!(c, 0, "{o}{e}");
    let _ = std::fs::remove_dir_all(&d);
}
