// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-889** — lệnh cấp 1 `add`/`remove`/`update` (tách khỏi `lenh.rs` giữ R1-mềm).

use std::path::Path;

use vis_core::host::NetHost;
use vis_loader::lock_meta::{doc_lock, GoiKhoa};

use super::lenh::{chan_o_thanh_vien, cwd, dung, ghi_lock_cua, goc_du_an, phan_tich, TuyChon};
use super::resolver::compat_major;
use super::semver::{Version, VersionReq};
use super::sua_toml;
use super::vis_toml::{doc_toml_co_tran, la_ten_hop_le, parse_vis_toml, DepToml};
use super::{nguon, sparse, store};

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

/// **ST-1184 (VD-927 0.8-E)** — dựng `DuAn` với root manifest giả định trong bộ nhớ
/// (dry-run `add`/`remove`: không ghi `vis.toml`; thành viên workspace đọc như bản thật).
fn du_an_voi_root(cwd: &Path, src_hypo: &str) -> Result<nguon::DuAn, String> {
    let mut da = nguon::doc_du_an(cwd)?;
    da.root = parse_vis_toml(src_hypo)?;
    da.root_src = src_hypo.to_string();
    Ok(da)
}

pub(super) fn lenh_add(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "add")?;
    if tc.locked || tc.frozen {
        return Err(
            "`add` không nhận `--locked`/`--frozen` — dùng `vis sync --locked|--frozen`"
                .to_string(),
        );
    }
    if tc.verify_store {
        return Err("`add` không nhận `--verify-store` — dùng `vis sync --verify-store` hoặc `vis pkg verify`".to_string());
    }
    if tc.pos.len() > 1 {
        return Err(format!("`add` chỉ nhận một spec — {}", dung()));
    }
    let cwd = cwd()?;
    chan_o_thanh_vien(&cwd, "add")?;
    let toml_path = cwd.join("vis.toml");
    if !toml_path.is_file() {
        return Err("chưa có `vis.toml` — chạy `vis init` trước".to_string());
    }
    let src =
        doc_toml_co_tran(&toml_path).map_err(|e| format!("không đọc được `vis.toml`: {e}"))?;
    let tom = parse_vis_toml(&src)?;
    let lock_path = cwd.join("vis.lock");
    // **ST-1109**: mọi mục `vis.lock` hiện hữu (kể cả FIFO/thư mục/symlink hỏng) phải qua
    // `doc_lock` để từ chối tường minh, không im lặng bỏ qua như `is_file()` cũ.
    if lock_path.symlink_metadata().is_ok() {
        let _ = doc_lock(&lock_path, true)?;
    }
    let lock_cu = sparse::doc_bytes_gioi_han(&lock_path, 16 * 1024 * 1024).ok();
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
        let tsrc = doc_toml_co_tran(&dir.join("vis.toml"))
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
    if !la_ten_hop_le(&alias) {
        return Err(format!(
            "alias gói `{alias}` không hợp lệ (cần [a-z][a-z0-9_-]*, 1..=64, không `std`/`pkg`)"
        ));
    }
    if tc.dev && tom.dep_specs.contains_key(&alias) {
        return Err(format!(
            "alias `{alias}` đã có trong [dependencies] — bỏ `--dev` hoặc `vis remove {alias}` trước"
        ));
    }
    if !tc.dev && tom.dev_dep_specs.contains_key(&alias) {
        return Err(format!(
            "alias `{alias}` đã có trong [dev-dependencies] — thêm `--dev` hoặc `vis remove {alias}` trước"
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
    if tc.dry_run {
        parse_vis_toml(&src1)?;
    } else {
        sua_toml::sua_va_kiem(&toml_path, &src1)?;
    }
    let mut src2_hypo: Option<String> = None;
    let kq_res: Result<(nguon::KetQuaGiai, String), String> = (|| {
        let tc2 = TuyChon {
            registry: tc.registry.clone(),
            keys: tc.keys.clone(),
            require_sig: tc.require_sig,
            allow_unsigned: tc.allow_unsigned,
            offline: tc.offline,
            ..Default::default()
        };
        let (_da, mut kq) = if tc.dry_run {
            nguon::giai_tu_moi(du_an_voi_root(&cwd, &src1)?, &tc2, net)?
        } else {
            nguon::giai_moi(&cwd, &tc2, net)?
        };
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
            if tc.dry_run {
                src2_hypo = Some(src2);
            } else {
                sua_toml::sua_va_kiem(&toml_path, &src2)?;
            }
            can_giai_lai = true;
        }
        if can_giai_lai {
            let (_da, kq2) = if tc.dry_run {
                let hypo = src2_hypo
                    .as_deref()
                    .ok_or_else(|| "thiếu manifest giả định khi giải lại".to_string())?;
                nguon::giai_tu_moi(du_an_voi_root(&cwd, hypo)?, &tc2, net)?
            } else {
                nguon::giai_moi(&cwd, &tc2, net)?
            };
            kq = kq2;
        }
        Ok((kq, ver_chon))
    })();
    let (kq, ver_chon) = match kq_res {
        Ok(v) => v,
        Err(e) => {
            if !tc.dry_run {
                let _ = sua_toml::ghi_atomic(&toml_path, src_goc.as_bytes());
                match &lock_cu {
                    Some(b) => {
                        let _ = sua_toml::ghi_atomic(&lock_path, b);
                    }
                    None => {
                        let _ = std::fs::remove_file(&lock_path);
                    }
                }
            }
            return Err(e);
        }
    };
    let ten = dep.package.as_deref().unwrap_or(&alias).to_string();
    if tc.dry_run {
        println!(
            "(dry-run) sẽ thêm {alias} = {ten}@{ver_chon} — không ghi vis.toml/vis.lock/store"
        );
        return Ok(());
    }
    if let Err(e) = store::cai_va_ghi_lock(&cwd, &kq, |c| ghi_lock_cua(c, &kq.khoa)) {
        let _ = sua_toml::ghi_atomic(&toml_path, src_goc.as_bytes());
        match &lock_cu {
            Some(b) => {
                let _ = sua_toml::ghi_atomic(&lock_path, b);
            }
            None => {
                let _ = std::fs::remove_file(&lock_path);
            }
        }
        return Err(e);
    }
    println!("đã thêm {alias} = {ten}@{ver_chon}");
    Ok(())
}

pub(super) fn lenh_remove(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "remove")?;
    if tc.locked || tc.frozen {
        return Err(
            "`remove` không nhận `--locked`/`--frozen` — dùng `vis sync --locked|--frozen`"
                .to_string(),
        );
    }
    if tc.verify_store {
        return Err("`remove` không nhận `--verify-store` — dùng `vis sync --verify-store` hoặc `vis pkg verify`".to_string());
    }
    if tc.pos.len() != 1 || tc.pos[0].starts_with('-') {
        return Err(format!("`remove` cần đúng một tên gói — {}", dung()));
    }
    let ten = &tc.pos[0];
    let cwd = cwd()?;
    chan_o_thanh_vien(&cwd, "remove")?;
    let toml_path = cwd.join("vis.toml");
    if !toml_path.is_file() {
        return Err("chưa có `vis.toml`".to_string());
    }
    let src =
        doc_toml_co_tran(&toml_path).map_err(|e| format!("không đọc được `vis.toml`: {e}"))?;
    let lock_path = cwd.join("vis.lock");
    // **ST-1109**: mọi mục `vis.lock` hiện hữu (kể cả FIFO/thư mục/symlink hỏng) phải qua
    // `doc_lock` để từ chối tường minh, không im lặng bỏ qua như `is_file()` cũ.
    if lock_path.symlink_metadata().is_ok() {
        let _ = doc_lock(&lock_path, true)?;
    }
    let lock_cu = sparse::doc_bytes_gioi_han(&lock_path, 16 * 1024 * 1024).ok();
    let (src2, xoa) = sua_toml::xoa_phu_thuoc(&src, ten)?;
    if !xoa {
        return Err(format!(
            "không có phụ thuộc `{ten}` trong `vis.toml` — xem `[dependencies]`/`[dev-dependencies]`"
        ));
    }
    if tc.dry_run {
        parse_vis_toml(&src2)?;
    } else {
        sua_toml::sua_va_kiem(&toml_path, &src2)?;
    }
    let tc2 = TuyChon {
        registry: tc.registry.clone(),
        keys: tc.keys.clone(),
        require_sig: tc.require_sig,
        allow_unsigned: tc.allow_unsigned,
        offline: tc.offline,
        ..Default::default()
    };
    let kq_res: Result<usize, String> = (|| {
        let (_da, kq) = if tc.dry_run {
            nguon::giai_tu_moi(du_an_voi_root(&cwd, &src2)?, &tc2, net)?
        } else {
            nguon::giai_moi(&cwd, &tc2, net)?
        };
        if tc.dry_run {
            return Ok(kq.khoa.goi.len());
        }
        store::cai_va_ghi_lock(&cwd, &kq, |c| ghi_lock_cua(c, &kq.khoa))?;
        Ok(kq.khoa.goi.len())
    })();
    let so_goi = match kq_res {
        Ok(n) => n,
        Err(e) => {
            if !tc.dry_run {
                let _ = sua_toml::ghi_atomic(&toml_path, src.as_bytes());
                match &lock_cu {
                    Some(b) => {
                        let _ = sua_toml::ghi_atomic(&lock_path, b);
                    }
                    None => {
                        let _ = std::fs::remove_file(&lock_path);
                    }
                }
            }
            return Err(e);
        }
    };
    if tc.dry_run {
        println!(
            "(dry-run) sẽ xoá {ten} — sẽ đồng bộ {so_goi} gói, không ghi vis.toml/vis.lock/store"
        );
    } else {
        println!("đã xoá {ten}");
    }
    Ok(())
}

fn ten_goi_muc_tieu(da: &nguon::DuAn, alias: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    {
        let mut them = |specs: &std::collections::BTreeMap<String, DepToml>| {
            if let Some(d) = specs.get(alias) {
                out.insert(d.ten_goi(alias).to_string());
            }
        };
        them(&da.root.dep_specs);
        them(&da.root.dev_dep_specs);
        for tv in &da.thanh_vien {
            them(&tv.tom.dep_specs);
            them(&tv.tom.dev_dep_specs);
        }
    }
    if out.is_empty() {
        out.insert(alias.to_string());
    }
    out
}

pub(super) fn lenh_update(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "update")?;
    if tc.locked || tc.frozen {
        return Err(
            "`update` không nhận `--locked`/`--frozen` — dùng `vis sync --locked|--frozen`"
                .to_string(),
        );
    }
    if tc.verify_store {
        return Err("`update` không nhận `--verify-store` — dùng `vis sync --verify-store` hoặc `vis pkg verify`".to_string());
    }
    if tc.pos.len() > 1 {
        return Err(format!("`update` chỉ nhận tối đa một tên gói — {}", dung()));
    }
    let cwd = goc_du_an()?;
    if !cwd.join("vis.toml").is_file() {
        return Err("chưa có `vis.toml`".to_string());
    }
    let da = nguon::doc_du_an(&cwd)?;
    let mut muc_tieu = std::collections::BTreeSet::new();
    if let Some(ten) = tc.pos.first() {
        let co = da.root.dep_specs.contains_key(ten)
            || da.root.dev_dep_specs.contains_key(ten)
            || da.thanh_vien.iter().any(|tv| {
                tv.tom.dep_specs.contains_key(ten) || tv.tom.dev_dep_specs.contains_key(ten)
            });
        if !co {
            return Err(format!("không có phụ thuộc `{ten}` trong dự án"));
        }
        muc_tieu = ten_goi_muc_tieu(&da, ten);
    }
    let lock_p = cwd.join("vis.lock");
    // **ST-1119**: giống add/remove (ST-1109), mọi mục vis.lock hiện hữu phải qua doc_lock.
    let old = if lock_p.symlink_metadata().is_ok() {
        Some(doc_lock(&lock_p, true)?)
    } else {
        None
    };
    let mut ghim: std::collections::BTreeMap<(String, (u64, u64)), String> =
        std::collections::BTreeMap::new();
    if !muc_tieu.is_empty() {
        if let Some(k) = &old {
            for g in &k.goi {
                if muc_tieu.contains(&g.name) {
                    continue;
                }
                if let Ok(v) = Version::parse(&g.version) {
                    ghim.insert((g.name.clone(), compat_major(&v)), g.version.clone());
                }
            }
        }
    }
    let (_da, kq) = match nguon::giai_moi_ghim(&cwd, &tc, net, &ghim) {
        Ok(v) => v,
        Err(e) if !ghim.is_empty() => {
            eprintln!(
                "lưu ý: không giữ được mọi bản đã ghim khi cập nhật `{}` ({e}) — giải lại toàn bộ dự án",
                tc.pos.first().map(String::as_str).unwrap_or("")
            );
            nguon::giai_moi(&cwd, &tc, net)?
        }
        Err(e) => return Err(e),
    };
    let cu: std::collections::BTreeMap<(String, String), String> = old
        .as_ref()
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
    if !tc.dry_run {
        store::cai_va_ghi_lock(&cwd, &kq, |c| ghi_lock_cua(c, &kq.khoa))?;
    }
    let tien = if tc.dry_run { "(dry-run) " } else { "" };
    let dong = if tc.dry_run { "sẽ" } else { "đã" };
    for g in &kq.khoa.goi {
        let k = (g.name.clone(), g.version.clone());
        if cu.get(&k).map(String::as_str) == g.tree_sha256.as_deref() {
            println!("{tien}không đổi {} {}", g.name, g.version);
        } else {
            println!("{tien}{dong} cập nhật {} {}", g.name, g.version);
        }
    }
    Ok(())
}
