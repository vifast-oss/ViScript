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
    let (c, o, e) = vis_env(
        &app,
        &["pkg", "gc", "--root", app.to_str().unwrap()],
        &home,
        &[],
    );
    assert_eq!(c, 0, "{o}{e}");
    let store = home.join("store/pkg");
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
    // ký đúng rồi publish lại; key sai ⇒ VS0708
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
    let bad_key = "00".repeat(32);
    let (c, _o, e) = vis(
        &app,
        &[
            "add",
            "baz",
            "--registry",
            reg.to_str().unwrap(),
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
