// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-922** — chính sách chữ ký nguồn `url+` theo A2/U1′ và fast-path/vendor.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st922-{tag}-{}-{n}", std::process::id()));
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

fn vis_home(cwd: &Path, home: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .env("VIS_HOME", home)
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn vis(cwd: &Path, home: &Path, args: &[&str]) -> (i32, String, String) {
    vis_home(cwd, home, args)
}

struct Fixture {
    d: PathBuf,
    home: PathBuf,
    app: PathBuf,
    pub_hex: String,
    lock: String,
}

fn fixture(tag: &str) -> Fixture {
    let d = tmp_dir(tag);
    let home = d.join(".vis-home");
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    );
    ghi(&pkg.join("src/lib.vis"), "pub fn so() -> int:\n    7\n");
    let (c, o, e) = vis(&pkg, &home, &["pkg", "keygen", "-o", "keys"]);
    assert_eq!(c, 0, "{o}{e}");
    let pub_hex = doc(&pkg.join("keys/ed25519.pub")).trim().to_string();
    let reg = d.join("reg");
    let (c, o, e) = vis(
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
    );
    assert_eq!(c, 0, "{o}{e}");
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, o, e) = vis(
        &app,
        &home,
        &[
            "add",
            "foo",
            "--registry",
            reg.to_str().unwrap(),
            "--registry-key",
            &pub_hex,
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    let lock = doc(&app.join("vis.lock"));
    Fixture {
        d,
        home,
        app,
        pub_hex,
        lock,
    }
}

impl Fixture {
    fn dat_lock(&self, text: &str) {
        std::fs::write(self.app.join("vis.lock"), text).expect("ghi lock");
    }
    fn lock_url(&self, url: &str) -> String {
        let mut out = String::new();
        for line in self.lock.lines() {
            if line.starts_with("source = ") {
                out.push_str(&format!("source = \"url+{url}\"\n"));
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        out
    }
    fn lock_url_bo_sig(&self, url: &str) -> String {
        self.lock_url(url)
            .lines()
            .filter(|l| !l.starts_with("sig = "))
            .fold(String::new(), |mut s, l| {
                s.push_str(l);
                s.push('\n');
                s
            })
    }
    fn lock_url_sai_sig(&self, url: &str) -> String {
        let mut out = String::new();
        for line in self.lock_url(url).lines() {
            if let Some(rest) = line.strip_prefix("sig = \"") {
                let mut s = rest.to_string();
                let first = s.chars().next().unwrap();
                s.replace_range(0..1, if first == '0' { "1" } else { "0" });
                out.push_str(&format!("sig = \"{s}\n"));
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        out
    }
    fn lock_source(&self, src: &str) -> String {
        let mut out = String::new();
        for line in self.lock.lines() {
            if line.starts_with("source = ") {
                out.push_str(&format!("source = \"{src}\"\n"));
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        out
    }
    fn lock_bo_sig(&self) -> String {
        self.lock
            .lines()
            .filter(|l| !l.starts_with("sig = "))
            .fold(String::new(), |mut s, l| {
                s.push_str(l);
                s.push('\n');
                s
            })
    }
    fn lock_sai_sig(&self) -> String {
        let mut out = String::new();
        for line in self.lock.lines() {
            if let Some(rest) = line.strip_prefix("sig = \"") {
                let mut s = rest.to_string();
                let first = s.chars().next().unwrap();
                s.replace_range(0..1, if first == '0' { "1" } else { "0" });
                out.push_str(&format!("sig = \"{s}\n"));
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        out
    }
    fn don(&self) {
        let _ = std::fs::remove_dir_all(&self.d);
    }
}

const URL: &str = "https://example.invalid/foo-1.0.0.tar.gz";

#[test]
fn st922_verify_url_chinh_sach_dict_va_sai() {
    let f = fixture("verify");
    let url_lock = f.lock_url(URL);

    // T1: chữ ký đúng ⇒ OK; sửa 1 hex ⇒ VS0708.
    f.dat_lock(&url_lock);
    let (c, o, e) = vis(
        &f.app,
        &f.home,
        &["pkg", "verify", "--registry-key", &f.pub_hex],
    );
    assert_eq!(c, 0, "{o}{e}");
    f.dat_lock(&f.lock_url_sai_sig(URL));
    let (c, _o, e) = vis(
        &f.app,
        &f.home,
        &["pkg", "verify", "--registry-key", &f.pub_hex],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0708"), "{e}");

    // T2: A2 — có khoá, không --require-sig, không sig ⇒ vẫn pass.
    f.dat_lock(&f.lock_url_bo_sig(URL));
    let (c, o, e) = vis(
        &f.app,
        &f.home,
        &["pkg", "verify", "--registry-key", &f.pub_hex],
    );
    assert_eq!(c, 0, "A2 ô 2 phải đi qua: {o}{e}");

    // T3: --require-sig thiếu sig, có/không khoá ⇒ VS0708.
    let (c, _o, e) = vis(
        &f.app,
        &f.home,
        &[
            "pkg",
            "verify",
            "--require-sig",
            "--registry-key",
            &f.pub_hex,
        ],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0708"), "{e}");
    let (c, _o, e) = vis(&f.app, &f.home, &["pkg", "verify", "--require-sig"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0708"), "{e}");

    // T4: sig giả + --require-sig không khoá ⇒ VS0708 (bản cũ rc0 nhờ duoc_mien=true).
    f.dat_lock(&f.lock_url_sai_sig(URL));
    let (c, _o, e) = vis(&f.app, &f.home, &["pkg", "verify", "--require-sig"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0708"), "{e}");

    // T5: mặc định không cờ/khoá/sig ⇒ vẫn pass.
    f.dat_lock(&f.lock_url_bo_sig(URL));
    let (c, o, e) = vis(&f.app, &f.home, &["pkg", "verify"]);
    assert_eq!(c, 0, "{o}{e}");

    // T6: loopback + --allow-unsigned-local được miễn.
    f.dat_lock(&f.lock_url_bo_sig("https://127.0.0.1:9/x.tar.gz"));
    let (c, o, e) = vis(
        &f.app,
        &f.home,
        &["pkg", "verify", "--require-sig", "--allow-unsigned-local"],
    );
    assert_eq!(c, 0, "{o}{e}");

    f.don();
}

#[test]
fn st922_sync_fastpath_url_van_kiem_require_sig() {
    let f = fixture("fastpath");
    f.dat_lock(&f.lock_url_bo_sig(URL));
    // Gói đã nằm trong Global Store (add từ registry cùng tree) ⇒ đi fast-path,
    // nhưng P4 vẫn phải chặn khi --require-sig.
    let (c, _o, e) = vis(
        &f.app,
        &f.home,
        &[
            "sync",
            "--locked",
            "--require-sig",
            "--registry-key",
            &f.pub_hex,
        ],
    );
    assert_eq!(c, 2, "fast-path url+ phải bị chặn: {e}");
    assert!(e.contains("VS0708"), "{e}");
    f.don();
}

#[test]
fn st939_sync_fastpath_registry_https_va_vendor() {
    let f = fixture("reghttps");
    let https = "registry+https://127.0.0.1:9";
    // (i) https + thiếu sig + không khoá + không --require-sig ⇒ https tự ép can_ky ⇒ VS0708.
    f.dat_lock(
        &f.lock_source(https)
            .lines()
            .filter(|l| !l.starts_with("sig = "))
            .fold(String::new(), |mut s, l| {
                s.push_str(l);
                s.push('\n');
                s
            }),
    );
    let (c, _o, e) = vis(&f.app, &f.home, &["sync", "--locked"]);
    assert_eq!(c, 2, "https registry thiếu sig phải bị chặn: {e}");
    assert!(e.contains("VS0708"), "{e}");
    // (ii) loopback + --allow-unsigned-local + --require-sig ⇒ được miễn khi không có khoá.
    let (c, o, e) = vis(
        &f.app,
        &f.home,
        &[
            "sync",
            "--locked",
            "--require-sig",
            "--allow-unsigned-local",
        ],
    );
    assert_eq!(c, 0, "loopback allow-unsigned phải qua: {o}{e}");
    // (iii) vendor-hit: home2 rỗng, vendor hợp lệ nhưng lock thiếu sig + --require-sig.
    let (c, o, e) = vis(&f.app, &f.home, &["pkg", "vendor"]);
    assert_eq!(c, 0, "pkg vendor: {o}{e}");
    assert!(f.app.join("vendor/foo@1.0.0/vis.toml").is_file());
    f.dat_lock(
        &f.lock_source(https)
            .lines()
            .filter(|l| !l.starts_with("sig = "))
            .fold(String::new(), |mut s, l| {
                s.push_str(l);
                s.push('\n');
                s
            }),
    );
    let home2 = f.d.join(".vis-home2");
    let (c, _o, e) = vis_home(
        &f.app,
        &home2,
        &[
            "sync",
            "--locked",
            "--require-sig",
            "--registry-key",
            &f.pub_hex,
        ],
    );
    assert_eq!(c, 2, "vendor-hit registry thiếu sig phải bị chặn: {e}");
    assert!(e.contains("VS0708"), "{e}");
    f.don();
}

#[test]
fn st939_sync_fastpath_registry_van_kiem_require_sig() {
    let f = fixture("regfast");
    // Gói đã nằm trong Global Store từ `add` không cờ ⇒ đi fast-path registry, nhưng
    // vẫn phải bị chặn khi chữ ký trong lock bị sai hoặc thiếu với --require-sig.
    f.dat_lock(&f.lock_sai_sig());
    let (c, _o, e) = vis(
        &f.app,
        &f.home,
        &[
            "sync",
            "--locked",
            "--require-sig",
            "--registry-key",
            &f.pub_hex,
        ],
    );
    assert_eq!(c, 2, "fast-path registry sai sig phải bị chặn: {e}");
    assert!(e.contains("VS0708"), "{e}");
    f.dat_lock(&f.lock_bo_sig());
    let (c, _o, e) = vis(
        &f.app,
        &f.home,
        &[
            "sync",
            "--locked",
            "--require-sig",
            "--registry-key",
            &f.pub_hex,
        ],
    );
    assert_eq!(c, 2, "fast-path registry thiếu sig phải bị chặn: {e}");
    assert!(e.contains("VS0708"), "{e}");
    // Đối chứng: sig nguyên vẹn ⇒ xanh.
    f.dat_lock(&f.lock);
    let (c, o, e) = vis(
        &f.app,
        &f.home,
        &[
            "sync",
            "--locked",
            "--require-sig",
            "--registry-key",
            &f.pub_hex,
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    f.don();
}
