// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

fn mau() -> Khoa {
    let mut root_deps = BTreeMap::new();
    root_deps.insert("web".into(), "web@1.2.3".into());
    root_deps.insert("mylib".into(), "mylib@0.1.0".into());
    let mut dev = BTreeMap::new();
    dev.insert("mock".into(), "mock@0.3.1".into());
    let mut gdeps = BTreeMap::new();
    gdeps.insert("http".into(), "http@1.0.2".into());
    let tree = "a".repeat(64);
    let arc = "b".repeat(64);
    Khoa {
        manifest_hash: Some("c".repeat(64)),
        checksum_db: Some("offline".into()),
        root_deps,
        root_dev_deps: dev,
        workspace_members: BTreeMap::new(),
        goi: vec![
            GoiKhoa {
                name: "http".into(),
                version: "1.0.2".into(),
                source: "registry+https://pkg.vifast.org".into(),
                entry: "src/lib.vis".into(),
                archive_sha256: Some(arc.clone()),
                tree_sha256: Some(tree.clone()),
                sig: None,
                deps: BTreeMap::new(),
            },
            GoiKhoa {
                name: "mock".into(),
                version: "0.3.1".into(),
                source: "registry+https://pkg.vifast.org".into(),
                entry: "src/lib.vis".into(),
                archive_sha256: Some(arc.clone()),
                tree_sha256: Some(tree.clone()),
                sig: None,
                deps: BTreeMap::new(),
            },
            GoiKhoa {
                name: "mylib".into(),
                version: "0.1.0".into(),
                source: "path+../mylib".into(),
                entry: "src/lib.vis".into(),
                archive_sha256: None,
                tree_sha256: None,
                sig: None,
                deps: BTreeMap::new(),
            },
            GoiKhoa {
                name: "web".into(),
                version: "1.2.3".into(),
                source: "registry+https://pkg.vifast.org".into(),
                entry: "src/lib.vis".into(),
                archive_sha256: Some(arc),
                tree_sha256: Some(tree),
                sig: None,
                deps: gdeps,
            },
        ],
    }
}

#[test]
fn vong_trit_toml_v4_va_tat_dinh() {
    let k = mau();
    let a = khoa_thanh_toml(&k);
    let b = khoa_thanh_toml(&k);
    assert_eq!(a, b);
    assert!(a.contains("lock_version = 4"));
    assert!(a.contains("[[package]]"));
    assert!(!a.contains("files"));
    let tmp = std::env::temp_dir().join(format!("vis-lock-v4-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let p = tmp.join("vis.lock");
    std::fs::write(&p, &a).unwrap();
    let doc = doc_lock(&p, true).unwrap();
    assert_eq!(doc, k);
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn tu_choi_lock_cu_va_json() {
    let tmp = std::env::temp_dir().join(format!("vis-lock-cu-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let p = tmp.join("vis.lock");
    std::fs::write(&p, "{\"lock\":3}").unwrap();
    let e = doc_lock(&p, true).unwrap_err();
    assert!(e.contains("VS0706") && e.contains("vis sync"), "{e}");
    std::fs::write(&p, "lock_version = 3\n").unwrap();
    let e = doc_lock(&p, true).unwrap_err();
    assert!(e.contains("VS0706") && e.contains("vis sync"), "{e}");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn kiem_path_chat_chan_rong_cham_va_nul() {
    assert!(super::kiem_path("src/lib.vis").is_ok());
    assert!(super::kiem_path("vis.toml").is_ok());
    for x in [
        "",
        "/x",
        "a/../b",
        "a//b",
        "a/./b",
        "a\\b",
        "a\0b",
        "../x",
        "./x",
        ".. /x",
        "a/foo.",
        "a/foo ",
        "CON",
        "nul.txt",
        "a/COM1.vis",
        "a/LPT9",
        "C:/evil.txt",
        "src/a:b",
        "a:b",
    ] {
        assert!(super::kiem_path(x).is_err(), "phải từ chối {x:?}");
    }
}

fn doc_tam(tag: &str, s: &str) -> Result<Khoa, String> {
    let tmp = std::env::temp_dir().join(format!("vis-lock-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let p = tmp.join("vis.lock");
    std::fs::write(&p, s).unwrap();
    let r = doc_lock(&p, true);
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

#[test]
fn tu_choi_khoang_la_canh_treo_alias_trung_source_la() {
    let base = "lock_version = 4\nmanifest_hash = \"0000000000000000000000000000000000000000000000000000000000000000\"\nchecksum_db = \"offline\"\n\n[root]\ndeps = []\ndev_deps = []\n";
    let la = format!("{base}\n[workspace_member.app]\npath = \"app\"\nla = 1\n");
    let e = doc_tam("la", &la).unwrap_err();
    assert!(e.contains("khoá lạ"), "{e}");
    let treo = "lock_version = 4\nmanifest_hash = \"0000000000000000000000000000000000000000000000000000000000000000\"\nchecksum_db = \"offline\"\n\n[root]\ndeps = [\"a = a@1.0.0\"]\ndev_deps = []\n";
    let e = doc_tam("treo", treo).unwrap_err();
    assert!(e.contains("không có trong vis.lock"), "{e}");
    let alias = "lock_version = 4\n\n[root]\ndeps = [\"a = a@1.0.0\"]\ndev_deps = [\"a = a@1.0.0\"]\n\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\nsource = \"registry+x\"\nentry = \"src/lib.vis\"\ntree_sha256 = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\ndeps = []\n";
    let e = doc_tam("alias", alias).unwrap_err();
    assert!(e.contains("trùng"), "{e}");
    let src = "lock_version = 4\n\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\nsource = \"vendor+bad\"\nentry = \"src/lib.vis\"\ntree_sha256 = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\ndeps = []\n";
    let e = doc_tam("src", src).unwrap_err();
    assert!(e.contains("source"), "{e}");
}

#[cfg(unix)]
#[test]
fn st890_ghi_lock_khong_theo_symlink_tmp() {
    let tmp = std::env::temp_dir().join(format!("vis-lock-tmp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let victim = tmp.join("victim");
    std::fs::write(&victim, b"nguyen ven").unwrap();
    let cand = tmp.join(format!(".vis.lock.tmp-{}", std::process::id()));
    std::os::unix::fs::symlink(&victim, &cand).unwrap();
    let duong = tmp.join("vis.lock");
    ghi_lock(&duong, &mau()).unwrap();
    assert_eq!(std::fs::read(&victim).unwrap(), b"nguyen ven");
    assert!(doc_lock(&duong, true).is_ok());
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn tu_choi_files_va_hash_sai() {
    let s = "lock_version = 4\n[root]\ndeps = []\n\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\nsource = \"registry+x\"\nentry = \"src/lib.vis\"\nfiles = []\n";
    let tmp = std::env::temp_dir().join(format!("vis-lock-files-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let p = tmp.join("vis.lock");
    std::fs::write(&p, s).unwrap();
    let e = doc_lock(&p, true).unwrap_err();
    assert!(e.contains("files"), "{e}");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn st1030_doc_lock_chan_qua_tran_va_ghi_khong_sot_tmp() {
    let tmp = std::env::temp_dir().join(format!("vis-lock-st1030-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let p = tmp.join("vis.lock");
    let f = std::fs::File::create(&p).unwrap();
    f.set_len(16 * 1024 * 1024 + 1).unwrap();
    drop(f);
    let e = doc_lock(&p, true).unwrap_err();
    assert!(e.contains("trần"), "{e}");
    let _ = std::fs::remove_file(&p);
    ghi_lock(&p, &mau()).unwrap();
    ghi_lock(&p, &mau()).unwrap();
    let sot: Vec<_> = std::fs::read_dir(&tmp)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
        .collect();
    assert!(sot.is_empty(), "sót tmp: {sot:?}");
    assert!(doc_lock(&p, true).is_ok());
    let _ = std::fs::remove_dir_all(&tmp);
}

#[cfg(unix)]
#[test]
fn st1074_doc_lock_tu_choi_fifo_va_thu_muc_khong_treo() {
    let tmp = std::env::temp_dir().join(format!("vis-lock-1074-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let fifo = tmp.join("vis.lock");
    assert!(std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    let e = doc_lock(&fifo, true).unwrap_err();
    assert!(e.contains("tệp thường"), "{e}");
    let e2 = doc_lock(&tmp, true).unwrap_err();
    assert!(e2.contains("tệp thường"), "{e2}");
    let thieu = tmp.join("khong-co.lock");
    assert!(doc_lock(&thieu, false).is_ok());
    assert!(doc_lock(&thieu, true).is_err());
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn st1135_so_phien_ban_chi_nhan_chu_so_thap_phan() {
    assert_eq!(so_phien_ban("1.2.3").unwrap(), vec![1, 2, 3]);
    assert_eq!(so_phien_ban("0").unwrap(), vec![0]);
    for bad in ["+1.2.3", "1.+2.3", "1. 2", "1..2", "", "1.", ".1", "1_2"] {
        assert!(so_phien_ban(bad).is_err(), "phải từ chối `{bad}`");
    }
}
