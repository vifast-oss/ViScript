// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §3)** — test đỏ-trước cho `vis.toml` v2, `vis.lock` v4, Global Store,
//! loader strict/multi-major/dev-dep, `vis init`/`new`, lệnh không tham số + `-p`, `vis bundle`
//! v2 ngoại tuyến và `[diagnostics]` zh/ko.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st880-{tag}-{}-{}", std::process::id(), n));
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
fn init_va_new_chay_khong_tham_so() {
    let d = tmp_dir("init");
    let (c, _o, e) = vis(&d, &["init"]);
    assert_eq!(c, 0, "{e}");
    assert!(d.join("vis.toml").is_file());
    assert!(d.join(".gitignore").is_file());
    assert!(doc(&d.join("vis.toml")).contains("[package]"));
    // init lần 2 không ghi đè vis.toml người dùng sửa.
    ghi(
        &d.join("vis.toml"),
        "# giu\n[package]\nname=\"giu\"\nversion=\"0.1.0\"\n",
    );
    let (c, _o, e) = vis(&d, &["init"]);
    assert_eq!(c, 0, "{e}");
    assert!(doc(&d.join("vis.toml")).contains("# giu"));
    // new bin: chạy không tham số check/test/run/doc/fmt --check.
    let (c, _o, e) = vis(&d, &["new", "app", "--template", "bin"]);
    assert_eq!(c, 0, "{e}");
    let app = d.join("app");
    assert!(app.join("vis.toml").is_file() && app.join("src/main.vis").is_file());
    assert!(app.join("tests/smoke.vis").is_file() && app.join(".gitignore").is_file());
    for args in [&["check"][..], &["test"][..], &["fmt", "--check"][..]] {
        let (c, o, e) = vis(&app, args);
        assert_eq!(c, 0, "{args:?}: {o}{e}");
    }
    let (c, o, e) = vis(&app, &["run"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o, "hello from ViScript\n");
    let (c, o, e) = vis(&app, &["doc"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("src/main.vis"), "{o}");
    // new lib: check/test xanh không cần run.
    let (c, _o, e) = vis(&d, &["new", "libp", "--template", "lib"]);
    assert_eq!(c, 0, "{e}");
    let libp = d.join("libp");
    assert!(libp.join("src/lib.vis").is_file());
    assert!(libp.join("vis.toml").is_file());
    for args in [&["check"][..], &["test"][..]] {
        let (c, o, e) = vis(&libp, args);
        assert_eq!(c, 0, "{args:?}: {o}{e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn path_live_reload_0_copy_va_phantom_vs0706() {
    let d = tmp_dir("path");
    ghi(
        &d.join("sublib/vis.toml"),
        "[package]\nname = \"sublib\"\nversion = \"0.1.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(
        &d.join("sublib/src/lib.vis"),
        "pub fn so() -> int:\n    9\n",
    );
    ghi(
        &d.join("mylib/vis.toml"),
        "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nentry = \"src/lib.vis\"\n\n[dependencies]\nsublib = { path = \"../sublib\" }\n",
    );
    ghi(
        &d.join("mylib/src/lib.vis"),
        "pub fn ten() -> str:\n    \"v1\"\n",
    );
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nmylib = { path = \"../mylib\" }\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/mylib as m\nfn main():\n    print(m.ten())\n",
    );
    let (c, _o, e) = vis(&app, &["sync"]);
    assert_eq!(c, 0, "{e}");
    let store = vis_home(&app).join("store/pkg");
    assert!(
        !store.exists() || std::fs::read_dir(&store).unwrap().count() == 0,
        "path dep không được copy vào Global Store"
    );
    let (c, o, e) = vis(&app, &["run"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.trim(), "v1");
    ghi(
        &d.join("mylib/src/lib.vis"),
        "pub fn ten() -> str:\n    \"v2\"\n",
    );
    let (c, o, e) = vis(&app, &["run"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.trim(), "v2", "path phải live-read 0 copy");
    // phantom: app dùng trực tiếp pkg/sublib (phụ thuộc bắc cầu của mylib) ⇒ VS0706.
    ghi(
        &app.join("src/main.vis"),
        "use pkg/sublib as s\nfn main():\n    print(s.so())\n",
    );
    let (c, o, e) = vis(&app, &["check"]);
    let all = format!("{o}{e}");
    assert_ne!(c, 0, "{all}");
    assert!(all.contains("VS0706"), "{all}");
    assert!(
        all.contains("sublib") && all.contains("vis add sublib"),
        "{all}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dev_dependency_xanh_trong_test_fn_va_vs0301_trong_san_pham() {
    let d = tmp_dir("dev");
    ghi(
        &d.join("mock/vis.toml"),
        "[package]\nname = \"mock_http\"\nversion = \"0.3.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(&d.join("mock/src/lib.vis"), "pub fn ok() -> int:\n    7\n");
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dev-dependencies]\nmock_http = { path = \"../mock\" }\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/mock_http as m\nfn main():\n    print(m.ok())\n",
    );
    ghi(
        &app.join("tests/t.vis"),
        "use pkg/mock_http as m\ntest fn dung_mock():\n    assert m.ok() == 7\n",
    );
    let (c, _o, e) = vis(&app, &["sync"]);
    assert_eq!(c, 0, "{e}");
    assert!(doc(&app.join("vis.lock")).contains("dev_deps = [\"mock_http = mock_http@0.3.0\"]"));
    // test fn xanh.
    let (c, o, e) = vis(&app, &["test"]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.contains("ok 1 - dung_mock"), "{o}");
    // sản phẩm: check và run đều VS0301.
    for args in [&["check"][..], &["run"][..]] {
        let (c, o, e) = vis(&app, args);
        let all = format!("{o}{e}");
        assert_ne!(c, 0, "{args:?}: {all}");
        assert!(all.contains("VS0301"), "{args:?}: {all}");
        assert!(all.contains("dev-dependencies"), "{args:?}: {all}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn multi_major_web1_web2_parity_interp_vm() {
    let d = tmp_dir("multi");
    for (dir, ver, val) in [("web1", "1.0.0", "1"), ("web2", "2.0.0", "2")] {
        ghi(
            &d.join(dir).join("vis.toml"),
            &format!("[package]\nname = \"web\"\nversion = \"{ver}\"\nentry = \"src/lib.vis\"\n"),
        );
        ghi(
            &d.join(dir).join("src/lib.vis"),
            &format!("pub fn ban() -> str:\n    \"web-{val}\"\n"),
        );
    }
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nweb1 = { package = \"web\", path = \"../web1\" }\nweb2 = { package = \"web\", path = \"../web2\" }\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/web1 as w1\nuse pkg/web2 as w2\nfn main():\n    print(w1.ban())\n    print(w2.ban())\n",
    );
    let (c, _o, e) = vis(&app, &["sync"]);
    assert_eq!(c, 0, "{e}");
    let lock = doc(&app.join("vis.lock"));
    assert!(lock.contains("web1 = web@1.0.0"), "{lock}");
    assert!(lock.contains("web2 = web@2.0.0"), "{lock}");
    assert_eq!(lock.matches("name = \"web\"").count(), 2, "{lock}");
    let (ci, oi, ei) = vis(&app, &["run", "--interp"]);
    assert_eq!(ci, 0, "--interp: {ei}");
    let (cv, ov, ev) = vis(&app, &["run"]);
    assert_eq!(cv, 0, "--vm mặc định: {ev}");
    assert_eq!(oi, "web-1\nweb-2\n");
    assert_eq!(ov, oi, "parity interp≡VM");
    let (c, _o, e) = vis(&app, &["run", "--dump-deps"]);
    assert_eq!(c, 0, "{e}");
    assert!(e.contains("pkg/web@1.0.0/src/lib.vis"), "{e}");
    assert!(e.contains("pkg/web@2.0.0/src/lib.vis"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_v2_chay_offline_khong_vis_home() {
    let d = tmp_dir("bundle");
    let reg = d.join("reg");
    ghi(
        &reg.join("foo/1.0.0/vis.toml"),
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &reg.join("foo/1.0.0/src/main.vis"),
        "pub fn gia_tri() -> int:\n    73\n",
    );
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "from pkg/foo use gia_tri\nfn main():\n    print(gia_tri())\n",
    );
    let (c, _o, e) = vis(&app, &["add", "foo", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let (c, _o, e) = vis(&app, &["bundle"]);
    assert_eq!(c, 0, "{e}");
    let visb = app.join("app.visb");
    assert!(visb.is_file(), "vis bundle không tham số phải ra app.visb");
    let (c, o, e) = vis(&app, &["bundle", "--list", "app.visb"]);
    assert_eq!(c, 0, "{e}");
    for f in [
        "vis.toml\t",
        "vis.lock\t",
        "vendor/foo@1.0.0/src/main.vis\t",
    ] {
        assert!(o.lines().any(|l| l.starts_with(f)), "thiếu {f} trong:\n{o}");
    }
    assert!(!o.contains(".vis/pkg"), "{o}");
    // Bản sao sang thư mục sạch, VIS_HOME trỏ chỗ không tồn tại, không registry.
    let clean = d.join("clean");
    std::fs::create_dir_all(&clean).unwrap();
    std::fs::copy(&visb, clean.join("app.visb")).unwrap();
    for args in [
        &["run", "app.visb"][..],
        &["run", "--interp", "app.visb"][..],
    ] {
        let (c, o, e) = vis_env(
            &clean,
            args,
            &clean.join("khong-co-vis-home"),
            &[("HOME", &clean.join("khong-co-home").to_string_lossy())],
        );
        assert_eq!(c, 0, "{args:?}: {e}");
        assert_eq!(o, "73\n", "{args:?}: {o}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn workspace_thanh_vien_lenh_khong_tham_so_va_p() {
    let d = tmp_dir("ws");
    let reg = d.join("reg");
    ghi(
        &reg.join("foo/1.0.0/vis.toml"),
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &reg.join("foo/1.0.0/src/main.vis"),
        "pub fn so() -> int:\n    5\n",
    );
    ghi(
        &d.join("libs/core/vis.toml"),
        "[package]\nname = \"core\"\nversion = \"0.2.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(
        &d.join("libs/core/src/lib.vis"),
        "pub fn so() -> int:\n    42\n",
    );
    ghi(
        &d.join("vis.toml"),
        "[workspace]\nmembers = [\"app\", \"libs/core\"]\n\n[workspace.dependencies]\nfoo = \"^1.0.0\"\n",
    );
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\ncore = { path = \"../libs/core\" }\nfoo = { workspace = true }\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/core as c\nfrom pkg/foo use so as f\nfn main():\n    print(c.so())\n    print(f())\nbench fn nhanh():\n    assert 1 + 1 == 2\n",
    );
    ghi(
        &app.join("tests/t.vis"),
        "use pkg/core as c\ntest fn ws():\n    assert c.so() == 42\n",
    );
    let (c, _o, e) = vis(&d, &["sync", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let lock = doc(&d.join("vis.lock"));
    assert!(lock.contains("[workspace_member.app]"), "{lock}");
    assert!(
        lock.contains("deps = [\"core = core@0.2.0\", \"foo = foo@1.0.0\"]"),
        "{lock}"
    );
    // -p app: run/check/test/fmt/doc/bench.
    let (c, o, e) = vis(&d, &["run", "-p", "app"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o, "42\n5\n");
    let (c, o, e) = vis(&d, &["check", "-p", "app"]);
    assert_eq!(c, 0, "{o}{e}");
    let (c, o, e) = vis(&d, &["test", "-p", "app"]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.contains("ok 1 - ws"), "{o}");
    let (c, _o, e) = vis(&d, &["fmt", "--check", "-p", "app"]);
    assert_eq!(c, 0, "{e}");
    let (c, o, e) = vis(&d, &["doc", "-p", "app"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("app"), "{o}");
    let (c, o, e) = vis(
        &d,
        &[
            "bench",
            "-p",
            "app",
            "--iters",
            "1",
            "--samples",
            "1",
            "--warmup",
            "0",
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    assert!(o.contains("nhanh"), "{o}");
    // Thiếu -p ở gốc workspace (không có entry) ⇒ lỗi rõ; member lạ ⇒ lỗi rõ.
    let (c, _o, e) = vis(&d, &["run"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("entry"), "{e}");
    let (c, _o, e) = vis(&d, &["check", "-p", "khong_co"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("khong_co"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn diagnostics_lang_zh_ko_tu_vis_toml() {
    let d = tmp_dir("diag");
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[diagnostics]\nlang = \"zh\"\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    let s = \"abc\n");
    let (c, o, e) = vis(&d, &["check"]);
    let all = format!("{o}{e}");
    assert_eq!(c, 1, "{all}");
    assert!(all.contains("字符串未终止"), "zh: {all}");
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[diagnostics]\nlang = \"ko\"\n",
    );
    let (c, o, e) = vis(&d, &["check"]);
    let all = format!("{o}{e}");
    assert_eq!(c, 1, "{all}");
    assert!(all.contains("닫히지 않은 문자열"), "ko: {all}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn caps_tu_vis_toml_ap_cho_cap_khong_khai_at() {
    let d = tmp_dir("caps");
    ghi(&d.join("data/a.txt"), "trong-cap");
    ghi(&d.join("other.txt"), "ngoai-cap\n");
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[caps]\ndir = [\"./data:read\"]\n",
    );
    ghi(
        &d.join("src/main.vis"),
        "use std/fs\nfn main(d: cap[Dir]):\n    match fs.read(\"data/a.txt\"):\n        Ok(s): print(s)\n        Err(e): print(\"ERR\")\n",
    );
    let (c, o, e) = vis(&d, &["run"]);
    assert_eq!(c, 0, "trong cap: {o}{e}");
    assert_eq!(o, "trong-cap\n");
    // đổi [caps] sang thư mục khác ⇒ đọc data/a.txt vượt cap ⇒ VS0604 exit 2.
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[caps]\ndir = [\"./other:read\"]\n",
    );
    std::fs::create_dir_all(d.join("other")).unwrap();
    let (c, o, e) = vis(&d, &["run"]);
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "ngoài cap phải VS0604: {all}");
    assert!(all.contains("VS0604"), "{all}");
    // CLI --grant cùng tên thắng [caps].
    let (c, o, e) = vis(&d, &["run", "--grant", "d=."]);
    assert_eq!(c, 0, "grant thắng vis.toml: {o}{e}");
    assert_eq!(o, "trong-cap\n");
    let _ = std::fs::remove_dir_all(&d);
}
