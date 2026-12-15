// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.2–2.3)** — `vis.lock` v4 TOML nhiều dòng, không `files[]`, có `[root]`
//! và `[[package]]`, ghi tất định byte-identical, từ chối JSON/v1–v3/`migrate`, cập nhật
//! `vis.toml` đồng bộ `manifest_hash`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lock-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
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

fn doc(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()))
}

fn ghi(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi");
}

fn du_an(d: &Path) {
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
}

fn ghi_goi(reg: &Path, ten: &str, ver: &str, than: &str) {
    let dir = reg.join(ten).join(ver);
    ghi(&dir.join("src/main.vis"), than);
    ghi(
        &dir.join("vis.toml"),
        &format!("[package]\nname = \"{ten}\"\nversion = \"{ver}\"\nentry = \"src/main.vis\"\n"),
    );
}

#[test]
fn lock_v4_khong_files_ghi_hai_lan_cung_byte_va_deps() {
    let d = tmp_dir("idem");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(
        &d,
        &["add", "http@^1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let lock1 = doc(&d.join("vis.lock"));
    assert!(lock1.starts_with("# Tự sinh bởi `vis`"), "{lock1}");
    assert!(lock1.contains("lock_version = 4"), "{lock1}");
    assert!(lock1.contains("manifest_hash = \""), "{lock1}");
    assert!(lock1.contains("checksum_db = \"offline\""), "{lock1}");
    assert!(lock1.contains("[root]"), "{lock1}");
    assert!(lock1.contains("deps = [\"http = http@1.0.0\"]"), "{lock1}");
    assert!(lock1.contains("dev_deps = []"), "{lock1}");
    assert!(lock1.contains("[[package]]"), "{lock1}");
    assert!(lock1.contains("name = \"http\""), "{lock1}");
    assert!(lock1.contains("version = \"1.0.0\""), "{lock1}");
    assert!(lock1.contains("entry = \"src/main.vis\""), "{lock1}");
    assert!(lock1.contains("deps = [\"util = util@0.1.0\"]"), "{lock1}");
    assert!(
        !lock1.contains("files"),
        "v4 không được có files[]: {lock1}"
    );
    assert!(!lock1.contains('{'), "v4 không phải JSON: {lock1}");
    // sync lần nữa: byte-identical.
    let (c, _o, e) = vis(&d, &["sync"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(doc(&d.join("vis.lock")), lock1, "sync không đổi byte");
    // xoá lock rồi lock lại: cùng byte.
    std::fs::remove_file(d.join("vis.lock")).unwrap();
    let (c, _o, e) = vis(&d, &["pkg", "lock", "--registry", fx.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(doc(&d.join("vis.lock")), lock1, "lock lại phải cùng byte");
    // lock có thứ tự package tất định theo tên.
    let i_http = lock1.find("name = \"http\"").unwrap();
    let i_util = lock1.find("name = \"util\"").unwrap();
    assert!(i_http < i_util, "{lock1}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn lock_v4_tu_choi_json_va_v3_va_migrate_da_go() {
    let d = tmp_dir("cu");
    du_an(&d);
    for (ten, noi_dung) in [
        ("json", "{\"lock\":3,\"roots\":{},\"packages\":[]}\n"),
        ("json2", "{\"lock\":2,\"packages\":[]}\n"),
        ("v3", "lock_version = 3\nmanifest_hash = \"00\"\n"),
        ("v1", "lock_version = 1\n"),
    ] {
        ghi(&d.join("vis.lock"), noi_dung);
        for args in [
            vec!["sync", "--offline"],
            vec!["sync", "--locked"],
            vec!["pkg", "verify"],
            vec!["update"],
        ] {
            let (c, o, e) = vis(&d, &args);
            let all = format!("{o}{e}");
            assert_eq!(c, 2, "{ten} {args:?}: {all}");
            assert!(all.contains("VS0706"), "{ten} {args:?}: {all}");
            assert!(all.contains("vis sync"), "{ten} {args:?}: {all}");
        }
    }
    let (c, _o, e) = vis(&d, &["pkg", "migrate"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("đã gỡ"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn add_tach_dependencies_va_dev_dependencies() {
    let d = tmp_dir("split");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(&d, &["add", "util", "--registry", fx.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let (c, _o, e) = vis(
        &d,
        &[
            "add",
            "http@1.0.0",
            "--dev",
            "--registry",
            fx.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "{e}");
    let toml = doc(&d.join("vis.toml"));
    let i_dep = toml.find("[dependencies]").unwrap();
    let i_dev = toml.find("[dev-dependencies]").unwrap();
    let dep = &toml[i_dep..i_dev];
    let dev = &toml[i_dev..];
    assert!(
        dep.contains("util = { version = \"^0.1.0\", registry = "),
        "{toml}"
    );
    assert!(!dep.contains("http"), "http chỉ dev: {toml}");
    assert!(
        dev.contains("http = { version = \"=1.0.0\", registry = "),
        "{toml}"
    );
    let lock = doc(&d.join("vis.lock"));
    assert!(lock.contains("deps = [\"util = util@0.1.0\"]"), "{lock}");
    assert!(
        lock.contains("dev_deps = [\"http = http@1.0.0\"]"),
        "{lock}"
    );
    // verify xanh dù dev-dep cũng nằm trong kho.
    let (c, o, e) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("OK"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn remove_bo_ca_roots_va_lock_van_hop_le() {
    let d = tmp_dir("remove");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(
        &d,
        &["add", "http@^1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    let (c, _o, e) = vis(&d, &["remove", "http"]);
    assert_eq!(c, 0, "{e}");
    let lock = doc(&d.join("vis.lock"));
    assert!(
        !lock.contains("http"),
        "phải bỏ cả roots lẫn package: {lock}"
    );
    assert!(lock.contains("deps = []"), "{lock}");
    assert!(!lock.contains("[[package]]"), "{lock}");
    let (c, _o, e) = vis(&d, &["sync"]);
    assert_eq!(c, 0, "sync sau remove: {e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn verify_manifest_hash_lech_bi_chan_va_lock_khop_lai() {
    let d = tmp_dir("hash");
    let reg = d.join("reg");
    ghi_goi(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1\n");
    ghi_goi(&reg, "foo", "1.2.0", "pub fn f() -> int:\n    2\n");
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nfoo = \"^1.0.0\"\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(&d, &["pkg", "lock", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let lock1 = doc(&d.join("vis.lock"));
    assert!(
        lock1.contains("version = \"1.0.0\""),
        "MVS chọn 1.0.0: {lock1}"
    );
    // sửa vis.toml ⇒ verify/sync --locked bị chặn manifest_hash lệch.
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nfoo = \"^1.2.0\"\n",
    );
    let (c, _o, e) = vis(&d, &["pkg", "verify"]);
    assert_ne!(c, 0, "verify phải chặn lệch manifest_hash");
    assert!(e.contains("manifest_hash"), "{e}");
    let (c, _o, e) = vis(&d, &["sync", "--locked"]);
    assert_ne!(c, 0, "sync --locked phải chặn lệch");
    assert!(e.contains("VS0706"), "{e}");
    // lock lại ⇒ chọn 1.2.0, verify xanh.
    let (c, _o, e) = vis(&d, &["sync", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let lock2 = doc(&d.join("vis.lock"));
    assert!(lock2.contains("version = \"1.2.0\""), "{lock2}");
    assert!(!lock2.contains("1.0.0"), "{lock2}");
    let (c, o, e) = vis(&d, &["pkg", "verify"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("OK"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn update_khong_doi_lock_byte_identical_va_ten_la_exit2() {
    let d = tmp_dir("upd");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(&d, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let lock1 = doc(&d.join("vis.lock"));
    let (c, o, e) = vis(&d, &["update", "--registry", fx.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("không đổi"), "{o}");
    assert_eq!(doc(&d.join("vis.lock")), lock1);
    let (c, _o, e) = vis(
        &d,
        &["update", "khong_co", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("không có phụ thuộc"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn workspace_ghi_thanh_vien_va_workspace_dependencies() {
    let d = tmp_dir("ws");
    let reg = d.join("reg");
    ghi_goi(&reg, "foo", "1.0.0", "pub fn f() -> int:\n    1\n");
    ghi(
        &d.join("vis.toml"),
        "[workspace]\nmembers = [\"app\"]\n\n[workspace.dependencies]\nfoo = \"^1.0.0\"\n",
    );
    ghi(
        &d.join("app/vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\nfoo = { workspace = true }\n",
    );
    ghi(&d.join("app/src/main.vis"), "fn main():\n    pass\n");
    let (c, _o, e) = vis(&d, &["sync", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let lock = doc(&d.join("vis.lock"));
    assert!(lock.contains("[workspace_member.app]"), "{lock}");
    assert!(lock.contains("path = \"app\""), "{lock}");
    assert!(lock.contains("deps = [\"foo = foo@1.0.0\"]"), "{lock}");
    let (c, _o, e) = vis(&d, &["sync", "--locked"]);
    assert_eq!(c, 0, "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st889_lock_kiem_do_thi_khoa_la_va_source() {
    let d = tmp_dir("graph");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(
        &d,
        &["add", "http@^1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    let lock_p = d.join("vis.lock");
    let goc = doc(&lock_p);
    assert!(goc.contains("deps = [\"http = http@1.0.0\"]"), "{goc}");
    let treo = goc.replace("http = http@1.0.0", "http = http@9.9.9");
    std::fs::write(&lock_p, &treo).unwrap();
    let (c, o, e) = vis(&d, &["pkg", "tree"]);
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(
        all.contains("VS0706") && all.contains("không có trong vis.lock"),
        "{all}"
    );
    let khoa_la = format!("{goc}\n[workspace_member.x]\npath = \"x\"\nla = 1\n");
    std::fs::write(&lock_p, &khoa_la).unwrap();
    let (c, o, e) = vis(&d, &["pkg", "tree"]);
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(all.contains("VS0706") && all.contains("khoá lạ"), "{all}");
    let src_la = goc.replacen("source = \"registry+", "source = \"vendor+", 1);
    assert_ne!(src_la, goc);
    std::fs::write(&lock_p, &src_la).unwrap();
    let (c, o, e) = vis(&d, &["pkg", "tree"]);
    let all = format!("{o}{e}");
    assert_eq!(c, 2, "{all}");
    assert!(all.contains("VS0706") && all.contains("source"), "{all}");
    std::fs::write(&lock_p, &goc).unwrap();
    let (c, o, e) = vis(&d, &["pkg", "tree"]);
    assert_eq!(c, 0, "{o}{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn list_json_khong_con_version_req_ma_co_tree_sha() {
    let d = tmp_dir("list-json");
    du_an(&d);
    let fx = fixture();
    let (c, _o, e) = vis(
        &d,
        &["add", "http@^1.0.0", "--registry", fx.to_str().unwrap()],
    );
    assert_eq!(c, 0, "{e}");
    let (c, o, e) = vis(&d, &["pkg", "list", "--json"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.lines().count(), 1, "{o}");
    let v = vis_core::json::decode(&o).expect("JSON hợp lệ");
    let vis_core::value::Value::Map(kv) = v else {
        panic!("không phải object")
    };
    let Some(vis_core::value::Value::List(ps)) = kv.iter().find_map(|(k, v)| {
        matches!(k, vis_core::value::Value::Str(s) if s == "packages").then_some(v)
    }) else {
        panic!("thiếu packages")
    };
    assert_eq!(ps.len(), 2);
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
        assert_eq!(lay("tree_sha256").unwrap().len(), 64);
        assert!(lay("source").unwrap().starts_with("registry+"));
        assert!(lay("version_req").is_none(), "v4 không dùng version_req");
    }
    let _ = std::fs::remove_dir_all(&d);
}
