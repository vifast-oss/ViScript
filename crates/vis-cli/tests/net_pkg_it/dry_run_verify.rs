// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1184** — test `add`/`remove`/`update`/`sync`/`pkg lock` `--dry-run` + `--verify-store`
//! (tách khỏi `st880b_pkg_v2.rs` để giữ R1-mềm ≤1500 dòng; dùng helper `super::st880b_pkg_v2`).

use super::st880b_pkg_v2::{ghi, ghi_goi_reg, snap_cay, tmp_dir, vis, vis_home};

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
