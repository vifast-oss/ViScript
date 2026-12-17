// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-711 (VD-762)** — E2E `vis bundle` + `vis run <gói>.visb`.
//!
//! Khoá hợp đồng phase 1: gói `.visb` (kind = 1, **nguồn**) chạy lại cho **cùng stdout/mã thoát**
//! với bản nguồn; chẩn đoán đổi tiền tố thư mục tạm thành `<gói>!<rel>`; gói hỏng/nguồn lỗi bị
//! từ chối **trước** khi ghi; dọn thư mục tạm sau mỗi lần chạy.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-bundle-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn chay_env(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> (i32, String, String) {
    // `TMPDIR` riêng từng ca: đếm thư mục tạm của gói không bị ca chạy song song xen vào.
    let tmp = dir.join("tmp");
    let _ = std::fs::create_dir_all(&tmp);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_vis"));
    cmd.current_dir(dir)
        .env("TMPDIR", &tmp)
        .env("VIS_HOME", dir.join("no-vis-home"))
        .env_remove("VIS_LANG")
        .args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let o = cmd.output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn chay(dir: &Path, args: &[&str]) -> (i32, String, String) {
    chay_env(dir, args, &[])
}

fn dem_tam(dir: &Path) -> usize {
    std::fs::read_dir(dir.join("tmp"))
        .map(|it| {
            it.filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().starts_with("visb-"))
                .count()
        })
        .unwrap_or(0)
}

const MAIN: &str =
    "from ./util use ten\n\nfn main(xs: list[str]):\n    print(\"hi \" + ten())\n    print(len(xs))\n";
const UTIL: &str = "pub fn ten() -> str:\n    \"vis\"\n";

#[test]
fn bundle_roi_chay_lai_cung_stdout_va_ma_thoat() {
    let d = tam("parity");
    std::fs::write(d.join("app.vis"), MAIN).unwrap();
    std::fs::write(d.join("util.vis"), UTIL).unwrap();

    let (c0, out0, err0) = chay(&d, &["run", "app.vis", "--", "a", "b"]);
    assert_eq!(c0, 0, "nguồn: {err0}");
    let truoc = dem_tam(&d);
    let (cb, _o, eb) = chay(&d, &["bundle", "app.vis"]);
    assert_eq!(cb, 0, "bundle: {eb}");
    assert!(d.join("app.visb").is_file(), "phải tạo app.visb");
    let (c1, out1, err1) = chay(&d, &["run", "app.visb", "--", "a", "b"]);
    assert_eq!(c1, 0, "gói: {err1}");
    assert_eq!(out0, out1, "stdout phải giống hệt bản nguồn");
    assert_eq!(dem_tam(&d), truoc, "phải dọn sạch thư mục tạm");
    // Tự định tuyến `vis app.visb` cũng phải chạy như `vis run`.
    let (c2, out2, _e2) = chay(&d, &["app.visb", "--", "a", "b"]);
    assert_eq!(c2, 0);
    assert_eq!(out0, out2);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_trap_trong_module_hien_thi_ten_goi_khong_lo_duong_tam() {
    let d = tam("trap");
    std::fs::write(
        d.join("app.vis"),
        "from ./util use no\n\nfn main():\n    no()\n",
    )
    .unwrap();
    std::fs::write(d.join("util.vis"), "pub fn no():\n    panic(\"bom\")\n").unwrap();
    let (c, _o, e) = chay(&d, &["bundle", "app.vis"]);
    assert_eq!(c, 0, "{e}");
    let (c, _o, e) = chay(&d, &["run", "app.visb"]);
    assert_eq!(c, 101, "trap phải exit 101: {e}");
    assert!(
        e.contains("app.visb!util.vis:"),
        "phải hiện `<gói>!<rel>`: {e}"
    );
    assert!(!e.contains("visb-"), "không được lộ đường dẫn tạm: {e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_tu_choi_nguon_loi_va_khong_tao_tep() {
    let d = tam("loi");
    std::fs::write(d.join("app.vis"), "fn main():\n    khong_ton_tai()\n").unwrap();
    let (c, _o, e) = chay(&d, &["bundle", "app.vis"]);
    assert_eq!(c, 2, "nguồn lỗi phải exit 2: {e}");
    assert!(e.contains("không đóng gói khi còn lỗi"), "{e}");
    assert!(!d.join("app.visb").exists(), "không được tạo gói dở");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_tep_hong_bi_tu_choi_va_khong_ghi_de() {
    let d = tam("hong");
    std::fs::write(d.join("app.vis"), "fn main():\n    print(1)\n").unwrap();
    std::fs::write(d.join("rac.visb"), b"khong phai goi").unwrap();
    let (c, _o, e) = chay(&d, &["run", "rac.visb"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("không hợp lệ"), "{e}");

    assert_eq!(chay(&d, &["bundle", "app.vis"]).0, 0);
    let (c, _o, e) = chay(&d, &["bundle", "app.vis"]);
    assert_eq!(c, 2, "đã tồn tại phải exit 2: {e}");
    assert!(e.contains("--force"), "{e}");
    assert_eq!(chay(&d, &["bundle", "app.vis", "--force"]).0, 0);

    // Sửa một byte trong gói ⇒ sha256 lệch, phải từ chối trước khi chạy.
    let mut b = std::fs::read(d.join("app.visb")).unwrap();
    let n = b.len();
    b[n - 1] ^= 0xFF;
    std::fs::write(d.join("sua.visb"), b).unwrap();
    let (c, _o, e) = chay(&d, &["run", "sua.visb"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("sha256"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_giu_co_dry_va_interp() {
    let d = tam("co");
    std::fs::write(d.join("app.vis"), "fn main():\n    print(7)\n").unwrap();
    assert_eq!(chay(&d, &["bundle", "app.vis"]).0, 0);
    let (c, o, e) = chay(&d, &["run", "app.visb", "--dry"]);
    assert_eq!(c, 0, "{e}");
    assert!(e.contains("(không khai báo quyền)"), "{e}");
    assert!(e.contains("strict-caps: bật"), "{e}");
    assert!(o.is_empty(), "stdout --dry phải rỗng: {o}");
    let (c, o, e) = chay(&d, &["run", "app.visb", "--interp"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.trim(), "7");
    let (c, o, e) = chay(&d, &["run", "app.visb", "--workers", "2"]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.trim(), "7");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_giu_che_do_lenh_cua_vish() {
    let d = tam("vish");
    // `.vish`: `main` chỉ khai `cap`, pipeline cấp tệp mới là chương trình.
    std::fs::write(
        d.join("app.vish"),
        "fn main():\n    pass\n\nprint(\"hi vish\")\n",
    )
    .unwrap();
    let (c0, out0, e0) = chay(&d, &["run", "app.vish"]);
    assert_eq!(c0, 0, "{e0}");
    assert_eq!(chay(&d, &["bundle", "app.vish", "-o", "cong.visb"]).0, 0);
    let (c1, out1, e1) = chay(&d, &["run", "cong.visb"]);
    assert_eq!(c1, 0, "{e1}");
    assert_eq!(out0, out1, "chế độ lệnh phải giữ nguyên qua gói");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_giu_goi_va_chan_lock_gia_o_thu_muc_cha() {
    let d = tam("pkg");
    let lib = "pub fn chao() -> str:\n    \"pkg ok\"\n";
    std::fs::create_dir_all(d.join("mylib/src")).unwrap();
    std::fs::write(
        d.join("mylib/vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nentry = \"src/lib.vis\"\n",
    )
    .unwrap();
    std::fs::write(d.join("mylib/src/lib.vis"), lib).unwrap();
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n\n[dependencies]\ndemo = { path = \"mylib\" }\n",
    )
    .unwrap();
    std::fs::write(
        d.join("src/main.vis"),
        "from pkg/demo use chao\n\nfn main():\n    print(chao())\n",
    )
    .unwrap();

    let (c, o, e) = chay(&d, &["sync"]);
    assert_eq!(c, 0, "sync: {o}{e}");
    let (c0, out0, e0) = chay(&d, &["run"]);
    assert_eq!(c0, 0, "nguồn + gói: {e0}");
    assert_eq!(out0.trim(), "pkg ok");

    let (cb, _o, eb) = chay(&d, &["bundle"]);
    assert_eq!(cb, 0, "bundle không tham số: {eb}");

    // Bẫy ở thư mục cha của chỗ giải nén (TMPDIR = d/tmp): lock giả + gói giả. Gói `.visb`
    // phải dùng `vendor/` bên trong chính nó, không nạp bản ở thư mục cha.
    let tmp = d.join("tmp");
    std::fs::create_dir_all(tmp.join("vendor/demo@0.1.0/src")).unwrap();
    std::fs::write(
        tmp.join("vendor/demo@0.1.0/src/lib.vis"),
        "pub fn chao() -> str:\n    \"GIA MAO\"\n",
    )
    .unwrap();
    std::fs::write(
        tmp.join("vis.lock"),
        "lock_version = 4\nmanifest_hash = \"0000000000000000000000000000000000000000000000000000000000000000\"\nchecksum_db = \"offline\"\n\n[root]\ndeps = [\"demo = demo@0.1.0\"]\ndev_deps = []\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\nsource = \"registry+https://pkg.invalid\"\nentry = \"src/lib.vis\"\ntree_sha256 = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\ndeps = []\n",
    )
    .unwrap();

    let (c1, out1, e1) = chay(&d, &["run", "app.visb"]);
    assert_eq!(c1, 0, "gói: {e1}");
    assert_eq!(
        out1.trim(),
        "pkg ok",
        "không được nạp gói giả ở thư mục cha"
    );
    let (cl, ol, _) = chay(&d, &["bundle", "--list", "app.visb"]);
    assert_eq!(cl, 0);
    assert!(ol.lines().any(|l| l.starts_with("vis.toml\t")), "{ol}");
    assert!(
        ol.lines()
            .any(|l| l.starts_with("vendor/demo@0.1.0/src/lib.vis\t")),
        "{ol}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_verify_va_list_goi() {
    let d = tam("kiem");
    std::fs::write(d.join("app.vis"), MAIN).unwrap();
    std::fs::write(d.join("util.vis"), UTIL).unwrap();
    assert_eq!(chay(&d, &["bundle", "app.vis"]).0, 0);

    let (c, o, e) = chay(&d, &["bundle", "--verify", "app.visb"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("OK") && o.contains("main=app.vis"), "{o}");

    let (c, o, _e) = chay(&d, &["bundle", "--list", "app.visb"]);
    assert_eq!(c, 0);
    let dong: Vec<&str> = o.lines().collect();
    assert_eq!(dong.len(), 2, "phải đúng 2 tệp: {o}");
    assert!(dong[0].starts_with("app.vis\t"), "{o}");
    assert!(dong[1].starts_with("util.vis\t"), "{o}");

    // **ST-1129**: flags lạ nhưng sha256 được tính lại vẫn phải bị từ chối.
    let mut fb = std::fs::read(d.join("app.visb")).unwrap();
    let n = fb.len();
    fb[7] = 0xFF;
    let h = vis_bytecode::format::bytes_hash(&fb[..n - 32]);
    fb[n - 32..].copy_from_slice(&h);
    std::fs::write(d.join("flags.visb"), &fb).unwrap();
    let (cf, _of, ef) = chay(&d, &["bundle", "--verify", "flags.visb"]);
    assert_eq!(cf, 2, "flags lạ phải bị từ chối: {ef}");
    assert!(ef.contains("flags"), "{ef}");

    // Gói sửa 1 byte: cả --verify lẫn --list phải từ chối.
    let mut b = std::fs::read(d.join("app.visb")).unwrap();
    let n = b.len();
    b[n - 1] ^= 0xFF;
    std::fs::write(d.join("sua.visb"), b).unwrap();
    for co in [["--verify", "sua.visb"], ["--list", "sua.visb"]] {
        let (c, _o, e) = chay(&d, &["bundle", co[0], co[1]]);
        assert_eq!(c, 2, "{e}");
        assert!(e.contains("sha256"), "{e}");
    }
    // Cờ không đi cùng `-o`.
    let (c, _o, e) = chay(&d, &["bundle", "--verify", "app.visb", "-o", "x.visb"]);
    assert_eq!(c, 2, "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_giu_rel_thu_muc_con_va_lock_o_goc() {
    let d = tam("sub");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    // `vis.lock` v4 ở gốc khoá ⇒ `goc_khoa` là gốc, tệp chính có rel `sub/app.vis`.
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"root\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        d.join("vis.lock"),
        "lock_version = 4\nmanifest_hash = \"0000000000000000000000000000000000000000000000000000000000000000\"\nchecksum_db = \"offline\"\n\n[root]\ndeps = []\ndev_deps = []\n",
    )
    .unwrap();
    std::fs::write(
        d.join("sub/app.vis"),
        "from ./util use ten\n\nfn main():\n    print(\"sub \" + ten())\n",
    )
    .unwrap();
    std::fs::write(d.join("sub/util.vis"), "pub fn ten() -> str:\n    \"ok\"\n").unwrap();

    let (c0, out0, e0) = chay(&d, &["run", "sub/app.vis"]);
    assert_eq!(c0, 0, "{e0}");
    assert_eq!(out0.trim(), "sub ok");
    assert_eq!(chay(&d, &["bundle", "sub/app.vis", "-o", "sub.visb"]).0, 0);
    let (c, o, _e) = chay(&d, &["bundle", "--list", "sub.visb"]);
    assert_eq!(c, 0);
    assert!(o.lines().any(|l| l.starts_with("sub/app.vis\t")), "{o}");
    assert!(o.lines().any(|l| l.starts_with("sub/util.vis\t")), "{o}");
    let (c1, out1, e1) = chay(&d, &["run", "sub.visb"]);
    assert_eq!(c1, 0, "{e1}");
    assert_eq!(out0, out1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_giu_cap_dir_va_chan_doc_ngoai_goc() {
    let d = tam("cap");
    std::fs::create_dir_all(d.join("data")).unwrap();
    std::fs::write(d.join("data/hello.txt"), "xin chao cap\n").unwrap();
    std::fs::write(
        d.join("app.vis"),
        "use std/fs\n\nfn main(goc: cap[Dir] @ p\"./data\"):\n    match fs.read(\"data/hello.txt\"):\n        Ok(s): print(\"OK:\" + s)\n        Err(e): print(\"ERR:\" + e.message)\n    match fs.read(\"app.vis\"):\n        Ok(_): print(\"RO!\")\n        Err(e): print(\"CHAN:\" + e.message)\n",
    )
    .unwrap();

    // Nguồn: đọc trong cap OK rồi chạm ngoài cap ⇒ trap VS0604 (exit 2).
    let (c0, o0, e0) = chay(&d, &["run", "app.vis"]);
    assert_eq!(c0, 2, "{e0}");
    assert!(o0.contains("OK:xin chao cap"), "{o0}");
    assert!(!o0.contains("RO!"), "không được đọc ngoài cap: {o0}");

    assert_eq!(chay(&d, &["bundle", "app.vis"]).0, 0);
    // Gói giữ nguyên cap + cwd: cùng OK, cùng trap, chỉ khác nhãn `<gói>!<rel>`.
    let (c1, o1, e1) = chay(&d, &["run", "app.visb"]);
    assert_eq!(c1, 2, "{e1}");
    assert!(o1.contains("OK:xin chao cap"), "{o1}");
    assert!(!o1.contains("RO!"), "{o1}");
    assert!(e1.contains("app.visb!app.vis"), "{e1}");
    assert!(e1.contains("VS0604"), "{e1}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_sai_magic_bi_tu_choi_ro_rang() {
    let d = tam("magic");
    let mut b = vec![b'X'; 4];
    b.extend_from_slice(&[0u8; 64]);
    std::fs::write(d.join("la.visb"), b).unwrap();
    let (c, _o, e) = chay(&d, &["run", "la.visb"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VISB") || e.contains("không phải gói"), "{e}");
    let (c, _o, e) = chay(&d, &["bundle", "--verify", "la.visb"]);
    assert_eq!(c, 2, "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_ten_tep_utf8_giu_nguyen() {
    let d = tam("utf8");
    std::fs::write(
        d.join("app.vis"),
        "from ./mô_đun use chao\n\nfn main():\n    print(chao())\n",
    )
    .unwrap();
    std::fs::write(
        d.join("mô_đun.vis"),
        "pub fn chao() -> str:\n    \"xin chào\"\n",
    )
    .unwrap();
    let (c0, out0, e0) = chay(&d, &["run", "app.vis"]);
    assert_eq!(c0, 0, "{e0}");
    assert_eq!(chay(&d, &["bundle", "app.vis"]).0, 0);
    let (c, o, _e) = chay(&d, &["bundle", "--list", "app.visb"]);
    assert_eq!(c, 0);
    assert!(o.contains("mô_đun.vis"), "phải giữ tên UTF-8: {o}");
    let (c1, out1, e1) = chay(&d, &["run", "app.visb"]);
    assert_eq!(c1, 0, "{e1}");
    assert_eq!(out0, out1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bundle_chay_song_song_khong_dung_thu_muc_tam() {
    let d = tam("song-song");
    std::fs::write(d.join("app.vis"), "fn main():\n    print(\"song song\")\n").unwrap();
    assert_eq!(chay(&d, &["bundle", "app.vis"]).0, 0);
    let truoc = dem_tam(&d);
    let d1 = d.clone();
    let d2 = d.clone();
    let t1 = std::thread::spawn(move || chay(&d1, &["run", "app.visb"]));
    let t2 = std::thread::spawn(move || chay(&d2, &["run", "app.visb"]));
    let (c1, o1, e1) = t1.join().unwrap();
    let (c2, o2, e2) = t2.join().unwrap();
    assert_eq!((c1, c2), (0, 0), "{e1} / {e2}");
    assert_eq!(o1, o2, "hai lần chạy phải cùng stdout");
    assert_eq!(o1.trim(), "song song");
    assert_eq!(dem_tam(&d), truoc, "không được sót thư mục tạm");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-783** — `use .util` là tiền tố **tương đối** (SPEC.md:174); trước đây split sinh segment
/// rỗng ⇒ `seg.join("/")` = `/util` (tuyệt đối) ⇒ `VS0701` dù tệp bên cạnh tồn tại.
#[test]
fn use_dot_tuong_doi_chay_duoc() {
    let d = tam("use-dot");
    std::fs::write(
        d.join("vis.lock"),
        "lock_version = 4\nmanifest_hash = \"0000000000000000000000000000000000000000000000000000000000000000\"\nchecksum_db = \"offline\"\n\n[root]\ndeps = []\ndev_deps = []\n",
    )
    .unwrap();
    std::fs::write(
        d.join("app.vis"),
        "use .util\n\nfn main():\n    print(util.ten())\n",
    )
    .unwrap();
    std::fs::write(d.join("util.vis"), "pub fn ten() -> str:\n    \"ok\"\n").unwrap();
    let (c, o, e) = chay(&d, &["run", "app.vis"]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o.trim(), "ok");
}

#[test]
fn bundle_tu_choi_dau_ra_trung_dau_vao() {
    let d = tam("trung");
    let goc = "fn main():\n    print(1)\n";
    std::fs::write(d.join("app.vis"), goc).unwrap();
    let (c, _o, e) = chay(&d, &["bundle", "app.vis", "-o", "app.vis", "--force"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("trùng tệp đầu vào"), "{e}");
    assert_eq!(std::fs::read_to_string(d.join("app.vis")).unwrap(), goc);
    let _ = std::fs::remove_dir_all(&d);
}

#[cfg(unix)]
#[test]
fn st1081_visb_fifo_bi_tu_choi_khong_treo() {
    let d = tam("fifo-visb");
    let g = d.join("g.visb");
    assert!(Command::new("mkfifo").arg(&g).status().unwrap().success());
    for args in [vec!["bundle", "--verify", "g.visb"], vec!["run", "g.visb"]] {
        let (c, _o, e) = chay(&d, &args);
        assert_eq!(c, 2, "{args:?}: {e}");
        assert!(e.contains("tệp thường"), "{args:?}: {e}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

// ---------------------------------------------------------------------------
// **ST-1217** — `vis bundle --lang` / `VIS_LANG` / `[diagnostics] lang`.
// ---------------------------------------------------------------------------

#[test]
fn st1217_bundle_lang_cli_env_toml() {
    let d = tam("lang");
    let bad = "fn main():\n    let x: int = \"s\"\n";
    std::fs::write(d.join("app.vis"), bad).unwrap();
    let (c, _o, e) = chay(&d, &["bundle", "app.vis", "--lang", "en"]);
    assert_eq!(c, 2, "stderr: {e}");
    assert!(e.contains("type mismatch"), "--lang en: {e}");
    assert!(!e.contains("khai báo `let`"), "--lang en: {e}");
    assert!(!e.contains("không đóng gói"), "footer Anh: {e}");
    assert!(!d.join("app.visb").exists(), "không được tạo gói khi lỗi");
    let (c, _o, e) = chay_env(&d, &["bundle", "app.vis"], &[("VIS_LANG", "en")]);
    assert_eq!(c, 2, "{e}");
    assert!(
        e.contains("type mismatch") && !e.contains("khai báo `let`"),
        "{e}"
    );
    let (c, _o, e) = chay(&d, &["bundle", "app.vis", "--lang", "xx"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("--lang") && e.contains("vi|en|ja|zh|ko"), "{e}");
    // Mặc định Vi byte-identical.
    let (c, _o, e) = chay(&d, &["bundle", "app.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("khai báo `let`"), "{e}");
    // vis.toml lang=en, rồi CLI --lang vi thắng.
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[diagnostics]\nlang = \"en\"\n",
    )
    .unwrap();
    let (c, _o, e) = chay(&d, &["bundle", "app.vis"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("type mismatch"), "vis.toml en: {e}");
    let (c, _o, e) = chay(&d, &["bundle", "app.vis", "--lang", "vi"]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("khai báo `let`"), "CLI vi thắng toml: {e}");
    let _ = std::fs::remove_dir_all(&d);
}
