// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.5)** — các lệnh `vis pkg` trên `vis.toml` + `vis.lock` v4 +
//! Global Store (`$VIS_HOME/store/pkg`), và chuyển tiếp mỏng cho lệnh cấp 1 `vis add/remove/
//! sync/update`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vis_core::host::NetHost;
use vis_loader::home;
use vis_loader::lock_meta::{doc_lock, ghi_lock, GoiKhoa, Khoa, LOCK_PHIEN_BAN};

use super::resolver::{KhoNguon, NguonChiDinh};
use super::semver::Version;
use super::vis_toml::{doc_vis_toml, tim_goc_workspace};
use super::{gc, gop_trust_keys, nguon, store, url_pkg};

/// Chạy `vis pkg …`; lỗi ⇒ `vis pkg: …` + exit 2.
pub fn run(args: &[String], net: &mut dyn NetHost) -> ExitCode {
    match chay(args, net) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("vis pkg: {e}");
            ExitCode::from(2)
        }
    }
}

/// Chạy lệnh cấp 1 (`vis add/remove/sync/update`) — cùng thân với `vis pkg`.
pub fn run_cap1(lenh: &str, args: &[String], net: &mut dyn NetHost) -> ExitCode {
    match chay_cap1(lenh, args, net) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("vis {lenh}: {e}");
            ExitCode::from(2)
        }
    }
}

pub fn chay_cap1(lenh: &str, args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    match lenh {
        "add" => super::lenh_them::lenh_add(args, net),
        "remove" => super::lenh_them::lenh_remove(args, net),
        "sync" => lenh_sync(args, net),
        "update" => super::lenh_them::lenh_update(args, net),
        _ => Err(format!("lệnh lạ `{lenh}`")),
    }
}

pub(crate) fn dung() -> &'static str {
    "dùng: vis add <spec> [--dev] [--path <dir>] [--url <url>] [--as <alias>] [--registry <dir|url>] [--registry-key <tệp>] [--require-sig|--allow-unsigned-local] [--dry-run] | \
     vis remove <tên> [--registry <dir|url>] [--registry-key <tệp>] [--require-sig|--allow-unsigned-local] [--dry-run] | \
     vis sync [--locked|--frozen|--offline] [--verify-store|--dry-run] [--registry <dir|url>] [--registry-key <tệp>] [--require-sig|--allow-unsigned-local] | \
     vis update [<tên>] [--dry-run] [--registry <dir|url>] [--registry-key <tệp>] [--require-sig|--allow-unsigned-local] | \
     vis pkg lock [--dry-run] [--registry <dir|url>] | \
     vis pkg list|tree [--json] | vis pkg verify [--require-sig|--allow-unsigned-local] [--registry-key <tệp>] | vis pkg outdated [--json] | \
     vis pkg gc [--dry-run] [--root <dir>] | vis pkg pack [-o|--out <tệp>] [--dry-run] [--sign-key <tệp>] | \
     vis pkg publish --registry <dir|url> [--sign-key <tệp>]|vendor [-o|--out <tệp>] | pkg keygen [-o|--out <tệp>] [tuỳ chọn]"
}

pub(crate) fn chay(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let Some(lenh) = args.first() else {
        return Err(dung().to_string());
    };
    match lenh.as_str() {
        "add" | "remove" | "sync" | "update" | "install" => {
            let goi_y = if lenh == "install" { "sync" } else { lenh };
            Err(format!(
                "{}: `vis pkg {lenh}` đã gỡ ở 0.8 — dùng `vis {goi_y}` (lệnh cấp 1)",
                vis_diag::code(706)
            ))
        }
        "lock" => lenh_lock(&args[1..], net),
        "list" | "tree" | "verify" | "outdated" | "pack" | "publish" | "vendor" | "keygen" => {
            super::lenh_kho::chay(lenh, &args[1..], net)
        }
        "gc" => gc::lenh(&args[1..]),
        "migrate" => Err(format!(
            "{}: đã gỡ `vis pkg migrate` — hãy tạo lại `vis.lock` v4 bằng `vis sync`",
            vis_diag::code(706)
        )),
        khac => Err(format!("lệnh lạ `{khac}` — {}", dung())),
    }
}

// ----- tuỳ chọn CLI -----

#[derive(Default)]
#[allow(dead_code)]
pub(super) struct TuyChon {
    pub(super) pos: Vec<String>,
    pub(super) registry: Option<String>,
    pub(super) keys: Vec<String>,
    pub(super) require_sig: bool,
    pub(super) allow_unsigned: bool,
    pub(super) offline: bool,
    pub(super) locked: bool,
    pub(super) frozen: bool,
    pub(super) dev: bool,
    pub(super) path: Option<String>,
    pub(super) url: Option<String>,
    pub(super) alias: Option<String>,
    pub(super) json: bool,
    pub(super) dry_run: bool,
    pub(super) verify_store: bool,
    pub(super) out: Option<String>,
    pub(super) sign_key: Option<String>,
}

pub(super) fn phan_tich(args: &[String], la: &str) -> Result<TuyChon, String> {
    let co_gia_tri = |f: &str| -> bool {
        matches!(
            f,
            "--registry"
                | "--registry-key"
                | "--path"
                | "--url"
                | "--as"
                | "--root"
                | "-o"
                | "--out"
                | "--sign-key"
        )
    };
    let hop_le = |f: &str| -> bool {
        matches!(
            f,
            "--dev"
                | "--require-sig"
                | "--allow-unsigned-local"
                | "--offline"
                | "--locked"
                | "--frozen"
                | "--json"
                | "--dry-run"
                | "--verify-store"
                | "--registry"
                | "--registry-key"
                | "--path"
                | "--url"
                | "--as"
                | "--root"
                | "-o"
                | "--out"
                | "--sign-key"
        )
    };
    let mut tc = TuyChon::default();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a.starts_with('-') {
            if !hop_le(a) {
                return Err(format!("`{la}`: cờ lạ `{a}`"));
            }
            if co_gia_tri(a) {
                i += 1;
                let Some(v) = args.get(i) else {
                    return Err(format!("`{la}`: thiếu giá trị sau `{a}`"));
                };
                match a {
                    "--registry" => tc.registry = Some(v.clone()),
                    "--registry-key" => tc.keys.push(v.clone()),
                    "--path" => tc.path = Some(v.clone()),
                    "--url" => tc.url = Some(v.clone()),
                    "--as" => tc.alias = Some(v.clone()),
                    "--root" => {}
                    "-o" | "--out" => tc.out = Some(v.clone()),
                    "--sign-key" => tc.sign_key = Some(v.clone()),
                    _ => unreachable!(),
                }
            } else {
                match a {
                    "--dev" => tc.dev = true,
                    "--require-sig" => tc.require_sig = true,
                    "--allow-unsigned-local" => tc.allow_unsigned = true,
                    "--offline" => tc.offline = true,
                    "--locked" => tc.locked = true,
                    "--frozen" => tc.frozen = true,
                    "--json" => tc.json = true,
                    "--dry-run" => tc.dry_run = true,
                    "--verify-store" => tc.verify_store = true,
                    _ => unreachable!(),
                }
            }
        } else {
            tc.pos.push(a.to_string());
        }
        i += 1;
    }
    Ok(tc)
}

pub(super) fn cwd() -> Result<PathBuf, String> {
    std::env::current_dir().map_err(|e| format!("không lấy được thư mục hiện tại: {e}"))
}

/// **ST-889** — gốc workspace (hoặc thư mục hiện tại nếu dự án đơn) cho lệnh toàn dự án.
pub(super) fn goc_du_an() -> Result<PathBuf, String> {
    let c = cwd()?;
    Ok(tim_goc_workspace(&c)?.unwrap_or(c))
}

/// **ST-889** — `add`/`remove` chỉ sửa manifest gốc; đang ở thư mục thành viên ⇒ báo lỗi rõ.
pub(super) fn chan_o_thanh_vien(cwd: &Path, lenh: &str) -> Result<(), String> {
    let Some((p, _)) = doc_vis_toml(cwd)? else {
        return Ok(());
    };
    let gan = p
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| cwd.to_path_buf());
    if let Some(ws) = tim_goc_workspace(cwd)? {
        let cgan = std::fs::canonicalize(&gan).unwrap_or_else(|_| gan.clone());
        let cws = std::fs::canonicalize(&ws).unwrap_or_else(|_| ws.clone());
        if cgan != cws {
            return Err(format!(
                "`{lenh}` phải chạy từ gốc workspace `{}` (đang ở thành viên `{}`) — về gốc workspace, hoặc dùng `vis run -p <member>`",
                ws.display(),
                gan.display()
            ));
        }
    }
    Ok(())
}

fn kiem_deep_tat_ca(cwd: &Path, khoa: &Khoa) -> Result<(), String> {
    for g in &khoa.goi {
        kiem_goi_trong_kho(cwd, g, true)?;
    }
    Ok(())
}

pub(super) fn default_registry(cwd: &Path, tc: &TuyChon) -> Result<String, String> {
    let raw = tc
        .registry
        .clone()
        .or_else(|| std::env::var("VIS_REGISTRY").ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| nguon::REGISTRY_MAC_DINH.to_string());
    nguon::chuan_hoa_registry(&raw, cwd)
}

pub(super) fn ghi_lock_cua(cwd: &Path, khoa: &Khoa) -> Result<(), String> {
    // Caller `cai_va_ghi_lock` đã giữ khoá store ⇒ dùng biến thể dưới khoá.
    store::ghi_nhan_goc_du_an_duoi_khoa(cwd);
    ghi_lock(&cwd.join("vis.lock"), khoa)
}

fn lenh_lock(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "pkg lock")?;
    if !tc.pos.is_empty() {
        return Err(format!("`lock` không nhận đối số — {}", dung()));
    }
    let cwd = goc_du_an()?;
    if !cwd.join("vis.toml").is_file() {
        return Err("chưa có `vis.toml` — chạy `vis init` hoặc tạo `vis.toml`".to_string());
    }
    let (_da, kq) = nguon::giai_moi(&cwd, &tc, net)?;
    if tc.dry_run {
        println!(
            "(dry-run) sẽ ghi vis.lock (định dạng {LOCK_PHIEN_BAN}, {} gói) — không ghi tệp/store",
            kq.khoa.goi.len()
        );
        return Ok(());
    }
    store::cai_va_ghi_lock(&cwd, &kq, |c| ghi_lock_cua(c, &kq.khoa))?;
    println!(
        "đã ghi vis.lock (định dạng {LOCK_PHIEN_BAN}, {} gói)",
        kq.khoa.goi.len()
    );
    Ok(())
}

/// Kiểm tra gói path còn tồn tại; gói không phải path phải nằm trong Global Store/vendor.
pub(super) fn kiem_goi_trong_kho(cwd: &Path, g: &GoiKhoa, kiem_sau: bool) -> Result<usize, String> {
    if let Some(p) = g.source.strip_prefix("path+") {
        let dir = {
            let d = Path::new(p);
            if d.is_absolute() {
                d.to_path_buf()
            } else {
                cwd.join(d)
            }
        };
        if !dir.is_dir() {
            return Err(format!(
                "phụ thuộc `path` `{}` của `{}@{}` không tồn tại",
                dir.display(),
                g.name,
                g.version
            ));
        }
        if !dir.join(&g.entry).is_file() {
            return Err(format!(
                "gói `{}@{}`: entry `{}` không có trong `{}`",
                g.name,
                g.version,
                g.entry,
                dir.display()
            ));
        }
        // **ST-1263**: entry trong lock phải khớp `vis.toml` của path dep (như store/vendor).
        store::GoiNoiDung::kiem_entry(&dir, &g.entry)?;
        return Ok(store::liet_ke_tat(&dir)?.len());
    }
    let tree = g.tree_sha256.as_deref().ok_or_else(|| {
        format!(
            "{}: `{}@{}` thiếu `tree_sha256` trong vis.lock",
            vis_diag::code(706),
            g.name,
            g.version
        )
    })?;
    let vendor = cwd.join("vendor").join(format!("{}@{}", g.name, g.version));
    let dir = if vendor.is_dir() {
        vendor
    } else {
        home::duong_kho(&g.name, &g.version, tree)
    };
    if !dir.is_dir() {
        return Err(format!(
            "thiếu gói `{}@{}` trong Global Store hay `vendor/` — chạy `vis sync`",
            g.name, g.version
        ));
    }
    store::GoiNoiDung::kiem_entry(&dir, &g.entry)?;
    if kiem_sau {
        store::kiem_thu_muc(&dir, tree, &g.name, &g.version)
    } else {
        Ok(store::liet_ke_tat(&dir)?.len())
    }
}

fn cai_tu_khoa(
    cwd: &Path,
    da: &nguon::DuAn,
    khoa: &Khoa,
    cho_mang: bool,
    tc: &TuyChon,
    net: &mut dyn NetHost,
) -> Result<(), String> {
    let _ = store::ghi_nhan_goc_du_an(cwd);
    let keys = gop_trust_keys(&da.root, &tc.keys)?;
    for g in &khoa.goi {
        if g.source.starts_with("path+") {
            kiem_goi_trong_kho(cwd, g, false)?;
            continue;
        }
        let tree = g.tree_sha256.as_deref().ok_or_else(|| {
            format!(
                "{}: `{}@{}` thiếu `tree_sha256`",
                vis_diag::code(706),
                g.name,
                g.version
            )
        })?;
        // **ST-922 (A2)** — nguồn url+: kiểm chữ ký theo U1′ trước mọi đường đi (kho có sẵn /
        // vendor / tải mới), kể cả khi `sig` vắng. Tải mới kiểm lại ở `tai_noi_dung_url`.
        if let Some(url) = g.source.strip_prefix("url+") {
            super::kiem_chu_ky_url(
                &g.name,
                &g.version,
                (g.archive_sha256.as_deref(), Some(tree)),
                g.sig.as_deref(),
                &keys,
                tc.require_sig,
                tc.allow_unsigned,
                url,
            )?;
        }
        // **ST-939 (F1)** — nguồn registry+: kiểm chữ ký ngay đây trước mọi đường
        // kho-có-sẵn/vendor, đối xứng khối url+ phía trên (trước đây chỉ kiểm ở nhánh
        // tải mới nên gói đã có trong kho/vendor bỏ qua hoàn toàn). Nhánh tải mới kiểm
        // lại lần nữa — xác minh thuần nên kiểm trùng vô hại.
        if let Some(base) = g.source.strip_prefix("registry+") {
            let base_n = nguon::chuan_hoa_registry(base, cwd)?;
            let https = base_n.starts_with("https://");
            let duoc_mien = tc.allow_unsigned && (!https || super::sparse::la_loopback(&base_n));
            super::kiem_chu_ky_goi(
                &g.name,
                &g.version,
                (g.archive_sha256.as_deref(), Some(tree)),
                g.sig.as_deref(),
                &keys,
                https || tc.require_sig,
                duoc_mien,
            )?;
        }
        let dest = home::duong_kho(&g.name, &g.version, tree);
        match std::fs::symlink_metadata(&dest) {
            Ok(md) if md.file_type().is_symlink() => {
                return Err(format!(
                    "`{}` là symlink trong Global Store — từ chối dùng",
                    dest.display()
                ));
            }
            Ok(md) if md.file_type().is_dir() => {
                match store::kiem_thu_muc(&dest, tree, &g.name, &g.version) {
                    Ok(_) => {
                        store::GoiNoiDung::kiem_entry(&dest, &g.entry)?;
                        store::chan_dir(&dest);
                        continue;
                    }
                    Err(e) if store::marker_khop(&dest, tree) => {
                        // Marker khớp nhưng nội dung lệch ⇒ gói bị sửa: giữ nguyên lỗi VS0707.
                        return Err(e);
                    }
                    Err(_) => {
                        // **ST-883/ST-1178**: tự lành dưới khoá store; kiểm lại dưới khoá để
                        // không xoá gói hợp lệ vừa được tiến trình khác cài (TOCTOU).
                        let _khoa = super::store_lock::khoa_kho()?;
                        let hop_le = std::fs::symlink_metadata(&dest)
                            .map(|md| md.file_type().is_dir() && !md.file_type().is_symlink())
                            .unwrap_or(false)
                            && store::kiem_thu_muc(&dest, tree, &g.name, &g.version).is_ok();
                        if hop_le {
                            store::GoiNoiDung::kiem_entry(&dest, &g.entry)?;
                            store::chan_dir(&dest);
                            continue;
                        }
                        store::xoa_cay(&dest).map_err(|e| {
                            format!(
                                "không dọn được đích hỏng `{}` để tự lành: {e}",
                                dest.display()
                            )
                        })?;
                    }
                }
            }
            Ok(_) => {
                return Err(format!(
                    "`{}` đã tồn tại nhưng không phải thư mục gói",
                    dest.display()
                ));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!("không đọc được metadata `{}`: {e}", dest.display()));
            }
        }
        // thử vendor/ cục bộ trước khi tải mạng
        let vendor = cwd.join("vendor").join(format!("{}@{}", g.name, g.version));
        if vendor.is_dir() {
            store::kiem_thu_muc(&vendor, tree, &g.name, &g.version)?;
            let nd = store::GoiNoiDung::tu_thu_muc_da_cai(&vendor, &g.name, &g.version, &g.entry)?;
            if nd.tree_sha256 != tree {
                return Err(format!(
                    "{}: `{}@{}` tree_sha256 lệch vis.lock (`{}` vs `{tree}`)",
                    vis_diag::code(707),
                    g.name,
                    g.version,
                    nd.tree_sha256
                ));
            }
            store::ghi_kho_atomic(&nd)?;
            continue;
        }
        if !cho_mang {
            return Err(format!(
                "thiếu gói `{}@{}` trong Global Store — chế độ --offline/--frozen chặn tải; chạy `vis sync` khi có mạng",
                g.name, g.version
            ));
        }
        if let Some(base) = g.source.strip_prefix("registry+") {
            let base_n = nguon::chuan_hoa_registry(base, cwd)?;
            let https = base_n.starts_with("https://");
            let duoc_mien = tc.allow_unsigned && (!https || super::sparse::la_loopback(&base_n));
            super::kiem_chu_ky_goi(
                &g.name,
                &g.version,
                (g.archive_sha256.as_deref(), Some(tree)),
                g.sig.as_deref(),
                &keys,
                https || tc.require_sig,
                duoc_mien,
            )?;
            let mut cat = nguon::Catalog::moi(cwd.to_path_buf(), base_n.clone(), net);
            cat.trust_keys = keys.clone();
            cat.require_sig = tc.require_sig;
            cat.allow_unsigned_local = tc.allow_unsigned;
            let ds = cat.liet_ke(&g.name, &NguonChiDinh::Registry(base_n.clone()))?;
            let Some(m) = ds.iter().find(|m| m.version.to_string() == g.version) else {
                return Err(format!(
                    "không tìm thấy `{}@{}` trong registry `{base}` — chạy `vis sync` để giải lại",
                    g.name, g.version
                ));
            };
            let mut m2 = m.clone();
            if let Some(t) = &g.tree_sha256 {
                m2.tree_sha256 = Some(t.clone());
            }
            let nd = cat.doc_noi_dung(&m2)?;
            if nd.tree_sha256 != tree {
                return Err(format!(
                    "{}: `{}@{}` tree_sha256 lệch vis.lock (`{}` vs `{tree}`)",
                    vis_diag::code(707),
                    g.name,
                    g.version,
                    nd.tree_sha256
                ));
            }
            store::ghi_kho_atomic(&nd)?;
        } else if let Some(url) = g.source.strip_prefix("url+") {
            let mut cat = nguon::Catalog::moi(cwd.to_path_buf(), default_registry(cwd, tc)?, net);
            cat.trust_keys = keys.clone();
            cat.require_sig = tc.require_sig;
            cat.allow_unsigned_local = tc.allow_unsigned;
            let m = super::resolver::BanMeta {
                name: g.name.clone(),
                version: Version::parse(&g.version)
                    .map_err(|e| format!("version `{}`: {e}", g.version))?,
                entry: g.entry.clone(),
                deps: Default::default(),
                yanked: false,
                source: g.source.clone(),
                archive_sha256: g.archive_sha256.clone(),
                tree_sha256: g.tree_sha256.clone(),
                sig: g.sig.clone(),
                nguon: NguonChiDinh::Url {
                    url: url.to_string(),
                },
                vi_tri: None,
                archive: None,
            };
            let nd = url_pkg::tai_noi_dung_url(&mut cat, &m, url)?;
            if nd.tree_sha256 != tree {
                return Err(format!(
                    "{}: `{}@{}` tree_sha256 lệch vis.lock",
                    vis_diag::code(707),
                    g.name,
                    g.version
                ));
            }
            store::ghi_kho_atomic(&nd)?;
        } else {
            return Err(format!(
                "nguồn `{}` của `{}@{}` chưa hỗ trợ tải lại",
                g.source, g.name, g.version
            ));
        }
    }
    Ok(())
}

/// **ST-1149** — lock hiện hữu không phải tệp thường (FIFO/thư mục/symlink) hoặc quá lớn:
/// lỗi `doc_lock` phải fail-closed, không bị coi là "lock cũ" rồi ghi đè.
fn lock_khong_phai_tep_thuong(p: &Path) -> bool {
    match std::fs::symlink_metadata(p) {
        Ok(md) => !md.file_type().is_file() || md.len() > 16 * 1024 * 1024,
        Err(_) => true,
    }
}

fn lenh_sync(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "sync")?;
    if !tc.pos.is_empty() {
        return Err(format!("`sync` không nhận đối số — {}", dung()));
    }
    if tc.dry_run && tc.verify_store {
        return Err(
            "`sync` không nhận đồng thời `--dry-run` và `--verify-store` — chọn một".to_string(),
        );
    }
    let cwd = goc_du_an()?;
    if !cwd.join("vis.toml").is_file() {
        return Err("chưa có `vis.toml` — chạy `vis init`".to_string());
    }
    let da = nguon::doc_du_an(&cwd)?;
    let lock_path = cwd.join("vis.lock");
    let hien_tai = nguon::bam_manifest_du_an(&da);
    let chan_tai = tc.offline || tc.frozen;
    if tc.locked || tc.frozen {
        // **ST-1119**: lock hiện hữu nhưng không phải tệp thường phải báo đúng lỗi doc_lock,
        // không bị coi như "chưa có vis.lock".
        if lock_path.symlink_metadata().is_err() {
            return Err(format!(
                "{}: chế độ --locked/--frozen cần `vis.lock` — chạy `vis sync` trước",
                vis_diag::code(706)
            ));
        }
        let khoa = doc_lock(&lock_path, true)?;
        let Some(mh) = &khoa.manifest_hash else {
            return Err(format!(
                "{}: `vis.lock` thiếu `manifest_hash`",
                vis_diag::code(706)
            ));
        };
        if mh != &hien_tai {
            return Err(format!(
                "{}: `vis.toml` đã thay đổi so với `vis.lock` (--locked/--frozen chặn lệch) — chạy `vis sync`",
                vis_diag::code(706)
            ));
        }
        if tc.dry_run {
            println!(
                "(dry-run) sẽ đồng bộ {} gói (--locked) — không ghi store",
                khoa.goi.len()
            );
            return Ok(());
        }
        cai_tu_khoa(&cwd, &da, &khoa, !chan_tai, &tc, net)?;
        if tc.verify_store {
            kiem_deep_tat_ca(&cwd, &khoa)?;
        }
        println!("đã đồng bộ {} gói (--locked)", khoa.goi.len());
        return Ok(());
    }
    if lock_path.symlink_metadata().is_ok() {
        match doc_lock(&lock_path, true) {
            Ok(khoa) => {
                if khoa.manifest_hash.as_deref() == Some(hien_tai.as_str()) {
                    if tc.dry_run {
                        println!(
                            "(dry-run) sẽ đồng bộ {} gói — không ghi store",
                            khoa.goi.len()
                        );
                        return Ok(());
                    }
                    cai_tu_khoa(&cwd, &da, &khoa, !tc.offline, &tc, net)?;
                    if tc.verify_store {
                        kiem_deep_tat_ca(&cwd, &khoa)?;
                    }
                    println!("đã đồng bộ {} gói", khoa.goi.len());
                    return Ok(());
                }
                if tc.offline {
                    return Err(format!(
                        "{}: `vis.toml` đã thay đổi so với `vis.lock` — --offline không giải lại",
                        vis_diag::code(706)
                    ));
                }
            }
            Err(e) => {
                // Lock cũ/hỏng dạng tệp thường: `vis sync` (không --offline/--locked) khởi tạo
                // lại; nhưng FIFO/thư mục/symlink/quá lớn phải báo lỗi (ST-1149).
                if tc.offline || lock_khong_phai_tep_thuong(&lock_path) {
                    return Err(e);
                }
            }
        }
    } else if tc.offline {
        return Err(format!(
            "{}: --offline cần `vis.lock` — chạy `vis sync` khi có mạng trước",
            vis_diag::code(706)
        ));
    }
    let (_da, kq) = nguon::giai_moi(&cwd, &tc, net)?;
    if tc.dry_run {
        println!(
            "(dry-run) sẽ đồng bộ {} gói — không ghi vis.lock/store",
            kq.khoa.goi.len()
        );
        return Ok(());
    }
    store::cai_va_ghi_lock(&cwd, &kq, |c| ghi_lock_cua(c, &kq.khoa))?;
    if tc.verify_store {
        kiem_deep_tat_ca(&cwd, &kq.khoa)?;
    }
    println!("đã đồng bộ {} gói", kq.khoa.goi.len());
    Ok(())
}

/// **ST-880b (ADR-026 §2.5)** — auto-sync minh bạch cho `vis run`/`test`/`check`/`bench`:
/// đồng bộ `vis.toml` + `vis.lock` vào Global Store khi dự án có phụ thuộc; fail-closed với
/// `--offline`/`--locked`/`--frozen`. Dự án không phụ thuộc và chưa có lock thì bỏ qua.
pub fn dong_bo_tu_dong(
    cwd: &Path,
    offline: bool,
    locked: bool,
    frozen: bool,
    net: &mut dyn NetHost,
) -> Result<(), String> {
    let Some((toml_p, _)) = doc_vis_toml(cwd)? else {
        return Ok(());
    };
    let goc = match tim_goc_workspace(cwd)? {
        Some(ws) => ws,
        None => toml_p
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| cwd.to_path_buf()),
    };
    let da = nguon::doc_du_an(&goc)?;
    let co_dep = !da.root.dep_specs.is_empty()
        || !da.root.dev_dep_specs.is_empty()
        || da
            .thanh_vien
            .iter()
            .any(|tv| !tv.tom.dep_specs.is_empty() || !tv.tom.dev_dep_specs.is_empty());
    let lock_p = goc.join("vis.lock");
    if !co_dep && lock_p.symlink_metadata().is_err() {
        return Ok(());
    }
    let tc = TuyChon {
        offline,
        locked,
        frozen,
        ..Default::default()
    };
    let hien_tai = nguon::bam_manifest_du_an(&da);
    let chan_tai = offline || frozen;
    if locked || frozen {
        if lock_p.symlink_metadata().is_err() {
            return Err(format!(
                "{}: chế độ --locked/--frozen cần `vis.lock` — chạy `vis sync` trước",
                vis_diag::code(706)
            ));
        }
        let khoa = doc_lock(&lock_p, true)?;
        let Some(mh) = &khoa.manifest_hash else {
            return Err(format!(
                "{}: `vis.lock` thiếu `manifest_hash`",
                vis_diag::code(706)
            ));
        };
        if mh != &hien_tai {
            return Err(format!(
                "{}: `vis.toml` đã thay đổi so với `vis.lock` (--locked/--frozen chặn lệch) — chạy `vis sync`",
                vis_diag::code(706)
            ));
        }
        cai_tu_khoa(&goc, &da, &khoa, !chan_tai, &tc, net)?;
        return Ok(());
    }
    if lock_p.symlink_metadata().is_ok() {
        match doc_lock(&lock_p, true) {
            Ok(khoa) => {
                if khoa.manifest_hash.as_deref() == Some(hien_tai.as_str()) {
                    cai_tu_khoa(&goc, &da, &khoa, !offline, &tc, net)?;
                    return Ok(());
                }
                if offline {
                    return Err(format!(
                        "{}: `vis.toml` đã thay đổi so với `vis.lock` — --offline không giải lại",
                        vis_diag::code(706)
                    ));
                }
            }
            Err(e) => {
                if offline || lock_khong_phai_tep_thuong(&lock_p) {
                    return Err(e);
                }
            }
        }
    } else if offline {
        return Err(format!(
            "{}: --offline cần `vis.lock` — chạy `vis sync` khi có mạng trước",
            vis_diag::code(706)
        ));
    }
    let (_da, kq) = nguon::giai_moi(&goc, &tc, net)?;
    store::cai_va_ghi_lock(&goc, &kq, |c| ghi_lock_cua(c, &kq.khoa))?;
    eprintln!("vis: đã tự đồng bộ {} gói", kq.khoa.goi.len());
    Ok(())
}
