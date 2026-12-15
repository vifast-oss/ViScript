// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-949** — lõi đóng gói gói nguồn (`pack`/`publish`): lọc include/exclude, ký hợp đồng,
//! tạo `tar.gz` + băm cây. Tách khỏi `lenh_kho.rs` để giữ R1.

use std::collections::BTreeMap;
use std::path::Path;

use vis_loader::lock_meta::chuan_hoa;

use super::archive;
use super::lenh::TuyChon;
use super::store::{self, GoiNoiDung};
use super::vis_toml::{doc_toml_co_tran, parse_vis_toml, DepToml, VisToml};
use crate::pkg_sig;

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

pub(super) struct DongGoi {
    pub(super) bytes: Vec<u8>,
    pub(super) name: String,
    pub(super) version: String,
    pub(super) entry: String,
    pub(super) deps: BTreeMap<String, DepToml>,
    pub(super) archive_sha256: String,
    pub(super) tree_sha256: String,
    pub(super) sig: Option<String>,
}

fn ky_hop_dong(tc: &TuyChon, msg: &[u8]) -> Result<Option<String>, String> {
    let Some(p) = &tc.sign_key else {
        return Ok(None);
    };
    // **ST-1076**: khoá hợp lệ ≤64 byte — đọc qua helper có trần 1 MiB + kiểm tệp thường
    // để FIFO/thiết bị không treo và không nạp cả tệp khổng lồ vào RAM.
    let raw = super::sparse::doc_bytes_gioi_han(Path::new(p), 1024 * 1024).map_err(|e| {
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
    // **ST-1013**: mở rộng chặn bí mật phổ biến (.envrc, *.key, *.pem, khoá SSH).
    ten == ".env"
        || ten.starts_with(".env.")
        || ten == ".envrc"
        || ten.ends_with(".key")
        || ten.ends_with(".pem")
        || matches!(ten, "id_rsa" | "id_ed25519" | "id_ecdsa" | "id_dsa")
}

pub(super) fn dong_goi(cwd: &Path, tc: &TuyChon) -> Result<DongGoi, String> {
    let toml_p = cwd.join("vis.toml");
    let src = doc_toml_co_tran(&toml_p).map_err(|e| format!("không đọc được `vis.toml`: {e}"))?;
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
        let raw = store::doc_tep_co_tran(&cwd.join(&rel), archive::MAX_TAR)
            .map_err(|e| format!("không đọc được `{rel}`: {e}"))?;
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
        // **ST-1013**: mở rộng mẫu bí mật phổ biến.
        ghi(".envrc", "export TOKEN=bi-mat\n");
        ghi("keys/private.pem", "bi-mat\n");
        ghi("cert.key", "bi-mat\n");
        ghi("id_rsa", "bi-mat\n");
        let dg = dong_goi(&d, &TuyChon::default()).expect("dong_goi");
        let map = archive::giai_tar_gz(&dg.bytes).unwrap();
        assert!(map.contains_key("vis.toml") && map.contains_key("src/lib.vis"));
        for te in [
            ".env",
            ".env.local",
            ".envrc",
            "keys/ed25519.key",
            "keys/private.pem",
            "cert.key",
            "id_rsa",
            "out.tar.gz",
        ] {
            assert!(!map.contains_key(te), "không được đóng `{te}`");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1056_dong_goi_tu_choi_tep_qua_tran_som() {
        let d = std::env::temp_dir().join(format!("vis-pkg-tran-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).unwrap();
        std::fs::write(
            d.join("vis.toml"),
            "[package]\nname = \"big\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\n",
        )
        .unwrap();
        std::fs::write(d.join("src/lib.vis"), "pub fn f() -> int:\n    1\n").unwrap();
        let f = std::fs::File::create(d.join("big.bin")).unwrap();
        f.set_len(archive::MAX_TAR as u64 + 1).unwrap();
        drop(f);
        let e = match dong_goi(&d, &TuyChon::default()) {
            Ok(_) => panic!("phải từ chối tệp quá trần"),
            Err(e) => e,
        };
        assert!(e.contains("vượt trần"), "{e}");
        assert!(!e.contains("tổng kích thước"), "{e}");
        let _ = std::fs::remove_dir_all(&d);
    }
    #[cfg(unix)]
    #[test]
    fn st1076_ky_hop_dong_tu_choi_fifo_va_khoa_qua_tran() {
        let d = std::env::temp_dir().join(format!("vis-pkg-1076-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let fifo = d.join("key.fifo");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        let tc = TuyChon {
            sign_key: Some(fifo.display().to_string()),
            ..TuyChon::default()
        };
        let e = ky_hop_dong(&tc, b"msg").unwrap_err();
        assert!(e.contains("tệp thường"), "{e}");
        assert!(e.contains("VS0708"), "{e}");
        let lon = d.join("key.lon");
        let f = std::fs::File::create(&lon).unwrap();
        f.set_len(1024 * 1024 + 1).unwrap();
        drop(f);
        let tc2 = TuyChon {
            sign_key: Some(lon.display().to_string()),
            ..TuyChon::default()
        };
        let e2 = ky_hop_dong(&tc2, b"msg").unwrap_err();
        assert!(e2.contains("vượt trần"), "{e2}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
