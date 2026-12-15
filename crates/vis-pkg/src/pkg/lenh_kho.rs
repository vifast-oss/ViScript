// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §2.5)** — hiển thị (`list`/`tree`/`verify`/`outdated`) và xuất bản
//! (`pack`/`publish`/`vendor`/`keygen`) trên `vis.toml` + `vis.lock` v4 + Global Store.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use vis_core::host::NetHost;
use vis_core::json::decode;
use vis_core::json::json;
use vis_core::value::Value;
use vis_loader::home;
use vis_loader::lock_meta::{chuan_hoa, doc_lock, GoiKhoa, Khoa};

use super::archive;
use super::nguon;
use super::resolver::{KhoNguon, NguonChiDinh};
use super::semver::Version;
use super::store;
use super::vis_toml::{parse_vis_toml, DepToml};
use super::{gop_trust_keys, store::GoiNoiDung, vis_toml::VisToml};
use crate::pkg_sig;

use super::lenh::{cwd, dung, goc_du_an, kiem_goi_trong_kho, phan_tich, TuyChon};

pub(super) fn chay(lenh: &str, args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    match lenh {
        "list" => lenh_list(args),
        "tree" => lenh_tree(args),
        "verify" => lenh_verify(args),
        "outdated" => lenh_outdated(args, net),
        "pack" => lenh_pack(args),
        "publish" => lenh_publish(args),
        "vendor" => lenh_vendor(args),
        "keygen" => lenh_keygen(args),
        khac => Err(format!("lệnh lạ `{khac}` — {}", dung())),
    }
}

fn lenh_list(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg list")?;
    if !tc.pos.is_empty() {
        return Err(format!("`list` không nhận đối số — {}", dung()));
    }
    let cwd = goc_du_an()?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    if tc.json {
        let mut out = String::from("{\"packages\":[");
        for (i, g) in khoa.goi.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"name\":\"{}\",\"version\":\"{}\",\"source\":\"{}\",\"entry\":\"{}\",\"tree_sha256\":\"{}\",\"archive_sha256\":\"{}\"}}",
                crate::json_esc::esc(&g.name),
                crate::json_esc::esc(&g.version),
                crate::json_esc::esc(&g.source),
                crate::json_esc::esc(&g.entry),
                crate::json_esc::esc(g.tree_sha256.as_deref().unwrap_or("")),
                crate::json_esc::esc(g.archive_sha256.as_deref().unwrap_or(""))
            ));
        }
        out.push_str("]}");
        println!("{out}");
        return Ok(());
    }
    for g in &khoa.goi {
        let bam = g
            .tree_sha256
            .as_deref()
            .or(g.archive_sha256.as_deref())
            .unwrap_or("-");
        println!("{} {} {}", g.name, g.version, &bam[..12.min(bam.len())]);
    }
    Ok(())
}

fn lenh_tree(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg tree")?;
    if !tc.pos.is_empty() {
        return Err(format!("`tree` không nhận đối số — {}", dung()));
    }
    let cwd = goc_du_an()?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    let tim = |cap: &str| khoa.tim_theo_cap(cap);
    if tc.json {
        let mut pk = Vec::new();
        for g in &khoa.goi {
            let mut deps: Vec<String> = g
                .deps
                .iter()
                .map(|(k, v)| {
                    format!(
                        "[\"{}\",\"{}\"]",
                        crate::json_esc::esc(k),
                        crate::json_esc::esc(v)
                    )
                })
                .collect();
            deps.sort();
            pk.push(format!(
                "{{\"name\":\"{}\",\"version\":\"{}\",\"deps\":[{}]}}",
                crate::json_esc::esc(&g.name),
                crate::json_esc::esc(&g.version),
                deps.join(",")
            ));
        }
        let mut root_hat: Vec<String> = khoa
            .root_deps
            .iter()
            .chain(khoa.root_dev_deps.iter())
            .map(|(a, c)| {
                format!(
                    "[\"{}\",\"{}\"]",
                    crate::json_esc::esc(a),
                    crate::json_esc::esc(c)
                )
            })
            .collect();
        root_hat.sort();
        println!(
            "{{\"roots\":[{}],\"packages\":[{}]}}",
            root_hat.join(","),
            pk.join(",")
        );
        return Ok(());
    }
    fn in_cay(
        khoa: &Khoa,
        cap: &str,
        prefix: &str,
        da_tham: &mut std::collections::BTreeSet<String>,
        aliases: Option<&str>,
    ) {
        if !da_tham.insert(cap.to_string()) {
            println!("{prefix}* {cap}");
            return;
        }
        if let Some(alias) = aliases {
            print!("{prefix}{alias} -> ");
        }
        let Some(g) = khoa.tim_theo_cap(cap) else {
            println!("{prefix}{cap} (thiếu trong lock)");
            return;
        };
        println!("{} {}", g.name, g.version);
        let n = g.deps.len();
        for (i, (alias, c)) in g.deps.iter().enumerate() {
            let last = i + 1 == n;
            let con = if last { "└── " } else { "├── " };
            let p2 = format!("{prefix}{}", if last { "    " } else { "│   " });
            let mut dd = da_tham.clone();
            in_cay(khoa, c, &format!("{prefix}{con}"), &mut dd, Some(alias));
            let _ = p2;
        }
        da_tham.remove(cap);
    }
    for (alias, cap) in khoa.root_deps.iter() {
        let mut da = std::collections::BTreeSet::new();
        in_cay(&khoa, cap, "", &mut da, Some(alias));
    }
    for (alias, cap) in khoa.root_dev_deps.iter() {
        println!("[dev]");
        let mut da = std::collections::BTreeSet::new();
        in_cay(&khoa, cap, "", &mut da, Some(alias));
    }
    for (ten, tv) in &khoa.workspace_members {
        for (alias, cap) in &tv.deps {
            println!("[{ten}]");
            let mut da = std::collections::BTreeSet::new();
            in_cay(&khoa, cap, "", &mut da, Some(alias));
        }
        for (alias, cap) in &tv.dev_deps {
            println!("[{ten} dev]");
            let mut da = std::collections::BTreeSet::new();
            in_cay(&khoa, cap, "", &mut da, Some(alias));
        }
    }
    let _ = tim;
    Ok(())
}

fn lenh_verify(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg verify")?;
    if !tc.pos.is_empty() {
        return Err(format!("`verify` không nhận đối số — {}", dung()));
    }
    let cwd = goc_du_an()?;
    let da = nguon::doc_du_an(&cwd)?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    let Some(mh) = &khoa.manifest_hash else {
        return Err(format!(
            "{}: `vis.lock` thiếu `manifest_hash` — chạy `vis sync`",
            vis_diag::code(706)
        ));
    };
    let hien = nguon::bam_manifest_du_an(&da);
    if mh != &hien {
        return Err(format!(
            "{}: `vis.toml` đã thay đổi so với `vis.lock` (manifest_hash lệch) — chạy `vis sync`",
            vis_diag::code(706)
        ));
    }
    let mut so_tep = 0usize;
    for g in &khoa.goi {
        so_tep += kiem_goi_trong_kho(&cwd, g, true)?;
    }
    // Kiểm chữ ký Ed25519 theo đúng chính sách nguồn (`HTTPS`/`--require-sig`/khoá tin cậy).
    let keys = gop_trust_keys(&da.root, &tc.keys)?;
    for g in &khoa.goi {
        if g.source.starts_with("path+") {
            continue;
        }
        if let Some(base) = g.source.strip_prefix("registry+") {
            let base_n = nguon::chuan_hoa_registry(base, &cwd)?;
            let https = base_n.starts_with("https://");
            let duoc_mien = tc.allow_unsigned && (!https || super::sparse::la_loopback(&base_n));
            super::kiem_chu_ky_goi(
                &g.name,
                &g.version,
                (g.archive_sha256.as_deref(), g.tree_sha256.as_deref()),
                g.sig.as_deref(),
                &keys,
                https || tc.require_sig,
                duoc_mien,
            )?;
        } else if let Some(url) = g.source.strip_prefix("url+") {
            super::kiem_chu_ky_url(
                &g.name,
                &g.version,
                (g.archive_sha256.as_deref(), g.tree_sha256.as_deref()),
                g.sig.as_deref(),
                &keys,
                tc.require_sig,
                tc.allow_unsigned,
                url,
            )?;
        }
    }
    println!(
        "vis pkg verify: OK ({} gói, {} tệp)",
        khoa.goi.len(),
        so_tep
    );
    Ok(())
}

// ----- pack / publish / vendor / outdated / keygen (ST-880b) -----

fn khop_seg(pat: &str, seg: &str) -> bool {
    let p: Vec<char> = pat.chars().collect();
    let s: Vec<char> = seg.chars().collect();
    let (mut i, mut j) = (0usize, 0usize);
    let (mut sao, mut khac) = (usize::MAX, 0usize);
    while j < s.len() {
        if i < p.len() && (p[i] == '?' || p[i] == s[j]) {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == '*' {
            sao = i;
            khac = j;
            i += 1;
        } else if sao != usize::MAX {
            i = sao + 1;
            khac += 1;
            j = khac;
        } else {
            return false;
        }
    }
    while i < p.len() && p[i] == '*' {
        i += 1;
    }
    i == p.len()
}

fn khop_mau(pat: &str, path: &str) -> bool {
    let p = pat.trim().trim_start_matches("./");
    if p.is_empty() {
        return false;
    }
    if !p.contains('/') {
        let ten = path.rsplit('/').next().unwrap_or(path);
        return khop_seg(p, ten);
    }
    let ps: Vec<&str> = p.split('/').collect();
    let xs: Vec<&str> = path.split('/').collect();
    fn deq(ps: &[&str], xs: &[&str]) -> bool {
        if ps.is_empty() {
            return xs.is_empty();
        }
        if ps[0] == "**" {
            if deq(&ps[1..], xs) {
                return true;
            }
            return !xs.is_empty() && deq(ps, &xs[1..]);
        }
        if xs.is_empty() || !khop_seg(ps[0], xs[0]) {
            return false;
        }
        deq(&ps[1..], &xs[1..])
    }
    deq(&ps, &xs)
}

fn entry_cua(t: &VisToml, dir: &Path) -> Result<String, String> {
    if let Some(e) = &t.entry {
        return Ok(e.clone());
    }
    for c in ["src/main.vis", "main.vis", "src/lib.vis", "lib.vis"] {
        if dir.join(c).is_file() {
            return Ok(c.to_string());
        }
    }
    Err("gói thiếu `package.entry` và không có src/main.vis/src/lib.vis".to_string())
}

struct DongGoi {
    bytes: Vec<u8>,
    name: String,
    version: String,
    entry: String,
    deps: BTreeMap<String, DepToml>,
    archive_sha256: String,
    tree_sha256: String,
    sig: Option<String>,
}

fn ky_hop_dong(tc: &TuyChon, msg: &[u8]) -> Result<Option<String>, String> {
    let Some(p) = &tc.sign_key else {
        return Ok(None);
    };
    let raw = std::fs::read(p).map_err(|e| {
        format!(
            "{}: không đọc được khoá bí mật `{p}`: {e}",
            vis_diag::code(708)
        )
    })?;
    let secret = if raw.len() == 64 && raw.iter().all(|b| b.is_ascii_hexdigit()) {
        pkg_sig::hex_giai(std::str::from_utf8(&raw).unwrap_or(""), 32)
            .map_err(|e| format!("{}: {e}", vis_diag::code(708)))?
    } else {
        raw
    };
    let ky =
        pkg_sig::ky_ed25519(&secret, msg).map_err(|e| format!("{}: {e}", vis_diag::code(708)))?;
    Ok(Some(pkg_sig::hex_ma(&ky)))
}

/// **ST-898** — ghi tệp mới (`create_new`) rồi `sync_all`; lỗi thì dọn tmp, trước khi rename.
fn ghi_co_sync(p: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let kq = (|| -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(p)?;
        f.write_all(bytes)?;
        f.sync_all()
    })();
    if kq.is_err() {
        let _ = std::fs::remove_file(p);
    }
    kq
}
/// **ST-898** — fsync thư mục cha (Unix) để tên tệp sau rename bền qua sự cố.
fn dong_bo_cha(p: &Path) {
    #[cfg(unix)]
    if let Some(d) = p.parent() {
        if let Ok(f) = std::fs::File::open(d) {
            let _ = f.sync_all();
        }
    }
    #[cfg(not(unix))]
    let _ = p;
}
/// **ST-898** — tệp bí mật/artifacts không bao giờ được đóng vào gói (kể cả khi thiếu `include`).
fn la_te_cam_goi(rel: &str, khoa_ky_rel: Option<&str>) -> bool {
    if khoa_ky_rel == Some(rel) {
        return true;
    }
    let thap = rel.to_ascii_lowercase();
    if thap.ends_with(".tar.gz") {
        return true;
    }
    let ten = thap.rsplit('/').next().unwrap_or(&thap);
    ten == ".env" || ten.starts_with(".env.") || ten == "ed25519.key"
}

fn dong_goi(cwd: &Path, tc: &TuyChon) -> Result<DongGoi, String> {
    let toml_p = cwd.join("vis.toml");
    let src =
        std::fs::read_to_string(&toml_p).map_err(|e| format!("không đọc được `vis.toml`: {e}"))?;
    let t = parse_vis_toml(&src)?;
    if t.name.is_empty() {
        return Err("`vis.toml` thiếu `[package].name`".to_string());
    }
    let entry = entry_cua(&t, cwd)?;
    let cwd_canon = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    let khoa_ky_rel = tc.sign_key.as_ref().and_then(|p| {
        let raw = Path::new(p);
        let abs = if raw.is_absolute() {
            raw.to_path_buf()
        } else {
            cwd.join(raw)
        };
        let canon = std::fs::canonicalize(&abs).unwrap_or(abs);
        canon
            .strip_prefix(&cwd_canon)
            .ok()
            .map(|r| r.to_string_lossy().replace('\\', "/"))
    });
    let ds = store::liet_ke_tat(cwd)?;
    let mut map: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for rel in ds {
        if rel == "vis.lock" || la_te_cam_goi(&rel, khoa_ky_rel.as_deref()) {
            continue;
        }
        let co_include = t.include.is_empty()
            || rel == "vis.toml"
            || t.include.iter().any(|p| khop_mau(p, &rel));
        if !co_include || t.exclude.iter().any(|p| khop_mau(p, &rel)) {
            continue;
        }
        let raw =
            std::fs::read(cwd.join(&rel)).map_err(|e| format!("không đọc được `{rel}`: {e}"))?;
        let chu = chuan_hoa(&raw).map_err(|e| format!("`{rel}`: {e}"))?;
        map.insert(rel, chu.into_bytes());
    }
    if !map.contains_key("vis.toml") {
        return Err("gói thiếu `vis.toml` sau khi lọc include/exclude".to_string());
    }
    let g = GoiNoiDung::tu_tar(&map, &t.name, &t.version, Some(&entry))?;
    let tree_sha256 = g.tree_sha256.clone();
    let bytes = archive::tao_tar_gz(&map)?;
    let archive_sha256 = archive::sha256_hex(&bytes);
    let msg = pkg_sig::thong_diep_ky2(&t.name, &t.version, &archive_sha256, &tree_sha256);
    let sig = ky_hop_dong(tc, &msg)?;
    Ok(DongGoi {
        bytes,
        name: t.name,
        version: t.version,
        entry,
        deps: t.dep_specs,
        archive_sha256,
        tree_sha256,
        sig,
    })
}

fn lenh_pack(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg pack")?;
    if !tc.pos.is_empty() {
        return Err(format!("`pack` không nhận đối số — {}", dung()));
    }
    if tc.dry_run {
        return Err("`pkg pack --dry-run` chưa hỗ trợ — bỏ `--dry-run`".to_string());
    }
    let cwd = cwd()?;
    let dg = dong_goi(&cwd, &tc)?;
    let out = tc
        .out
        .clone()
        .unwrap_or_else(|| format!("{}-{}.tar.gz", dg.name, dg.version));
    let out_p = if Path::new(&out).is_absolute() {
        std::path::PathBuf::from(&out)
    } else {
        cwd.join(&out)
    };
    if let Some(d) = out_p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    std::fs::write(&out_p, &dg.bytes)
        .map_err(|e| format!("không ghi được `{}`: {e}", out_p.display()))?;
    println!("đã đóng gói {}", out_p.display());
    println!("archive_sha256 = {}", dg.archive_sha256);
    println!("tree_sha256 = {}", dg.tree_sha256);
    if let Some(s) = &dg.sig {
        println!("signature_ed25519 = {s}");
    }
    Ok(())
}

fn deps_value(deps: &BTreeMap<String, DepToml>) -> Result<Value, String> {
    let mut pairs = Vec::new();
    for (alias, d) in deps {
        if (d.path.is_some() || d.url.is_some() || d.workspace) && d.version.is_none() {
            return Err(format!(
                "{}: phụ thuộc `{alias}` không thể publish nếu thiếu `version` (path/url phải khai kèm version khi phát hành)",
                vis_diag::code(706)
            ));
        }
        let req = d.version.clone().unwrap_or_default();
        let val = if d.package.is_some() || d.registry.is_some() {
            let mut kv = vec![(Value::Str("version".into()), Value::Str(req))];
            if let Some(p) = &d.package {
                kv.push((Value::Str("package".into()), Value::Str(p.clone())));
            }
            if let Some(r) = &d.registry {
                kv.push((Value::Str("registry".into()), Value::Str(r.clone())));
            }
            Value::map(kv)
        } else {
            Value::Str(req)
        };
        pairs.push((Value::Str(alias.clone()), val));
    }
    Ok(Value::map(pairs))
}

/// **ST-896** — khoá publish cục bộ bằng thư mục `create_dir` (tuần tự hoá đọc–sửa–ghi index).
const KHOA_PUBLISH_CHO_TOI_DA: std::time::Duration = std::time::Duration::from_secs(15);
const KHOA_PUBLISH_STALE: std::time::Duration = std::time::Duration::from_secs(300);

struct KhoaPublish {
    p: std::path::PathBuf,
}

impl Drop for KhoaPublish {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.p);
    }
}

fn khoa_publish(idx_p: &Path) -> Result<KhoaPublish, String> {
    let mut os = idx_p.as_os_str().to_os_string();
    os.push(".publish-lock");
    let p = std::path::PathBuf::from(os);
    let bat_dau = std::time::Instant::now();
    loop {
        match std::fs::create_dir(&p) {
            Ok(()) => {
                let _ = std::fs::write(p.join("pid"), std::process::id().to_string());
                return Ok(KhoaPublish { p });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let cu = std::fs::symlink_metadata(&p)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .map(|d| d > KHOA_PUBLISH_STALE)
                    .unwrap_or(false);
                if cu {
                    return Err(format!(
                        "{}: khoá publish cũ/stale tại `{}` — kiểm tra không còn tiến trình publish rồi xoá thư mục này",
                        vis_diag::code(706),
                        p.display()
                    ));
                }
                if bat_dau.elapsed() > KHOA_PUBLISH_CHO_TOI_DA {
                    return Err(format!(
                        "{}: registry đang bị khoá publish `{}` quá {}s — thử lại sau hoặc xoá thư mục khoá nếu tiến trình cũ đã chết",
                        vis_diag::code(706),
                        p.display(),
                        KHOA_PUBLISH_CHO_TOI_DA.as_secs()
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            Err(e) => {
                return Err(format!(
                    "không tạo được khoá publish `{}`: {e}",
                    p.display()
                ))
            }
        }
    }
}

fn lenh_publish(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg publish")?;
    if !tc.pos.is_empty() {
        return Err(format!("`publish` không nhận đối số — {}", dung()));
    }
    if tc.dry_run {
        return Err("`pkg publish --dry-run` chưa hỗ trợ — bỏ `--dry-run`".to_string());
    }
    let Some(reg_raw) = &tc.registry else {
        return Err("`publish` cần `--registry <dir|https://...>`".to_string());
    };
    let cwd = cwd()?;
    let dg = dong_goi(&cwd, &tc)?;
    if reg_raw.starts_with("https://") || reg_raw.starts_with("http://") {
        return Err(format!(
            "{}: publish lên registry HTTPS chưa hỗ trợ trong bản này — publish cục bộ bằng `--registry <dir>` rồi đồng bộ/mirror",
            vis_diag::code(706)
        ));
    }
    let reg_s = nguon::chuan_hoa_registry(reg_raw, &cwd)?;
    let reg = Path::new(&reg_s);
    let deps_v = deps_value(&dg.deps)?;
    let archive_rel = format!("archives/{}/{}.tar.gz", dg.name, dg.version);
    let arc_p = reg.join(&archive_rel);
    if let Some(d) = arc_p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    let idx_p = reg.join(archive::duong_index(&dg.name));
    if let Some(d) = idx_p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    // **ST-896** — giữ khoá suốt đọc index → kiểm trùng → ghi archive/index để hai publish
    // song song không ghi đè mất version của nhau.
    let _khoa_publish = khoa_publish(&idx_p)?;
    let mut versions: Vec<(Version, Value)> = Vec::new();
    if idx_p.is_file() {
        let text = std::fs::read_to_string(&idx_p)
            .map_err(|e| format!("không đọc được index `{}`: {e}", idx_p.display()))?;
        let Value::Map(kv) = decode(&text).map_err(|e| {
            format!(
                "{}: Sparse Index `{}` hỏng ({e}) — không ghi đè mất lịch sử",
                vis_diag::code(706),
                idx_p.display()
            )
        })?
        else {
            return Err(format!(
                "{}: Sparse Index `{}` không phải object",
                vis_diag::code(706),
                idx_p.display()
            ));
        };
        if let Some(Value::List(ds)) = vis_loader::lock_meta::lay(kv.as_slice(), "versions") {
            for it in ds.iter() {
                if let Value::Map(ik) = it {
                    if let Some(vs) = vis_loader::lock_meta::lay_chuoi(ik.as_slice(), "version") {
                        if let Ok(ver) = Version::parse(&vs) {
                            versions.push((ver, it.clone()));
                        }
                    }
                }
            }
        }
    }
    let ver_new = Version::parse(&dg.version).map_err(|e| format!("version: {e}"))?;
    if versions.iter().any(|(v, _)| v == &ver_new) {
        return Err(format!(
            "{}: phiên bản `{}@{}` đã tồn tại trong registry — không ghi đè; xoá thủ công archive/index nếu cố ý phát lại",
            vis_diag::code(706),
            dg.name,
            dg.version
        ));
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_arc = arc_p.with_extension(format!("tar.gz.tmp-{}-{stamp}", std::process::id()));
    ghi_co_sync(&tmp_arc, &dg.bytes)
        .map_err(|e| format!("không ghi được `{}`: {e}", tmp_arc.display()))?;
    std::fs::rename(&tmp_arc, &arc_p).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_arc);
        format!("không ghi được `{}`: {e}", arc_p.display())
    })?;
    dong_bo_cha(&arc_p);
    let mut kv = vec![
        (Value::Str("version".into()), Value::Str(dg.version.clone())),
        (Value::Str("entry".into()), Value::Str(dg.entry.clone())),
        (Value::Str("deps".into()), deps_v),
        (Value::Str("yanked".into()), Value::Bool(false)),
        (Value::Str("archive".into()), Value::Str(archive_rel)),
        (
            Value::Str("archive_sha256".into()),
            Value::Str(dg.archive_sha256.clone()),
        ),
        (
            Value::Str("tree_sha256".into()),
            Value::Str(dg.tree_sha256.clone()),
        ),
    ];
    if let Some(s) = &dg.sig {
        kv.push((
            Value::Str("signature_ed25519".into()),
            Value::Str(s.clone()),
        ));
    }
    versions.push((ver_new, Value::map(kv)));
    versions.sort_by_key(|a| a.0);
    let mut list = Vec::new();
    for (_, v) in versions {
        list.push(v);
    }
    let root = Value::map(vec![
        (
            Value::Str("format".into()),
            Value::Str("vispkg-sparse2".into()),
        ),
        (Value::Str("name".into()), Value::Str(dg.name.clone())),
        (Value::Str("versions".into()), Value::list(list)),
    ]);
    let mut out = String::new();
    json(&root, false, &mut out);
    out.push('\n');
    let tmp = idx_p.with_extension(format!("json.tmp-{}-{stamp}", std::process::id()));
    ghi_co_sync(&tmp, out.as_bytes())
        .map_err(|e| format!("không ghi được `{}`: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &idx_p).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("không cập nhật được `{}`: {e}", idx_p.display())
    })?;
    dong_bo_cha(&idx_p);
    println!("đã publish {} {} → {}", dg.name, dg.version, reg.display());
    Ok(())
}

fn lay_noi_dung_cho_vendor(cwd: &Path, g: &GoiKhoa) -> Result<GoiNoiDung, String> {
    if let Some(p) = g.source.strip_prefix("path+") {
        let dir = {
            let d = Path::new(p);
            if d.is_absolute() {
                d.to_path_buf()
            } else {
                cwd.join(d)
            }
        };
        return GoiNoiDung::tu_thu_muc(&dir, Some(&g.entry));
    }
    let tree = g.tree_sha256.as_deref().ok_or_else(|| {
        format!(
            "`{}@{}` thiếu tree_sha256 trong vis.lock",
            g.name, g.version
        )
    })?;
    let vendor = cwd.join("vendor").join(format!("{}@{}", g.name, g.version));
    let dir = if vendor.is_dir() {
        vendor
    } else {
        home::duong_kho(&g.name, &g.version, tree)
    };
    if dir.is_dir() {
        store::kiem_thu_muc(&dir, tree, &g.name, &g.version)?;
        let ds = store::liet_ke_tat(&dir)?;
        let mut g2 = GoiNoiDung::tu_thu_muc_da_cai(&dir, &g.name, &g.version, &g.entry)?;
        g2.files.retain(|f| ds.contains(&f.path));
        return Ok(g2);
    }
    let cache_arc = g.archive_sha256.as_deref().map(|a| {
        home::vis_home()
            .join("cache")
            .join("downloads")
            .join(format!("{a}.tar.gz"))
    });
    if let Some(p) = cache_arc {
        if let Ok(bytes) = std::fs::read(&p) {
            if let Some(a) = &g.archive_sha256 {
                let thuc = archive::sha256_hex(&bytes);
                if &thuc != a {
                    return Err(format!(
                        "{}: `{}@{}` archive_sha256 lệch vis.lock khi vendor",
                        vis_diag::code(707),
                        g.name,
                        g.version
                    ));
                }
            }
            let map = archive::boc_thu_muc_goc(archive::giai_tar_gz(&bytes)?);
            let g2 = GoiNoiDung::tu_tar(&map, &g.name, &g.version, Some(&g.entry))?;
            if g2.tree_sha256 != *tree {
                return Err(format!(
                    "{}: `{}@{}` tree_sha256 lệch khi vendor",
                    vis_diag::code(707),
                    g.name,
                    g.version
                ));
            }
            return Ok(g2);
        }
    }
    Err(format!(
        "thiếu gói `{}@{}` trong Global Store hay `vendor/` — chạy `vis sync` trước",
        g.name, g.version
    ))
}

fn lenh_vendor(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg vendor")?;
    if !tc.pos.is_empty() {
        return Err(format!("`vendor` không nhận đối số — {}", dung()));
    }
    if tc.dry_run {
        return Err("`pkg vendor --dry-run` chưa hỗ trợ — bỏ `--dry-run`".to_string());
    }
    let cwd = goc_du_an()?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    let out_dir = {
        let o = tc.out.clone().unwrap_or_else(|| "vendor".to_string());
        if Path::new(&o).is_absolute() {
            std::path::PathBuf::from(o)
        } else {
            cwd.join(o)
        }
    };
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("không tạo được `{}`: {e}", out_dir.display()))?;
    let mut n = 0usize;
    for g in &khoa.goi {
        let nd = lay_noi_dung_cho_vendor(&cwd, g)?;
        let dest = out_dir.join(format!("{}@{}", g.name, g.version));
        if dest.exists() {
            let _ = store::xoa_cay(&dest);
        }
        std::fs::create_dir_all(&dest)
            .map_err(|e| format!("không tạo được `{}`: {e}", dest.display()))?;
        for f in &nd.files {
            let p = dest.join(&f.path);
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)
                    .map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
            }
            std::fs::write(&p, f.noi_dung.as_bytes())
                .map_err(|e| format!("không ghi được `{}`: {e}", p.display()))?;
        }
        let tree = g.tree_sha256.as_deref().unwrap_or(&nd.tree_sha256);
        std::fs::write(dest.join(".vis-tree.sha256"), format!("{tree}\n"))
            .map_err(|e| format!("không ghi được `.vis-tree.sha256`: {e}"))?;
        n += 1;
    }
    println!("đã vendor {n} gói vào {}", out_dir.display());
    Ok(())
}

fn lenh_outdated(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "pkg outdated")?;
    if !tc.pos.is_empty() {
        return Err(format!("`outdated` không nhận đối số — {}", dung()));
    }
    let cwd = goc_du_an()?;
    let da = nguon::doc_du_an(&cwd)?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    let keys = gop_trust_keys(&da.root, &tc.keys)?;
    let mut diffs: Vec<(String, String, String)> = Vec::new();
    let mut up_to_date: Vec<(String, String)> = Vec::new();
    let mut skipped: Vec<(String, String, String)> = Vec::new();
    for g in &khoa.goi {
        let Some(base_raw) = g.source.strip_prefix("registry+") else {
            skipped.push((g.name.clone(), g.version.clone(), g.source.clone()));
            continue;
        };
        let base = nguon::chuan_hoa_registry(base_raw, &cwd)?;
        let mut cat = nguon::Catalog::moi(cwd.clone(), base.clone(), net);
        cat.trust_keys = keys.clone();
        cat.require_sig = tc.require_sig;
        cat.allow_unsigned_local = tc.allow_unsigned;
        cat.offline = tc.offline;
        let ds = cat.liet_ke(&g.name, &NguonChiDinh::Registry(base.clone()))?;
        let cur = Version::parse(&g.version).map_err(|e| format!("version hỏng: {e}"))?;
        let comp = super::resolver::compat_major(&cur);
        let newest = ds
            .iter()
            .filter(|m| !m.yanked && super::resolver::compat_major(&m.version) == comp)
            .map(|m| m.version)
            .max();
        match newest {
            Some(v) if v > cur => diffs.push((g.name.clone(), g.version.clone(), v.to_string())),
            _ => up_to_date.push((g.name.clone(), g.version.clone())),
        }
    }
    if tc.json {
        let mut s = String::from("{\"outdated\":[");
        for (i, (n, c, m)) in diffs.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"current\":\"{}\",\"latest\":\"{}\"}}",
                crate::json_esc::esc(n),
                crate::json_esc::esc(c),
                crate::json_esc::esc(m)
            ));
        }
        s.push_str("],\"up_to_date\":[");
        for (i, (n, c)) in up_to_date.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"current\":\"{}\"}}",
                crate::json_esc::esc(n),
                crate::json_esc::esc(c)
            ));
        }
        s.push_str("],\"skipped\":[");
        for (i, (n, c, src)) in skipped.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"current\":\"{}\",\"source\":\"{}\"}}",
                crate::json_esc::esc(n),
                crate::json_esc::esc(c),
                crate::json_esc::esc(src)
            ));
        }
        s.push_str("]}");
        println!("{s}");
        return Ok(());
    }
    for (n, c, m) in &diffs {
        println!("{n} {c} -> {m}");
    }
    for (n, c) in &up_to_date {
        println!("{n} {c} (mới nhất)");
    }
    for (n, c, src) in &skipped {
        println!("{n} {c} (bỏ qua: nguồn {src})");
    }
    Ok(())
}

fn lenh_keygen(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg keygen")?;
    if !tc.pos.is_empty() {
        return Err(format!("`keygen` không nhận đối số — {}", dung()));
    }
    if tc.dry_run {
        return Err("`pkg keygen --dry-run` chưa hỗ trợ — bỏ `--dry-run`".to_string());
    }
    let dir_raw = tc.out.clone().unwrap_or_else(|| ".".to_string());
    let dir = if Path::new(&dir_raw).is_absolute() {
        std::path::PathBuf::from(&dir_raw)
    } else {
        cwd()?.join(&dir_raw)
    };
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("không tạo được `{}`: {e}", dir.display()))?;
    let (secret, pub_k) =
        pkg_sig::sinh_khoa_ed25519().map_err(|e| format!("{}: {e}", vis_diag::code(708)))?;
    let pub_hex = pkg_sig::hex_ma(&pub_k);
    let sec_p = dir.join("ed25519.key");
    let pub_p = dir.join("ed25519.pub");
    if sec_p.exists() || pub_p.exists() {
        return Err(format!(
            "{}: khoá đã tồn tại trong `{}` — không ghi đè",
            vis_diag::code(708),
            dir.display()
        ));
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts
        .open(&sec_p)
        .map_err(|e| format!("không ghi được `{}`: {e}", sec_p.display()))?;
    f.write_all(&secret)
        .map_err(|e| format!("không ghi được `{}`: {e}", sec_p.display()))?;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pub_p)
        .and_then(|mut f| f.write_all(format!("{pub_hex}\n").as_bytes()))
        .map_err(|e| format!("không ghi được `{}`: {e}", pub_p.display()))?;
    println!("đã sinh khoá Ed25519 trong {}", dir.display());
    println!("public key: {pub_hex}");
    println!("secret: {}", sec_p.display());
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st898_dong_goi_an_bi_mat_va_tar_gz() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d = std::env::temp_dir().join(format!("vis-pkg-cam-{}-{stamp}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let ghi = |rel: &str, s: &str| {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, s).unwrap();
        };
        ghi(
            "vis.toml",
            "[package]\nname = \"secret\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\n",
        );
        ghi("src/lib.vis", "pub fn f() -> int:\n    1\n");
        ghi(".env", "TOKEN=bi-mat\n");
        ghi(".env.local", "KEY=bi-mat\n");
        ghi("keys/ed25519.key", "bi-mat\n");
        ghi("out.tar.gz", "artifact\n");
        let dg = dong_goi(&d, &TuyChon::default()).expect("dong_goi");
        let map = archive::giai_tar_gz(&dg.bytes).unwrap();
        assert!(map.contains_key("vis.toml") && map.contains_key("src/lib.vis"));
        for te in [".env", ".env.local", "keys/ed25519.key", "out.tar.gz"] {
            assert!(!map.contains_key(te), "không được đóng `{te}`");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
