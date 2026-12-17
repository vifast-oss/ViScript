// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-404c (ADR-011 Pha 2)** — update, self update/uninstall, cache clean.

use crate::{archive, home, manifest, net, settings, sha, sig, store};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// **ST-1264** — ghi cache/kênh nguyên tử, từ chối đích symlink để không ghi xuyên link.
fn ghi_cache_an_toan(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    vis_core::host::fsio::ghi_tep_atomic_voi_quyen(path, data, None, true, true)
}

/// **ST-835 (`VD-860`)** — tên kênh hợp lệ cho `visup update` (không phải số phiên bản).
pub fn la_ten_kenh(spec: &str) -> bool {
    matches!(spec, "stable" | "beta" | "nightly")
}

pub fn cmd_update(args: &[String]) -> ExitCode {
    let mut spec: Option<String> = None;
    let mut dist_server: Option<String> = None;
    let mut keys: Vec<String> = Vec::new();
    let mut allow_unsigned = false;
    let mut allow_downgrade = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--allow-unsigned" => allow_unsigned = true,
            "--allow-downgrade" => allow_downgrade = true,
            "--dist-server" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --dist-server thiếu URL");
                    return ExitCode::from(2);
                }
                dist_server = Some(args[i].clone());
            }
            "--key" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --key thiếu giá trị");
                    return ExitCode::from(2);
                }
                keys.push(args[i].clone());
            }
            s if s.starts_with('-') => {
                eprintln!("visup: cờ không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
            s => {
                if spec.is_none() {
                    spec = Some(s.to_string());
                } else {
                    eprintln!("visup: tham số thừa `{s}`");
                    return ExitCode::from(2);
                }
            }
        }
        i += 1;
    }
    let home = match home::vis_home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let st = settings::Settings::load(&settings::settings_path(&home)).unwrap_or_default();
    let spec = spec.unwrap_or_else(|| {
        st.default_toolchain
            .clone()
            .unwrap_or_else(|| "stable".to_string())
    });
    // `update` nhận tên kênh; nếu default là số phiên bản đã cài thì idempotent (không 404).
    if !la_ten_kenh(&spec) {
        match store::verify_installed(&home, &spec) {
            Ok(_) => {
                println!("visup: {spec} đã cài và là bản hiện tại (idempotent)");
                return ExitCode::SUCCESS;
            }
            Err(_) => {
                eprintln!(
                    "visup: `update` chỉ nhận tên kênh (`stable`, `beta`, `nightly`) — chưa cài `{spec}`; dùng `visup install {spec}`"
                );
                return ExitCode::from(2);
            }
        }
    }
    let spec_resolved = match crate::resolve::giai_kenh(&home, &spec) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let server = dist_server.unwrap_or_else(|| net::dist_server(&st));
    let keys = sig::thu_thap_khoa(&keys);

    // **ST-887**: tải + xác minh manifest qua một đường chung (resolver, kênh, chữ ký).
    let channel_name = spec.clone();
    let manifest = match tai_manifest(&spec, &server, &keys, allow_unsigned) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    // F5: chặn hạ cấp kênh theo baseline toolchain mặc định (fail-closed khi có mốc).
    if !allow_downgrade {
        if let Some(cur) = st.default_toolchain.as_deref() {
            if manifest::la_version_hop_le(cur) && manifest::la_ha_cap(&manifest.version, cur) {
                eprintln!(
                    "visup: từ chối hạ cấp kênh `{}` từ {cur} xuống {} (dùng --allow-downgrade nếu thật sự cần)",
                    spec, manifest.version
                );
                return ExitCode::from(1);
            }
        }
    }
    let target = home::host_target();
    let t = match manifest.targets.get(target) {
        Some(t) => t,
        None => {
            eprintln!(
                "visup: channel `{}` không có target `{target}`",
                manifest.channel
            );
            return ExitCode::from(1);
        }
    };

    // Idempotent: đã cài đúng version của kênh ⇒ chỉ làm mới channels/<ten>.
    if store::verify_installed(&home, &manifest.version).is_ok() {
        let ch_dir = home.join("channels");
        let _ = std::fs::create_dir_all(&ch_dir);
        let data = format!("{}\n", manifest.version);
        let _ = ghi_cache_an_toan(&ch_dir.join(&spec), data.as_bytes());
        println!("visup: {} đã là bản mới nhất ({})", spec, manifest.version);
        return ExitCode::SUCCESS;
    }
    // S2: kiểm phòng thủ tên archive từ manifest.
    if let Err(e) = net::kiem_ten_archive_an_toan(&t.vis.file) {
        eprintln!("{e}");
        return ExitCode::from(1);
    }
    let downloads = home.join("downloads");
    if let Err(e) = home::dam_bao_thu_muc(&downloads) {
        eprintln!("{e}");
        return ExitCode::from(1);
    }
    let archive_path = downloads.join(&t.vis.file);

    // S7: tái sử dụng cache hợp lệ.
    let mut dung_cache = false;
    if archive_path.is_file() {
        let size_ok = t.vis.size == 0
            || std::fs::metadata(&archive_path)
                .map(|m| m.len() == t.vis.size)
                .unwrap_or(false);
        if size_ok {
            if let Ok(got) = sha::sha256_file(&archive_path) {
                if got.eq_ignore_ascii_case(&t.vis.sha256) {
                    dung_cache = true;
                }
            }
        }
    }

    if !dung_cache {
        let ar_resp = match net::get(&t.vis.url) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(1);
            }
        };
        if ar_resp.status != 200 {
            eprintln!("visup: tải archive thất bại: HTTP {}", ar_resp.status);
            return ExitCode::from(1);
        }
        if ar_resp.body.len() as u64 != t.vis.size && t.vis.size != 0 {
            eprintln!(
                "visup: kích thước archive không khớp (mong {}, có {})",
                t.vis.size,
                ar_resp.body.len()
            );
            return ExitCode::from(1);
        }
        let got_sha = sha256_bytes(&ar_resp.body);
        if !got_sha.eq_ignore_ascii_case(&t.vis.sha256) {
            eprintln!(
                "visup: SHA-256 archive không khớp (mong {}, có {got_sha})",
                t.vis.sha256
            );
            return ExitCode::from(1);
        }
        if let Err(e) = ghi_cache_an_toan(&archive_path, &ar_resp.body) {
            eprintln!("visup: không ghi cache `{}`: {e}", archive_path.display());
            return ExitCode::from(1);
        }
    }

    let ver = manifest.version.clone();
    match store::install_from_archive(&home, &ver, &archive_path, true) {
        Ok(info) => {
            // cập nhật channel
            let ch_dir = home.join("channels");
            let _ = std::fs::create_dir_all(&ch_dir);
            let ch_path = ch_dir.join(&channel_name);
            let data = format!("{ver}\n");
            let _ = ghi_cache_an_toan(&ch_path, data.as_bytes());
            // nếu spec là default channel, cũng ok; giữ default như cũ
            let _ = spec_resolved;
            println!(
                "visup: đã cập nhật {channel_name} -> {ver} ({})",
                info.target
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

/// Tải + xác minh manifest kênh v2 (`stable` hoặc version cụ thể).
pub fn tai_manifest(
    spec: &str,
    dist_server: &str,
    keys: &[String],
    allow_unsigned: bool,
) -> Result<net::ChannelManifest, String> {
    // **ST-1221 (VD-927)**: tiền-kiểm neo trước mọi truy cập mạng — không khoá và không
    // --allow-unsigned tường minh ⇒ fail-closed (không dò .sig, không tải gì cả).
    sig::kiem_neo_manifest(keys, allow_unsigned).map_err(|e| e.0)?;
    let mut da_thu: Vec<String> = Vec::new();
    let mut ok: Option<(String, Vec<u8>)> = None;
    for url in net::ung_vien_manifest(dist_server, spec) {
        da_thu.push(url.clone());
        match net::get(&url)? {
            r if r.status == 200 => {
                ok = Some((url, r.body));
                break;
            }
            _ => {}
        }
    }
    let (url, body) = ok.ok_or_else(|| {
        format!(
            "visup: tải channel manifest thất bại cho `{spec}` (đã thử: {})",
            da_thu.join(", ")
        )
    })?;
    if !keys.is_empty() {
        let sig_url = format!("{url}.sig");
        let sig_resp = net::get_gioi_han(&sig_url, 64 * 1024)?;
        if sig_resp.status != 200 {
            let hint = if sig_resp.status == 404 {
                " (bản phát hành có thể chưa ký)"
            } else {
                ""
            };
            return Err(format!(
                "visup: tải chữ ký channel thất bại: HTTP {}{hint}",
                sig_resp.status
            ));
        }
        // **ST-1221**: trần 64 KiB cho chữ ký mạng (như đường `--from-file`); bản tải tổng
        // vẫn có trần vận chuyển riêng ở tầng net.
        if sig_resp.body.len() > 64 * 1024 {
            return Err("visup: chữ ký channel vượt trần 64 KiB (fail-closed)".to_string());
        }
        let sig_content = String::from_utf8_lossy(&sig_resp.body).to_string();
        sig::xac_minh_ed25519(keys, &sig_content, &body).map_err(|e| e.0)?;
    }
    let m = net::parse_channel_manifest(&String::from_utf8_lossy(&body))?;
    if keys.is_empty() {
        eprintln!("visup: cảnh báo: manifest chưa xác minh Ed25519 (--allow-unsigned) — chỉ tin qua HTTPS và SHA-256 trong manifest");
    }
    if la_ten_kenh(spec) {
        if m.channel != spec {
            return Err(format!(
                "visup: channel manifest khai channel `{}` ≠ `{spec}`",
                m.channel
            ));
        }
    } else {
        let want = spec.strip_prefix('v').unwrap_or(spec);
        if m.channel != "stable" || m.version != want {
            return Err(format!(
                "visup: channel manifest khai channel/version `{}`/`{}` ≠ `stable`/`{want}`",
                m.channel, m.version
            ));
        }
    }
    Ok(m)
}

/// Cài online một kênh/phiên bản `vis` từ `visup-channel2`; trả version đã cài.
pub fn cai_online(
    home: &Path,
    spec: &str,
    dist_server: &str,
    keys: &[String],
    allow_unsigned: bool,
) -> Result<String, String> {
    let st = settings::Settings::load(&settings::settings_path(home)).unwrap_or_default();
    let manifest = tai_manifest(spec, dist_server, keys, allow_unsigned)?;
    if store::verify_installed(home, &manifest.version).is_ok() {
        let ch = home.join("channels");
        let _ = std::fs::create_dir_all(&ch);
        if la_ten_kenh(spec) {
            let data = format!("{}\n", manifest.version);
            let _ = ghi_cache_an_toan(&ch.join(spec), data.as_bytes());
        }
        if st.default_toolchain.is_none() {
            let mut st2 = st.clone();
            st2.default_toolchain = Some(manifest.version.clone());
            let _ = st2.save(&settings::settings_path(home));
        }
        return Ok(manifest.version);
    }
    let target = home::host_target();
    let t = manifest
        .targets
        .get(target)
        .ok_or_else(|| format!("visup: channel `{spec}` không có target `{target}`"))?;
    net::kiem_ten_archive_an_toan(&t.vis.file)?;
    net::kiem_url_an_toan(&t.vis.url)?;
    let downloads = home.join("downloads");
    home::dam_bao_thu_muc(&downloads)?;
    let archive_path = downloads.join(&t.vis.file);
    let mut dung_cache = false;
    if archive_path.is_file() {
        let size_ok = t.vis.size == 0
            || std::fs::metadata(&archive_path)
                .map(|m| m.len() == t.vis.size)
                .unwrap_or(false);
        if size_ok {
            if let Ok(got) = sha::sha256_file(&archive_path) {
                if got.eq_ignore_ascii_case(&t.vis.sha256) {
                    dung_cache = true;
                }
            }
        }
    }
    if !dung_cache {
        let ar = net::get(&t.vis.url)?;
        if ar.status != 200 {
            return Err(format!("visup: tải archive thất bại: HTTP {}", ar.status));
        }
        if t.vis.size != 0 && ar.body.len() as u64 != t.vis.size {
            return Err(format!(
                "visup: kích thước archive không khớp (mong {}, có {})",
                t.vis.size,
                ar.body.len()
            ));
        }
        let got = sha256_bytes(&ar.body);
        if !got.eq_ignore_ascii_case(&t.vis.sha256) {
            return Err(format!(
                "visup: SHA-256 archive không khớp (mong {}, có {got})",
                t.vis.sha256
            ));
        }
        ghi_cache_an_toan(&archive_path, &ar.body)
            .map_err(|e| format!("visup: không ghi cache `{}`: {e}", archive_path.display()))?;
    }
    store::install_from_archive(home, &manifest.version, &archive_path, true)?;
    if la_ten_kenh(spec) {
        let ch = home.join("channels");
        let _ = std::fs::create_dir_all(&ch);
        let data = format!("{}\n", manifest.version);
        let _ = ghi_cache_an_toan(&ch.join(spec), data.as_bytes());
    }
    if st.default_toolchain.is_none() {
        let mut st2 = st.clone();
        st2.default_toolchain = Some(manifest.version.clone());
        let _ = st2.save(&settings::settings_path(home));
    }
    Ok(manifest.version)
}

fn sha256_bytes(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b);
    let d = h.finalize();
    let mut s = String::new();
    for x in d {
        use std::fmt::Write;
        let _ = write!(s, "{x:02x}");
    }
    s
}

pub fn cmd_self(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("visup: thiếu lệnh con cho `self` (update|uninstall)");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "update" => cmd_self_update(&args[1..]),
        "uninstall" => cmd_self_uninstall(&args[1..]),
        other => {
            eprintln!("visup: self lệnh không hỗ trợ `{other}`");
            ExitCode::from(2)
        }
    }
}

fn cmd_self_update(args: &[String]) -> ExitCode {
    let mut from_file: Option<PathBuf> = None;
    let mut url: Option<String> = None;
    let mut sha256_want: Option<String> = None;
    let mut sig_path: Option<PathBuf> = None;
    let mut dist_server: Option<String> = None;
    let mut keys: Vec<String> = Vec::new();
    let mut allow_unsigned = false;
    let mut allow_downgrade = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--allow-unsigned" => allow_unsigned = true,
            "--allow-downgrade" => allow_downgrade = true,
            "--from-file" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --from-file thiếu đường dẫn");
                    return ExitCode::from(2);
                }
                from_file = Some(PathBuf::from(&args[i]));
            }
            "--url" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --url thiếu URL");
                    return ExitCode::from(2);
                }
                url = Some(args[i].clone());
            }
            "--sha256" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --sha256 thiếu giá trị");
                    return ExitCode::from(2);
                }
                sha256_want = Some(args[i].clone());
            }
            "--sig" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --sig thiếu đường dẫn");
                    return ExitCode::from(2);
                }
                sig_path = Some(PathBuf::from(&args[i]));
            }
            "--key" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --key thiếu giá trị");
                    return ExitCode::from(2);
                }
                keys.push(args[i].clone());
            }
            "--dist-server" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --dist-server thiếu URL");
                    return ExitCode::from(2);
                }
                dist_server = Some(args[i].clone());
            }
            s if s.starts_with('-') => {
                eprintln!("visup: cờ không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
            s => {
                eprintln!("visup: tham số thừa `{s}`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    if from_file.is_some() && url.is_some() {
        eprintln!("visup: chỉ dùng một trong --from-file hoặc --url");
        return ExitCode::from(2);
    }
    let khoa_tuong_minh = sig::khoa_tuong_minh(&keys);
    let khoa_nhung = sig::khoa_nhung_hop_le();
    let keys = sig::thu_thap_khoa(&keys);
    let co_sha = sha256_want
        .as_deref()
        .map(str::trim)
        .is_some_and(|s| !s.is_empty());
    if co_sha {
        let s = sha256_want.as_deref().unwrap_or("").trim();
        if !sha::la_hex64(s) {
            eprintln!("visup: --sha256 phải là 64 ký tự hex");
            return ExitCode::from(2);
        }
    }
    let data: Vec<u8> = if let Some(ref p) = from_file {
        // VD-927/ST-1213: --from-file cần neo toàn vẹn --sha256 hoặc --key(+.sig);
        // --sig đơn lẻ không tính là neo. Chặn trước khi đọc tệp (fail-closed, exit 2).
        // F3 (B1): khoá nhúng không chặn đường tay có --sha256 tường minh; khoá tường minh vẫn bắt .sig.
        if khoa_tuong_minh.is_empty() && !co_sha {
            eprintln!(
                "visup: self update --from-file cần --sha256 hoặc --key/VISUP_DIST_KEY (fail-closed)"
            );
            return ExitCode::from(2);
        }
        let b = match archive::doc_tong_co_tran(p, net::GIOI_HAN_TAI as u64) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("visup: không đọc `{}`: {e}", p.display());
                return ExitCode::from(1);
            }
        };
        // S3: --from-file kèm --key/VISUP_DIST_KEY tường minh bắt buộc xác minh Ed25519 (fail-closed).
        // F3 (B1): có --sha256 tường minh thì cho phép bỏ .sig (cảnh báo nếu có khoá nhúng).
        if !khoa_tuong_minh.is_empty() {
            let sp = sig_path
                .clone()
                .unwrap_or_else(|| PathBuf::from(format!("{}.sig", p.display())));
            let sig_content = match archive::doc_chuoi_co_tran(&sp, 64 * 1024) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!(
                        "visup: cần chữ ký `{}` để xác minh --from-file (fail-closed): {e}",
                        sp.display()
                    );
                    return ExitCode::from(1);
                }
            };
            if let Err(e) = sig::xac_minh_ed25519(&keys, &sig_content, &b) {
                eprintln!("{e}");
                return ExitCode::from(1);
            }
        } else if co_sha && !khoa_nhung.is_empty() {
            eprintln!("visup: cảnh báo: dùng --sha256 làm neo cho self update --from-file (bỏ qua kiểm .sig khoá nhúng)");
        } else if !khoa_nhung.is_empty() && !co_sha {
            eprintln!(
                "visup: self update --from-file cần --sha256 <64-hex> hoặc --key/VISUP_DIST_KEY kèm .sig (fail-closed; build có khoá nhúng)"
            );
            return ExitCode::from(2);
        }
        b
    } else if let Some(u) = url {
        // F3 (B1): khoá tường minh => bắt buộc .sig. Có --sha256 tường minh (không khoá tường minh)
        // => cho phép pin sha256, bỏ .sig. Chỉ khoá nhúng mà không sha256 => fail-closed.
        if !khoa_tuong_minh.is_empty() {
            let sig_url = format!("{u}.sig");
            let sig_resp = match net::get_gioi_han(&sig_url, 64 * 1024) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(1);
                }
            };
            if sig_resp.status != 200 {
                eprintln!("visup: tải chữ ký thất bại: HTTP {}", sig_resp.status);
                return ExitCode::from(1);
            }
            let resp = match net::get(&u) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(1);
                }
            };
            if resp.status != 200 {
                eprintln!("visup: tải self update thất bại: HTTP {}", resp.status);
                return ExitCode::from(1);
            }
            let sig_content = String::from_utf8_lossy(&sig_resp.body).to_string();
            if let Err(e) = sig::xac_minh_ed25519(&keys, &sig_content, &resp.body) {
                eprintln!("{e}");
                return ExitCode::from(1);
            }
            resp.body
        } else {
            // VD-927: --url không khóa tường minh bắt buộc --sha256 ngoài băng
            // (fail-closed, chặn trước khi tải). Có khóa tường minh ⇒ nhánh trên đã verify {url}.sig.
            if !co_sha {
                eprintln!(
                    "visup: self update --url cần --sha256 hoặc --key/VISUP_DIST_KEY (fail-closed)"
                );
                return ExitCode::from(2);
            }
            if !khoa_nhung.is_empty() {
                eprintln!("visup: cảnh báo: dùng --sha256 làm neo cho self update --url (bỏ qua kiểm .sig khoá nhúng)");
            }
            let resp = match net::get(&u) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(1);
                }
            };
            if resp.status != 200 {
                eprintln!("visup: tải self update thất bại: HTTP {}", resp.status);
                return ExitCode::from(1);
            }
            resp.body
        }
    } else {
        let home = match home::vis_home() {
            Ok(h) => h,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
        let st = settings::Settings::load(&settings::settings_path(&home)).unwrap_or_default();
        let dist = dist_server.unwrap_or_else(|| net::dist_server(&st));
        let manifest = match tai_manifest("stable", &dist, &keys, allow_unsigned) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(1);
            }
        };
        // F5: chặn hạ cấp self-update (baseline = phiên bản visup đang chạy).
        if !allow_downgrade {
            let cur = env!("CARGO_PKG_VERSION");
            if manifest::la_ha_cap(&manifest.version, cur) {
                eprintln!(
                    "visup: từ chối hạ cấp self update từ {cur} xuống {} (dùng --allow-downgrade nếu thật sự cần)",
                    manifest.version
                );
                return ExitCode::from(1);
            }
        }
        let target = home::host_target();
        let Some(t) = manifest.targets.get(target) else {
            eprintln!("visup: channel `stable` không có target `{target}`");
            return ExitCode::from(1);
        };
        let resp = match net::get(&t.visup.url) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(1);
            }
        };
        if resp.status != 200 {
            eprintln!("visup: tải self update thất bại: HTTP {}", resp.status);
            return ExitCode::from(1);
        }
        if t.visup.size != 0 && resp.body.len() as u64 != t.visup.size {
            eprintln!(
                "visup: kích thước self update không khớp (mong {}, có {})",
                t.visup.size,
                resp.body.len()
            );
            return ExitCode::from(1);
        }
        let got = sha256_bytes(&resp.body);
        if !got.eq_ignore_ascii_case(&t.visup.sha256) {
            eprintln!(
                "visup: SHA-256 self update không khớp (mong {}, có {got})",
                t.visup.sha256
            );
            return ExitCode::from(1);
        }
        // **ST-887**: `tai_manifest` đã xác minh chữ ký manifest (khi có khoá) và
        // sha256/size trong manifest đã ký là neo tin cậy — không đòi thêm `.sig` asset.
        resp.body
    };

    if let Some(want) = sha256_want {
        let got = sha256_bytes(&data);
        if !got.eq_ignore_ascii_case(want.trim()) {
            eprintln!(
                "visup: SHA-256 self update không khớp (mong {}, có {got})",
                want.trim()
            );
            return ExitCode::from(1);
        }
    }

    let cur = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("visup: không xác định current_exe: {e}");
            return ExitCode::from(1);
        }
    };
    let parent = cur.parent().unwrap_or(Path::new("."));
    let tmp = match settings::ghi_tmp_create_new(parent, "vis-self-tmp", &data, 0o755) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("visup: không ghi được tệp tạm: {e}");
            return ExitCode::from(1);
        }
    };
    let old = cur.with_extension("old");
    // Windows: rename running exe to .old first
    if cur.exists() {
        let _ = std::fs::remove_file(&old);
        if let Err(e) = std::fs::rename(&cur, &old) {
            let _ = std::fs::remove_file(&tmp);
            eprintln!("visup: không đổi tên binary cũ sang .old: {e}");
            return ExitCode::from(1);
        }
    }
    if let Err(e) = std::fs::rename(&tmp, &cur) {
        let _ = std::fs::rename(&old, &cur);
        let _ = std::fs::remove_file(&tmp);
        eprintln!("visup: không thay thế binary: {e}");
        return ExitCode::from(1);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&cur, std::fs::Permissions::from_mode(0o755));
    }
    if let Ok(home) = home::vis_home() {
        let _ = store::sync_shim(&home);
    }
    println!("visup: đã tự cập nhật {}", cur.display());
    ExitCode::SUCCESS
}

fn cmd_self_uninstall(args: &[String]) -> ExitCode {
    let mut yes = false;
    for a in args {
        match a.as_str() {
            "--yes" => yes = true,
            s if s.starts_with('-') => {
                eprintln!("visup: cờ không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
            s => {
                eprintln!("visup: tham số thừa `{s}`");
                return ExitCode::from(2);
            }
        }
    }
    if !yes {
        eprintln!(
            "visup: `self uninstall` sẽ xoá visup khỏi hệ thống; chạy lại với --yes để xác nhận"
        );
        return ExitCode::from(2);
    }
    let home = match home::vis_home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    // S3: guard an toàn - không được xoá / hoặc $HOME/%USERPROFILE%.
    let home_canon = std::fs::canonicalize(&home).unwrap_or_else(|_| home.clone());
    let la_goc = home_canon == Path::new("/");
    let la_home_user = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .and_then(|p| std::fs::canonicalize(&p).ok())
        .map(|p| p == home_canon)
        .unwrap_or(false)
        || std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .and_then(|p| std::fs::canonicalize(&p).ok())
            .map(|p| p == home_canon)
            .unwrap_or(false);
    if la_goc || la_home_user {
        eprintln!(
            "visup: từ chối self uninstall trên đường dẫn nguy hiểm `{}`",
            home.display()
        );
        return ExitCode::from(1);
    }

    // Dọn sạch nội dung visup trong home.
    for sub in ["toolchains", "channels", "downloads", "tmp"] {
        let p = home.join(sub);
        if p.exists() {
            let _ = std::fs::remove_dir_all(&p);
        }
    }
    let _ = std::fs::remove_file(home.join("settings.toml"));
    let shim = home.join("bin").join(home::vis_bin_name());
    let _ = std::fs::remove_file(&shim);

    // S3: CHỈ xoá/đổi tên .old cho current_exe() khi nó nằm trong home/bin.
    let cur = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("visup: không xác định current_exe: {e}");
            return ExitCode::from(1);
        }
    };
    let cur_canon = std::fs::canonicalize(&cur).unwrap_or_else(|_| cur.clone());
    let bin_canon = std::fs::canonicalize(home.join("bin")).unwrap_or_else(|_| home.join("bin"));
    let trong_home_bin = cur_canon.starts_with(&bin_canon);
    if trong_home_bin {
        #[cfg(windows)]
        {
            let old = cur.with_extension("old");
            let _ = std::fs::remove_file(&old);
            let _ = std::fs::rename(&cur, &old);
            println!("visup: đã gỡ (binary cũ đổi tên .old): {}", cur.display());
        }
        #[cfg(not(windows))]
        {
            let _ = std::fs::remove_file(&cur);
            println!("visup: đã gỡ {}", cur.display());
        }
    } else {
        println!(
            "visup: đã dọn dữ liệu visup tại `{}` (giữ nguyên binary ngoài home/bin: {})",
            home.display(),
            cur.display()
        );
    }
    ExitCode::SUCCESS
}

pub fn cmd_cache(args: &[String]) -> ExitCode {
    if args.is_empty() || args[0] != "clean" {
        eprintln!("visup: dùng `visup cache clean`");
        return ExitCode::from(2);
    }
    if args.len() > 1 {
        eprintln!("visup: cache clean không nhận tham số thêm");
        return ExitCode::from(2);
    }
    let home = match home::vis_home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    for sub in ["downloads", "tmp"] {
        let p = home.join(sub);
        if p.exists() {
            if let Err(e) = std::fs::remove_dir_all(&p) {
                eprintln!("visup: không xoá `{}`: {e}", p.display());
                return ExitCode::from(1);
            }
        }
        let _ = std::fs::create_dir_all(&p);
    }
    println!("visup: đã dọn cache (downloads/, tmp/)");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::ghi_cache_an_toan;

    #[test]
    fn st1264_ghi_cache_tu_choi_symlink_va_giu_nan_nhan() {
        let d = std::env::temp_dir().join(format!("visup-cache-sym-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let regular = d.join("cache.bin");
        ghi_cache_an_toan(&regular, b"mot").unwrap();
        ghi_cache_an_toan(&regular, b"hai").unwrap();
        assert_eq!(std::fs::read(&regular).unwrap(), b"hai");
        #[cfg(unix)]
        {
            let victim = d.join("victim.txt");
            std::fs::write(&victim, b"VICTIM").unwrap();
            let link = d.join("link.bin");
            std::os::unix::fs::symlink(&victim, &link).unwrap();
            assert!(ghi_cache_an_toan(&link, b"DOC").is_err());
            assert_eq!(std::fs::read(&victim).unwrap(), b"VICTIM");
            assert!(std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink());
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
