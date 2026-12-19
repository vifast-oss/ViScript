// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — helper TAP/fix/stdin của `vis check` tách cơ cấu từ `check.rs`.
use super::*;

/// **ST-870 (ADR-025)** — dịch chẩn đoán theo mã + `MsgId`; khi không có `MsgId` vẫn dùng
/// câu ngắn của mã theo ngôn ngữ (không rơi về tiếng Việt), còn `Vi` giữ nguyên fallback.
pub(super) fn dich_ma_theo_lang(
    ma: &str,
    msg_id: Option<vis_diag::MsgId>,
    args: &[String],
    lang: Lang,
    fallback: &str,
) -> String {
    match vis_diag::lookup_str(ma) {
        Some(code) => vis_diag::render_chi_tiet(code, msg_id, args, lang, fallback),
        None => fallback.to_string(),
    }
}

/// Dòng TAP `not ok` + **đúng một** dòng chẩn đoán — dùng chung cho đường tệp và `--stdin`
/// (nhờ vậy `-` in y hệt một tệp, chỉ khác tên).
pub(super) fn dong_not_ok(n: usize, path: &str, d: &ChanDoanCheck, lang: vis_diag::Lang) -> String {
    // ST-25: chẩn đoán ở tệp phụ ⇒ dòng `not ok` nêu `tệp:dòng:cột` (TAP đúng tệp).
    let them = if d.phu.is_empty() {
        String::new()
    } else {
        format!(" ({}:{}:{})", d.phu, d.line, d.col)
    };
    // Lỗi **đọc tệp** giữ nguyên định dạng cũ: `# không đọc được: …` (không mã).
    let msg = dich_ma_theo_lang(
        d.ma,
        d.msg_id,
        d.args.as_deref().unwrap_or(&[]),
        lang,
        &d.msg,
    );
    let la_loi_doc =
        d.msg_id == Some(vis_diag::MsgId::IoReadError) || d.msg.starts_with("không đọc được");
    let dong = if la_loi_doc {
        msg
    } else {
        dong_chan_doan(d.ma, d.line, d.col, &msg)
    };
    format!("not ok {n} - {path}{them}\n# {dong}\n")
}

/// **VD-269**: `vis check --stdin` — đọc **toàn bộ** UTF-8 từ stdin, kiểm như một tệp script
/// tên hiển thị `-` qua cùng đường [`check_stdin`]/[`check_all_stdin`]. Không nhận tệp/đối số;
/// `--syntax`, `--no-extern`, `--json` vẫn được tôn trọng. Thoát 0 sạch / 1 có chẩn đoán /
/// 2 dùng sai, lỗi đọc hoặc stdin **không phải UTF-8**.
pub(super) fn run_check_stdin(
    con_lai: &[&String],
    cho_ngoai: bool,
    kiem_kieu: bool,
    json_ra: bool,
    sarif_ra: bool,
    with_help: bool,
    lang: Lang,
) -> ExitCode {
    if let Some(bad) = con_lai.iter().find(|a| a.starts_with('-')) {
        eprintln!("vis check: không hỗ trợ cờ `{bad}` khi dùng --stdin");
        return usage_check();
    }
    if let Some(a) = con_lai.first() {
        eprintln!("vis check: --stdin không nhận đối số `{a}` (không nhận tệp)");
        return usage_check();
    }
    let raw = match crate::cli::fmt::doc_stdin_bytes(crate::cli::fmt::TRAN_STDIN_BYTES) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("vis check: không đọc được stdin: {e}");
            return ExitCode::from(2);
        }
    };
    let src = match String::from_utf8(raw) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("vis check: stdin không phải UTF-8 hợp lệ");
            return ExitCode::from(2);
        }
    };
    if json_ra || sarif_ra {
        let kq = check_all_stdin(&src, cho_ngoai, kiem_kieu);
        if sarif_ra {
            return xuat_check_sarif(&[kq], lang);
        }
        return xuat_check_json(&[kq], with_help, lang);
    }
    let mut tap = String::from("TAP version 13\n1..1\n");
    let (dong, failed) = match check_stdin(&src, cho_ngoai, kiem_kieu, lang) {
        Ok(()) => ("ok 1 - -\n".to_string(), false),
        Err(d) => (dong_not_ok(1, "-", &d, lang), true),
    };
    tap.push_str(&dong);
    if !xuat_stdout(&tap) {
        return ExitCode::from(2);
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// **ST-751a (VD-785)** / **ST-754a (VD-788)** — `vis check --fix [--dry-run] <tệp…>`:
/// áp `Diagnostic.suggestion` (B5c/`VD-764`) vào **mọi tệp của chương trình** (tệp chính + module
/// được `use`). Chỉ sửa khi văn bản đang là NFC/LF (span byte trỏ vào văn bản đã chuẩn hoá).
/// Mỗi tệp: sắp theo offset, bỏ gợi ý chồng lấn, áp từ phải sang trái. `--dry-run` không ghi,
/// thoát 1 nếu còn gợi ý; áp xong kiểm lại tệp chính và in TAP còn lại.
pub(super) fn sua_mot_tep(
    hien: &str,
    abs: &str,
    mut sua: Vec<(&GoiYSua, usize, usize)>,
    bam_goc: &str,
    dry_run: bool,
    lang: vis_diag::Lang,
) -> Result<usize, String> {
    let raw = crate::cli::fmt::doc_tep_chuoi(
        std::path::Path::new(abs),
        crate::cli::fmt::TRAN_STDIN_BYTES,
    )
    .map_err(|e| format!("không đọc được `{hien}`: {e}"))?;
    if raw.contains("\r\n") || vis_syntax::lex::normalize_source(&raw) != raw {
        return Err(format!(
            "`{hien}` không ở dạng NFC/LF — không sửa để tránh lệch vị trí"
        ));
    }
    // **ST-1039**: tệp đổi giữa chẩn đoán và ghi ⇒ từ chối để không áp offset cũ.
    if vis_loader::lock_meta::bam(&raw) != bam_goc {
        return Err(format!(
            "`{hien}` đã thay đổi sau khi chẩn đoán — chạy lại `vis check --fix`"
        ));
    }
    sua.retain(|(_, a, b)| {
        a <= b && *b <= raw.len() && raw.is_char_boundary(*a) && raw.is_char_boundary(*b)
    });
    sua.sort_by_key(|(_, a, _)| *a);
    let mut giu: Vec<(&GoiYSua, usize, usize)> = Vec::new();
    let mut cuoi = 0usize;
    for (g, a, b) in sua {
        if a >= cuoi {
            cuoi = b;
            giu.push((g, a, b));
        }
    }
    if giu.is_empty() {
        return Ok(0);
    }
    if dry_run {
        let dong = match lang {
            Lang::Vi => format!("vis check --fix: {hien}: {} gợi ý sẽ sửa", giu.len()),
            Lang::En => format!(
                "vis check --fix: {hien}: {} suggestion(s) would be applied",
                giu.len()
            ),
            Lang::Ja => format!(
                "vis check --fix: {hien}: {} 件の提案を適用します",
                giu.len()
            ),
            Lang::Zh => format!("vis check --fix: {hien}: 将应用 {} 条建议", giu.len()),
            Lang::Ko => format!("vis check --fix: {hien}: 제안 {}개를 적용합니다", giu.len()),
        };
        eprintln!("{dong}");
        for (g, _, _) in &giu {
            let tieu_de = vis_diag::dich_tieu_de_goi_y(&g.title, lang);
            eprintln!("  {}:{} {} -> {}", g.line, g.col, tieu_de, g.replacement);
        }
        return Ok(giu.len());
    }
    let mut moi = raw;
    for (g, a, b) in giu.iter().rev() {
        moi.replace_range(*a..*b, &g.replacement);
    }
    crate::cli::fmt::ghi_tep_nguyen_tu(std::path::Path::new(abs), moi.as_bytes())
        .map_err(|e| format!("không ghi được `{hien}`: {e}"))?;
    let xong = match lang {
        Lang::Vi => format!("vis check --fix: {hien}: đã sửa {} gợi ý", giu.len()),
        Lang::En => format!(
            "vis check --fix: {hien}: applied {} suggestion(s)",
            giu.len()
        ),
        Lang::Ja => format!(
            "vis check --fix: {hien}: {} 件の提案を適用しました",
            giu.len()
        ),
        Lang::Zh => format!("vis check --fix: {hien}: 已应用 {} 条建议", giu.len()),
        Lang::Ko => format!(
            "vis check --fix: {hien}: 제안 {}개를 적용했습니다",
            giu.len()
        ),
    };
    eprintln!("{xong}");
    Ok(giu.len())
}

pub(super) fn run_check_fix_voi_lang(
    args: &[&String],
    cho_ngoai: bool,
    kiem_kieu: bool,
    dry_run: bool,
    lang: vis_diag::Lang,
) -> ExitCode {
    let mut tap = String::from("TAP version 13\n");
    tap.push_str(&format!("1..{}\n", args.len()));
    let mut failed = false;
    let mut dung_sai = false;
    for (i, path) in args.iter().enumerate() {
        let kq = check_all(path.as_str(), cho_ngoai, kiem_kieu);
        let mut tong = 0usize;
        for tep in &kq.files {
            let mut sua: Vec<(&GoiYSua, usize, usize)> = Vec::new();
            for d in &kq.diags {
                let rel = if d.phu.is_empty() {
                    kq.files[0].rel.as_str()
                } else {
                    d.phu.as_str()
                };
                if rel != tep.rel {
                    continue;
                }
                if let Some(g) = &d.suggestion {
                    if g.start <= g.end {
                        sua.push((g, g.start, g.end));
                    }
                }
            }
            if sua.is_empty() {
                continue;
            }
            match sua_mot_tep(&tep.hien, &tep.abs, sua, &tep.bam_goc, dry_run, lang) {
                Ok(n) => tong += n,
                Err(msg) => {
                    eprintln!("vis check --fix: {msg}");
                    dung_sai = true;
                }
            }
        }
        if tong > 0 && dry_run {
            let ghi_chu = match lang {
                Lang::Vi => format!("# có {tong} gợi ý sửa (--fix để áp dụng)"),
                Lang::En => format!("# {tong} fix suggestion(s) (use --fix to apply)"),
                Lang::Ja => format!("# {tong} 件の修正提案 (適用するには --fix)"),
                Lang::Zh => format!("# 有 {tong} 条修复建议（使用 --fix 应用）"),
                Lang::Ko => format!("# 수정 제안 {tong}개 (--fix로 적용)"),
            };
            tap.push_str(&format!("not ok {} - {path}\n{ghi_chu}\n", i + 1));
            failed = true;
        } else {
            let (dong, f) = match check_mode(path.as_str(), cho_ngoai, kiem_kieu, lang) {
                Ok(()) => (format!("ok {} - {path}\n", i + 1), false),
                Err(d) => (dong_not_ok(i + 1, path, &d, lang), true),
            };
            tap.push_str(&dong);
            failed |= f;
        }
    }
    if !xuat_stdout(&tap) {
        return ExitCode::from(2);
    }
    if dung_sai {
        ExitCode::from(2)
    } else if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
