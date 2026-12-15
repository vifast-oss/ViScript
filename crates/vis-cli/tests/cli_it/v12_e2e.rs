// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-398a** (Sóng 87, Track v1.2) — E2E liên chuỗi toàn bộ tính năng Track v1.2.0.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn tmp_dir(tag: &str) -> PathBuf {
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-v12e2e-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/pkg/registry")
}

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).expect("mkdir");
    for e in std::fs::read_dir(src).expect("rd") {
        let e = e.expect("entry");
        let p = e.path();
        let q = dst.join(e.file_name());
        if p.is_dir() {
            copy_dir(&p, &q);
        } else {
            std::fs::copy(&p, &q).expect("copy");
        }
    }
}

fn vis(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .env("VIS_HOME", cwd.join(".vis-home"))
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn vis_env(cwd: &Path, args: &[&str], envs: &[(&str, &Path)]) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.current_dir(cwd)
        .args(args)
        .env("VIS_HOME", cwd.join(".vis-home"));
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

#[test]
fn v12_e2e_pkg_yanked_tree_verify_va_run_vm_cache() {
    let d = tmp_dir("pkg");
    let reg = d.join("registry");
    copy_dir(&fixture(), &reg);
    // đánh dấu http@1.0.0 yanked ⇒ MVS chọn bản nhỏ nhất kế tiếp 1.9.0.
    std::fs::write(reg.join("http/1.0.0/.yanked"), "").expect("yanked marker");
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nentry = \"app.vis\"\n",
    )
    .expect("vis.toml");

    let (c, _o, e) = vis(&d, &["add", "http", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "add stderr: {e}");
    let lock = std::fs::read_to_string(d.join("vis.lock")).unwrap_or_default();
    assert!(lock.contains("lock_version = 4"), "lock: {lock}");
    assert!(lock.contains("name = \"http\""), "lock: {lock}");
    assert!(lock.contains("version = \"1.9.0\""), "lock: {lock}");
    assert!(!lock.contains("1.10.0"), "không được chọn bản cao: {lock}");
    assert!(!lock.contains("files"), "v4 không có files[]: {lock}");

    let (c, o, e) = vis(&d, &["pkg", "tree"]);
    assert_eq!(c, 0, "tree stderr: {e}");
    assert!(o.contains("http 1.9.0"), "tree stdout: {o}");
    assert!(o.contains("util"), "tree stdout: {o}");

    let (c, o, e) = vis(&d, &["pkg", "tree", "--json"]);
    assert_eq!(c, 0, "tree json stderr: {e}");
    assert!(o.contains("\"roots\""), "tree json: {o}");
    assert!(o.contains("\"packages\""), "tree json: {o}");

    let (c, o, e) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 0, "verify stderr: {e}");
    assert!(o.contains("vis pkg verify: OK"), "verify stdout: {o}");

    // chạy script dùng pkg.http (interp + VM) — parity byte.
    let cache = d.join("cache");
    std::fs::create_dir_all(&cache).expect("cache");
    let script = d.join("app.vis");
    std::fs::write(
        &script,
        "from pkg/http use http_version\n\nfn main():\n    print(http_version())\n",
    )
    .expect("write script");
    for extra in [&[][..], &["--vm"][..]] {
        let mut args = vec!["run", "--no-strict-caps"];
        args.extend_from_slice(extra);
        args.push(script.to_str().unwrap());
        let (c, o, e) = vis_env(&d, &args, &[("VIS_CACHE_DIR", cache.as_path())]);
        assert_eq!(c, 0, "run stderr: {e}");
        assert_eq!(o, "190\n", "run stdout: {o}");
    }

    // sửa một tệp trong Global Store (phải bỏ chỉ-đọc trước) ⇒ verify exit 2.
    let store = d.join(".vis-home/store/pkg");
    let mut files = Vec::new();
    fn walk(p: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = std::fs::read_dir(p) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().and_then(|x| x.to_str()) == Some("vis") {
                    out.push(p);
                }
            }
        }
    }
    walk(&store, &mut files);
    files.sort();
    let target = files.first().expect("có file .vis trong store");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o644));
    }
    let mut bytes = std::fs::read(target).expect("read");
    bytes[0] ^= 1;
    std::fs::write(target, bytes).expect("write corrupt");
    let (c, _o, _e) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 2, "verify sau hỏng phải exit 2");
    let _ = std::fs::remove_dir_all(&d);
}

fn dem_dong(haystack: &str, needle: &str) -> usize {
    haystack.lines().filter(|l| l.contains(needle)).count()
}

#[test]
fn v12_e2e_audit_caps_va_cache_source_hash_parity() {
    let d = tmp_dir("audit");
    let cache = d.join("cache");
    std::fs::create_dir_all(&cache).expect("cache");
    let data = d.join("data.txt");
    std::fs::write(&data, "xin-chao").expect("data");
    let data_s = data.to_string_lossy().replace('\\', "/");
    let script = d.join("read.vis");
    std::fs::write(
        &script,
        format!(
            "use std/fs\n\nfn main():\n    match fs.read(\"{}\"): \n        Ok(s): print(s)\n        Err(e): print(\"ERR {{e}}\")\n",
            data_s
        ),
    )
    .expect("script");

    let (c1, o1, e1) = vis_env(
        &d,
        &[
            "run",
            "--no-strict-caps",
            "--audit-caps",
            script.to_str().unwrap(),
        ],
        &[("VIS_CACHE_DIR", cache.as_path())],
    );
    let (c2, o2, e2) = vis_env(
        &d,
        &[
            "run",
            "--no-strict-caps",
            "--vm",
            "--audit-caps",
            script.to_str().unwrap(),
        ],
        &[("VIS_CACHE_DIR", cache.as_path())],
    );
    assert_eq!(c1, 0, "interp stderr: {e1}");
    assert_eq!(c2, 0, "vm stderr: {e2}");
    assert_eq!(o1, o2, "stdout parity interp/vm");
    assert_eq!(o1, "xin-chao\n", "stdout: {o1}");
    assert_eq!(
        dem_dong(&e1, "[audit-caps] thiếu cap[Dir]"),
        1,
        "interp stderr: {e1}"
    );
    assert_eq!(
        dem_dong(&e2, "[audit-caps] thiếu cap[Dir]"),
        1,
        "vm stderr: {e2}"
    );
    assert_eq!(
        dem_dong(&e1, "[audit-caps] thiếu cap[Proc]"),
        0,
        "interp: {e1}"
    );
    assert_eq!(dem_dong(&e2, "[audit-caps] thiếu cap[Proc]"), 0, "vm: {e2}");

    // swap .vbc in VIS_CACHE_DIR with another script's vbc
    let other = d.join("other.vis");
    std::fs::write(&other, "fn main():\n    print(\"KHAC\")\n").expect("other");
    let (co, oo, eo) = vis_env(
        &d,
        &["run", "--no-strict-caps", "--vm", other.to_str().unwrap()],
        &[("VIS_CACHE_DIR", cache.as_path())],
    );
    assert_eq!(co, 0, "other stderr: {eo}");
    assert_eq!(oo, "KHAC\n");

    fn tim_vbc(dir: &Path) -> Vec<PathBuf> {
        let mut ds = Vec::new();
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    ds.extend(tim_vbc(&p));
                } else if p.extension().and_then(|x| x.to_str()) == Some("vbc") {
                    ds.push(p);
                }
            }
        }
        ds
    }
    let vbcs = tim_vbc(&cache);
    assert!(vbcs.len() >= 2, "cần >=2 vbc, có {}", vbcs.len());
    // find vbc for read.vis by running read.vis again fresh? Easier: identify by running read.vis to a clean cache, capture vbc, and other to clean cache. Simpler approach: use two separate cache dirs to get each vbc, then plant other's into main.
    let cache_a = d.join("cache_a");
    let cache_b = d.join("cache_b");
    std::fs::create_dir_all(&cache_a).unwrap();
    std::fs::create_dir_all(&cache_b).unwrap();
    let _ = vis_env(
        &d,
        &["run", "--no-strict-caps", "--vm", script.to_str().unwrap()],
        &[("VIS_CACHE_DIR", cache_a.as_path())],
    );
    let _ = vis_env(
        &d,
        &["run", "--no-strict-caps", "--vm", other.to_str().unwrap()],
        &[("VIS_CACHE_DIR", cache_b.as_path())],
    );
    let vbc_a = tim_vbc(&cache_a);
    let vbc_b = tim_vbc(&cache_b);
    assert_eq!(vbc_a.len(), 1);
    assert_eq!(vbc_b.len(), 1);
    let bytes_b = std::fs::read(&vbc_b[0]).unwrap();
    std::fs::write(&vbc_a[0], bytes_b).unwrap();

    let (c3, o3, e3) = vis_env(
        &d,
        &[
            "run",
            "--no-strict-caps",
            "--vm",
            "--audit-caps",
            script.to_str().unwrap(),
        ],
        &[("VIS_CACHE_DIR", cache_a.as_path())],
    );
    assert_eq!(c3, 0, "swapped stderr: {e3}");
    assert_eq!(o3, "xin-chao\n", "swapped stdout: {o3}");
    assert_eq!(
        dem_dong(&e3, "[audit-caps] thiếu cap[Dir]"),
        1,
        "swapped stderr: {e3}"
    );

    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn v12_e2e_sandbox_check_strict_va_dry_tuyet_doi() {
    let d = tmp_dir("sbx");
    let f = d.join("a.vis");
    std::fs::write(&f, "fn main():\n    print(\"x\")\n").expect("ghi");

    // --sandbox-check --strict-caps
    let (c, o, _e) = vis(
        &d,
        &[
            "run",
            "--sandbox-check",
            "--strict-caps",
            f.to_str().unwrap(),
        ],
    );
    assert!(o.contains("strict-caps: bật"), "stdout: {o}");
    if cfg!(target_os = "linux") {
        assert_eq!(c, 0, "linux sandbox-check exit: {c}, stdout: {o}");
        assert!(o.contains("ABI=V"), "linux stdout: {o}");
    } else {
        assert_eq!(c, 3, "non-linux sandbox-check exit: {c}, stdout: {o}");
    }

    // `--dry` **mặc định** của `track/v2.0` (`ADR-014` #33) đã siết; `--no-strict-caps` mới tắt.
    let (c1, o1, e1) = vis(&d, &["run", "--dry", f.to_str().unwrap()]);
    assert_eq!(c1, 0, "stderr: {e1}");
    assert!(o1.is_empty(), "stdout: {o1}");
    assert!(e1.contains("(không khai báo quyền)"), "stderr: {e1}");
    assert!(e1.contains("strict-caps: bật"), "stderr: {e1}");

    let (c2, o2, e2) = vis(
        &d,
        &["run", "--no-strict-caps", "--dry", f.to_str().unwrap()],
    );
    assert_eq!(c2, 0, "stderr: {e2}");
    assert!(o2.is_empty(), "stdout: {o2}");
    assert_eq!(
        e2, "(không khai báo quyền)\nstrict-caps: tắt\n",
        "stderr: {e2:?}"
    );

    let _ = std::fs::remove_dir_all(&d);
}
