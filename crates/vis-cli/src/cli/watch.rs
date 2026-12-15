// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-704 (VD-755)** — `vis watch`: chạy lại `check`/`test`/`run` khi tệp/thư mục đổi.
//!
//! Polling metadata (không thêm dependency, không `unsafe`): băm đường dẫn + `mtime` + kích
//! thước của tệp, và metadata thư mục để bắt tệp mới/xoá. Khi fingerprint đổi, chờ thêm một
//! nhịp cho ổn định (debounce) rồi chạy lại **cùng binary `vis`** với tham số ban đầu.
//!
//! `--once` chạy đúng một lần rồi trả mã thoát của lệnh con — dùng cho CI/test, không vòng lặp.
//! Mọi thông báo của watcher đi **stderr**; stdout là của chương trình con (giữ parity).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, UNIX_EPOCH};

const POLL_MAC_DINH_MS: u64 = 300;
const POLL_TOI_THIEU_MS: u64 = 50;
const TOI_DA_TEP: usize = 20_000;
const SAU_TOI_DA: usize = 32;

struct CauHinh {
    mode: String,
    path: PathBuf,
    poll: Duration,
    once: bool,
    extra: Vec<String>,
}

fn usage_text() -> String {
    format!(
        "dùng: vis watch [--poll <ms>] [--once] <check|run|test> <tệp|thư mục> [-- <đối số>]\n  \
         --poll <ms>  chu kỳ quét, mặc định {POLL_MAC_DINH_MS}, tối thiểu {POLL_TOI_THIEU_MS}\n  \
         --once       chạy một lần rồi thoát (CI/test), không theo dõi\n  \
         test nhận thư mục; check/run cần tệp\n"
    )
}

fn usage() -> ExitCode {
    eprint!("{}", usage_text());
    ExitCode::from(2)
}

pub(crate) fn usage_ok() -> ExitCode {
    print!("{}", usage_text());
    ExitCode::SUCCESS
}

fn parse(args: &[String]) -> Result<CauHinh, ExitCode> {
    let mut poll_ms = POLL_MAC_DINH_MS;
    let mut once = false;
    let mut mode: Option<String> = None;
    let mut path: Option<PathBuf> = None;
    let mut extra: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--poll" => {
                let Some(v) = args.get(i + 1).and_then(|s| s.parse::<u64>().ok()) else {
                    eprintln!("vis watch: `--poll` cần số mili-giây");
                    return Err(ExitCode::from(2));
                };
                if v < POLL_TOI_THIEU_MS {
                    eprintln!("vis watch: `--poll` tối thiểu {POLL_TOI_THIEU_MS} ms");
                    return Err(ExitCode::from(2));
                }
                poll_ms = v;
                i += 2;
            }
            "--once" => {
                once = true;
                i += 1;
            }
            "--" => {
                extra.extend(args[i + 1..].iter().cloned());
                break;
            }
            a if a.starts_with('-') => {
                eprintln!("vis watch: không hỗ trợ cờ `{a}`");
                return Err(usage());
            }
            a => {
                if mode.is_none() {
                    mode = Some(a.to_string());
                } else if path.is_none() {
                    path = Some(PathBuf::from(a));
                } else {
                    eprintln!("vis watch: tham số thừa `{a}`");
                    return Err(usage());
                }
                i += 1;
            }
        }
    }
    let Some(mode) = mode else {
        return Err(usage());
    };
    if !matches!(mode.as_str(), "check" | "run" | "test") {
        eprintln!("vis watch: lệnh `{mode}` không hỗ trợ (dùng check|run|test)");
        return Err(ExitCode::from(2));
    }
    let Some(path) = path else {
        return Err(usage());
    };
    if !path.exists() {
        eprintln!("vis watch: không thấy `{}`", path.display());
        return Err(ExitCode::from(2));
    }
    // **ST-708 (VD-759)**: `check`/`run` của `vis` nhận **tệp**, không nhận thư mục; chỉ `test`
    // nhận thư mục. Chặn sớm thay vì để lệnh con báo `VS0201 không đọc được` khó hiểu.
    if mode != "test" && path.is_dir() {
        eprintln!(
            "vis watch: `{mode}` cần tệp, không nhận thư mục `{}` (dùng `test` cho thư mục)",
            path.display()
        );
        return Err(ExitCode::from(2));
    }
    Ok(CauHinh {
        mode,
        path,
        poll: Duration::from_millis(poll_ms),
        once,
        extra,
    })
}

fn bam_meta(p: &Path, md: &std::fs::Metadata, h: &mut impl Hasher) {
    p.to_string_lossy().hash(h);
    md.len().hash(h);
    let mtime = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    mtime.hash(h);
    md.is_dir().hash(h);
}

/// **ST-1092** — gom tối đa `ngan_sach` mục rồi sắp theo tên: chặn `collect` cả thư mục
/// khổng lồ vượt trần 20.000 trong khi giữ nguyên kết quả khi thư mục dưới trần.
fn gom_muc(rd: std::fs::ReadDir, ngan_sach: usize) -> Vec<std::fs::DirEntry> {
    let mut muc: Vec<_> = rd.filter_map(Result::ok).take(ngan_sach).collect();
    muc.sort_by_key(|e| e.file_name());
    muc
}

fn quet(dir: &Path, sau: usize, h: &mut impl Hasher, dem: &mut usize) {
    if sau > SAU_TOI_DA || *dem >= TOI_DA_TEP {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let muc = gom_muc(rd, TOI_DA_TEP.saturating_sub(*dem));
    for e in muc {
        if *dem >= TOI_DA_TEP {
            break;
        }
        let ten = e.file_name();
        let ten = ten.to_string_lossy();
        if matches!(ten.as_ref(), "target" | ".git" | ".vis" | "node_modules") {
            continue;
        }
        // **ST-1098**: không đi theo symlink (tránh vòng/ra ngoài gốc, cùng quy ước ST-1017).
        let Ok(ft) = e.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let p = e.path();
        let Ok(md) = e.metadata() else {
            continue;
        };
        *dem += 1;
        bam_meta(&p, &md, h);
        if md.is_dir() {
            quet(&p, sau + 1, h, dem);
        }
    }
}

/// Băm trạng thái tệp (hoặc cả cây thư mục, tối đa [`TOI_DA_TEP`] mục).
pub(crate) fn fingerprint(root: &Path) -> u64 {
    let mut h = DefaultHasher::new();
    let Ok(md) = std::fs::metadata(root) else {
        "khong-doc-duoc".hash(&mut h);
        return h.finish();
    };
    if md.is_file() {
        bam_meta(root, &md, &mut h);
    } else {
        let mut dem = 0;
        quet(root, 0, &mut h, &mut dem);
    }
    h.finish()
}

fn chay_con(cfg: &CauHinh) -> ExitCode {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("vis"));
    let mut c = Command::new(exe);
    c.arg(&cfg.mode).arg(&cfg.path);
    if !cfg.extra.is_empty() {
        // Đối số sau `--` là của **chương trình** (quan trọng với `run`); `vis` yêu cầu `--`.
        c.arg("--");
        for a in &cfg.extra {
            c.arg(a);
        }
    }
    c.stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    match c.status() {
        Ok(s) => ExitCode::from(s.code().unwrap_or(101).clamp(0, 255) as u8),
        Err(e) => {
            eprintln!("vis watch: không chạy được `vis {}`: {e}", cfg.mode);
            ExitCode::from(2)
        }
    }
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    let cfg = match parse(args) {
        Ok(c) => c,
        Err(code) => return code,
    };
    if cfg.once {
        return chay_con(&cfg);
    }
    eprintln!(
        "[watch] vis {} {} (poll {} ms) — Ctrl-C để dừng",
        cfg.mode,
        cfg.path.display(),
        cfg.poll.as_millis()
    );
    // Chụp fingerprint **trước** lần chạy đầu: nếu người dùng sửa tệp trong lúc lệnh con
    // đang chạy, vòng lặp vẫn thấy khác và chạy lại (tránh race "lấy mốc sau khi đã sửa").
    let mut last = fingerprint(&cfg.path);
    let _ = chay_con(&cfg);
    loop {
        std::thread::sleep(cfg.poll);
        let cur = fingerprint(&cfg.path);
        if cur == last {
            last = cur;
            continue;
        }
        // Debounce: chờ fingerprint ổn định một nhịp trước khi chạy lại.
        let mut stable = cur;
        loop {
            std::thread::sleep(cfg.poll);
            let next = fingerprint(&cfg.path);
            if next == stable {
                break;
            }
            stable = next;
        }
        last = stable;
        eprintln!("[watch] thay đổi — chạy lại");
        let _ = chay_con(&cfg);
    }
}

#[cfg(test)]
mod tests {
    use super::{fingerprint, gom_muc, parse};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tam(tag: &str) -> std::path::PathBuf {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!("vis-watch-{tag}-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn fingerprint_doi_khi_noi_dung_doi() {
        let d = tam("fp");
        let f = d.join("a.vis");
        std::fs::write(&f, "fn main():\n    print(1)\n").unwrap();
        let a = fingerprint(&f);
        std::fs::write(&f, "fn main():\n    print(22)\n").unwrap();
        let b = fingerprint(&f);
        assert_ne!(a, b, "đổi nội dung/kích thước phải đổi fingerprint");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fingerprint_bat_tep_moi_trong_thu_muc() {
        let d = tam("dir");
        let a = fingerprint(&d);
        std::fs::write(d.join("moi.vis"), "fn main():\n    ()\n").unwrap();
        let b = fingerprint(&d);
        assert_ne!(a, b, "tệp mới phải đổi fingerprint");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn st1092_gom_muc_ton_trong_ngan_sach_va_sap_ten() {
        let d = tam("gom");
        for ten in ["h", "b", "f", "a", "g", "c", "e", "d"] {
            std::fs::write(d.join(ten), "x").unwrap();
        }
        let rd = std::fs::read_dir(&d).unwrap();
        let muc = gom_muc(rd, 5);
        assert_eq!(muc.len(), 5);
        let ten: Vec<String> = muc
            .iter()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert!(
            ten.windows(2).all(|w| w[0] <= w[1]),
            "phải sắp tên: {ten:?}"
        );
        assert_eq!(gom_muc(std::fs::read_dir(&d).unwrap(), 0).len(), 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn st1098_fingerprint_bo_qua_symlink() {
        let d = tam("sym");
        let ngoai = tam("sym-ngoai");
        let f = d.join("a.vis");
        std::fs::write(&f, "x").unwrap();
        std::os::unix::fs::symlink(&ngoai, d.join("lien-ket")).unwrap();
        let a = fingerprint(&d);
        std::fs::write(ngoai.join("moi.vis"), "doi noi dung").unwrap();
        let b = fingerprint(&d);
        assert_eq!(
            a, b,
            "thay đổi đích symlink ngoài gốc không được đổi fingerprint"
        );
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&ngoai);
    }

    #[test]
    fn parse_chan_co_sai() {
        assert!(parse(&["--poll".into(), "10".into(), "check".into(), "x".into()]).is_err());
        assert!(parse(&["build".into(), "x".into()]).is_err());
        assert!(parse(&["check".into()]).is_err());
    }
}
