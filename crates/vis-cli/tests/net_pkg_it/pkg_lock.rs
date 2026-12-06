// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-129 (VD-125)** — `vis.lock` **định dạng 2** (`roots` + `version_req`), migration từ định dạng
//! cũ, `install` **giữ nguyên byte** khi lock còn thoả, `update` **giải lại**, `list --json` có
//! `version_req`.
//!
//! Định dạng **cũ** (đo bằng binary ở commit ST-128, xem JOURNAL §3):
//! `{"lock":1,"packages":[{"name","version","entry","sha256","files":[{"path","sha256"}]}]}`.
//! Định dạng **mới**: thêm `"lock":2`, `"roots":{tên:ràng buộc}`, `"version_req"` trong từng gói.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-lock-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/pkg/registry")
}

fn vis(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("chạy `vis`");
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

/// Sao registry mẫu ra thư mục tạm (để thêm phiên bản mới trong ca "update nâng cấp").
fn sao_registry(dst: &Path) {
    fn di(src: &Path, dst: &Path) {
        std::fs::create_dir_all(dst).expect("mkdir");
        for e in std::fs::read_dir(src).expect("read_dir") {
            let e = e.expect("entry");
            let p = e.path();
            let q = dst.join(e.file_name());
            if p.is_dir() {
                di(&p, &q);
            } else {
                std::fs::copy(&p, &q).expect("copy");
            }
        }
    }
    di(&fixture(), dst);
}

/// Thêm một phiên bản gói vào registry tạm (manifest băm đúng nội dung).
fn them_ban(reg: &Path, ten: &str, ver: &str, than: &str) {
    let dir = reg.join(ten).join(ver);
    std::fs::create_dir_all(dir.join("src")).expect("mkdir");
    let noi_dung = format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n\n{than}");
    std::fs::write(dir.join("src/main.vis"), &noi_dung).expect("ghi nguồn");
    let h = vis_bytecode::source_hash(&noi_dung);
    let sha: String = h.iter().map(|b| format!("{b:02x}")).collect();
    let m = format!(
        "{{\"deps\":{{}},\"entry\":\"src/main.vis\",\"files\":[{{\"path\":\"src/main.vis\",\"sha256\":\"{sha}\"}}],\"name\":\"{ten}\",\"version\":\"{ver}\"}}"
    );
    std::fs::write(dir.join("manifest.json"), m).expect("ghi manifest");
}

/// Đổi lock định dạng 2 thành định dạng **1** (bỏ `roots` + `version_req`, `lock` = 1) — đúng định
/// dạng cũ đã **đo** ở ST-128.
fn ve_dinh_dang_cu(lock: &str) -> String {
    let mut s = lock.to_string();
    assert!(s.contains("\"lock\":3"), "lock phải là định dạng 3: {s}");
    s = s.replace("\"lock\":3", "\"lock\":1");
    s = s.replace("\"roots\":{},", "");
    // bỏ mọi `"version_req":"…",`
    while let Some(i) = s.find("\"version_req\":\"") {
        let j = s[i..].find("\",\"").map(|k| i + k + 1).expect("kết thúc");
        s.replace_range(i..j + 1, "");
        // dọn dấu phẩy thừa nếu có (không xảy ra vì `version_req` luôn ở giữa)
    }
    s
}

/// Ca 1 — `install` khi lock định dạng 2 **còn thoả** ⇒ **không** đổi byte.
#[test]
fn install_giu_nguyen_lock_khi_con_thoa() {
    let d = tmp_dir("giu-nguyen");
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@^1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let truoc = doc(&d.join("vis.lock"));
    assert!(truoc.contains("\"lock\":3"), "lock mới phải là 3: {truoc}");
    assert!(truoc.contains("\"version_req\":\"^1.0.0\""), "{truoc}");
    assert!(
        truoc.contains("\"roots\":{\"http\":\"^1.0.0\"}"),
        "roots phải có ràng buộc gốc: {truoc}"
    );
    let (c2, _o2, e2) = vis(&d, &["pkg", "install"]);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert_eq!(
        doc(&d.join("vis.lock")),
        truoc,
        "install không được đổi byte"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 2 — lock **định dạng cũ** ⇒ `install` đọc được, **ghi lại định dạng mới**; ghi lại lần nữa
/// (install lần 2) cho **cùng byte**.
#[test]
fn lock_cu_migrate_va_ghi_hai_lan_cung_byte() {
    let d = tmp_dir("migrate");
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let cu = ve_dinh_dang_cu(&doc(&d.join("vis.lock")));
    assert!(
        cu.contains("\"lock\":1") && !cu.contains("version_req"),
        "{cu}"
    );
    ghi(&d.join("vis.lock"), &cu);
    // **`ADR-013` #115**: lock v1 **bị từ chối** (không tự migrate ngầm) và chỉ đường `pkg migrate`.
    let (c0, _o0, e0) = vis(&d, &["pkg", "install"]);
    assert_eq!(c0, 2, "lock v1 phải bị từ chối: {e0}");
    assert!(e0.contains("định dạng v1 không còn được dùng"), "{e0}");
    assert!(e0.contains("pkg migrate"), "phải chỉ đường: {e0}");
    // `pkg migrate` nâng lên v3; chạy hai lần cùng byte (idempotent).
    let (cm, _om, em) = vis(&d, &["pkg", "migrate"]);
    assert_eq!(cm, 0, "stderr: {em}");
    let moi = doc(&d.join("vis.lock"));
    assert!(moi.contains("\"lock\":3"), "phải migrate lên 3: {moi}");
    let (cm2, _om2, em2) = vis(&d, &["pkg", "migrate"]);
    assert_eq!(cm2, 0, "stderr: {em2}");
    assert_eq!(doc(&d.join("vis.lock")), moi, "ghi lại hai lần cùng byte");
    let (c1, _o1, e1) = vis(&d, &["pkg", "install"]);
    assert_eq!(c1, 0, "sau migrate, install phải chạy: {e1}");
    let (c2, _o2, e2) = vis(&d, &["pkg", "install"]);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert_eq!(doc(&d.join("vis.lock")), moi, "install không đổi byte");
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 3 — lock định dạng mới nhưng **không còn thoả** ⇒ exit 2, chỉ đường `vis pkg update`.
#[test]
fn install_lock_khong_con_thoa_chi_duong_update() {
    let d = tmp_dir("khong-thoa");
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let lock = doc(&d.join("vis.lock"))
        .replace("\"version_req\":\"=1.0.0\"", "\"version_req\":\"^2.0.0\"");
    ghi(&d.join("vis.lock"), &lock);
    let (c2, _o2, e2) = vis(&d, &["pkg", "install"]);
    assert_eq!(c2, 2, "stderr: {e2}");
    assert!(e2.contains("không còn thoả"), "{e2}");
    assert!(e2.contains("pkg update"), "phải chỉ đường: {e2}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 4 — `update` **giải lại** theo `roots`: thêm phiên bản mới trong khoảng ⇒ nâng cấp,
/// `version_req` giữ nguyên ràng buộc gốc.
#[test]
fn update_nang_trong_khoang() {
    let d = tmp_dir("nang-cap");
    let reg = d.join("reg");
    sao_registry(&reg);
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@^1.0.0",
            "--registry",
            reg.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    assert!(
        doc(&d.join("vis.lock")).contains("\"version\":\"1.10.0\""),
        "ban đầu 1.10.0"
    );
    // Bản mới xuất hiện **sau** khi add ⇒ chỉ `update` mới thấy.
    them_ban(
        &reg,
        "http",
        "1.11.0",
        "pub fn http_version() -> int:\n    111\n",
    );
    let (c2, o2, e2) = vis(&d, &["pkg", "update", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c2, 0, "stdout: {o2} stderr: {e2}");
    assert!(o2.contains("đã cập nhật http 1.11.0"), "stdout: {o2}");
    let lock = doc(&d.join("vis.lock"));
    assert!(lock.contains("\"version\":\"1.11.0\""), "phải nâng: {lock}");
    assert!(
        lock.contains("\"version_req\":\"^1.0.0\""),
        "giữ ràng buộc gốc: {lock}"
    );
    assert!(
        d.join(".vis/pkg/http/1.11.0/src/main.vis").is_file(),
        "cây cài phải có bản mới"
    );
    // Update lần nữa: không còn gì đổi ⇒ **cùng byte**.
    let (c3, _o3, e3) = vis(&d, &["pkg", "update", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c3, 0, "stderr: {e3}");
    assert_eq!(
        doc(&d.join("vis.lock")),
        lock,
        "update lần 2 không đổi byte"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 5 — `list --json` có `version_req` (đúng ràng buộc **hiệu lực** của từng gói).
#[test]
fn list_json_co_version_req() {
    let d = tmp_dir("list-req");
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@^1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let (c2, o, e2) = vis(&d, &["pkg", "list", "--json"]);
    assert_eq!(c2, 0, "stderr: {e2}");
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
    let mut thay = 0;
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
        let req = lay("version_req").unwrap_or_else(|| panic!("thiếu `version_req`: {m:?}"));
        assert!(!req.is_empty());
        let ten = lay("name").unwrap();
        let muon = if ten == "http" { "^1.0.0" } else { "^0.1.0" };
        assert_eq!(req, muon, "ràng buộc hiệu lực của `{ten}`");
        thay += 1;
    }
    assert_eq!(thay, 2, "http + util");
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 6 — `add` nhiều gói ⇒ `roots` giữ **cả hai**, `version_req` của dep là ràng buộc **của cha**.
#[test]
fn add_ghi_roots_va_rang_buoc_dep() {
    let d = tmp_dir("roots");
    let reg = d.join("reg");
    sao_registry(&reg);
    for spec in ["http@^1.0.0", "util@^0.1.0"] {
        let (c, _o, e) = vis(
            &d,
            &["pkg", "add", spec, "--registry", reg.to_str().unwrap()],
        );
        assert_eq!(c, 0, "{spec}: {e}");
    }
    let lock = doc(&d.join("vis.lock"));
    assert!(
        lock.contains("\"roots\":{\"http\":\"^1.0.0\",\"util\":\"^0.1.0\"}"),
        "roots phải có cả hai, sắp theo tên: {lock}"
    );
    // `util` vừa là root (`^0.1.0`) vừa là dep của `http` (`^0.1.0`) ⇒ cùng một ràng buộc,
    // gộp **một** lần (`ADR-013` #115: mọi ràng buộc đủ 3 thành phần).
    assert!(
        lock.contains("\"name\":\"util\",\"version\":\"0.1.0\",\"version_req\":\"^0.1.0\""),
        "version_req của util: {lock}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 7 — `remove` bỏ cả `roots`; lock vẫn hợp lệ và `install` chạy lại được.
#[test]
fn remove_bo_ca_roots() {
    let d = tmp_dir("remove-roots");
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@^1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let (c2, _o2, e2) = vis(&d, &["pkg", "remove", "http"]);
    assert_eq!(c2, 0, "stderr: {e2}");
    let lock = doc(&d.join("vis.lock"));
    assert!(!lock.contains("\"http\""), "phải bỏ cả roots: {lock}");
    assert!(lock.contains("\"roots\":{}"), "{lock}");
    let (c3, _o3, e3) = vis(&d, &["pkg", "install"]);
    assert_eq!(c3, 0, "install sau remove: {e3}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca 8 — lock cũ (định dạng 1) + `update` ⇒ ghi định dạng 2 **một lần**, lần sau cùng byte.
#[test]
fn update_lock_cu_ghi_dinh_dang_moi_mot_lan() {
    let d = tmp_dir("update-cu");
    let reg = d.join("reg");
    sao_registry(&reg);
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@1.0.0",
            "--registry",
            reg.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    ghi(
        &d.join("vis.lock"),
        &ve_dinh_dang_cu(&doc(&d.join("vis.lock"))),
    );
    // **`ADR-013` #115**: lock v1 bị từ chối; `pkg migrate` nâng lên v3 trước khi `update`.
    let (c0, _o0, e0) = vis(&d, &["pkg", "update", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c0, 2, "lock v1 phải bị từ chối: {e0}");
    assert!(e0.contains("pkg migrate"), "{e0}");
    let (cm, _om, em) = vis(&d, &["pkg", "migrate"]);
    assert_eq!(cm, 0, "stderr: {em}");
    let (c1, _o1, e1) = vis(&d, &["pkg", "update", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c1, 0, "stderr: {e1}");
    let moi = doc(&d.join("vis.lock"));
    assert!(moi.contains("\"lock\":3"), "{moi}");
    assert!(
        moi.contains("\"roots\":{\"http\":\"=1.0.0\""),
        "roots từ lock cũ: {moi}"
    );
    let (c2, _o2, e2) = vis(&d, &["pkg", "update", "--registry", reg.to_str().unwrap()]);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert_eq!(doc(&d.join("vis.lock")), moi, "update lần 2 cùng byte");
    let _ = std::fs::remove_dir_all(&d);
}

// ---- ADR-003-B / `#119` (VD-449 W3): `deps` là trường tuỳ chọn của **từng gói** trong `packages[]`
// (ẩn khi rỗng ⇒ byte-identical với lock `1.0.0`; `LOCK_PHIEN_BAN` vẫn `2`). ----

/// `deps` của gói: đọc được (chuẩn hoá req), `install` giữ nguyên byte.
#[test]
fn deps_cua_goi_duoc_doc_va_giu_nguyen_qua_install() {
    let d = tmp_dir("deps-goi-giu");
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@^1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let truoc = doc(&d.join("vis.lock"));
    // Chèn `deps` vào object của gói `http` (ghi đè deps hiện có).
    let co_deps = truoc.replacen(
        r#""deps":{"util":"^0.1.0"}"#,
        r#""deps":{"alpha":"=1.2.0","util":"^0.1.0"}"#,
        1,
    );
    assert_ne!(co_deps, truoc, "phải ghi đè được deps");
    ghi(&d.join("vis.lock"), &co_deps);

    let (c2, o2, e2) = vis(&d, &["pkg", "list", "--json"]);
    assert_eq!(c2, 0, "list với deps: {e2}");
    assert!(o2.contains("http"), "{o2}");

    let (c3, _o3, e3) = vis(&d, &["pkg", "install"]);
    assert_eq!(c3, 0, "install với deps: {e3}");
    assert_eq!(
        doc(&d.join("vis.lock")),
        co_deps,
        "install (lock còn thoả) phải giữ nguyên byte, kể cả deps của gói"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Lock **không có** `deps` (đúng byte của `1.0.0`) vẫn đọc được; update thành công.
#[test]
fn lock_1_0_khong_co_deps_van_doc_va_update() {
    let d = tmp_dir("deps-goi-khong-co");
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@^1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    // Xoá khoá deps của http để mô phỏng lock 1.0.0 (kèm dấu phẩy trước).
    let khuong_dang_1 = doc(&d.join("vis.lock")).replace(r#","deps":{"util":"^0.1.0"}"#, "");
    assert!(!khuong_dang_1.contains("\"deps\""), "{khuong_dang_1}");
    ghi(&d.join("vis.lock"), &khuong_dang_1);

    let (c2, o2, e2) = vis(&d, &["pkg", "list", "--json"]);
    assert_eq!(c2, 0, "đọc lock 1.0.0: {e2}");
    assert!(o2.contains("http"), "{o2}");

    let (c3, _o3, e3) = vis(
        &d,
        &["pkg", "update", "--registry", fixture().to_str().unwrap()],
    );
    assert_eq!(c3, 0, "update lock 1.0.0: {e3}");
    let moi = doc(&d.join("vis.lock"));
    assert!(moi.contains("\"lock\":3"), "{moi}");
    assert!(moi.contains("\"roots\":{\"http\":\"^1.0.0\"}"), "{moi}");
    let _ = std::fs::remove_dir_all(&d);
}

/// `deps` sai kiểu / req hỏng ⇒ lỗi rõ, không cấp mã `VS*` mới.
#[test]
fn deps_cua_goi_sai_kieu_va_req_hong_bi_tu_choi() {
    let d = tmp_dir("deps-goi-loi");
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "http@^1.0.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let truoc = doc(&d.join("vis.lock"));

    // sai kiểu: deps là mảng
    let co_sai_kieu = truoc.replace(r#""deps":{"util":"^0.1.0"}"#, r#""deps":[]"#);
    ghi(&d.join("vis.lock"), &co_sai_kieu);
    let (c1, _o1, e1) = vis(&d, &["pkg", "list", "--json"]);
    assert_ne!(c1, 0, "deps phải là object");
    assert!(e1.contains("`deps` phải là object"), "{e1}");

    // req hỏng
    let co_req_hong = truoc.replace(r#""deps":{"util":"^0.1.0"}"#, r#""deps":{"x":"???"}"#);
    ghi(&d.join("vis.lock"), &co_req_hong);
    let (c2, _o2, e2) = vis(&d, &["pkg", "list", "--json"]);
    assert_ne!(c2, 0, "req trong deps hỏng phải bị từ chối");
    assert!(e2.contains("`deps.x`"), "{e2}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Gói **không có** `deps` (util) không ghi khoá `deps` (ẩn khi rỗng ⇒ byte-identical v1.0).
#[test]
fn goi_khong_co_deps_khong_ghi_khoa_deps() {
    let d = tmp_dir("deps-goi-rong");
    let (c, _o, e) = vis(
        &d,
        &[
            "pkg",
            "add",
            "util@^0.1.0",
            "--registry",
            fixture().to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stderr: {e}");
    let lock = doc(&d.join("vis.lock"));
    assert!(
        !lock.contains("\"deps\""),
        "gói 0 deps không được ghi khoá deps: {lock}"
    );
    let _ = std::fs::remove_dir_all(&d);
}
