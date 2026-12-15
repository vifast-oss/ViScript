// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.5)** — các lệnh `vis pkg` trên `vis.toml` + `vis.lock` v4 +
//! Global Store (`$VIS_HOME/store/pkg`), và chuyển tiếp mỏng cho lệnh cấp 1 `vis add/remove/
//! sync/update`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vis_core::host::NetHost;
use vis_loader::home;
use vis_loader::lock_meta::{doc_lock, ghi_lock, GoiKhoa, Khoa, LOCK_PHIEN_BAN};

use super::resolver::{KhoNguon, NguonChiDinh, Resolver, YeuCauGoc};
use super::semver::{Version, VersionReq};
use super::sua_toml;
use super::vis_toml::{doc_vis_toml, la_ten_hop_le, parse_vis_toml, DepToml};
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
        "add" => lenh_add(args, net),
        "remove" => lenh_remove(args, net),
        "sync" | "install" => lenh_sync(args, net),
        "update" => lenh_update(args, net),
        _ => Err(format!("lệnh lạ `{lenh}`")),
    }
}

pub(crate) fn dung() -> &'static str {
    "dùng: vis add <spec> [--dev] [--path <dir>] [--url <url>] [--as <alias>] [--registry <dir|url>] | \
     vis remove <tên> | vis sync [--locked|--frozen|--offline] | vis update [<tên>] | \
     vis pkg lock|sync [--registry <dir|url>] | vis pkg list [--json] | vis pkg tree [--json] | \
     vis pkg list|tree|verify|outdated|gc | vis pkg pack|publish|vendor|keygen [tuỳ chọn]"
}

pub(crate) fn chay(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let Some(lenh) = args.first() else {
        return Err(dung().to_string());
    };
    match lenh.as_str() {
        "add" => lenh_add(&args[1..], net),
        "remove" => lenh_remove(&args[1..], net),
        "sync" | "install" => lenh_sync(&args[1..], net),
        "update" => lenh_update(&args[1..], net),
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
    pub(super) entry: Option<String>,
    pub(super) json: bool,
    pub(super) dry_run: bool,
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
                | "--entry"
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
                | "--entry"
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
                    "--entry" => tc.entry = Some(v.clone()),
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

pub(super) fn default_registry(cwd: &Path, tc: &TuyChon) -> Result<String, String> {
    let raw = tc
        .registry
        .clone()
        .or_else(|| std::env::var("VIS_REGISTRY").ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| nguon::REGISTRY_MAC_DINH.to_string());
    nguon::chuan_hoa_registry(&raw, cwd)
}

fn giai_moi(
    cwd: &Path,
    tc: &TuyChon,
    net: &mut dyn NetHost,
) -> Result<(nguon::DuAn, nguon::KetQuaGiai), String> {
    let da = nguon::doc_du_an(cwd)?;
    let default_reg = default_registry(cwd, tc)?;
    let keys = gop_trust_keys(&da.root, &tc.keys)?;
    let mut cat = nguon::Catalog::moi(cwd.to_path_buf(), default_reg.clone(), net);
    cat.trust_keys = keys;
    cat.require_sig = tc.require_sig;
    cat.allow_unsigned_local = tc.allow_unsigned;
    cat.offline = tc.offline;
    let reqs: Vec<YeuCauGoc> = nguon::yeu_cau_du_an(&da, &cat, &default_reg)?;
    let giai = {
        let mut r = Resolver::moi(&mut cat);
        r.giai(&reqs)
            .map_err(|e| format!("{}: {e}", vis_diag::code(704)))?
    };
    let kq = nguon::dung_khoa_va_noi_dung(&da, giai, &mut cat, Some("offline".to_string()))?;
    Ok((da, kq))
}

fn cai_noi_dung(kq: &nguon::KetQuaGiai) -> Result<(), String> {
    for g in &kq.khoa.goi {
        if g.source.starts_with("path+") {
            continue;
        }
        let Some(nd) = kq
            .noi_dung
            .iter()
            .find(|n| n.name == g.name && n.version == g.version)
        else {
            return Err(format!(
                "thiếu nội dung đã tải cho `{}@{}`",
                g.name, g.version
            ));
        };
        if let Some(t) = &g.tree_sha256 {
            if t != &nd.tree_sha256 {
                return Err(format!(
                    "{}: {}@{} tree_sha256 lệch khi lắp (`{}` vs `{t}`)",
                    vis_diag::code(707),
                    g.name,
                    g.version,
                    nd.tree_sha256
                ));
            }
        }
        store::ghi_kho_atomic(nd)?;
    }
    Ok(())
}

fn ghi_lock_cua(cwd: &Path, khoa: &Khoa) -> Result<(), String> {
    store::ghi_nhan_goc_du_an(cwd);
    ghi_lock(&cwd.join("vis.lock"), khoa)
}

fn lenh_lock(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "pkg lock")?;
    if !tc.pos.is_empty() {
        return Err(format!("`lock` không nhận đối số — {}", dung()));
    }
    let cwd = cwd()?;
    if !cwd.join("vis.toml").is_file() {
        return Err("chưa có `vis.toml` — chạy `vis init` hoặc tạo `vis.toml`".to_string());
    }
    let (_da, kq) = giai_moi(&cwd, &tc, net)?;
    cai_noi_dung(&kq)?;
    ghi_lock_cua(&cwd, &kq.khoa)?;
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
    store::ghi_nhan_goc_du_an(cwd);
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
                    Ok(_) => continue,
                    Err(e) if store::marker_khop(&dest, tree) => {
                        // Marker khớp nhưng nội dung lệch ⇒ gói bị sửa: giữ nguyên lỗi VS0707.
                        return Err(e);
                    }
                    Err(_) => {
                        // **ST-883**: đích dựng dở/thiếu marker ⇒ dọn để cài lại (tự lành).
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

fn lenh_sync(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "sync")?;
    if !tc.pos.is_empty() {
        return Err(format!("`sync` không nhận đối số — {}", dung()));
    }
    let cwd = cwd()?;
    if !cwd.join("vis.toml").is_file() {
        return Err("chưa có `vis.toml` — chạy `vis init`".to_string());
    }
    let da = nguon::doc_du_an(&cwd)?;
    let lock_path = cwd.join("vis.lock");
    let hien_tai = nguon::bam_manifest_du_an(&da);
    let chan_tai = tc.offline || tc.frozen;
    if tc.locked || tc.frozen {
        if !lock_path.is_file() {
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
        cai_tu_khoa(&cwd, &da, &khoa, !chan_tai, &tc, net)?;
        println!("đã đồng bộ {} gói (--locked)", khoa.goi.len());
        return Ok(());
    }
    if lock_path.is_file() {
        match doc_lock(&lock_path, true) {
            Ok(khoa) => {
                if khoa.manifest_hash.as_deref() == Some(hien_tai.as_str()) {
                    cai_tu_khoa(&cwd, &da, &khoa, !tc.offline, &tc, net)?;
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
                // Lock cũ/hỏng: `vis sync` (không --offline/--locked) là lệnh khởi tạo lại.
                if tc.offline {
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
    let (_da, kq) = giai_moi(&cwd, &tc, net)?;
    cai_noi_dung(&kq)?;
    ghi_lock_cua(&cwd, &kq.khoa)?;
    println!("đã đồng bộ {} gói", kq.khoa.goi.len());
    Ok(())
}

fn chuan_req_cli(raw: &str) -> Result<String, String> {
    let t = raw.trim();
    if Version::parse(t).is_ok() {
        return Ok(format!("={t}"));
    }
    let r = VersionReq::parse(t).map_err(|e| format!("ràng buộc `{raw}` không hợp lệ: {e}"))?;
    Ok(r.chuan_hoa())
}

fn tach_ten_cli(spec: &str) -> Result<(String, Option<String>), String> {
    match spec.rsplit_once('@') {
        Some((ten, ver)) => {
            if ten.is_empty() || ver.is_empty() {
                return Err(format!("tên gói `{spec}` không hợp lệ (dạng `tên[@req]`)"));
            }
            Ok((ten.to_string(), Some(chuan_req_cli(ver)?)))
        }
        None => Ok((spec.to_string(), None)),
    }
}

fn alias_tu_url(u: &str) -> String {
    let raw = if let Some(rest) = u.strip_prefix("github:") {
        rest.split('@')
            .next()
            .unwrap_or(rest)
            .rsplit('/')
            .next()
            .unwrap_or("")
    } else {
        let last = u.trim_end_matches('/').rsplit('/').next().unwrap_or("");
        last.strip_suffix(".tar.gz").unwrap_or(last)
    };
    let mut s = String::new();
    for c in raw.chars() {
        let c = c.to_ascii_lowercase();
        if s.is_empty() {
            if c.is_ascii_lowercase() {
                s.push(c);
            }
        } else if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-' {
            s.push(c);
        } else {
            s.push('-');
        }
    }
    if s.is_empty() {
        "pkg".to_string()
    } else {
        s
    }
}

fn lenh_add(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "add")?;
    if tc.locked || tc.frozen {
        return Err(
            "`add` không nhận `--locked`/`--frozen` — dùng `vis sync --locked|--frozen`"
                .to_string(),
        );
    }
    if tc.pos.len() > 1 {
        return Err(format!("`add` chỉ nhận một spec — {}", dung()));
    }
    let cwd = cwd()?;
    let toml_path = cwd.join("vis.toml");
    if !toml_path.is_file() {
        return Err("chưa có `vis.toml` — chạy `vis init` trước".to_string());
    }
    let src = std::fs::read_to_string(&toml_path)
        .map_err(|e| format!("không đọc được `vis.toml`: {e}"))?;
    let _tom = parse_vis_toml(&src)?;
    if cwd.join("vis.lock").is_file() {
        let _ = doc_lock(&cwd.join("vis.lock"), true)?;
    }
    let spec = tc.pos.first().cloned().unwrap_or_default();

    let mut dep = DepToml::default();
    let alias;
    if let Some(p) = &tc.path {
        let dir = {
            let d = Path::new(p);
            if d.is_absolute() {
                d.to_path_buf()
            } else {
                cwd.join(d)
            }
        };
        let tsrc = std::fs::read_to_string(dir.join("vis.toml"))
            .map_err(|e| format!("`{p}` không có vis.toml đọc được: {e}"))?;
        let t = parse_vis_toml(&tsrc).map_err(|e| format!("`{p}`: {e}"))?;
        if t.name.is_empty() {
            return Err(format!("`{p}/vis.toml` thiếu `[package]`"));
        }
        let (ten_pos, req_pos) = if spec.is_empty() {
            (None, None)
        } else {
            let (n, r) = tach_ten_cli(&spec)?;
            (Some(n), r)
        };
        alias = tc
            .alias
            .clone()
            .or(ten_pos.clone())
            .unwrap_or_else(|| t.name.clone());
        dep.path = Some(p.clone());
        dep.version = req_pos;
        if alias != t.name {
            dep.package = Some(t.name.clone());
        }
    } else if let Some(u) = &tc.url {
        alias = tc
            .alias
            .clone()
            .or_else(|| {
                (!spec.is_empty() && !spec.contains("://") && !spec.starts_with("github:"))
                    .then(|| spec.split('@').next().unwrap_or("").to_string())
            })
            .unwrap_or_else(|| alias_tu_url(u));
        dep.url = Some(u.clone());
        if !spec.is_empty() && !spec.contains("://") && !spec.starts_with("github:") {
            let (_n, r) = tach_ten_cli(&spec)?;
            dep.version = r;
        }
    } else if spec.starts_with("github:")
        || spec.starts_with("https://")
        || spec.starts_with("http://")
    {
        alias = tc.alias.clone().unwrap_or_else(|| alias_tu_url(&spec));
        dep.url = Some(spec.clone());
    } else {
        if spec.is_empty() {
            return Err(format!("thiếu spec gói — {}", dung()));
        }
        let (ten, req) = tach_ten_cli(&spec)?;
        alias = tc.alias.clone().unwrap_or_else(|| ten.clone());
        dep.version = Some(req.clone().unwrap_or_else(|| ">=0.0.0".to_string()));
        if alias != ten {
            dep.package = Some(ten);
        }
    }
    if let Some(e) = &tc.entry {
        let _ = e; // tương thích cờ cũ; entry lấy từ vis.toml gói
    }
    if !la_ten_hop_le(&alias) {
        return Err(format!(
            "alias gói `{alias}` không hợp lệ (cần [a-z][a-z0-9_-]*, 1..=64, không `std`/`pkg`)"
        ));
    }
    if let Some(r) = &tc.registry {
        if dep.registry.is_none() && dep.path.is_none() && dep.url.is_none() {
            dep.registry = Some(r.clone());
        }
    }
    let tu_chon = dep.version.is_none() && dep.path.is_none() && dep.url.is_none();
    let mut dep_giai = dep.clone();
    if tu_chon && dep.version.is_none() {
        // chưa biết ràng buộc (registry không ghi @): tạm nới rồi thu sau.
        dep_giai.version = Some(">=0.0.0".to_string());
    }
    let src_goc = src.clone();
    let src = if tc.keys.is_empty() {
        src
    } else {
        sua_toml::them_trust_keys(&src, &tc.keys)
            .map_err(|e| format!("{}: {e}", vis_diag::code(708)))?
    };
    let src1 = sua_toml::them_phu_thuoc(&src, &alias, &sua_toml::format_dep(&dep_giai), tc.dev)?;
    sua_toml::sua_va_kiem(&toml_path, &src1)?;
    let kq_res: Result<(nguon::KetQuaGiai, String), String> = (|| {
        let tc2 = TuyChon {
            registry: tc.registry.clone(),
            keys: tc.keys.clone(),
            require_sig: tc.require_sig,
            allow_unsigned: tc.allow_unsigned,
            offline: tc.offline,
            ..Default::default()
        };
        let (_da, mut kq) = giai_moi(&cwd, &tc2, net)?;
        let map = if tc.dev {
            &kq.khoa.root_dev_deps
        } else {
            &kq.khoa.root_deps
        };
        let cap = map
            .get(&alias)
            .ok_or_else(|| format!("lời giải thiếu `{alias}`"))?
            .clone();
        let ver_chon = GoiKhoa::tach_dep(&cap)
            .map(|(_, v)| v.to_string())
            .ok_or_else(|| format!("cạnh phụ thuộc `{cap}` hỏng"))?;
        let mut can_giai_lai = false;
        let can_thu_hep = tu_chon
            || (dep.version.as_deref() == Some(">=0.0.0")
                && dep.path.is_none()
                && dep.url.is_none());
        if can_thu_hep {
            dep.version = Some(format!("^{ver_chon}"));
            let src2 = sua_toml::them_phu_thuoc(&src, &alias, &sua_toml::format_dep(&dep), tc.dev)?;
            sua_toml::sua_va_kiem(&toml_path, &src2)?;
            can_giai_lai = true;
        }
        if can_giai_lai {
            let (_da, kq2) = giai_moi(&cwd, &tc2, net)?;
            kq = kq2;
        }
        Ok((kq, ver_chon))
    })();
    let (kq, ver_chon) = match kq_res {
        Ok(v) => v,
        Err(e) => {
            let _ = sua_toml::ghi_atomic(&toml_path, src_goc.as_bytes());
            return Err(e);
        }
    };
    if let Err(e) = cai_noi_dung(&kq).and_then(|_| ghi_lock_cua(&cwd, &kq.khoa)) {
        let _ = sua_toml::ghi_atomic(&toml_path, src_goc.as_bytes());
        return Err(e);
    }
    let ten = dep.package.as_deref().unwrap_or(&alias).to_string();
    println!("đã thêm {alias} = {ten}@{ver_chon}");
    Ok(())
}

fn lenh_remove(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "remove")?;
    if tc.locked || tc.frozen {
        return Err(
            "`remove` không nhận `--locked`/`--frozen` — dùng `vis sync --locked|--frozen`"
                .to_string(),
        );
    }
    if tc.pos.len() != 1 || tc.pos[0].starts_with('-') {
        return Err(format!("`remove` cần đúng một tên gói — {}", dung()));
    }
    let ten = &tc.pos[0];
    let cwd = cwd()?;
    let toml_path = cwd.join("vis.toml");
    if !toml_path.is_file() {
        return Err("chưa có `vis.toml`".to_string());
    }
    let src = std::fs::read_to_string(&toml_path)
        .map_err(|e| format!("không đọc được `vis.toml`: {e}"))?;
    if cwd.join("vis.lock").is_file() {
        let _ = doc_lock(&cwd.join("vis.lock"), true)?;
    }
    let (src2, xoa) = sua_toml::xoa_phu_thuoc(&src, ten);
    if !xoa {
        return Err(format!(
            "không có phụ thuộc `{ten}` trong `vis.toml` — xem `[dependencies]`/`[dev-dependencies]`"
        ));
    }
    sua_toml::sua_va_kiem(&toml_path, &src2)?;
    let tc2 = TuyChon {
        registry: tc.registry.clone(),
        keys: tc.keys.clone(),
        require_sig: tc.require_sig,
        allow_unsigned: tc.allow_unsigned,
        offline: tc.offline,
        ..Default::default()
    };
    let kq_res: Result<(), String> = (|| {
        let (_da, kq) = giai_moi(&cwd, &tc2, net)?;
        cai_noi_dung(&kq)?;
        ghi_lock_cua(&cwd, &kq.khoa)
    })();
    if let Err(e) = kq_res {
        let _ = sua_toml::ghi_atomic(&toml_path, src.as_bytes());
        return Err(e);
    }
    println!("đã xoá {ten}");
    Ok(())
}

fn lenh_update(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "update")?;
    if tc.locked || tc.frozen {
        return Err(
            "`update` không nhận `--locked`/`--frozen` — dùng `vis sync --locked|--frozen`"
                .to_string(),
        );
    }
    if tc.pos.len() > 1 {
        return Err(format!("`update` chỉ nhận tối đa một tên gói — {}", dung()));
    }
    let cwd = cwd()?;
    if !cwd.join("vis.toml").is_file() {
        return Err("chưa có `vis.toml`".to_string());
    }
    let da = nguon::doc_du_an(&cwd)?;
    if let Some(ten) = tc.pos.first() {
        let co = da.root.dep_specs.contains_key(ten)
            || da.root.dev_dep_specs.contains_key(ten)
            || da.thanh_vien.iter().any(|tv| {
                tv.tom.dep_specs.contains_key(ten) || tv.tom.dev_dep_specs.contains_key(ten)
            });
        if !co {
            return Err(format!("không có phụ thuộc `{ten}` trong dự án"));
        }
    }
    let lock_p = cwd.join("vis.lock");
    let old = if lock_p.is_file() {
        Some(doc_lock(&lock_p, true)?)
    } else {
        None
    };
    let (_da, kq) = giai_moi(&cwd, &tc, net)?;
    cai_noi_dung(&kq)?;
    ghi_lock_cua(&cwd, &kq.khoa)?;
    let cu: std::collections::BTreeMap<(String, String), String> = old
        .map(|k| {
            k.goi
                .iter()
                .map(|g| {
                    (
                        (g.name.clone(), g.version.clone()),
                        g.tree_sha256.clone().unwrap_or_default(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    for g in &kq.khoa.goi {
        let k = (g.name.clone(), g.version.clone());
        if cu.get(&k).map(String::as_str) == g.tree_sha256.as_deref() {
            println!("không đổi {} {}", g.name, g.version);
        } else {
            println!("đã cập nhật {} {}", g.name, g.version);
        }
    }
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
    let goc = toml_p
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| cwd.to_path_buf());
    let da = nguon::doc_du_an(&goc)?;
    let co_dep = !da.root.dep_specs.is_empty()
        || !da.root.dev_dep_specs.is_empty()
        || da
            .thanh_vien
            .iter()
            .any(|tv| !tv.tom.dep_specs.is_empty() || !tv.tom.dev_dep_specs.is_empty());
    let lock_p = goc.join("vis.lock");
    if !co_dep && !lock_p.is_file() {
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
        if !lock_p.is_file() {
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
    if lock_p.is_file() {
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
                if offline {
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
    let (_da, kq) = giai_moi(&goc, &tc, net)?;
    cai_noi_dung(&kq)?;
    ghi_lock_cua(&goc, &kq.khoa)?;
    eprintln!("vis: đã tự đồng bộ {} gói", kq.khoa.goi.len());
    Ok(())
}
