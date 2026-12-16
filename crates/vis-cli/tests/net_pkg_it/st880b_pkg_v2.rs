// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §3)** — test đỏ-trước cho Sparse Index cục bộ + `.tar.gz`, Ed25519,
//! quy trình `keygen → pack (0 manifest.json) → publish → add → sync → vendor → frozen →
//! remove → gc`, auto-sync `vis run` (và fail-closed `--frozen`), `url`/`github:` mở rộng,
//! gỡ stub ST-880b.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st880b-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(d.join(".vis_home_root"), "").expect("marker");
    d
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

fn vis_env(cwd: &Path, args: &[&str], home: &Path, envs: &[(&str, &str)]) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.current_dir(cwd).args(args).env("VIS_HOME", home);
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

fn vis(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    vis_env(cwd, args, &vis_home(cwd), &[])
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

fn ghi_goi_reg(reg: &Path, ten: &str, ver: &str, entry: &str, than: &str) {
    let dir = reg.join(ten).join(ver);
    ghi(
        &dir.join("vis.toml"),
        &format!("[package]\nname = \"{ten}\"\nversion = \"{ver}\"\nentry = \"{entry}\"\n"),
    );
    ghi(&dir.join(entry), than);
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

#[test]
fn sparse_cuc_bo_keygen_pack_publish_add_vendor_remove_gc() {
    let d = tmp_dir("flow");
    let home = vis_home(&d);
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\nlicense = \"MIT OR Apache-2.0\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    );
    ghi(&pkg.join("src/lib.vis"), "pub fn so() -> int:\n    42\n");
    // keygen
    let (c, o, e) = vis(&pkg, &["pkg", "keygen", "-o", "keys"]);
    assert_eq!(c, 0, "{o}{e}");
    let pub_p = pkg.join("keys/ed25519.pub");
    let sec_p = pkg.join("keys/ed25519.key");
    assert!(pub_p.is_file() && sec_p.is_file(), "{o}{e}");
    let pub_hex = doc(&pub_p).trim().to_string();
    assert_eq!(pub_hex.len(), 64);
    assert!(o.contains(&pub_hex), "{o}");
    // pack ký
    let (c, o, e) = vis(
        &pkg,
        &[
            "pkg",
            "pack",
            "-o",
            "dist/foo-1.0.0.tar.gz",
            "--sign-key",
            "keys/ed25519.key",
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    let arc = pkg.join("dist/foo-1.0.0.tar.gz");
    assert!(arc.is_file());
    let pack_out = format!("{o}{e}");
    assert!(pack_out.contains("archive_sha256 = "), "{pack_out}");
    assert!(pack_out.contains("tree_sha256 = "), "{pack_out}");
    assert!(!pkg.join("manifest.json").exists());
    // publish lên sparse cục bộ
    let reg = d.join("reg");
    let (c, o, e) = vis(
        &pkg,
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
    assert!(reg.join("index/3/f/foo.json").is_file(), "{o}{e}");
    assert!(reg.join("archives/foo/1.0.0.tar.gz").is_file());
    // app thêm gói từ sparse cục bộ có kiểm chữ ký
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/foo as f\nfn main():\n    print(f.so())\n",
    );
    let (c, o, e) = vis(
        &app,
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
    assert!(lock.contains("tree_sha256 = "), "{lock}");
    assert!(lock.contains("sig = "), "{lock}");
    assert!(lock.contains("registry+"), "{lock}");
    assert!(doc(&app.join("vis.toml")).contains("foo"));
    let (c, o, e) = vis(&app, &["run"]);
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o.trim(), "42");
    // sync offline/locked ổn
    let (c, o, e) = vis(&app, &["sync", "--locked"]);
    assert_eq!(c, 0, "{o}{e}");
    // vendor mặc định ./vendor rồi chạy --frozen với VIS_HOME sạch
    let (c, o, e) = vis(&app, &["pkg", "vendor"]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(app.join("vendor/foo@1.0.0/vis.toml").is_file());
    assert!(app.join("vendor/foo@1.0.0/src/lib.vis").is_file());
    let home_sach = d.join("home-sach");
    let (c, o, e) = vis_env(&app, &["run", "--frozen"], &home_sach, &[]);
    assert_eq!(c, 0, "vendor frozen sạch: {o}{e}");
    assert_eq!(o.trim(), "42");
    // remove + gc dọn gói mồ côi
    let (c, o, e) = vis(
        &app,
        &["remove", "foo", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{o}{e}");
    assert!(!doc(&app.join("vis.lock")).contains("name = \"foo\""));
    let store = home.join("store/pkg");
    // ST-890: GC có grace 60s cho gói vừa cài còn marker — làm cũ mtime để kiểm dọn mồ côi.
    #[cfg(unix)]
    if let Ok(rd) = std::fs::read_dir(&store) {
        for e in rd.flatten() {
            let p = e.path();
            if let Ok(f) = std::fs::File::open(&p) {
                let cu = std::time::SystemTime::now() - std::time::Duration::from_secs(120);
                let _ = f.set_modified(cu);
            }
        }
    }
    let (c, o, e) = vis_env(
        &app,
        &["pkg", "gc", "--root", app.to_str().unwrap()],
        &home,
        &[],
    );
    assert_eq!(c, 0, "{o}{e}");
    let con_lai = if store.is_dir() {
        std::fs::read_dir(&store).unwrap().count()
    } else {
        0
    };
    assert_eq!(con_lai, 0, "gc phải dọn foo mồ côi: {o}{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn auto_sync_khi_run_va_frozen_chan_thieu() {
    let d = tmp_dir("autosync");
    let home = vis_home(&d);
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"bar\"\nversion = \"0.2.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(
        &pkg.join("src/lib.vis"),
        "pub fn gia_tri() -> int:\n    7\n",
    );
    let reg = d.join("reg");
    let (c, o, e) = vis(
        &pkg,
        &["pkg", "publish", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{o}{e}");
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nbar = \"^0.2.0\"\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/bar as b\nfn main():\n    print(b.gia_tri())\n",
    );
    // chưa có vis.lock: --frozen fail-closed
    let (c, _o, e) = vis(&app, &["run", "--frozen"]);
    assert_eq!(c, 2, "frozen phải chặn khi thiếu lock: {e}");
    assert!(!app.join("vis.lock").exists());
    // vis run thường tự đồng bộ từ sparse cục bộ rồi chạy
    let (c, o, e) = vis(&app, &["run", "--registry", reg.to_str().unwrap()]);
    // `vis run` không nhận --registry (chỉ sync/add...) ⇒ dùng VIS_REGISTRY môi trường
    let _ = (c, o, e);
    let (c, o, e) = vis_env(
        &app,
        &["run"],
        &home,
        &[("VIS_REGISTRY", reg.to_str().unwrap())],
    );
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o.trim(), "7");
    assert!(
        app.join("vis.lock").is_file(),
        "auto-sync phải ghi lock: {o}{e}"
    );
    // VIS_HOME sạch + lock sẵn: --frozen chặn thiếu store, run thường tự tải lại
    let home2 = d.join("home2");
    let (c, _o, e) = vis_env(
        &app,
        &["run", "--frozen"],
        &home2,
        &[("VIS_REGISTRY", reg.to_str().unwrap())],
    );
    assert_eq!(c, 2, "frozen chặn thiếu store: {e}");
    let (c, o, e) = vis_env(
        &app,
        &["run"],
        &home2,
        &[("VIS_REGISTRY", reg.to_str().unwrap())],
    );
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o.trim(), "7");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn chu_ky_sai_bi_tu_choi_vs0708() {
    let d = tmp_dir("badsig");
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"baz\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    );
    ghi(&pkg.join("src/lib.vis"), "pub fn x() -> int:\n    1\n");
    let reg = d.join("reg");
    // gói chưa ký
    let (c, o, e) = vis(
        &pkg,
        &["pkg", "publish", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{o}{e}");
    let (c, o, e) = vis(&pkg, &["pkg", "keygen", "-o", "keys"]);
    assert_eq!(c, 0, "{o}{e}");
    let pub_hex = doc(&pkg.join("keys/ed25519.pub")).trim().to_string();
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app.join("src/main.vis"), "fn main():\n    pass\n");
    // không có chữ ký + có key ⇒ VS0708
    let (c, _o, e) = vis(
        &app,
        &[
            "add",
            "baz",
            "--registry",
            reg.to_str().unwrap(),
            "--registry-key",
            &pub_hex,
        ],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0708"), "{e}");
    // ký đúng bản 1.0.1 (ST-889: không ghi đè 1.0.0); key đúng chạy, key sai ⇒ VS0708.
    let reg_signed = d.join("reg-signed");
    let rs = reg_signed.to_str().unwrap();
    std::fs::write(
        pkg.join("vis.toml"),
        "[package]\nname = \"baz\"\nversion = \"1.0.1\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    )
    .unwrap();
    let (c, o, e) = vis(
        &pkg,
        &[
            "pkg",
            "publish",
            "--registry",
            rs,
            "--sign-key",
            "keys/ed25519.key",
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    let app2 = d.join("app2");
    ghi(
        &app2.join("vis.toml"),
        "[package]\nname = \"app2\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app2.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, o, e) = vis(
        &app2,
        &[
            "add",
            "baz@1.0.1",
            "--registry",
            rs,
            "--registry-key",
            &pub_hex,
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    let bad_key = "00".repeat(32);
    let app3 = d.join("app3");
    ghi(
        &app3.join("vis.toml"),
        "[package]\nname = \"app3\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app3.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(
        &app3,
        &[
            "add",
            "baz@1.0.1",
            "--registry",
            rs,
            "--registry-key",
            &bad_key,
        ],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0708"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn github_url_mo_rong_va_sai_http_tu_choi() {
    let d = tmp_dir("url");
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(
        &app,
        &["add", "u", "--url", "http://example.invalid/u.tar.gz"],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("HTTPS"), "{e}");
    assert!(!app.join("vis.lock").exists());
    let (c, _o, e) = vis(
        &app,
        &[
            "add",
            "github:owner/repo",
            "--registry",
            "https://example.invalid",
        ],
    );
    assert_eq!(c, 2, "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn sparse_da_major_a_c1_va_b_c2_dong_thoi() {
    let d = tmp_dir("mm");
    let home = vis_home(&d);
    let reg = d.join("reg");
    for (dir, name, ver, body) in [
        ("c1", "c", "1.2.0", "pub fn v() -> str:\n    \"c1\"\n"),
        ("c2", "c", "2.0.1", "pub fn v() -> str:\n    \"c2\"\n"),
        (
            "a",
            "a",
            "1.0.0",
            "use pkg/c as c\npub fn f() -> str:\n    c.v()\n",
        ),
        (
            "b",
            "b",
            "1.0.0",
            "use pkg/c as c\npub fn f() -> str:\n    c.v()\n",
        ),
    ] {
        let pkg = d.join(dir);
        let deps = match name {
            "a" => "\n[dependencies]\nc = \"^1.0.0\"\n",
            "b" => "\n[dependencies]\nc = \"^2.0.0\"\n",
            _ => "",
        };
        ghi(
            &pkg.join("vis.toml"),
            &format!(
                "[package]\nname = \"{name}\"\nversion = \"{ver}\"\nentry = \"src/lib.vis\"\n{deps}"
            ),
        );
        ghi(&pkg.join("src/lib.vis"), body);
        let (c, o, e) = vis(
            &pkg,
            &["pkg", "publish", "--registry", reg.to_str().unwrap()],
        );
        assert_eq!(c, 0, "{name}: {o}{e}");
    }
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/a as a\nuse pkg/b as b\nfn main():\n    print(a.f() + b.f())\n",
    );
    for spec in ["a", "b"] {
        let (c, o, e) = vis(&app, &["add", spec, "--registry", reg.to_str().unwrap()]);
        assert_eq!(c, 0, "{spec}: {o}{e}");
    }
    let lock = doc(&app.join("vis.lock"));
    assert!(lock.contains("version = \"1.2.0\""), "{lock}");
    assert!(lock.contains("version = \"2.0.1\""), "{lock}");
    assert!(lock.contains("deps = [\"c = c@1.2.0\"]"), "{lock}");
    assert!(lock.contains("deps = [\"c = c@2.0.1\"]"), "{lock}");
    let (c, o, e) = vis_env(&app, &["run"], &home, &[]);
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o.trim(), "c1c2");
    let (c, o, e) = vis(&app, &["pkg", "outdated"]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.contains("a 1.0.0"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn auto_sync_check_test_bench_workspace_va_add_dev() {
    let d = tmp_dir("autosync2");
    let reg = d.join("reg");
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"bar\"\nversion = \"0.2.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(
        &pkg.join("src/lib.vis"),
        "pub fn gia_tri() -> int:\n    7\n",
    );
    let (c, o, e) = vis(
        &pkg,
        &["pkg", "publish", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{o}{e}");

    let lam_app = |ten: &str| -> std::path::PathBuf {
        let app = d.join(ten);
        ghi(
            &app.join("vis.toml"),
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nbar = \"^0.2.0\"\n",
        );
        ghi(
            &app.join("src/main.vis"),
            "use pkg/bar as b\nfn main():\n    print(b.gia_tri())\ntest fn t():\n    assert b.gia_tri() == 7\nbench fn b():\n    assert b.gia_tri() == 7\n",
        );
        app
    };

    // check auto-sync: --frozen fail-closed khi thiếu lock, rồi check thường tự đồng bộ.
    let app = lam_app("app-check");
    let (c, _o, e) = vis_env(
        &app,
        &["check", "--frozen"],
        &d.join("h-cf"),
        &[("VIS_REGISTRY", reg.to_str().unwrap())],
    );
    assert_eq!(c, 2, "check --frozen phải chặn: {e}");
    assert!(!app.join("vis.lock").exists());
    let (c, o, e) = vis_env(
        &app,
        &["check"],
        &d.join("h-c"),
        &[("VIS_REGISTRY", reg.to_str().unwrap())],
    );
    assert_eq!(c, 0, "check auto-sync: {o}{e}");
    assert!(app.join("vis.lock").is_file());

    let app_t = lam_app("app-test");
    let (c, o, e) = vis_env(
        &app_t,
        &["test"],
        &d.join("h-t"),
        &[("VIS_REGISTRY", reg.to_str().unwrap())],
    );
    assert_eq!(c, 0, "test auto-sync: {o}{e}");
    assert!(o.contains("ok 1 - t"), "{o}{e}");
    assert!(app_t.join("vis.lock").is_file());

    let app_b = lam_app("app-bench");
    let (c, o, e) = vis_env(
        &app_b,
        &["bench", "--iters", "1", "--samples", "1", "--warmup", "0"],
        &d.join("h-b"),
        &[("VIS_REGISTRY", reg.to_str().unwrap())],
    );
    assert_eq!(c, 0, "bench auto-sync: {o}{e}");
    assert!(o.contains("bench b"), "{o}{e}");
    assert!(app_b.join("vis.lock").is_file());

    // workspace: chạy -p app từ gốc chưa có vis.lock ⇒ auto-sync tạo lock gốc.
    let ws = d.join("ws");
    ghi(
        &ws.join("vis.toml"),
        "[workspace]\nmembers = [\"app\"]\n\n[workspace.dependencies]\nbar = \"^0.2.0\"\n",
    );
    ghi(
        &ws.join("app/vis.toml"),
        "[package]\nname = \"wsapp\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nbar = { workspace = true }\n",
    );
    ghi(
        &ws.join("app/src/main.vis"),
        "use pkg/bar as b\nfn main():\n    print(b.gia_tri())\n",
    );
    let (c, o, e) = vis_env(
        &ws,
        &["run", "-p", "app"],
        &d.join("h-ws"),
        &[("VIS_REGISTRY", reg.to_str().unwrap())],
    );
    assert_eq!(c, 0, "workspace auto-sync: {o}{e}");
    assert_eq!(o.trim(), "7");
    let lock = doc(&ws.join("vis.lock"));
    assert!(lock.contains("[workspace_member.wsapp]"), "{lock}");

    // vis add --dev ghi [dev-dependencies] + lock dev_deps.
    let app_d = d.join("app-dev");
    ghi(
        &app_d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &app_d.join("src/main.vis"),
        "use pkg/bar as b\ntest fn dev_ok():\n    assert b.gia_tri() == 7\n",
    );
    let (c, o, e) = vis_env(
        &app_d,
        &["add", "bar", "--dev", "--registry", reg.to_str().unwrap()],
        &d.join("h-d"),
        &[],
    );
    assert_eq!(c, 0, "add --dev: {o}{e}");
    let tom = doc(&app_d.join("vis.toml"));
    assert!(tom.contains("[dev-dependencies]"), "{tom}");
    let lock = doc(&app_d.join("vis.lock"));
    assert!(lock.contains("dev_deps = [\"bar = bar@0.2.0\"]"), "{lock}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn registry_http_bi_tu_choi_khong_ha_cap() {
    let d = tmp_dir("http-reg");
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(
        &app,
        &["add", "foo", "--registry", "http://example.invalid"],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("HTTPS"), "{e}");
    assert!(!app.join("vis.lock").exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn verify_kiem_sig_va_manifest_hash() {
    let d = tmp_dir("verify");
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    );
    ghi(&pkg.join("src/lib.vis"), "pub fn so() -> int:\n    42\n");
    let (c, o, e) = vis(&pkg, &["pkg", "keygen", "-o", "keys"]);
    assert_eq!(c, 0, "{o}{e}");
    let pub_hex = doc(&pkg.join("keys/ed25519.pub")).trim().to_string();
    let reg = d.join("reg");
    let (c, o, e) = vis(
        &pkg,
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
    let (c, o, e) = vis(
        &app,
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
    let (c, o, e) = vis(&app, &["pkg", "verify"]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.contains("OK"), "{o}");
    // Sửa chữ ký đã ghim trong lock ⇒ VS0708.
    let lock_p = app.join("vis.lock");
    let lock_goc = doc(&lock_p);
    let mut hong = String::new();
    let mut trong_sig = false;
    for ch in lock_goc.chars() {
        if trong_sig {
            if ch == '"' {
                trong_sig = false;
                hong.push(ch);
            } else if ch == '\n' || ch == ' ' {
                hong.push(ch);
            } else {
                hong.push('0');
            }
        } else {
            hong.push(ch);
        }
        if !trong_sig && hong.ends_with("sig = \"") {
            trong_sig = true;
        }
    }
    assert!(hong != lock_goc, "lock phải có sig để sửa: {lock_goc}");
    std::fs::write(&lock_p, hong).unwrap();
    let (c, _o, e) = vis(&app, &["pkg", "verify"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0708"), "{e}");
    std::fs::write(&lock_p, lock_goc).unwrap();
    // Đổi vis.toml sau lock ⇒ manifest_hash lệch (VS0706) trước khi kiểm gói.
    let toml_p = app.join("vis.toml");
    let toml_goc = doc(&toml_p);
    std::fs::write(&toml_p, format!("{toml_goc}\n# doi manifest\n")).unwrap();
    let (c, _o, e) = vis(&app, &["pkg", "verify"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0706"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn remove_rollback_khi_giai_lai_loi_va_keygen_khong_ghi_de() {
    let d = tmp_dir("rollback");
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    );
    ghi(&pkg.join("src/lib.vis"), "pub fn so() -> int:\n    1\n");
    let (c, o, e) = vis(&pkg, &["pkg", "keygen", "-o", "keys"]);
    assert_eq!(c, 0, "{o}{e}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(pkg.join("keys/ed25519.key"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "khoá bí mật phải 0600");
    }
    let (c, _o, e) = vis(&pkg, &["pkg", "keygen", "-o", "keys"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("không ghi đè"), "{e}");
    let reg = d.join("reg");
    let (c, o, e) = vis(
        &pkg,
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
    let pub_hex = doc(&pkg.join("keys/ed25519.pub")).trim().to_string();
    let (c, o, e) = vis(
        &app,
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
    let toml_p = app.join("vis.toml");
    let lock_p = app.join("vis.lock");
    let toml_goc = doc(&toml_p);
    let lock_goc = doc(&lock_p);
    // Thêm dep path hỏng trực tiếp (không qua add) để `remove` phải giải lại và thất bại.
    let toml_hong = format!("{toml_goc}\nbroken = {{ path = \"./khong-ton-tai\" }}\n");
    std::fs::write(&toml_p, &toml_hong).unwrap();
    let (c, _o, e) = vis(
        &app,
        &["remove", "foo", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(c, 2, "{e}");
    assert_eq!(doc(&toml_p), toml_hong, "remove lỗi phải rollback vis.toml");
    assert_eq!(doc(&lock_p), lock_goc, "remove lỗi không được đổi vis.lock");
    assert!(toml_hong.contains("foo"), "{toml_hong}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st889_workspace_member_chay_tu_thu_muc_member() {
    let d = tmp_dir("ws-member");
    let home = vis_home(&d);
    let reg = d.join("reg");
    ghi_goi_reg(
        &reg,
        "bar",
        "1.0.0",
        "src/lib.vis",
        "pub fn gia_tri() -> int:\n    7\n",
    );
    ghi(
        &d.join("vis.toml"),
        "[workspace]\nmembers = [\"app\"]\n\n[workspace.dependencies]\nbar = \"^1.0.0\"\n",
    );
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nbar = { workspace = true }\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/bar as b\nfn main():\n    print(b.gia_tri())\n",
    );
    let renv = reg.to_str().unwrap();
    let (c, o, e) = vis_env(&app, &["run"], &home, &[("VIS_REGISTRY", renv)]);
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o.trim(), "7");
    assert!(d.join("vis.lock").is_file(), "lock phải ở gốc workspace");
    assert!(
        !app.join("vis.lock").exists(),
        "không tạo lock trong member"
    );
    let (c, o, e) = vis_env(
        &app,
        &["run", "-p", "app"],
        &home,
        &[("VIS_REGISTRY", renv)],
    );
    assert_eq!(c, 0, "{o}{e}");
    assert_eq!(o.trim(), "7");
    let (c, o, e) = vis_env(&app, &["sync"], &home, &[("VIS_REGISTRY", renv)]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(!app.join("vis.lock").exists());
    let (c, _o, e) = vis_env(&app, &["add", "bar", "--registry", renv], &home, &[]);
    assert_eq!(c, 2, "add trong member phải bị chặn: {e}");
    assert!(e.contains("gốc workspace"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st889_update_theo_ten_giu_goi_khac_va_canh_bao() {
    let d = tmp_dir("upd-pin");
    let reg = d.join("reg");
    for (n, v) in [
        ("a", "1.0.0"),
        ("a", "1.1.0"),
        ("b", "1.0.0"),
        ("b", "1.1.0"),
    ] {
        ghi_goi_reg(
            &reg,
            n,
            v,
            "src/lib.vis",
            &format!("pub fn v() -> str:\n    \"{n}{v}\"\n"),
        );
    }
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\na = \">=1.0.0\"\nb = \">=1.0.0\"\n",
    );
    ghi(&app.join("src/main.vis"), "fn main():\n    pass\n");
    let r = reg.to_str().unwrap();
    let (c, o, e) = vis(&app, &["sync", "--registry", r]);
    assert_eq!(c, 0, "{o}{e}");
    let lock1 = doc(&app.join("vis.lock"));
    assert!(
        lock1.contains("name = \"a\"\nversion = \"1.0.0\""),
        "{lock1}"
    );
    assert!(
        lock1.contains("name = \"b\"\nversion = \"1.0.0\""),
        "{lock1}"
    );
    std::fs::remove_dir_all(reg.join("a/1.0.0")).unwrap();
    let (c, o, e) = vis(&app, &["update", "a", "--registry", r]);
    assert_eq!(c, 0, "{o}{e}");
    let lock2 = doc(&app.join("vis.lock"));
    assert!(
        lock2.contains("name = \"a\"\nversion = \"1.1.0\""),
        "{lock2}"
    );
    assert!(
        lock2.contains("name = \"b\"\nversion = \"1.0.0\""),
        "{lock2}"
    );
    assert!(
        !e.contains("lưu ý"),
        "không được cảnh báo khi giữ được b: {e}"
    );
    std::fs::remove_dir_all(reg.join("b/1.0.0")).unwrap();
    let (c, o, e) = vis(&app, &["update", "a", "--registry", r]);
    assert_eq!(c, 0, "{o}{e}");
    let lock3 = doc(&app.join("vis.lock"));
    assert!(
        lock3.contains("name = \"b\"\nversion = \"1.1.0\""),
        "{lock3}"
    );
    assert!(e.contains("lưu ý") && e.contains("ghim"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st889_dry_run_va_verify_store() {
    let d = tmp_dir("dry");
    let home = vis_home(&d);
    let reg = d.join("reg");
    ghi_goi_reg(
        &reg,
        "foo",
        "1.0.0",
        "src/lib.vis",
        "pub fn f() -> int:\n    1\n",
    );
    ghi_goi_reg(
        &reg,
        "bar",
        "1.0.0",
        "src/lib.vis",
        "pub fn g() -> int:\n    2\n",
    );
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nfoo = \"^1.0.0\"\n",
    );
    ghi(&app.join("src/main.vis"), "fn main():\n    pass\n");
    let r = reg.to_str().unwrap();
    let (c, o, e) = vis(&app, &["sync", "--registry", r]);
    assert_eq!(c, 0, "{o}{e}");
    let app_snap = snap_cay(&app);
    let home_snap = snap_cay(&home);
    for args in [
        vec!["sync", "--dry-run"],
        vec!["update", "foo", "--dry-run", "--registry", r],
        vec!["pkg", "lock", "--dry-run", "--registry", r],
        vec!["add", "bar", "--dry-run", "--registry", r],
        vec!["remove", "foo", "--dry-run"],
    ] {
        let (c, o, e) = vis(&app, &args);
        assert_eq!(c, 0, "{args:?}: {o}{e}");
        assert!(o.contains("dry-run"), "{args:?}: {o}");
    }
    assert_eq!(snap_cay(&app), app_snap, "dry-run không được đổi tệp dự án");
    assert_eq!(snap_cay(&home), home_snap, "dry-run không được đổi store");
    let add_dry = vis(&app, &["add", "bar", "--dry-run", "--registry", r]);
    assert_eq!(add_dry.0, 0, "{}", add_dry.2);
    assert!(
        add_dry.1.contains("(dry-run)")
            && add_dry.1.contains("bar = bar@1.0.0")
            && add_dry.1.contains("không ghi"),
        "{}",
        add_dry.1
    );
    let rm_dry = vis(&app, &["remove", "foo", "--dry-run"]);
    assert_eq!(rm_dry.0, 0, "{}", rm_dry.2);
    assert!(
        rm_dry.1.contains("(dry-run)") && rm_dry.1.contains("sẽ xoá foo"),
        "{}",
        rm_dry.1
    );
    assert_eq!(snap_cay(&app), app_snap, "add/remove dry-run không đổi tệp");
    assert_eq!(
        snap_cay(&home),
        home_snap,
        "add/remove dry-run không đổi store"
    );
    for args in [
        vec!["add", "bar", "--verify-store", "--registry", r],
        vec!["remove", "foo", "--verify-store"],
        vec!["update", "foo", "--verify-store", "--registry", r],
        vec!["sync", "--dry-run", "--verify-store"],
    ] {
        let (c, o, e) = vis(&app, &args);
        assert_eq!(c, 2, "{args:?}: {o}{e}");
        assert_eq!(snap_cay(&app), app_snap, "{args:?} không đổi dự án");
    }
    let update_dry = vis(&app, &["update", "foo", "--dry-run", "--registry", r]);
    assert_eq!(update_dry.0, 0, "{}", update_dry.2);
    assert!(
        update_dry.1.contains("(dry-run)") && update_dry.1.contains("foo 1.0.0"),
        "{}",
        update_dry.1
    );
    let app2 = d.join("app2");
    ghi(
        &app2.join("vis.toml"),
        "[package]\nname = \"app2\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nfoo = \"^1.0.0\"\n",
    );
    ghi(&app2.join("src/main.vis"), "fn main():\n    pass\n");
    let app2_toml = std::fs::read(app2.join("vis.toml")).unwrap();
    let (c, o, e) = vis(&app2, &["update", "foo", "--dry-run", "--registry", r]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.contains("dry-run"), "{o}");
    assert!(!app2.join("vis.lock").exists(), "dry-run không tạo lock");
    let (c, o, e) = vis(&app2, &["add", "bar", "--dry-run", "--registry", r]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.contains("(dry-run)") && o.contains("bar"), "{o}");
    assert!(
        !app2.join("vis.lock").exists(),
        "add dry-run không tạo lock"
    );
    assert_eq!(std::fs::read(app2.join("vis.toml")).unwrap(), app2_toml);
    let app2_snap = snap_cay(&app2);
    let home_snap2 = snap_cay(&home);
    let (c, _o, _e) = vis(
        &app2,
        &["add", "khong-co-goi", "--dry-run", "--registry", r],
    );
    assert_ne!(c, 0, "add gói không tồn tại phải lỗi");
    assert_eq!(snap_cay(&app2), app2_snap, "lỗi dry-run không đổi dự án");
    assert_eq!(snap_cay(&home), home_snap2, "lỗi dry-run không đổi store");

    // --verify-store phát hiện nội dung store bị sửa.
    let pkg_dir = home.join("store/pkg");
    let store_dir = std::fs::read_dir(&pkg_dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.starts_with("foo@1.0.0-"))
                .unwrap_or(false)
        })
        .expect("phải có gói foo trong store");
    let lib = store_dir.join("src/lib.vis");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&lib, std::fs::Permissions::from_mode(0o644));
    }
    std::fs::write(&lib, "pub fn f() -> int:\n    999\n").unwrap();
    let (c, _o, e) = vis(&app, &["sync", "--verify-store"]);
    assert_ne!(c, 0, "verify-store phải phát hiện sửa đổi");
    assert!(e.contains("VS0707"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st889_alias_trung_sua_toml_va_entry_bi_tu_choi() {
    let d = tmp_dir("toml-edit");
    let home = vis_home(&d);
    let reg = d.join("reg");
    ghi_goi_reg(
        &reg,
        "aa",
        "1.0.0",
        "src/lib.vis",
        "pub fn f() -> int:\n    1\n",
    );
    ghi_goi_reg(
        &reg,
        "bb",
        "1.0.0",
        "src/lib.vis",
        "pub fn g() -> int:\n    2\n",
    );
    let r = reg.to_str().unwrap();
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\naa = \"^1.0.0\"\n\n[dev-dependencies]\naa = \"^1.0.0\"\n",
    );
    ghi(&app.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(&app, &["sync", "--registry", r]);
    assert_eq!(c, 2, "alias trùng phải bị từ chối: {e}");
    assert!(e.contains("trùng"), "{e}");

    ghi(
        &app.join("vis.toml"),
        &format!(
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies] # chú thích\naa = {{\n  version = \"^1.0.0\",\n  registry = \"{r}\"\n}}\n"
        ),
    );
    let src1 = doc(&app.join("vis.toml"));
    let (c, _o, e) = vis(&app, &["add", "aa", "--dev", "--registry", r]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("đã có trong [dependencies]"), "{e}");
    assert_eq!(doc(&app.join("vis.toml")), src1, "lỗi không được sửa tệp");
    let (c, _o, e) = vis(
        &app,
        &["add", "bb", "--entry", "src/lib.vis", "--registry", r],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("--entry"), "{e}");
    assert_eq!(doc(&app.join("vis.toml")), src1);
    let (c, o, e) = vis_env(&app, &["add", "bb", "--registry", r], &home, &[]);
    assert_eq!(c, 0, "{o}{e}");
    let toml = doc(&app.join("vis.toml"));
    assert!(toml.contains("bb = { version = "), "{toml}");
    let lock = doc(&app.join("vis.lock"));
    assert!(
        lock.contains("name = \"aa\"") && lock.contains("name = \"bb\""),
        "{lock}"
    );
    let (c, o, e) = vis_env(&app, &["remove", "aa"], &home, &[]);
    assert_eq!(c, 0, "{o}{e}");
    let lock = doc(&app.join("vis.lock"));
    assert!(!lock.contains("name = \"aa\""), "{lock}");
    let (c, o, e) = vis(&app, &["sync", "--registry", r]);
    assert_eq!(c, 0, "{o}{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st889_rollback_store_khi_cai_loi_va_publish_outdated() {
    let d = tmp_dir("rb-store");
    let home = vis_home(&d);
    let reg = d.join("reg");
    ghi_goi_reg(
        &reg,
        "aaa",
        "1.0.0",
        "src/lib.vis",
        "pub fn a() -> int:\n    1\n",
    );
    ghi_goi_reg(
        &reg,
        "zzz",
        "1.0.0",
        "src/lib.vis",
        "pub fn z() -> int:\n    1\n",
    );
    let r = reg.to_str().unwrap();
    let app1 = d.join("app1");
    ghi(
        &app1.join("vis.toml"),
        "[package]\nname = \"a1\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nzzz = \"^1.0.0\"\n",
    );
    ghi(&app1.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, o, e) = vis(&app1, &["sync", "--registry", r]);
    assert_eq!(c, 0, "{o}{e}");
    let pkg_dir = home.join("store/pkg");
    let zzz_dir = std::fs::read_dir(&pkg_dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.starts_with("zzz@1.0.0-"))
                .unwrap_or(false)
        })
        .expect("zzz phải trong store");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fn mo(p: &Path) {
            if let Ok(rd) = std::fs::read_dir(p) {
                for e in rd.flatten() {
                    mo(&e.path());
                }
            }
            let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755));
        }
        mo(&zzz_dir);
    }
    std::fs::remove_dir_all(&zzz_dir).unwrap();
    std::fs::write(&zzz_dir, "chan").unwrap();
    let app2 = d.join("app2");
    ghi(
        &app2.join("vis.toml"),
        "[package]\nname = \"a2\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\naaa = \"^1.0.0\"\nzzz = \"^1.0.0\"\n",
    );
    ghi(&app2.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(&app2, &["sync", "--registry", r]);
    assert_eq!(c, 2, "phải lỗi khi store đích bị chặn: {e}");
    assert!(!app2.join("vis.lock").exists(), "không được ghi lock dở");
    let aaa_con = std::fs::read_dir(&pkg_dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .any(|p| {
            p.file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.starts_with("aaa@1.0.0-"))
                .unwrap_or(false)
        });
    assert!(!aaa_con, "rollback phải dọn gói aaa mới cài");
    assert!(zzz_dir.is_file(), "tệp chặn phải còn nguyên");

    // Publish không ghi đè; outdated có skipped cho dep path.
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"pub\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    );
    ghi(&pkg.join("src/lib.vis"), "pub fn f() -> int:\n    1\n");
    let reg2 = d.join("reg2");
    let r2 = reg2.to_str().unwrap();
    let (c, o, e) = vis(&pkg, &["pkg", "publish", "--registry", r2]);
    assert_eq!(c, 0, "{o}{e}");
    let idx = reg2.join("index/3/p/pub.json");
    let idx_bytes = std::fs::read(&idx).unwrap_or_default();
    let (c, o, e) = vis(&pkg, &["pkg", "publish", "--registry", r2]);
    assert_eq!(c, 2, "{o}{e}");
    assert!(e.contains("đã tồn tại"), "{e}");
    assert_eq!(std::fs::read(&idx).unwrap_or_default(), idx_bytes);
    let app3 = d.join("app3");
    ghi(
        &app3.join("vis.toml"),
        "[package]\nname = \"a3\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nzp = { path = \"../pkg\" }\n",
    );
    ghi(&app3.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, o, e) = vis(&app3, &["sync"]);
    assert_eq!(c, 0, "{o}{e}");
    let (c, o, e) = vis(&app3, &["pkg", "outdated", "--json"]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(
        o.contains("\"skipped\":[") && o.contains("\"name\":\"pub\""),
        "{o}"
    );
    let (c, o, e) = vis(&app3, &["pkg", "outdated"]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.contains("bỏ qua"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st896_publish_dong_thoi_khong_mat_version_va_khoa_duoc_don() {
    let d = tmp_dir("publish-race");
    let home = vis_home(&d);
    let reg = d.join("reg");
    let mut con = Vec::new();
    for i in 1..=4 {
        let pkg = d.join(format!("pkg{i}"));
        ghi(
            &pkg.join("vis.toml"),
            &format!(
                "[package]\nname = \"rac\"\nversion = \"0.{i}.0\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n"
            ),
        );
        ghi(
            &pkg.join("src/lib.vis"),
            &format!("pub fn v() -> int:\n    {i}\n"),
        );
        let con1 = Command::new(env!("CARGO_BIN_EXE_vis"))
            .current_dir(&pkg)
            .env("VIS_HOME", &home)
            .args(["pkg", "publish", "--registry", reg.to_str().unwrap()])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawn publish");
        con.push(con1);
    }
    for c in con {
        let o = c.wait_with_output().expect("đợi publish");
        assert!(
            o.status.success(),
            "publish song song lỗi: {}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
    }
    let idx_p = reg.join("index/3/r/rac.json");
    let idx = doc(&idx_p);
    for i in 1..=4 {
        assert!(
            idx.contains(&format!("\"0.{i}.0\"")),
            "mất version 0.{i}.0 trong index: {idx}"
        );
    }
    assert_eq!(
        idx.matches("\"version\"").count(),
        4,
        "index phải có đủ 4 version: {idx}"
    );
    let lock_p = reg.join("index/3/r/rac.json.publish-lock");
    assert!(!lock_p.exists(), "khoá publish phải được dọn sau khi xong");
    #[cfg(unix)]
    {
        std::fs::create_dir_all(&lock_p).unwrap();
        let f = std::fs::File::open(&lock_p).unwrap();
        f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(600))
            .unwrap();
        drop(f);
        let pkg = d.join("pkg5");
        ghi(
            &pkg.join("vis.toml"),
            "[package]\nname = \"rac\"\nversion = \"0.5.0\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
        );
        ghi(&pkg.join("src/lib.vis"), "pub fn v() -> int:\n    5\n");
        let (c, _o, e) = vis(
            &pkg,
            &["pkg", "publish", "--registry", reg.to_str().unwrap()],
        );
        assert_eq!(c, 2, "{e}");
        assert!(e.contains("stale"), "{e}");
        std::fs::remove_dir_all(&lock_p).unwrap();
        let (c, o, e) = vis(
            &pkg,
            &["pkg", "publish", "--registry", reg.to_str().unwrap()],
        );
        assert_eq!(c, 0, "{o}{e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st898_pack_an_bi_mat_va_kiem_entry_lock() {
    let d = tmp_dir("st898");
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"secret\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(
        &pkg.join("src/lib.vis"),
        "pub fn so() -> str:\n    \"GOOD\"\n",
    );
    ghi(
        &pkg.join("src/evil.vis"),
        "pub fn so() -> str:\n    \"EVIL\"\n",
    );
    ghi(&pkg.join(".env"), "TOKEN=super-secret\n");
    let (c, o, e) = vis(&pkg, &["pkg", "keygen", "-o", "keys"]);
    assert_eq!(c, 0, "{o}{e}");
    let (c, o, e) = vis(
        &pkg,
        &[
            "pkg",
            "pack",
            "--sign-key",
            "keys/ed25519.key",
            "-o",
            "out.tar.gz",
        ],
    );
    assert_eq!(
        c, 0,
        "pack phải bỏ qua khoá/bí mật, không chết UTF-8: {o}{e}"
    );
    let reg = d.join("reg");
    let (c, o, e) = vis(
        &pkg,
        &[
            "pkg",
            "publish",
            "--registry",
            reg.to_str().unwrap(),
            "--sign-key",
            "keys/ed25519.key",
        ],
    );
    assert_eq!(c, 0, "publish sau pack phải sống: {o}{e}");
    assert!(reg.join("index/se/cr/secret.json").is_file());
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, o, e) = vis(
        &app,
        &["add", "secret", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{o}{e}");
    let lock = doc(&app.join("vis.lock"));
    assert!(lock.contains("entry = \"src/lib.vis\""), "{lock}");
    let lock2 = lock.replacen("entry = \"src/lib.vis\"", "entry = \"src/evil.vis\"", 1);
    assert_ne!(lock2, lock);
    std::fs::write(app.join("vis.lock"), lock2).unwrap();
    let (c, _o, e) = vis(&app, &["sync", "--locked"]);
    assert_eq!(c, 2, "lock entry bị sửa phải bị từ chối: {e}");
    assert!(e.contains("VS0707") && e.contains("entry"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn test_web_server_lib_xanh() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = tmp_dir("web");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.current_dir(&d)
        .env("VIS_HOME", vis_home(&d))
        .arg("test")
        .arg(root.join("web/server/lib"));
    let o = c.output().expect("chạy vis test");
    let out = String::from_utf8_lossy(&o.stdout);
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "{out}{err}");
    assert!(out.contains("ok "), "{out}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-994** — `pkg pack --dry-run` chỉ tính băm (không tạo tệp/thư mục), và pack thường ghi
/// nguyên tử qua tmp+rename: đích symlink bị thay bằng archive thật, nạn nhân nguyên vẹn.
#[test]
fn st994_pack_dry_run_va_ghi_nguyen_tu() {
    let d = tmp_dir("st994-pack");
    let pkg = d.join("pkg");
    let out_dir = d.join("out");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"mini\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\nlicense = \"MIT OR Apache-2.0\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    );
    ghi(&pkg.join("src/lib.vis"), "pub fn so() -> int:\n    7\n");
    let arc = out_dir.join("mini.tar.gz");
    let arc_s = arc.to_str().unwrap();
    let (c, o, e) = vis(&pkg, &["pkg", "pack", "--dry-run", "-o", arc_s]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(
        o.contains("archive_sha256 = ") && o.contains("tree_sha256 = "),
        "{o}"
    );
    assert!(o.contains("dry-run"), "{o}");
    assert!(!arc.exists(), "dry-run không ghi tệp");
    let lay_bam = |out: &str, khoa: &str| -> String {
        out.split_once(khoa)
            .map(|(_, sau)| {
                sau.trim_start()
                    .split(|c: char| !c.is_ascii_hexdigit())
                    .next()
                    .unwrap_or("")
                    .to_string()
            })
            .unwrap_or_default()
    };
    let arc_sha = lay_bam(&o, "archive_sha256 = ");
    let tree_sha = lay_bam(&o, "tree_sha256 = ");
    assert_eq!(arc_sha.len(), 64);
    assert_eq!(tree_sha.len(), 64);
    let (c, o, e) = vis(&pkg, &["pkg", "pack", "-o", arc_s]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(arc.is_file());
    assert_eq!(lay_bam(&o, "archive_sha256 = "), arc_sha, "{o}");
    assert_eq!(lay_bam(&o, "tree_sha256 = "), tree_sha, "{o}");
    #[cfg(unix)]
    {
        std::fs::create_dir_all(&out_dir).unwrap();
        let victim = out_dir.join("victim.txt");
        std::fs::write(&victim, b"NGUYEN").unwrap();
        let link = out_dir.join("link.tar.gz");
        std::os::unix::fs::symlink(&victim, &link).unwrap();
        let link_s = link.to_str().unwrap();
        let (c, o, e) = vis(&pkg, &["pkg", "pack", "-o", link_s]);
        assert_eq!(c, 0, "{o}{e}");
        assert_eq!(
            std::fs::read(&victim).unwrap(),
            b"NGUYEN",
            "nạn nhân nguyên vẹn"
        );
        let md = std::fs::symlink_metadata(&link).unwrap();
        assert!(md.file_type().is_file() && !md.file_type().is_symlink());
        assert!(std::fs::metadata(&link).unwrap().len() > 20);
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[cfg(unix)]
#[test]
fn st1109_add_remove_tu_choi_vis_lock_khong_phai_tep_thuong() {
    let d = tmp_dir("st1109-lock");
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nfoo = { path = \"../foo\" }\n",
    );
    ghi(&app.join("src/main.vis"), "fn main():\n    print(1)\n");
    let dep = d.join("foo");
    ghi(
        &dep.join("vis.toml"),
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(&dep.join("src/lib.vis"), "pub fn so() -> int:\n    1\n");
    let lock = app.join("vis.lock");
    assert!(Command::new("mkfifo")
        .arg(&lock)
        .status()
        .expect("mkfifo")
        .success());
    let (c, o, e) = vis(&app, &["add", "foo", "--path", "../foo"]);
    assert_eq!(c, 2, "add phải từ chối vis.lock FIFO: {o}{e}");
    assert!(e.contains("tệp thường"), "phải nêu lý do tệp thường: {e}");
    let (c2, o2, e2) = vis(&app, &["remove", "foo"]);
    assert_eq!(c2, 2, "remove phải từ chối vis.lock FIFO: {o2}{e2}");
    assert!(e2.contains("tệp thường"), "phải nêu lý do tệp thường: {e2}");
    for argv in [
        &["update"][..],
        &["sync"][..],
        &["sync", "--locked"][..],
        &["sync", "--offline"][..],
    ] {
        let (cx, ox, ex) = vis(&app, argv);
        assert_eq!(cx, 2, "{argv:?} phải từ chối vis.lock FIFO: {ox}{ex}");
        assert!(ex.contains("tệp thường"), "{argv:?}: {ex}");
    }
    use std::os::unix::fs::FileTypeExt;
    assert!(
        std::fs::symlink_metadata(&lock)
            .unwrap()
            .file_type()
            .is_fifo(),
        "FIFO vis.lock phải còn nguyên"
    );
    // **ST-1149**: auto-sync dự án không phụ thuộc cũng fail-closed với vis.lock FIFO.
    let d0 = tmp_dir("st1149-lock");
    let app0 = d0.join("app");
    ghi(
        &app0.join("vis.toml"),
        "[package]\nname = \"app0\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&app0.join("src/main.vis"), "fn main():\n    print(1)\n");
    let lock0 = app0.join("vis.lock");
    assert!(Command::new("mkfifo")
        .arg(&lock0)
        .status()
        .expect("mkfifo")
        .success());
    let (cx, ox, ex) = vis(&app0, &["run", "src/main.vis"]);
    assert_eq!(cx, 2, "auto-sync phải từ chối vis.lock FIFO: {ox}{ex}");
    assert!(ex.contains("tệp thường"), "{ex}");
    assert!(
        std::fs::symlink_metadata(&lock0)
            .unwrap()
            .file_type()
            .is_fifo(),
        "FIFO vis.lock (auto-sync) phải còn nguyên"
    );
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::remove_dir_all(&d0);
}
