// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026)** — `vis pkg` trên `vis.toml` + `vis.lock` v4 + Global Store
//! `$VIS_HOME/store/pkg`. Hermetic: mỗi ca một thư mục tạm + `VIS_HOME` riêng.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-pkg-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    std::fs::write(d.join(".vis_home_root"), "").expect("marker");
    d
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/pkg/registry")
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

fn vis(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .env("VIS_HOME", vis_home(cwd))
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
        std::fs::create_dir_all(d).expect("tạo thư mục");
    }
    std::fs::write(p, s).expect("ghi tệp");
}

fn doc(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()))
}

fn sao_chep(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).expect("mkdir");
    for e in std::fs::read_dir(src).expect("read_dir") {
        let e = e.expect("entry");
        let p = e.path();
        let q = dst.join(e.file_name());
        if p.is_dir() {
            sao_chep(&p, &q);
        } else {
            std::fs::copy(&p, &q).expect("copy");
        }
    }
}

/// Tạo dự án tối giản (vis.toml + entry) tại `d`.
fn du_an(d: &Path) {
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
}

fn ghi_goi(reg: &Path, ten: &str, ver: &str, than: &str, deps: &[(&str, &str)]) {
    let dir = reg.join(ten).join(ver);
    ghi(&dir.join("src/main.vis"), than);
    let mut toml =
        format!("[package]\nname = \"{ten}\"\nversion = \"{ver}\"\nentry = \"src/main.vis\"\n");
    if !deps.is_empty() {
        toml.push_str("\n[dependencies]\n");
        for (n, r) in deps {
            toml.push_str(&format!("{n} = \"{r}\"\n"));
        }
    }
    ghi(&dir.join("vis.toml"), &toml);
}

#[test]
fn add_roi_list_tree_verify_va_store() {
    let d = tmp_dir("list");
    du_an(&d);
    let fx = fixture();
    let (code, out, err) = vis(&d, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("http@1.0.0"), "stdout: {out}");
    let toml = doc(&d.join("vis.toml"));
    assert!(
        toml.contains("http = { version = \"^1.0.0\", registry = "),
        "vis.toml: {toml}"
    );
    let lock = doc(&d.join("vis.lock"));
    assert!(lock.contains("lock_version = 4"), "lock: {lock}");
    assert!(
        lock.contains("deps = [\"http = http@1.0.0\"]"),
        "lock: {lock}"
    );
    assert!(
        lock.contains("name = \"http\"") && lock.contains("name = \"util\""),
        "lock: {lock}"
    );
    assert!(lock.contains("source = \"registry+"), "lock: {lock}");
    assert!(lock.contains("tree_sha256 = "), "lock: {lock}");
    assert!(!lock.contains("files"), "v4 không được có files[]: {lock}");
    assert!(
        !lock.contains("archive_sha256 = "),
        "registry thư mục không archive: {lock}"
    );
    // Global Store có hai gói, read-only + marker.
    let store = vis_home(&d).join("store/pkg");
    let mut ds: Vec<String> = std::fs::read_dir(&store)
        .expect("store")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    ds.sort();
    assert_eq!(ds.len(), 2, "store: {ds:?}");
    assert!(ds[0].starts_with("http@1.0.0-"), "{ds:?}");
    assert!(ds[1].starts_with("util@0.1.0-"), "{ds:?}");
    let http_dir = store.join(&ds[0]);
    assert!(http_dir.join(".vis-tree.sha256").is_file());
    assert!(http_dir.join("vis.toml").is_file());
    assert!(http_dir.join("src/main.vis").is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&http_dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o555, "thư mục kho phải chỉ đọc");
        let fmode = std::fs::metadata(http_dir.join("vis.toml"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(fmode, 0o444, "tệp kho phải chỉ đọc");
    }
    // tmp rỗng sau khi ghi nguyên tử.
    let tmp = vis_home(&d).join("store/tmp");
    assert_eq!(std::fs::read_dir(&tmp).map(|r| r.count()).unwrap_or(0), 0);

    let (c, out, err) = vis(&d, &["pkg", "list"]);
    assert_eq!(c, 0, "stderr: {err}");
    let dong: Vec<&str> = out.lines().collect();
    assert_eq!(dong.len(), 2, "list: {out:?}");
    assert!(dong[0].starts_with("http 1.0.0 "), "dòng 1: {:?}", dong[0]);
    assert!(dong[1].starts_with("util 0.1.0 "), "dòng 2: {:?}", dong[1]);
    assert_eq!(dong[0].split(' ').nth(2).unwrap().len(), 12);

    let (c, out, err) = vis(&d, &["pkg", "tree"]);
    assert_eq!(c, 0, "{err}");
    assert!(
        out.contains("http 1.0.0") && out.contains("util 0.1.0"),
        "{out}"
    );
    let (c, out, err) = vis(&d, &["pkg", "tree", "--json"]);
    assert_eq!(c, 0, "{err}");
    assert!(
        out.contains("\"roots\"") && out.contains("\"packages\""),
        "{out}"
    );

    let (c, out, err) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 0, "{err}");
    assert!(out.contains("vis pkg verify: OK"), "{out}");

    // thêm lại đúng phiên bản cụ thể ⇒ vẫn hợp lệ, vis.toml ghim `=1.0.0`.
    let (c, _o, e) = vis(
        &d,
        &["add", "http@1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    assert!(doc(&d.join("vis.toml")).contains("http = { version = \"=1.0.0\", registry = "));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn install_khong_can_registry_dung_kho_toan_cuc() {
    let d = tmp_dir("install");
    let reg = d.join("registry");
    sao_chep(&fixture(), &reg);
    let a = d.join("a");
    du_an(&a);
    let (c, _o, e) = vis(
        &a,
        &["add", "http@1.0.0", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(c, 0, "add: {e}");
    std::fs::remove_dir_all(&reg).expect("xoá registry");
    // Dự án B dùng cùng vis.toml + vis.lock, chỉ có Global Store dùng chung.
    let b = d.join("b");
    std::fs::create_dir_all(&b).unwrap();
    ghi(&b.join("vis.toml"), &doc(&a.join("vis.toml")));
    ghi(&b.join("vis.lock"), &doc(&a.join("vis.lock")));
    ghi(&b.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(&b, &["sync", "--offline"]);
    assert_eq!(c, 0, "sync offline từ Global Store: {e}");
    let (c, o, e) = vis(&b, &["pkg", "verify"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("OK"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn sync_giu_nguyen_lock_byte_identical_va_khong_co_duong_tam() {
    let d = tmp_dir("sync-idem");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(
        &d,
        &["add", "http@1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    let lock1 = doc(&d.join("vis.lock"));
    for _ in 0..2 {
        let (c, _o, e) = vis(&d, &["sync"]);
        assert_eq!(c, 0, "{e}");
        assert_eq!(
            doc(&d.join("vis.lock")),
            lock1,
            "sync không được đổi byte lock"
        );
    }
    assert!(
        !lock1.contains(d.to_str().unwrap()),
        "lock không chứa đường dẫn tạm: {lock1}"
    );
    // lock v4 ghi lại từ đầu cũng byte-identical.
    std::fs::remove_file(d.join("vis.lock")).unwrap();
    let (c, _o, e) = vis(&d, &["pkg", "lock", "--registry", fx.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(doc(&d.join("vis.lock")), lock1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn lock_cu_json_va_v3_bi_tu_choi_ro_va_migrate_da_go() {
    let d = tmp_dir("lock-cu");
    du_an(&d);
    let json = r#"{"lock":3,"roots":{},"packages":[]}"#;
    ghi(&d.join("vis.lock"), json);
    for args in [
        vec!["sync", "--offline"],
        vec!["sync", "--locked"],
        vec!["pkg", "verify"],
        vec!["pkg", "list"],
    ] {
        let (c, o, e) = vis(&d, &args);
        let all = format!("{o}{e}");
        assert_eq!(c, 2, "{args:?}: {all}");
        assert!(all.contains("VS0706"), "{args:?}: {all}");
        assert!(all.contains("vis sync"), "{args:?}: {all}");
    }
    ghi(
        &d.join("vis.lock"),
        "lock_version = 3\nmanifest_hash = \"00\"\n",
    );
    let (c, _o, e) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0706"), "{e}");
    let (c, _o, e) = vis(&d, &["pkg", "migrate"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("đã gỡ"), "{e}");
    // sync thường tạo lại lock v4 từ vis.toml.
    let (c, _o, e) = vis(&d, &["sync"]);
    assert_eq!(c, 0, "{e}");
    assert!(doc(&d.join("vis.lock")).contains("lock_version = 4"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn update_doi_noi_dung_cung_version_va_idempotent() {
    let d = tmp_dir("update");
    let reg = d.join("reg");
    ghi_goi(&reg, "a", "1.0.0", "pub fn a() -> int:\n    1\n", &[]);
    du_an(&d);
    let (c, _o, e) = vis(&d, &["add", "a", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let lock1 = doc(&d.join("vis.lock"));
    ghi_goi(&reg, "a", "1.0.0", "pub fn a() -> int:\n    42\n", &[]);
    let (c, o, e) = vis(&d, &["update", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("đã cập nhật a 1.0.0"), "{o}");
    let lock2 = doc(&d.join("vis.lock"));
    assert_ne!(lock1, lock2);
    let (c, o, e) = vis(&d, &["update", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("không đổi a 1.0.0"), "{o}");
    assert_eq!(doc(&d.join("vis.lock")), lock2, "lần 2 idempotent");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn remove_xoa_toml_lock_va_bao_thieu_dep() {
    let d = tmp_dir("remove");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(
        &d,
        &["add", "http@1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    let (c, _o, e) = vis(&d, &["remove", "http"]);
    assert_eq!(c, 0, "{e}");
    let toml = doc(&d.join("vis.toml"));
    assert!(!toml.contains("http"), "vis.toml: {toml}");
    let lock = doc(&d.join("vis.lock"));
    assert!(!lock.contains("name = \"http\""), "lock: {lock}");
    assert!(lock.contains("deps = []"), "lock: {lock}");
    // dùng lại pkg/http ⇒ phantom VS0706.
    ghi(
        &d.join("src/main.vis"),
        "use pkg/http as h\nfn main():\n    print(h.http_version())\n",
    );
    let (c, o, e) = vis(&d, &["check"]);
    let all = format!("{o}{e}");
    assert_ne!(c, 0, "{all}");
    assert!(all.contains("VS0706") && all.contains("http"), "{all}");
    // remove tên lạ ⇒ exit 2, lock không đổi.
    let truoc = doc(&d.join("vis.lock"));
    let (c, _o, e) = vis(&d, &["remove", "khong_co"]);
    assert_eq!(c, 2, "{e}");
    assert_eq!(doc(&d.join("vis.lock")), truoc);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn path_live_reload_khong_copy_vao_kho() {
    let d = tmp_dir("path");
    ghi(
        &d.join("mylib/vis.toml"),
        "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nentry = \"src/lib.vis\"\n",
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
    let lock = doc(&app.join("vis.lock"));
    assert!(lock.contains("source = \"path+../mylib\""), "{lock}");
    assert!(
        !lock.contains("tree_sha256"),
        "path không tree_sha256: {lock}"
    );
    // 0 copy vào Global Store.
    let store = vis_home(&app).join("store/pkg");
    assert!(!store.exists() || std::fs::read_dir(&store).unwrap().count() == 0);
    let (c, o, e) = vis(&app, &["run"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.trim(), "v1");
    // sửa nguồn thư viện ⇒ lần chạy sau thấy ngay (live-read).
    ghi(
        &d.join("mylib/src/lib.vis"),
        "pub fn ten() -> str:\n    \"v2\"\n",
    );
    let (c, o, e) = vis(&app, &["run"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.trim(), "v2");
    let (c, o, e) = vis(&app, &["run"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.trim(), "v2");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn add_path_ghi_inline_table_va_validate() {
    let d = tmp_dir("add-path");
    ghi(
        &d.join("mylib/vis.toml"),
        "[package]\nname = \"mylib\"\nversion = \"0.2.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(&d.join("mylib/src/lib.vis"), "pub fn x() -> int:\n    5\n");
    let app = d.join("app");
    du_an(&app);
    let (c, _o, e) = vis(&app, &["add", "--path", "../mylib", "--as", "libx"]);
    assert_eq!(c, 0, "{e}");
    let toml = doc(&app.join("vis.toml"));
    assert!(
        toml.contains("libx = { path = \"../mylib\", package = \"mylib\" }"),
        "{toml}"
    );
    let lock = doc(&app.join("vis.lock"));
    assert!(lock.contains("deps = [\"libx = mylib@0.2.0\"]"), "{lock}");
    assert!(lock.contains("source = \"path+../mylib\""), "{lock}");
    // lỗi ràng buộc sai cú pháp ⇒ exit 2, không sửa vis.toml.
    let truoc = doc(&app.join("vis.toml"));
    let (c, _o, e) = vis(&app, &["add", "http@^"]);
    assert_eq!(c, 2, "{e}");
    assert_eq!(doc(&app.join("vis.toml")), truoc);
    // lỗi không tìm thấy gói ⇒ exit 2, vis.toml nguyên vẹn (rollback).
    let (c, _o, e) = vis(
        &app,
        &["add", "khongco", "--registry", fixture().to_str().unwrap()],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0704"), "{e}");
    assert_eq!(
        doc(&app.join("vis.toml")),
        truoc,
        "vis.toml phải rollback khi add lỗi"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn use_pkg_chay_that_interp_vm_parity() {
    let d = tmp_dir("use");
    du_an(&d);
    let (c, _o, e) = vis(
        &d,
        &[
            "add",
            "http@1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "{e}");
    ghi(
        &d.join("src/main.vis"),
        "from pkg/http use http_version\n\nfn main():\n    print(http_version())\n",
    );
    let (c0, o0, e0) = vis(&d, &["run", "--interp"]);
    assert_eq!(c0, 0, "interp: {e0}");
    assert_eq!(o0, "100\n");
    let (c1, o1, e1) = vis(&d, &["run", "--no-cache"]);
    assert_eq!(c1, 0, "vm: {e1}");
    assert_eq!(o1, o0, "parity interp≡VM");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pkg_bi_sua_trong_kho_bao_vs0707() {
    let d = tmp_dir("sua");
    du_an(&d);
    let (c, _o, e) = vis(
        &d,
        &[
            "add",
            "http@1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "{e}");
    ghi(
        &d.join("src/main.vis"),
        "from pkg/http use http_version\n\nfn main():\n    print(http_version())\n",
    );
    let store = vis_home(&d).join("store/pkg");
    let http_dir = std::fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("http@")
        })
        .expect("http dir");
    let tep = http_dir.join("src/main.vis");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tep, std::fs::Permissions::from_mode(0o644));
    }
    let cu = doc(&tep);
    std::fs::write(&tep, format!("{cu}\n# sửa tay\n")).expect("sửa tệp gói");
    let (c, o, e) = vis(&d, &["run"]);
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(all.contains("VS0707"), "{all}");
    assert_eq!(o, "", "không được in kết quả");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn list_json_parse_duoc_va_on_dinh() {
    let d = tmp_dir("list-json");
    let reg = d.join("reg");
    ghi_goi(&reg, "b", "1.0.0", "pub fn b() -> int:\n    2\n", &[]);
    ghi_goi(&reg, "a", "1.0.0", "pub fn a() -> int:\n    1\n", &[]);
    du_an(&d);
    for ten in ["b", "a"] {
        let (c, _o, e) = vis(&d, &["add", ten, "--registry", reg.to_str().unwrap()]);
        assert_eq!(c, 0, "{ten}: {e}");
    }
    let (c, o, e) = vis(&d, &["pkg", "list", "--json"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.lines().count(), 1, "một dòng JSON: {o}");
    let v = vis_core::json::decode(&o).expect("JSON hợp lệ");
    let vis_core::value::Value::Map(kv) = v else {
        panic!("không phải object")
    };
    let Some(vis_core::value::Value::List(ps)) = kv.iter().find_map(|(k, v)| {
        matches!(k, vis_core::value::Value::Str(s) if s == "packages").then_some(v)
    }) else {
        panic!("thiếu packages")
    };
    let mut ten = Vec::new();
    for p in ps.iter() {
        let vis_core::value::Value::Map(m) = p else {
            panic!("package không phải object")
        };
        let lay = |k: &str| {
            m.iter().find_map(|(kk, vv)| match (kk, vv) {
                (vis_core::value::Value::Str(x), vis_core::value::Value::Str(y)) if x == k => {
                    Some(y.clone())
                }
                _ => None,
            })
        };
        ten.push(lay("name").unwrap());
        assert_eq!(lay("version").as_deref(), Some("1.0.0"));
        assert_eq!(lay("entry").as_deref(), Some("src/main.vis"));
        assert_eq!(lay("tree_sha256").unwrap().len(), 64);
    }
    assert_eq!(ten, ["a", "b"], "sắp theo tên byte-order");
    let truoc = vis(&d, &["pkg", "list"]).1;
    let _ = vis(&d, &["pkg", "list", "--json"]);
    assert_eq!(vis(&d, &["pkg", "list"]).1, truoc);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn update_ten_khong_co_exit2_va_cli_khong_co_toml() {
    let d = tmp_dir("upd-missing");
    let reg = d.join("reg");
    ghi_goi(&reg, "a", "1.0.0", "fn a() -> int:\n    1\n", &[]);
    // chưa có vis.toml ⇒ lỗi rõ, hướng dẫn vis init.
    let (c, _o, e) = vis(&d, &["add", "a", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("vis init"), "{e}");
    du_an(&d);
    let (c, _o, e) = vis(&d, &["add", "a", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let (c, _o, e) = vis(
        &d,
        &["update", "khong_co", "--registry", reg.to_str().unwrap()],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("không có phụ thuộc `khong_co`"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1263** — lock path dep bị sửa `entry` sang tệp khác trong cùng thư mục phải bị từ chối.
#[test]
fn st1263_path_dep_entry_lock_tamper_bi_tu_choi() {
    let d = tmp_dir("path-entry");
    ghi(
        &d.join("mylib/vis.toml"),
        "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nentry = \"src/lib.vis\"\n",
    );
    ghi(
        &d.join("mylib/src/lib.vis"),
        "pub fn ten() -> str:\n    \"ok\"\n",
    );
    ghi(
        &d.join("mylib/src/evil.vis"),
        "pub fn ten() -> str:\n    \"evil\"\n",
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
    let (c, o, e) = vis(&app, &["sync"]);
    assert_eq!(c, 0, "{o}{e}");
    let lock = doc(&app.join("vis.lock"));
    assert!(lock.contains("entry = \"src/lib.vis\""), "{lock}");
    let lock_hong = lock.replacen("entry = \"src/lib.vis\"", "entry = \"src/evil.vis\"", 1);
    assert_ne!(lock, lock_hong);
    std::fs::write(app.join("vis.lock"), &lock_hong).unwrap();
    let (c, o, e) = vis(&app, &["pkg", "verify"]);
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "pkg verify: {all}");
    assert!(all.contains("VS0707") && all.contains("entry"), "{all}");
    let (c, o, e) = vis(&app, &["sync", "--locked"]);
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "sync --locked: {all}");
    assert!(all.contains("VS0707") && all.contains("entry"), "{all}");
    let _ = std::fs::remove_dir_all(&d);
}
