// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-949** — vendor staging nguyên tử, publish dọn tmp mồ côi.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st949-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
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

fn ghi(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi");
}

fn doc(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()))
}

fn snap_cay(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn di(p: &Path, root: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let Ok(rd) = std::fs::read_dir(p) else { return };
        let mut ds: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        ds.sort();
        for x in ds {
            if x.is_dir() {
                di(&x, root, out);
            } else if let Ok(b) = std::fs::read(&x) {
                let rel = x
                    .strip_prefix(root)
                    .unwrap_or(&x)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, b));
            }
        }
    }
    let mut out = Vec::new();
    di(root, root, &mut out);
    out
}

struct Fixture {
    d: PathBuf,
    home: PathBuf,
    app: PathBuf,
    reg: PathBuf,
}

fn fixture(tag: &str) -> Fixture {
    let d = tmp_dir(tag);
    let home = d.join(".vis-home");
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    );
    ghi(&pkg.join("src/lib.vis"), "pub fn so() -> int:\n    42\n");
    let (c, o, e) = vis_home(&pkg, &home, &["pkg", "keygen", "-o", "keys"]);
    assert_eq!(c, 0, "{o}{e}");
    let pub_hex = doc(&pkg.join("keys/ed25519.pub")).trim().to_string();
    let reg = d.join("reg");
    let (c, o, e) = vis_home(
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
    ghi(
        &app.join("src/main.vis"),
        "use pkg/foo as f\nfn main():\n    print(f.so())\n",
    );
    let (c, o, e) = vis_home(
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
    Fixture { d, home, app, reg }
}

impl Fixture {
    fn vis(&self, args: &[&str]) -> (i32, String, String) {
        vis_home(&self.app, &self.home, args)
    }
    fn don(&self) {
        let _ = std::fs::remove_dir_all(&self.d);
    }
}

#[test]
fn st949_vendor_thanh_cong_khong_sot_tmp_bak() {
    let f = fixture("vok");
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(f.app.join("vendor/foo@1.0.0/vis.toml").is_file());
    // Lần 2 đích đã tồn tại: bak-first thay nguyên tử, không sót tmp/bak.
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    assert_eq!(c, 0, "{o}{e}");
    let vroot = f.app.join("vendor");
    let sot: Vec<String> = std::fs::read_dir(&vroot)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n.starts_with(".vendor-tmp-") || n.starts_with(".vendor-bak-"))
                .collect()
        })
        .unwrap_or_default();
    assert!(sot.is_empty(), "không được sót tmp/bak: {sot:?}");
    assert!(f.app.join("vendor/foo@1.0.0/src/lib.vis").is_file());
    f.don();
}

#[cfg(unix)]
#[test]
fn st949_vendor_loi_giu_ban_cu() {
    use std::os::unix::fs::PermissionsExt;
    let f = fixture("vfail");
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    assert_eq!(c, 0, "{o}{e}");
    let dest = f.app.join("vendor/foo@1.0.0");
    let truoc = snap_cay(&dest);
    assert!(!truoc.is_empty());
    let vroot = f.app.join("vendor");
    std::fs::set_permissions(&vroot, std::fs::Permissions::from_mode(0o500)).unwrap();
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    let sau = snap_cay(&dest);
    std::fs::set_permissions(&vroot, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_ne!(c, 0, "vendor phải lỗi khi gốc vendor chỉ-đọc: {o}{e}");
    assert_eq!(sau, truoc, "lỗi giữa chừng phải giữ nguyên bản cũ");
    f.don();
}
