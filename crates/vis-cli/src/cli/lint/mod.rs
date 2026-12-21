// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1371 (0.13-6a)** — `vis lint`: phân tích tĩnh thực dụng (rule ổn định `L001..L005`,
//! `--json`/`--format text|json|sarif`, `--allow`/`--deny`, `--fix` an toàn, cấu hình
//! `[lint]` trong `vis.toml`).
//!
//! Mã thoát: `0` sạch (không còn chẩn đoán sau allow), `1` có chẩn đoán (warning hoặc error,
//! gồm cả lỗi cú pháp/kiểu của tệp), `2` dùng sai CLI/không đọc được tệp/rule lạ.

mod rule;
use rule::*;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vis_diag::{Lang, Severity};
use vis_pkg::pkg::vis_toml::VisToml;
use vis_syntax::Mode;

#[derive(Clone, Copy, PartialEq, Eq)]
enum DinhDang {
    Text,
    Json,
    Sarif,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HanhDong {
    Allow,
    Deny,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Muc {
    Default,
    Allow,
    Deny,
}

impl Muc {
    fn severity(self) -> Option<&'static str> {
        match self {
            Muc::Allow => None,
            Muc::Default => Some("warning"),
            Muc::Deny => Some("error"),
        }
    }
}

struct TuyChon {
    format: DinhDang,
    fix: bool,
    lang_cli: Option<Lang>,
    lenh_rule: Vec<(HanhDong, String)>,
    paths: Vec<String>,
}

/// Một chẩn đoán sau khi áp allow/deny (hoặc lỗi cú pháp/kiểu từ bộ kiểm).
#[derive(Debug, Clone)]
pub(crate) struct ChanDoan {
    pub code: String,
    pub rule: String,
    pub severity: &'static str,
    pub line: u32,
    pub col: u32,
    pub message: String,
    pub fix: Option<Sua>,
}

pub(crate) struct KetQuaTep {
    pub path: PathBuf,
    pub display: String,
    pub chan_doan: Vec<ChanDoan>,
}

fn usage_text() -> String {
    let mut s = String::new();
    s.push_str(
        "dùng: vis lint [--json] [--format text|json|sarif] [--allow <rule>] [--deny <rule>] [--fix] [--lang vi|en|ja|zh|ko] <tệp|thư-mục>...\n",
    );
    s.push_str(
        "  rule: L001 unused-var (biến let/var không dùng), L002 unreachable-code (câu lệnh sau return/break/continue/panic), L003 unused-import (use/from không dùng), L004 trailing-whitespace (khoảng trắng cuối dòng), L005 must-use (bỏ kết quả lời gọi thuần, từ VS0417 của bộ kiểm kiểu)\n",
    );
    s.push_str(
        "  --allow <rule> / --deny <rule>: tắt rule / nâng mức thành error; nhận mã L001..L005, tên rule hoặc `all`; lặp lại thì cờ sau thắng; CLI thắng `[lint] allow/deny` trong vis.toml\n",
    );
    s.push_str(
        "  --json = --format json; --format sarif xuất SARIF 2.1.0; --fix chỉ áp gợi ý an toàn (L001 unused-var → `_tên`, L003 unused-import đơn dòng chiếm trọn dòng, L004 trailing-whitespace) rồi lint lại; không đi với --json/--format json|sarif\n",
    );
    s.push_str(
        "  --lang vi|en|ja|zh|ko: ngôn ngữ thông điệp (ưu tiên --lang > VIS_LANG > [diagnostics].lang trong vis.toml > vi); thông điệp rule có vi/en, chẩn đoán trình biên dịch đủ 5 ngữ\n",
    );
    s.push_str(
        "  thư mục được duyệt đệ quy các tệp .vis/.vish (bỏ thư mục ẩn/vendor/target/node_modules, không đi symlink)\n",
    );
    s.push_str(
        "  mã thoát: 0 sạch, 1 có chẩn đoán (warning hoặc error, kể cả lỗi cú pháp/kiểu của tệp), 2 dùng sai hoặc không đọc được tệp/vis.toml\n",
    );
    s
}

pub(crate) fn usage_ok() -> ExitCode {
    print!("{}", usage_text());
    ExitCode::SUCCESS
}

fn usage_err(msg: &str) -> ExitCode {
    eprintln!("vis lint: {msg}");
    eprint!("{}", usage_text());
    ExitCode::from(2)
}

fn doc_tuy_chon(args: &[String]) -> Result<TuyChon, String> {
    let mut o = TuyChon {
        format: DinhDang::Text,
        fix: false,
        lang_cli: None,
        lenh_rule: Vec::new(),
        paths: Vec::new(),
    };
    let mut sau_gach = false;
    let mut i = 0usize;
    while i < args.len() {
        let s = args[i].as_str();
        if sau_gach {
            o.paths.push(s.to_string());
            i += 1;
            continue;
        }
        if let Some(v) = s.strip_prefix("--format=") {
            o.format = parse_format(v)?;
        } else if let Some(v) = s.strip_prefix("--allow=") {
            if v.trim().is_empty() {
                return Err("`--allow` cần tên rule".into());
            }
            o.lenh_rule.push((HanhDong::Allow, v.to_string()));
        } else if let Some(v) = s.strip_prefix("--deny=") {
            if v.trim().is_empty() {
                return Err("`--deny` cần tên rule".into());
            }
            o.lenh_rule.push((HanhDong::Deny, v.to_string()));
        } else if let Some(v) = s.strip_prefix("--lang=") {
            o.lang_cli =
                Some(Lang::parse(v).ok_or_else(|| "`--lang` cần vi|en|ja|zh|ko".to_string())?);
        } else {
            match s {
                "--json" => o.format = DinhDang::Json,
                "--format" => {
                    i += 1;
                    let v = args
                        .get(i)
                        .ok_or_else(|| "`--format` cần text|json|sarif".to_string())?;
                    o.format = parse_format(v)?;
                }
                "--allow" | "--deny" => {
                    let la_allow = s == "--allow";
                    i += 1;
                    let v = args.get(i).ok_or_else(|| {
                        format!(
                            "`{}` cần tên rule",
                            if la_allow { "--allow" } else { "--deny" }
                        )
                    })?;
                    if v.trim().is_empty() {
                        return Err(format!("`{s}` cần tên rule"));
                    }
                    o.lenh_rule.push((
                        if la_allow {
                            HanhDong::Allow
                        } else {
                            HanhDong::Deny
                        },
                        v.clone(),
                    ));
                }
                "--fix" => o.fix = true,
                "--lang" => {
                    i += 1;
                    let v = args
                        .get(i)
                        .ok_or_else(|| "`--lang` cần vi|en|ja|zh|ko".to_string())?;
                    o.lang_cli = Some(
                        Lang::parse(v).ok_or_else(|| "`--lang` cần vi|en|ja|zh|ko".to_string())?,
                    );
                }
                "--" => sau_gach = true,
                x if x.starts_with('-') => {
                    return Err(format!("không hỗ trợ cờ `{x}`"));
                }
                x => o.paths.push(x.to_string()),
            }
        }
        i += 1;
    }
    Ok(o)
}

fn parse_format(v: &str) -> Result<DinhDang, String> {
    match v {
        "text" => Ok(DinhDang::Text),
        "json" => Ok(DinhDang::Json),
        "sarif" => Ok(DinhDang::Sarif),
        _ => Err(format!("`--format` không hỗ trợ `{v}` (text|json|sarif)")),
    }
}

fn ap_dung_rule(muc: &mut [Muc; 5], hd: HanhDong, spec: &str) -> Result<(), String> {
    let mut co = false;
    for part in spec.split(',').map(str::trim) {
        if part.is_empty() {
            continue;
        }
        co = true;
        if part.eq_ignore_ascii_case("all") {
            for m in muc.iter_mut() {
                *m = match hd {
                    HanhDong::Allow => Muc::Allow,
                    HanhDong::Deny => Muc::Deny,
                };
            }
            continue;
        }
        let idx = tim_rule(part).ok_or_else(|| {
            format!("rule không hỗ trợ `{part}` (dùng L001..L005, tên rule hoặc all)")
        })?;
        muc[idx] = match hd {
            HanhDong::Allow => Muc::Allow,
            HanhDong::Deny => Muc::Deny,
        };
    }
    if !co {
        return Err("cần ít nhất một tên rule".into());
    }
    Ok(())
}

fn doc_cau_hinh(tep_dau: &Path) -> Result<Option<VisToml>, String> {
    let dir = if tep_dau.is_dir() {
        tep_dau
    } else {
        tep_dau.parent().unwrap_or_else(|| Path::new("."))
    };
    let kq = vis_pkg::pkg::vis_toml::doc_vis_toml(dir).map_err(|e| format!("vis.toml: {e}"))?;
    Ok(kq.map(|(_, t)| t))
}

fn gom_nguon_dir(dir: &Path, ra: &mut Vec<PathBuf>) -> Result<(), String> {
    let rd = std::fs::read_dir(dir)
        .map_err(|e| format!("không đọc được thư mục `{}`: {e}", dir.display()))?;
    let mut ds: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    ds.sort();
    for p in ds {
        let Some(ten) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(ft) = std::fs::symlink_metadata(&p).map(|m| m.file_type()) else {
            continue;
        };
        if ft.is_dir() && !ft.is_symlink() {
            if ten.starts_with('.') || matches!(ten, "vendor" | "target" | "node_modules") {
                continue;
            }
            gom_nguon_dir(&p, ra)?;
        } else if ft.is_file()
            && matches!(
                p.extension().and_then(|x| x.to_str()),
                Some("vis") | Some("vish")
            )
        {
            ra.push(p);
        }
    }
    Ok(())
}

fn thu_thap_tep(paths: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut them = |p: PathBuf, out: &mut Vec<PathBuf>| {
        let khoa = std::fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if seen.insert(khoa) {
            out.push(p);
        }
    };
    for s in paths {
        let p = Path::new(s);
        let md = std::fs::metadata(p).map_err(|e| format!("không đọc được `{s}`: {e}"))?;
        if md.is_dir() {
            let mut ds = Vec::new();
            gom_nguon_dir(p, &mut ds)?;
            ds.sort();
            for f in ds {
                them(f, &mut out);
            }
        } else if md.is_file() {
            them(p.to_path_buf(), &mut out);
        } else {
            return Err(format!("không phải tệp hoặc thư mục: `{s}`"));
        }
    }
    if out.is_empty() {
        return Err("không có tệp `.vis`/`.vish` nào để lint".into());
    }
    Ok(out)
}

fn ten_goc(path: &Path) -> String {
    path.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string()
}

/// Lint **một tệp**: đọc UTF-8, nạp/kiểm bằng loader+tyck; lỗi cú pháp/kiểu trả về dưới dạng
/// chẩn đoán `VSxxxx` (không chạy rule HIR khi tệp chưa parse/lower được).
fn phan_tich_tep(path: &Path, muc: &[Muc; 5], lang: Lang) -> Result<KetQuaTep, String> {
    let display = path.to_string_lossy().to_string();
    let bytes = std::fs::read(path).map_err(|e| format!("không đọc được `{display}`: {e}"))?;
    let raw =
        String::from_utf8(bytes).map_err(|_| format!("`{display}` không phải UTF-8 hợp lệ"))?;
    let loaded = vis_loader::modules::load_full(&display, true, true)
        .map_err(|e| format!("không nạp được `{display}`: {e}"))?;
    let main_rel = loaded
        .files
        .last()
        .map(|f| f.rel.clone())
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| ten_goc(path));
    let diags_main: Vec<_> = loaded
        .diags
        .iter()
        .filter(|(r, _)| r == &main_rel)
        .collect();
    let la_loi =
        |d: &vis_syntax::Diagnostic| d.code.severity == Severity::Error || d.code.short == "VS0107";
    if diags_main.iter().any(|(_, d)| la_loi(d)) {
        let mut chan_doan = Vec::new();
        for (_, d) in &diags_main {
            if !la_loi(d) {
                continue;
            }
            let message = vis_diag::render_chi_tiet(d.code, d.msg_id, &d.args, lang, &d.message);
            chan_doan.push(ChanDoan {
                code: d.code.short.to_string(),
                rule: "compile".to_string(),
                severity: "error",
                line: d.line,
                col: d.col,
                message,
                fix: None,
            });
        }
        chan_doan.sort_by(|a, b| (a.line, a.col, &a.code).cmp(&(b.line, b.col, &b.code)));
        return Ok(KetQuaTep {
            path: path.to_path_buf(),
            display,
            chan_doan,
        });
    }

    let mode = if display.ends_with(".vish") {
        Mode::Command
    } else {
        Mode::Script
    };
    let po = vis_syntax::parse_file(&raw, mode, 0);
    let kq_hir = phan_tich_hir(&loaded.hir, &loaded.item_rel, &main_rel, &po.text, lang);
    let mut lint_diags = kq_hir.chan_doan;
    lint_diags.extend(rule_unused_import(
        &po,
        &kq_hir.field_names,
        &kq_hir.var_names,
        lang,
    ));
    lint_diags.extend(rule_trailing_whitespace(&raw, lang));
    for (_, d) in &diags_main {
        if d.code.short == "VS0417" {
            let message = vis_diag::render_chi_tiet(d.code, d.msg_id, &d.args, lang, &d.message);
            lint_diags.push(ChanDoanLint {
                rule: 4,
                line: d.line,
                col: d.col,
                message,
                fix: None,
            });
        }
    }
    let mut chan_doan = Vec::new();
    for d in lint_diags {
        let Some(sev) = muc[d.rule].severity() else {
            continue;
        };
        chan_doan.push(ChanDoan {
            code: RULES[d.rule].code.to_string(),
            rule: RULES[d.rule].name.to_string(),
            severity: sev,
            line: d.line,
            col: d.col,
            message: d.message,
            fix: d.fix,
        });
    }
    chan_doan.sort_by(|a, b| (a.line, a.col, &a.code).cmp(&(b.line, b.col, &b.code)));
    Ok(KetQuaTep {
        path: path.to_path_buf(),
        display,
        chan_doan,
    })
}

fn phan_tich_tat_ca(
    files: &[PathBuf],
    muc: &[Muc; 5],
    lang: Lang,
) -> Result<Vec<KetQuaTep>, String> {
    let mut out = Vec::with_capacity(files.len());
    for p in files {
        out.push(phan_tich_tep(p, muc, lang)?);
    }
    Ok(out)
}

fn ap_dung_fix(path: &Path, sua: &[Sua]) -> Result<usize, String> {
    if sua.is_empty() {
        return Ok(0);
    }
    let mut ds: Vec<&Sua> = sua.iter().collect();
    ds.sort_by_key(|s| s.start);
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("không đọc được `{}`: {e}", path.display()))?;
    let mut moi = raw;
    let mut n = 0usize;
    for s in ds.iter().rev() {
        if s.start > s.end
            || s.end > moi.len()
            || !moi.is_char_boundary(s.start)
            || !moi.is_char_boundary(s.end)
        {
            continue;
        }
        // Chỉ áp đúng gợi ý đã phát hiện trên văn bản hiện tại, tránh làm hỏng tệp nếu đổi giữa chừng.
        let cu = &moi[s.start..s.end];
        let hop_le = if s.replacement.is_empty() {
            cu.bytes().all(|b| b == b' ' || b == b'\t') || {
                let t = cu.trim();
                (t.starts_with("use ") || t.starts_with("from ")) && cu.matches('\n').count() <= 1
            }
        } else {
            // L001: đổi tên định danh `x` → `_x` (giữ nguyên ký tự gốc).
            !cu.is_empty()
                && cu.chars().all(|c| c.is_alphanumeric() || c == '_')
                && s.replacement == format!("_{cu}")
        };
        if !hop_le {
            continue;
        }
        moi.replace_range(s.start..s.end, &s.replacement);
        n += 1;
    }
    if n == 0 {
        return Ok(0);
    }
    crate::cli::fmt::ghi_tep_nguyen_tu(path, moi.as_bytes())
        .map_err(|e| format!("không ghi được `{}`: {e}", path.display()))?;
    Ok(n)
}

fn esc(s: &str) -> String {
    crate::json_esc::esc(s)
}

fn xuat_text(kqs: &[KetQuaTep]) -> String {
    let mut s = String::new();
    for kq in kqs {
        for d in &kq.chan_doan {
            s.push_str(&format!(
                "{}:{}:{}: {}[{} {}]: {}\n",
                kq.display, d.line, d.col, d.severity, d.code, d.rule, d.message
            ));
        }
    }
    s
}

fn xuat_json(kqs: &[KetQuaTep]) -> String {
    let ok = kqs.iter().all(|k| k.chan_doan.is_empty());
    let mut s = format!("{{\"schema_version\":1,\"ok\":{ok},\"files\":[");
    for (i, kq) in kqs.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"file\":\"{}\",\"diagnostics\":[",
            esc(&kq.display)
        ));
        for (j, d) in kq.chan_doan.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"code\":\"{}\",\"rule\":\"{}\",\"severity\":\"{}\",\"line\":{},\"col\":{},\"message\":\"{}\"",
                esc(&d.code),
                esc(&d.rule),
                d.severity,
                d.line,
                d.col,
                esc(&d.message)
            ));
            if let Some(f) = &d.fix {
                s.push_str(&format!(
                    ",\"fix\":{{\"replacement\":\"{}\",\"line\":{},\"col\":{},\"end_line\":{},\"end_col\":{}}}",
                    esc(&f.replacement),
                    f.line,
                    f.col,
                    f.end_line,
                    f.end_col
                ));
            }
            s.push('}');
        }
        s.push_str("]}");
    }
    s.push_str("]}\n");
    s
}

fn xuat_sarif(kqs: &[KetQuaTep], lang: Lang) -> String {
    let mut rules = String::new();
    for (i, r) in RULES.iter().enumerate() {
        if i > 0 {
            rules.push(',');
        }
        let desc = if lang == Lang::En {
            r.desc_en
        } else {
            r.desc_vi
        };
        rules.push_str(&format!(
            "{{\"id\":\"{}\",\"name\":\"{}\",\"shortDescription\":{{\"text\":\"{}\"}},\"defaultConfiguration\":{{\"level\":\"warning\"}}}}",
            esc(r.code),
            esc(r.name),
            esc(desc)
        ));
    }
    let mut ma_compile: Vec<String> = Vec::new();
    for kq in kqs {
        for d in &kq.chan_doan {
            if d.rule == "compile" && !ma_compile.contains(&d.code) {
                ma_compile.push(d.code.clone());
            }
        }
    }
    for code in &ma_compile {
        rules.push_str(&format!(
            ",{{\"id\":\"{}\",\"shortDescription\":{{\"text\":\"{}\"}}}}",
            esc(code),
            if lang == Lang::En {
                "compiler diagnostic"
            } else {
                "chẩn đoán trình biên dịch"
            }
        ));
    }
    let mut results = String::new();
    let mut dau = true;
    for kq in kqs {
        let uri = kq.display.replace('\\', "/");
        for d in &kq.chan_doan {
            if !dau {
                results.push(',');
            }
            dau = false;
            let level = if d.severity == "error" {
                "error"
            } else {
                "warning"
            };
            results.push_str("{\"ruleId\":\"");
            results.push_str(&esc(&d.code));
            results.push_str("\",\"level\":\"");
            results.push_str(level);
            results.push_str("\",\"message\":{\"text\":\"");
            results.push_str(&esc(&d.message));
            results.push_str(
                "\"},\"locations\":[{\"physicalLocation\":{\"artifactLocation\":{\"uri\":\"",
            );
            results.push_str(&esc(&uri));
            results.push_str("\"},\"region\":{\"startLine\":");
            results.push_str(&d.line.max(1).to_string());
            results.push_str(",\"startColumn\":");
            results.push_str(&d.col.max(1).to_string());
            results.push_str("}}}]}");
        }
    }
    let mut out = String::new();
    out.push_str(
        "{\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\"version\":\"2.1.0\",\"runs\":[{\"tool\":{\"driver\":{\"name\":\"vis-lint\",\"version\":\"",
    );
    out.push_str(&esc(env!("CARGO_PKG_VERSION")));
    out.push_str("\",\"rules\":[");
    out.push_str(&rules);
    out.push_str("]}},\"results\":[");
    out.push_str(&results);
    out.push_str("]}]}\n");
    out
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    if matches!(
        args.first().map(String::as_str),
        Some("--help") | Some("-h")
    ) {
        return usage_ok();
    }
    let opt = match doc_tuy_chon(args) {
        Ok(o) => o,
        Err(e) => return usage_err(&e),
    };
    if opt.paths.is_empty() {
        return usage_err("thiếu tệp hoặc thư mục");
    }
    if opt.fix && opt.format != DinhDang::Text {
        return usage_err("`--fix` không đi với --json/--format json|sarif");
    }
    let files = match thu_thap_tep(&opt.paths) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("vis lint: {e}");
            return ExitCode::from(2);
        }
    };
    let tom = match doc_cau_hinh(&files[0]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("vis lint: {e}");
            return ExitCode::from(2);
        }
    };
    let mut muc = [Muc::Default; 5];
    if let Some(t) = &tom {
        for spec in &t.lint_allow {
            if let Err(e) = ap_dung_rule(&mut muc, HanhDong::Allow, spec) {
                eprintln!("vis lint: vis.toml [lint].allow: {e}");
                return ExitCode::from(2);
            }
        }
        for spec in &t.lint_deny {
            if let Err(e) = ap_dung_rule(&mut muc, HanhDong::Deny, spec) {
                eprintln!("vis lint: vis.toml [lint].deny: {e}");
                return ExitCode::from(2);
            }
        }
    }
    for (hd, spec) in &opt.lenh_rule {
        if let Err(e) = ap_dung_rule(&mut muc, *hd, spec) {
            return usage_err(&e);
        }
    }
    let lang = if let Some(l) = opt.lang_cli {
        l
    } else if let Some(l) = std::env::var("VIS_LANG").ok().and_then(|v| Lang::parse(&v)) {
        l
    } else {
        tom.as_ref()
            .and_then(|t| t.diag_lang.as_deref().and_then(Lang::parse))
            .unwrap_or(Lang::Vi)
    };
    let mut kqs = match phan_tich_tat_ca(&files, &muc, lang) {
        Ok(k) => k,
        Err(e) => {
            eprintln!("vis lint: {e}");
            return ExitCode::from(2);
        }
    };
    if opt.fix {
        let mut da_sua = 0usize;
        for kq in &kqs {
            let sua: Vec<Sua> = kq
                .chan_doan
                .iter()
                .filter(|d| matches!(d.code.as_str(), "L001" | "L003" | "L004"))
                .filter_map(|d| d.fix.clone())
                .collect();
            if sua.is_empty() {
                continue;
            }
            match ap_dung_fix(&kq.path, &sua) {
                Ok(n) if n > 0 => {
                    da_sua += n;
                    let msg = match lang {
                        Lang::En => format!("vis lint --fix: {}: fixed {} issue(s)", kq.display, n),
                        _ => format!("vis lint --fix: {}: đã sửa {n} lỗi", kq.display),
                    };
                    eprintln!("{msg}");
                }
                Ok(_) => {}
                Err(e) => {
                    eprintln!("vis lint: {e}");
                    return ExitCode::from(2);
                }
            }
        }
        if da_sua > 0 {
            kqs = match phan_tich_tat_ca(&files, &muc, lang) {
                Ok(k) => k,
                Err(e) => {
                    eprintln!("vis lint: {e}");
                    return ExitCode::from(2);
                }
            };
        }
    }
    let out = match opt.format {
        DinhDang::Text => xuat_text(&kqs),
        DinhDang::Json => xuat_json(&kqs),
        DinhDang::Sarif => xuat_sarif(&kqs, lang),
    };
    if !crate::xuat_stdout(&out) {
        return ExitCode::from(2);
    }
    if kqs.iter().any(|k| !k.chan_doan.is_empty()) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
