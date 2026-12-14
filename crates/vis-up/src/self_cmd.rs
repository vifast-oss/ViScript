// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-404c (ADR-011 Pha 2)** — update, self update/uninstall, cache clean.

use crate::{home, net, settings, sha, sig, store};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// **ST-835 (`VD-860`)** — tên kênh hợp lệ cho `visup update` (không phải số phiên bản).
fn la_ten_kenh(spec: &str) -> bool {
    matches!(spec, "stable" | "beta" | "nightly")
}

pub fn cmd_update(args: &[String]) -> ExitCode {
    let mut spec: Option<String> = None;
    let mut dist_server: Option<String> = None;
    let mut keys: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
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
    let home = match home::visup_home() {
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
    // **ST-835 (`VD-860`)** — `update` chỉ hiểu **tên kênh**; số phiên bản (`0.5.0`) hay
    // `default_toolchain` dạng version sẽ ghép `channel-0.5.0.json` ⇒ HTTP 404 khó hiểu.
    // Chặn sớm, exit 2, chỉ rõ cách dùng thay thế.
    if !la_ten_kenh(&spec) {
        eprintln!(
            "visup: `update` chỉ nhận tên kênh (`stable`, `beta`, `nightly`) — không nhận số phiên bản `{spec}`"
        );
        eprintln!(
            "visup: để ghim bản cụ thể: `visup toolchain install {spec}` rồi `visup default {spec}` (không dùng `visup update`)"
        );
        return ExitCode::from(2);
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

    // tải channel manifest
    let channel_name = spec.clone();
    let manifest_url = format!(
        "{}/channel-{}.json",
        server.trim_end_matches('/'),
        channel_name
    );
    let resp = match net::get(&manifest_url) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    if resp.status != 200 {
        eprintln!("visup: tải channel manifest thất bại: HTTP {}", resp.status);
        return ExitCode::from(1);
    }
    let manifest_bytes = resp.body.clone();
    if !keys.is_empty() {
        let sig_url = format!("{manifest_url}.sig");
        let sig_resp = match net::get(&sig_url) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(1);
            }
        };
        if sig_resp.status != 200 {
            eprintln!(
                "visup: tải chữ ký channel thất bại: HTTP {}",
                sig_resp.status
            );
            return ExitCode::from(1);
        }
        let sig_content = String::from_utf8_lossy(&sig_resp.body).to_string();
        if let Err(e) = sig::xac_minh_ed25519(&keys, &sig_content, &manifest_bytes) {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    }

    let manifest = match net::parse_channel_manifest(&String::from_utf8_lossy(&manifest_bytes)) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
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

    // S2: kiểm phòng thủ tên archive từ manifest.
    if let Err(e) = net::kiem_ten_archive_an_toan(&t.archive) {
        eprintln!("{e}");
        return ExitCode::from(1);
    }
    let downloads = home.join("downloads");
    if let Err(e) = home::dam_bao_thu_muc(&downloads) {
        eprintln!("{e}");
        return ExitCode::from(1);
    }
    let archive_path = downloads.join(&t.archive);

    // S7: tái sử dụng cache hợp lệ.
    let mut dung_cache = false;
    if archive_path.is_file() {
        let size_ok = t.size == 0
            || std::fs::metadata(&archive_path)
                .map(|m| m.len() == t.size)
                .unwrap_or(false);
        if size_ok {
            if let Ok(got) = sha::sha256_file(&archive_path) {
                if got.eq_ignore_ascii_case(&t.sha256) {
                    dung_cache = true;
                }
            }
        }
    }

    if !dung_cache {
        let ar_resp = match net::get(&t.url) {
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
        if ar_resp.body.len() as u64 != t.size && t.size != 0 {
            eprintln!(
                "visup: kích thước archive không khớp (mong {}, có {})",
                t.size,
                ar_resp.body.len()
            );
            return ExitCode::from(1);
        }
        let got_sha = sha256_bytes(&ar_resp.body);
        if !got_sha.eq_ignore_ascii_case(&t.sha256) {
            eprintln!(
                "visup: SHA-256 archive không khớp (mong {}, có {got_sha})",
                t.sha256
            );
            return ExitCode::from(1);
        }
        if let Err(e) = std::fs::write(&archive_path, &ar_resp.body) {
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
            let _ = std::fs::write(&ch_path, format!("{ver}\n"));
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
    let mut keys: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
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
    let keys = sig::thu_thap_khoa(&keys);
    let data: Vec<u8> = if let Some(ref p) = from_file {
        let b = match std::fs::read(p) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("visup: không đọc `{}`: {e}", p.display());
                return ExitCode::from(1);
            }
        };
        // S3: --from-file kèm --key/VISUP_DIST_KEY bắt buộc xác minh Ed25519 (fail-closed).
        if !keys.is_empty() {
            let sp = sig_path
                .clone()
                .unwrap_or_else(|| PathBuf::from(format!("{}.sig", p.display())));
            let sig_content = match std::fs::read_to_string(&sp) {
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
        }
        b
    } else if let Some(u) = url {
        if !keys.is_empty() {
            let sig_url = format!("{u}.sig");
            let sig_resp = match net::get(&sig_url) {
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
        eprintln!("visup: cần --from-file <path> hoặc --url <url>");
        return ExitCode::from(2);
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
    let tmp = parent.join(format!(".visup-self-tmp-{}", std::process::id()));
    if let Err(e) = std::fs::write(&tmp, &data) {
        eprintln!("visup: không ghi tệp tạm `{}`: {e}", tmp.display());
        return ExitCode::from(1);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
    }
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
    if let Ok(home) = home::visup_home() {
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
    let home = match home::visup_home() {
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
    let home = match home::visup_home() {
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
