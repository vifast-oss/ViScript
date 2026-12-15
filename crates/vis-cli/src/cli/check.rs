// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-116b**: `vis check` (TAP + `--json`) — tách nguyên khối từ `main.rs`, không đổi hành vi.
//! **VD-269**: thêm `--stdin` — kiểm bộ đệm UTF-8 từ stdin như một tệp script tên `-`.

use crate::*;
use std::process::ExitCode;
use vis_diag::{long_help, Lang};

fn usage_check_text() -> String {
    let mut s = String::new();
    s.push_str("dùng: vis check [--syntax] [--no-extern] [--json [--with-help]] [--lang vi|en|ja|zh|ko] <tệp…> | vis check --fix [--dry-run] <tệp…> | vis check --stdin [--syntax] [--no-extern] [--json [--with-help]] [--lang vi|en|ja|zh|ko]");
    s.push('\n');
    s.push_str("  --stdin: đọc UTF-8 từ stdin, kiểm như một tệp script tên `-`; không nhận tệp; thoát 0 (sạch) / 1 (có chẩn đoán) / 2 (dùng sai, không đọc được hoặc không phải UTF-8)");
    s.push('\n');
    s.push_str(
        "  --with-help (chỉ với --json): thêm cause/fix cho 59 mã; --lang vi|en|ja|zh|ko chọn ngôn ngữ (mặc định vi, hoặc VIS_LANG/[diagnostics].lang trong vis.toml)",
    );
    s.push('\n');
    s.push_str("  --fix [--dry-run]: áp gợi ý sửa của chương trình (tệp chính + module; cần NFC/LF); --dry-run chỉ liệt kê, thoát 1 nếu còn gợi ý; không đi với --json/--stdin");
    s.push('\n');
    s
}

fn usage_check() -> ExitCode {
    eprint!("{}", usage_check_text());
    ExitCode::from(2)
}

pub(crate) fn usage_check_ok() -> ExitCode {
    print!("{}", usage_check_text());
    ExitCode::SUCCESS
}

/// Kết quả kiểm **một** tệp: `Ok(())` sạch, `Err(<mã> <dòng>:<cột> <thông điệp>)` hoặc
/// `Err(không đọc được: …)`. Chỉ trả **một** chẩn đoán (lọc tầng như `dong_chan_doan`).
/// Chẩn đoán của `vis check` cho một tệp (ST-25: có thể đến từ tệp **phụ**).
struct ChanDoanCheck {
    ma: &'static str,
    line: u32,
    col: u32,
    msg: String,
    /// Tệp phụ (rỗng nếu chẩn đoán ở tệp chính).
    phu: String,
    /// **ST-110**: `"error"` hoặc `"warning"` (lấy từ `vis_diag::Code.severity`).
    severity: &'static str,
    /// **ST-741 (VD-775)**: gợi ý sửa máy đọc được, đã quy về `dòng:cột` 1-based của **tệp chứa
    /// chẩn đoán** (span gợi ý thường hẹp hơn span chẩn đoán, vd tên phương thức).
    /// Box giữ `Err` nhỏ (clippy `result_large_err`) — cùng lý do `Diagnostic.suggestion`.
    suggestion: Option<Box<GoiYSua>>,
    /// **ST-825**: mẫu câu đa ngữ (giữ nguyên khi `lang = vi`). `args` boxed để `Result`
    /// không phình (`clippy::result_large_err`).
    msg_id: Option<vis_diag::MsgId>,
    args: Option<Box<[String]>>,
}

/// **ST-741 (VD-775)** — gợi ý sửa đã quy về toạ độ dòng/cột để `check --json` phát ra.
struct GoiYSua {
    title: String,
    replacement: String,
    line: u32,
    col: u32,
    /// Kết thúc **exclusive** (cột ngay sau ký tự cuối), cùng quy ước LSP.
    end_line: u32,
    end_col: u32,
    /// Offset byte trong **văn bản đã chuẩn hoá** của tệp chứa chẩn đoán — dùng cho `check --fix`.
    start: usize,
    end: usize,
}

/// **ST-756a (VD-790)** — gợi ý chèn `use std/<m>` khi gặp `VS0301` dạng
/// "module `std.<m>` chưa được `use`". Mẫu thông điệp do `vis-types` sinh (có test khoá mẫu);
/// nếu mẫu đổi, chỉ mất gợi ý, không đổi chẩn đoán. Chèn sau khối dòng trống/chú thích `#` đầu tệp.
fn goi_y_use_std(
    d: &vis_syntax::Diagnostic,
    rel: &str,
    loaded: &modules::Loaded,
) -> Option<GoiYSua> {
    if d.code.short != "VS0301" {
        return None;
    }
    let i = d.message.find("module `std.")?;
    let sau = &d.message[i + "module `std.".len()..];
    let j = sau.find('`')?;
    let m = &sau[..j];
    if m.is_empty()
        || !m
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        || !d.message.contains("chưa được `use`")
    {
        return None;
    }
    // **ST-868 (VD-894)**: dùng HIR (`HItem::Use`) thay vì so chuỗi dòng — nhận đúng
    // `use std: fs, ...`, danh sách `,`, khối thụt lề và `as`.
    let da_co = loaded
        .hir
        .items
        .iter()
        .zip(loaded.item_rel.iter())
        .any(|(it, r)| {
            r == rel
                && matches!(
                    it,
                    vis_hir::HItem::Use(u)
                        if u.mode == vis_hir::hir::UseMode::Namespace
                            && u.path.first().map(String::as_str) == Some("std")
                            && u.path.get(1).map(String::as_str) == Some(m)
                )
        });
    if da_co {
        return None;
    }
    let text = loaded.files.iter().find(|f| f.rel == rel)?.text.as_str();
    let mut off = 0usize;
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        if t.is_empty()
            || t.starts_with('#')
            || t.starts_with("use ")
            || t.starts_with("from ")
            || t.starts_with("pub use ")
            || t.starts_with("pub from ")
        {
            off += line.len();
        } else {
            break;
        }
    }
    let (line, col) = vis_loader::modules::vi_tri(text, vis_syntax::Span::new(off, off));
    Some(GoiYSua {
        title: format!("Thêm `use std/{m}`"),
        replacement: format!("use std/{m}\n"),
        line,
        col,
        end_line: line,
        end_col: col,
        start: off,
        end: off,
    })
}

/// Tệp trong `check --json`: `rel` để khớp chẩn đoán, `hien` để in (tệp chính = đường dẫn đối số).
struct TepJson {
    rel: String,
    hien: String,
    /// **ST-754a (VD-788)**: đường dẫn tuyệt đối để `--fix` sửa cả module được `use`.
    abs: String,
}

/// Kết quả `check_all`: **mọi tệp đã nạp** (chính trước, module theo thứ tự `use`) + chẩn đoán.
struct KetQuaCheck {
    files: Vec<TepJson>,
    diags: Vec<ChanDoanCheck>,
}

/// DFS **tiền tự** theo `deps`: chính trước, rồi module theo thứ tự `use` gặp.
fn thu_tu_nap(
    rel: &str,
    deps: &[(String, Vec<String>)],
    seen: &mut std::collections::BTreeSet<String>,
    out: &mut Vec<String>,
) {
    if !seen.insert(rel.to_string()) {
        return;
    }
    out.push(rel.to_string());
    if let Some((_, con)) = deps.iter().find(|(r, _)| r == rel) {
        for c in con {
            thu_tu_nap(c, deps, seen, out);
        }
    }
}

#[allow(dead_code)] // giữ API cũ (mặc định kiểm kiểu) cho người đọc/tests.
fn check_one_co(path: &str, cho_ngoai: bool) -> Result<(), ChanDoanCheck> {
    check_mode(path, cho_ngoai, true, Lang::Vi)
}

/// **ST-153 (VD-152)**: tên gốc của `path`, tách theo **cả** `/` (Unix) và `\` (Windows).
/// Dùng để so với `rel` của chẩn đoán: sai ở đây thì trên Windows `phu` luôn khác rỗng và bộ lọc
/// `--syntax` (QD §7.4) **giữ** chẩn đoán kiểu. Không đổi hành vi Unix.
fn ten_goc(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// `kiem_kieu = false` ⇒ `--syntax`: chỉ cú pháp/hạ (bỏ `tyck`).
fn check_mode(
    path: &str,
    cho_ngoai: bool,
    kiem_kieu: bool,
    lang: Lang,
) -> Result<(), ChanDoanCheck> {
    if let Err(e) = std::fs::read_to_string(path) {
        return Err(ChanDoanCheck {
            ma: "VS0201",
            line: 1,
            col: 1,
            msg: format!("không đọc được: {e}"),
            phu: String::new(),
            severity: "error",
            suggestion: None,
            msg_id: Some(vis_diag::MsgId::IoReadError),
            args: Some(vec![e.to_string()].into_boxed_slice()),
        });
    }
    let loaded = modules::load_full(path, cho_ngoai, kiem_kieu).map_err(loi_nap)?;
    check_loaded(path, loaded, kiem_kieu, lang)
}

/// **VD-269**: như [`check_mode`] nhưng tệp chính là **bộ đệm stdin** ảo `-` (cùng đường
/// [`modules::load_full_stdin`], không đọc/ghi đĩa).
fn check_stdin(
    text: &str,
    cho_ngoai: bool,
    kiem_kieu: bool,
    lang: Lang,
) -> Result<(), ChanDoanCheck> {
    let loaded = modules::load_full_stdin(text, cho_ngoai, kiem_kieu).map_err(loi_nap)?;
    check_loaded("-", loaded, kiem_kieu, lang)
}

/// Lỗi **cấp API** khi nạp (không phải chẩn đoán ngôn ngữ) ⇒ một dòng `VS0201`.
fn loi_nap(e: modules::LoadError) -> ChanDoanCheck {
    ChanDoanCheck {
        ma: "VS0201",
        line: 1,
        col: 1,
        msg: e.to_string(),
        phu: String::new(),
        severity: "error",
        suggestion: None,
        msg_id: None,
        args: None,
    }
}

/// Phần **sau nạp** dùng chung cho tệp và stdin: in warning mềm, lọc tầng (QD §7.4), trả
/// **một** chẩn đoán đầu tiên. `path` chỉ dùng để tách tệp chính/phụ (`-` cho stdin).
fn check_loaded(
    path: &str,
    loaded: modules::Loaded,
    kiem_kieu: bool,
    lang: Lang,
) -> Result<(), ChanDoanCheck> {
    let la_vish = path.ends_with(".vish");
    // **VD-216 (VD-212, 2026-11-18)**: `VS0111` chết — bỏ bộ lọc chết. Mọi `Severity::Warning`
    // khác (`VS0208` danh sách làm khoá, …) **in** ra stderr nhưng **không** làm đỏ;
    // `VS0107` (tab) vẫn đỏ như cũ (VD-12).
    const MEM: vis_diag::Severity = vis_diag::Severity::Warning;
    let mem = |d: &(String, vis_syntax::Diagnostic)| {
        d.1.code.severity == MEM && d.1.code.short != "VS0107"
    };
    for (r, w) in &loaded.diags {
        if w.code.severity == MEM && w.code.short != "VS0107" {
            let msg = vis_diag::render_chi_tiet(w.code, w.msg_id, &w.args, lang, &w.message);
            eprintln!("{r}:{}:{}: warning {}: {msg}", w.line, w.col, w.code.short);
        }
    }
    let Some((rel, d)) = loaded.diags.iter().find(|x| !mem(x)) else {
        return Ok(());
    };
    let ma = d.code.short;
    let chinh = ten_goc(path);
    let phu = if rel == chinh {
        String::new()
    } else {
        rel.clone()
    };
    // **SỬA KÈM LÝ DO (ST-28)**: `vis check` **mặc định** báo **đúng chẩn đoán đầu** như `vis run`
    // (bỏ bộ lọc `01xx/02xx/07xx` của ST-25 — nó làm hai đường **lệch kết luận**: check xanh trong
    // khi run `VS0412`/`VS0301`). Bộ lọc chỉ còn ở chế độ **`--syntax`** (chỉ parse + cấu trúc
    // module), dùng cho cổng "khối mã trong tài liệu parse được" (QD §7.4).
    if !kiem_kieu {
        let giu = la_vish
            || !phu.is_empty()
            || ma.starts_with("VS01")
            || ma.starts_with("VS02")
            || ma.starts_with("VS06")
            || ma.starts_with("VS07");
        if !giu {
            return Ok(());
        }
    }
    Err(ChanDoanCheck {
        ma,
        line: d.line,
        col: d.col,
        msg: d.message.clone(),
        phu,
        severity: severity_cua(d.code.severity),
        suggestion: None,
        msg_id: d.msg_id,
        args: if d.args.is_empty() {
            None
        } else {
            Some(d.args.clone().into_boxed_slice())
        },
    })
}

/// **ST-110**: ánh xạ **mức** của mã (`vis_diag::Severity`) — không thêm/chia lại sổ mã.
fn severity_cua(s: vis_diag::Severity) -> &'static str {
    match s {
        vis_diag::Severity::Warning => "warning",
        vis_diag::Severity::Error => "error",
    }
}

/// **ST-101**: như [`check_mode`] nhưng trả **mọi** chẩn đoán (giữ thứ tự phát hiện) — cho `--json`.
/// `vis check` TAP vẫn chỉ báo chẩn đoán **đầu** như trước; JSON cần đủ.
fn check_all(path: &str, cho_ngoai: bool, kiem_kieu: bool) -> KetQuaCheck {
    if let Err(e) = std::fs::read_to_string(path) {
        return ket_qua_loi_io(path, e.to_string());
    }
    match modules::load_full(path, cho_ngoai, kiem_kieu) {
        Ok(l) => check_all_loaded(path, l, kiem_kieu),
        Err(e) => ket_qua_loi(path, e.to_string()),
    }
}

/// **VD-269**: như [`check_all`] nhưng tệp chính là **bộ đệm stdin** ảo `-`.
fn check_all_stdin(text: &str, cho_ngoai: bool, kiem_kieu: bool) -> KetQuaCheck {
    match modules::load_full_stdin(text, cho_ngoai, kiem_kieu) {
        Ok(l) => check_all_loaded("-", l, kiem_kieu),
        Err(e) => ket_qua_loi("-", e.to_string()),
    }
}

/// Kết quả lỗi **đọc tệp** ⇒ một `VS0201` kèm `MsgId::IoReadError` để dịch 5 ngôn ngữ.
fn ket_qua_loi_io(path: &str, detail: String) -> KetQuaCheck {
    KetQuaCheck {
        files: vec![TepJson {
            rel: path.to_string(),
            hien: path.to_string(),
            abs: path.to_string(),
        }],
        diags: vec![ChanDoanCheck {
            ma: "VS0201",
            line: 1,
            col: 1,
            msg: format!("không đọc được: {detail}"),
            phu: String::new(),
            severity: "error",
            suggestion: None,
            msg_id: Some(vis_diag::MsgId::IoReadError),
            args: Some(vec![detail].into_boxed_slice()),
        }],
    }
}

/// Kết quả lỗi **cấp API** (không đọc được/nạp được) ⇒ đúng một `VS0201`, khớp đường TAP.
fn ket_qua_loi(path: &str, msg: String) -> KetQuaCheck {
    KetQuaCheck {
        files: vec![TepJson {
            rel: path.to_string(),
            hien: path.to_string(),
            abs: path.to_string(),
        }],
        diags: vec![ChanDoanCheck {
            ma: "VS0201",
            line: 1,
            col: 1,
            msg,
            phu: String::new(),
            severity: "error",
            suggestion: None,
            msg_id: None,
            args: None,
        }],
    }
}

/// Phần **sau nạp** dùng chung cho tệp và stdin: dựng danh sách tệp theo thứ tự nạp + lọc
/// chẩn đoán như [`check_loaded`]. `path` chỉ dùng để hiện tên tệp chính (`-` cho stdin).
fn check_all_loaded(path: &str, loaded: modules::Loaded, kiem_kieu: bool) -> KetQuaCheck {
    // `.vish` có thể có `FileUnit.rel` rỗng ⇒ fallback đúng đường dẫn đối số (không mất chẩn đoán).
    let root = loaded
        .files
        .last()
        .map(|f| f.rel.clone())
        .filter(|r| !r.is_empty())
        // **ST-211 (VD-184)**: cùng luật tách như `ten_goc` (ST-153) — `--syntax` giữ trọn chẩn đoán.
        .unwrap_or_else(|| ten_goc(path).to_string());
    let mut thu_tu = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    thu_tu_nap(&root, &loaded.deps, &mut seen, &mut thu_tu);
    for f in &loaded.files {
        if !seen.contains(&f.rel) {
            thu_tu.push(f.rel.clone());
        }
    }
    let la_vish = path.ends_with(".vish");
    let mut diags = Vec::new();
    for (rel, d) in &loaded.diags {
        let ma = d.code.short;
        let phu = if rel == &root {
            String::new()
        } else {
            rel.clone()
        };
        if !kiem_kieu {
            let giu = la_vish
                || !phu.is_empty()
                || ma.starts_with("VS01")
                || ma.starts_with("VS02")
                || ma.starts_with("VS06")
                || ma.starts_with("VS07");
            if !giu {
                continue;
            }
        }
        let suggestion = match d.suggestion.as_ref() {
            Some(g) => loaded.files.iter().find(|f| &f.rel == rel).map(|f| {
                let text = f.text.as_str();
                let (line, col) = vis_loader::modules::vi_tri(text, g.span);
                let (end_line, end_col) = vis_loader::modules::vi_tri(
                    text,
                    vis_syntax::Span::new(g.span.end, g.span.end),
                );
                Box::new(GoiYSua {
                    title: g.title.clone(),
                    replacement: g.replacement.clone(),
                    line,
                    col,
                    end_line,
                    end_col,
                    start: g.span.start,
                    end: g.span.end,
                })
            }),
            None => goi_y_use_std(d, rel, &loaded).map(Box::new),
        };
        diags.push(ChanDoanCheck {
            ma,
            line: d.line,
            col: d.col,
            msg: d.message.clone(),
            phu,
            severity: severity_cua(d.code.severity),
            suggestion,
            msg_id: d.msg_id,
            args: if d.args.is_empty() {
                None
            } else {
                Some(d.args.clone().into_boxed_slice())
            },
        });
    }
    let files = thu_tu
        .into_iter()
        .map(|rel| {
            let abs = loaded
                .files
                .iter()
                .find(|f| f.rel == rel)
                .map(|f| f.path.to_string_lossy().into_owned())
                .unwrap_or_else(|| rel.clone());
            let hien = if rel == root {
                path.to_string()
            } else {
                rel.clone()
            };
            TepJson { hien, rel, abs }
        })
        .collect();
    KetQuaCheck { files, diags }
}

/// **ST-101**: `vis check --json` — **một** object nén trên stdout; `line`/`col` **1-based**; thứ tự
/// `files` = thứ tự đối số (**ST-326b/#96**: mỗi `rel` chỉ một lần), `diagnostics` = thứ tự phát
/// hiện; exit y hệt không cờ.
pub(crate) fn run_check_json(
    args: &[&String],
    cho_ngoai: bool,
    kiem_kieu: bool,
    with_help: bool,
    lang: Lang,
) -> ExitCode {
    let kqs: Vec<KetQuaCheck> = args
        .iter()
        .map(|path| check_all(path.as_str(), cho_ngoai, kiem_kieu))
        .collect();
    xuat_check_json(&kqs, with_help, lang)
}

/// **VD-269**: phần in JSON dùng chung cho đường tệp và `--stdin` (một kết quả ⇒ một tệp `-`).
/// **ST-326b / #96**: module được `use` ở nhiều đối số chỉ in **một** mục `files` (dedup theo
/// `rel`, giữ lần gặp đầu); chẩn đoán vẫn lấy từ kết quả đã giới thiệu `rel` đó ⇒ gán đúng `phu`
/// và không nhân đôi. `ok`/exit (0/1/2) giữ nguyên.
fn xuat_check_json(kqs: &[KetQuaCheck], with_help: bool, lang: Lang) -> ExitCode {
    let mut ok = true;
    for kq in kqs {
        // **ST-240 / VD-242 §4 (nợ #180)**: khớp TAP — warning mềm vẫn được phát ra nhưng **không**
        // làm đỏ. Ngoại lệ `VS0107` (tab) vẫn là lỗi như TAP/`run --tap`.
        let co_loi = kq
            .diags
            .iter()
            .any(|d| !(d.severity == "warning" && d.ma != "VS0107"));
        if co_loi {
            ok = false;
        }
    }
    // Mỗi `rel` một mục, theo thứ tự đối số rồi thứ tự nạp trong đối số đó.
    let mut cac_tep: Vec<(&TepJson, &KetQuaCheck)> = Vec::new();
    let mut thay = std::collections::BTreeSet::new();
    for kq in kqs {
        for tep in &kq.files {
            if thay.insert(tep.rel.as_str()) {
                cac_tep.push((tep, kq));
            }
        }
    }
    let mut files = String::new();
    for (j, (tep, kq)) in cac_tep.iter().enumerate() {
        if j > 0 {
            files.push(',');
        }
        files.push_str(&format!(
            "{{\"file\":\"{}\",\"diagnostics\":[",
            json_esc::esc(&tep.hien)
        ));
        let cua = kq
            .diags
            .iter()
            .filter(|x| (tep.rel == kq.files[0].rel && x.phu.is_empty()) || x.phu == tep.rel);
        for (k, x) in cua.enumerate() {
            if k > 0 {
                files.push(',');
            }
            files.push_str(&format!(
                "{{\"code\":\"{}\",\"line\":{},\"col\":{},\"severity\":\"{}\",\"message\":\"{}\"",
                json_esc::esc(x.ma),
                x.line,
                x.col,
                x.severity,
                json_esc::esc(&dich_ma_theo_lang(
                    x.ma,
                    x.msg_id,
                    x.args.as_deref().unwrap_or(&[]),
                    lang,
                    &x.msg,
                ))
            ));
            // **ST-741 (VD-775)**: khoá **tuỳ chọn** — vắng mặt khi chẩn đoán không có gợi ý,
            // nên đầu ra của chẩn đoán cũ **byte-identical**.
            if let Some(g) = &x.suggestion {
                files.push_str(&format!(
                    ",\"suggestion\":{{\"title\":\"{}\",\"replacement\":\"{}\",\"line\":{},\"col\":{},\"end_line\":{},\"end_col\":{}}}",
                    json_esc::esc(&g.title),
                    json_esc::esc(&g.replacement),
                    g.line,
                    g.col,
                    g.end_line,
                    g.end_col
                ));
            }
            // **ST-777a (VD-811)**: khoá **tuỳ chọn** khi có `--with-help` — vắng mặt ở
            // chẩn đoán không có mô tả dài, nên đầu ra cũ (không cờ) **byte-identical**.
            if with_help {
                if let Some(h) = long_help(x.ma, lang) {
                    files.push_str(&format!(
                        ",\"cause\":\"{}\",\"fix\":\"{}\"",
                        json_esc::esc(h.cause),
                        json_esc::esc(h.fix)
                    ));
                }
            }
            files.push('}');
        }
        files.push_str("]}");
    }
    let body = format!("{{\"ok\":{},\"files\":[{files}]}}\n", ok);
    if !xuat_stdout(&body) {
        return ExitCode::from(2);
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// **ST-870 (ADR-025)** — dịch chẩn đoán theo mã + `MsgId`; khi không có `MsgId` vẫn dùng
/// câu ngắn của mã theo ngôn ngữ (không rơi về tiếng Việt), còn `Vi` giữ nguyên fallback.
fn dich_ma_theo_lang(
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
fn dong_not_ok(n: usize, path: &str, d: &ChanDoanCheck, lang: vis_diag::Lang) -> String {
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
fn run_check_stdin(
    con_lai: &[&String],
    cho_ngoai: bool,
    kiem_kieu: bool,
    json_ra: bool,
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
    if json_ra {
        let kq = check_all_stdin(&src, cho_ngoai, kiem_kieu);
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
fn sua_mot_tep(
    hien: &str,
    abs: &str,
    mut sua: Vec<(&GoiYSua, usize, usize)>,
    dry_run: bool,
) -> Result<usize, String> {
    let raw = std::fs::read_to_string(abs).map_err(|e| format!("không đọc được `{hien}`: {e}"))?;
    if raw.contains("\r\n") || vis_syntax::lex::normalize_source(&raw) != raw {
        return Err(format!(
            "`{hien}` không ở dạng NFC/LF — không sửa để tránh lệch vị trí"
        ));
    }
    sua.retain(|(_, a, b)| a <= b && *b <= raw.len());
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
        eprintln!("vis check --fix: {hien}: {} gợi ý sẽ sửa", giu.len());
        for (g, _, _) in &giu {
            eprintln!("  {}:{} {} -> {}", g.line, g.col, g.title, g.replacement);
        }
        return Ok(giu.len());
    }
    let mut moi = raw;
    for (g, a, b) in giu.iter().rev() {
        moi.replace_range(*a..*b, &g.replacement);
    }
    crate::cli::fmt::ghi_tep_nguyen_tu(std::path::Path::new(abs), moi.as_bytes())
        .map_err(|e| format!("không ghi được `{hien}`: {e}"))?;
    eprintln!("vis check --fix: {hien}: đã sửa {} gợi ý", giu.len());
    Ok(giu.len())
}

fn run_check_fix_voi_lang(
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
            match sua_mot_tep(&tep.hien, &tep.abs, sua, dry_run) {
                Ok(n) => tong += n,
                Err(msg) => {
                    eprintln!("vis check --fix: {msg}");
                    dung_sai = true;
                }
            }
        }
        if tong > 0 && dry_run {
            tap.push_str(&format!(
                "not ok {} - {path}\n# có {tong} gợi ý sửa (--fix để áp dụng)\n",
                i + 1
            ));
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

/// `vis check <tệp…>` — in TAP 13. Thoát 0 (sạch) / 1 (có tệp hỏng) / 2 (dùng sai, `.vish`).
pub(crate) fn run_check(args: &[String]) -> ExitCode {
    let args_vec;
    let args = match crate::cli::du_an::chuan_bi_check(args) {
        Ok(r) => {
            args_vec = r;
            &args_vec[..]
        }
        Err(e) => {
            eprintln!("vis check: {e}");
            return ExitCode::from(2);
        }
    };
    if args.is_empty() {
        return usage_check();
    }
    // ST-27: `--no-extern` — lệnh lạ báo `VS0601` (không cho chương trình ngoài).
    let cho_ngoai = !args.iter().any(|a| a == "--no-extern");
    // ST-28: `--syntax` — chỉ cú pháp/hạ (bỏ `tyck`), dùng cho cổng "khối mã trong tài liệu
    // **parse** được" (QD §7.4).
    let kiem_kieu = !args.iter().any(|a| a == "--syntax");
    // **ST-101**: `--json` — đầu ra máy đọc, một dòng, stderr rỗng.
    let json_ra = args.iter().any(|a| a == "--json");
    // **ST-777a (VD-811)**: `--with-help` chỉ đi với `--json`, thêm `cause`/`fix` (sổ mã).
    let with_help = args.iter().any(|a| a == "--with-help");
    if with_help && !json_ra {
        eprintln!("vis check: `--with-help` chỉ dùng cùng `--json`");
        return usage_check();
    }
    // **ST-780a (VD-814) / ST-825**: `--lang vi|en|ja|zh|ko` chọn ngôn ngữ cho **câu chẩn đoán**
    // (khi có `MsgId`) và `cause`/`fix`; dùng **độc lập**, không bắt buộc `--with-help`.
    // **ST-785**: `VIS_LANG=vi|en|ja` là mặc định cho `cause`/`fix` (như `vis explain`,
    // VD-730); `--lang` thắng env; giá trị lạ bỏ qua, không làm hỏng CLI.
    // **ST-792**: `[diagnostics] lang` trong `vis.toml` là mặc định cấp dự án (sau env).
    let env_lang = std::env::var("VIS_LANG").ok().and_then(|v| Lang::parse(&v));
    let mut lang = env_lang.unwrap_or(Lang::Vi);
    let mut lang_cli = false;
    if let Some(i) = args.iter().position(|a| a == "--lang") {
        match args.get(i + 1).and_then(|v| Lang::parse(v)) {
            Some(l) => {
                lang = l;
                lang_cli = true;
            }
            None => {
                eprintln!("vis check: `--lang` cần vi|en|ja|zh|ko");
                return usage_check();
            }
        }
    }
    // **ST-751a (VD-785)**: `--fix` áp `suggestion`; `--dry-run` chỉ liệt kê.
    let fix = args.iter().any(|a| a == "--fix");
    let dry_run = args.iter().any(|a| a == "--dry-run");
    if dry_run && !fix {
        eprintln!("vis check: `--dry-run` chỉ dùng cùng `--fix`");
        return usage_check();
    }
    if fix && json_ra {
        eprintln!("vis check: `--fix` không đi với `--json`");
        return usage_check();
    }
    // **VD-269**: `--stdin` là chế độ riêng — không lẫn với đường tệp.
    let stdin_ra = args.iter().any(|a| a == "--stdin");
    let mut loc: Vec<&String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--no-extern" | "--syntax" | "--json" | "--with-help" | "--stdin" | "--fix"
            | "--dry-run" => {}
            "--lang" => i += 1, // bỏ giá trị ngôn ngữ
            _ => loc.push(&args[i]),
        }
        i += 1;
    }
    let args = loc;
    // **ST-825**: chỉ còn cờ (vd `--lang en` mà không có tệp) ⇒ dùng sai, không in TAP `1..0`.
    if args.is_empty() && !stdin_ra {
        return usage_check();
    }
    // **ST-792 / ST-825**: `[diagnostics] lang` trong `vis.toml` là mặc định **cấp dự án**;
    // CLI (`--lang`) và env (`VIS_LANG`) thắng; áp cho cả `message` lẫn `cause`/`fix`.
    if !lang_cli && env_lang.is_none() {
        if let Some(l) = lang_tu_vis_toml(&args) {
            lang = l;
        }
    }
    if stdin_ra {
        if fix {
            eprintln!("vis check: `--fix` không đi với `--stdin`");
            return usage_check();
        }
        return run_check_stdin(&args, cho_ngoai, kiem_kieu, json_ra, with_help, lang);
    }
    if fix {
        if args.is_empty() {
            return usage_check();
        }
        if let Some(bad) = args.iter().find(|a| a.starts_with('-')) {
            eprintln!("vis check: không hỗ trợ cờ `{bad}`");
            return usage_check();
        }
        return run_check_fix_voi_lang(&args, cho_ngoai, kiem_kieu, dry_run, lang);
    }
    if json_ra {
        if args.is_empty() {
            return usage_check();
        }
        // **VD-270 (check-json, 2026-11-21)**: cờ lạ phải là **lỗi dùng** (exit 2, stdout rỗng)
        // như đường TAP/`--stdin`; trước đây `--json --la` coi `--la` là tệp ⇒ `VS0201` exit 1.
        if let Some(bad) = args.iter().find(|a| a.starts_with('-')) {
            eprintln!("vis check: không hỗ trợ cờ `{bad}`");
            return usage_check();
        }
        return run_check_json(&args, cho_ngoai, kiem_kieu, with_help, lang);
    }
    if let Some(bad) = args.iter().find(|a| a.starts_with('-')) {
        eprintln!("vis check: không hỗ trợ cờ `{bad}`");
        return usage_check();
    }
    let mut tap = String::new();
    tap.push_str("TAP version 13\n");
    tap.push_str(&format!("1..{}\n", args.len()));
    let mut failed = false;
    for (i, path) in args.iter().enumerate() {
        let n = i + 1;
        match check_mode(path, cho_ngoai, kiem_kieu, lang) {
            Ok(()) => tap.push_str(&format!("ok {n} - {path}\n")),
            Err(d) => {
                failed = true;
                tap.push_str(&dong_not_ok(n, path.as_str(), &d, lang));
            }
        }
    }
    if !xuat_stdout(&tap) {
        return ExitCode::from(2);
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// **ST-792** — `[diagnostics] lang` của `vis.toml` gần tệp đầu tiên (parent-walk của
/// `doc_vis_toml`); lỗi đọc/parse bị bỏ qua ⇒ rơi về mặc định (không làm hỏng `vis check`).
fn lang_tu_vis_toml(files: &[&String]) -> Option<Lang> {
    lang_tu_duong(std::path::Path::new(files.first()?.as_str()))
}

/// **ST-825** — `[diagnostics] lang` gần một **đường dẫn tệp/thư mục** (parent-walk); dùng
/// chung cho `vis check` và `vis run`.
pub(crate) fn lang_tu_duong(p: &std::path::Path) -> Option<Lang> {
    let dir = if p.is_dir() {
        p
    } else {
        p.parent().unwrap_or_else(|| std::path::Path::new("."))
    };
    let (_, t) = vis_pkg::pkg::vis_toml::doc_vis_toml(dir).ok().flatten()?;
    t.diag_lang.as_deref().and_then(Lang::parse)
}

#[cfg(test)]
mod tests {
    /// **ST-153 (VD-152)**: đường dẫn Windows dùng `\` ⇒ tên gốc **không** còn dấu phân cách
    /// (trước ST-153 hàm này trả nguyên cả đường dẫn).
    #[test]
    fn ten_goc_windows() {
        assert_eq!(super::ten_goc(r"C:\x\a.vis"), "a.vis");
    }

    /// **ST-153 (VD-152)**: đường dẫn Unix giữ **nguyên** hành vi cũ (`rsplit('/')`).
    #[test]
    fn ten_goc_unix() {
        assert_eq!(super::ten_goc("d/a.vis"), "a.vis");
    }

    /// **ST-153 (VD-152)**: tên **không** có dấu phân cách ⇒ nguyên vẹn.
    #[test]
    fn ten_goc_khong_co_dau() {
        assert_eq!(super::ten_goc("a.vis"), "a.vis");
    }

    /// **ST-211 (VD-184)**: bộ ca khoá đầy đủ cho tên gốc đường dẫn — tương đối, tuyệt đối `/…`,
    /// dấu Windows `C:\` + `C:/…`, tên chứa khoảng trắng, và Unix với dấu chết `\` (thái Long
    /// lưu ý: tách theo **cả** `\` và `/` — ST-153).
    #[test]
    fn ten_goc_du() {
        assert_eq!(super::ten_goc("./a.vis"), "a.vis"); // tương đối
        assert_eq!(super::ten_goc("/etc/vis/a.vis"), "a.vis"); // tuyệt đối Unix
        assert_eq!(super::ten_goc(r"C:\dir\a.vis"), "a.vis"); // Windows C:\
        assert_eq!(super::ten_goc("C:/dir/a.vis"), "a.vis"); // Windows C:/
        assert_eq!(super::ten_goc(r"C:/dir\a.vis"), "a.vis"); // hỗn hợp
        assert_eq!(super::ten_goc("my dir/a.vis"), "a.vis"); // khoảng trắng
        assert_eq!(super::ten_goc(""), ""); // rỗng (không panic)
        assert_eq!(super::ten_goc("dir/"), ""); // đuôi cắt
        assert_eq!(super::ten_goc("d\\a.vis"), "a.vis"); // \ trên cả Windows & Unix (ST-153)
    }
}
