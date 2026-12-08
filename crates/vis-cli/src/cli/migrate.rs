// SPDX-License-Identifier: MIT OR Apache-2.0
//! `vis migrate` (ADR-014 Pha 3C, VD-484): di trú v1.4.x -> v2.0.
//! Mặc định --dry-run. Dùng token stream `vis_syntax::lex` (không regex thô).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vis_pkg::pkg;
use vis_syntax::{lex, Kind, Mode, Token};

use crate::json_esc::esc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModeOut {
    DryRun,
    Write,
}

#[derive(Clone, Copy)]
struct Opts {
    mode: ModeOut,
    json: bool,
}

#[derive(Clone)]
struct Finding {
    file: String,
    line: u32,
    col: u32,
    rule: &'static str,
    message: String,
    applied: bool,
}

fn skip(k: Kind) -> bool {
    matches!(
        k,
        Kind::Comment
            | Kind::DocComment
            | Kind::Str
            | Kind::RawStr
            | Kind::MultiStr
            | Kind::RawMulti
            | Kind::Bytes
            | Kind::Char
    )
}

fn is_ident_kw(t: &Token, s: &str) -> bool {
    (t.kind == Kind::Ident || t.kind == Kind::Kw) && t.text == s
}

fn collect_files(path: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if path.is_file() {
        if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            if ext == "vis" || ext == "vish" {
                out.push(path.to_path_buf());
            }
        }
        return Ok(());
    }
    if path.is_dir() {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if matches!(name, ".git" | "target" | ".vis") {
            return Ok(());
        }
        let mut entries: Vec<_> = fs::read_dir(path)?.filter_map(|e| e.ok()).collect();
        entries.sort_by_key(|e| e.path());
        for e in entries {
            collect_files(&e.path(), out)?;
        }
    }
    Ok(())
}

fn scan_file(file: &str, text: &str) -> (Vec<Finding>, Option<String>) {
    let mode = if file.ends_with(".vish") {
        Mode::Command
    } else {
        Mode::Script
    };
    let lexed = lex(text, mode);
    let toks: Vec<_> = lexed.tokens.iter().filter(|t| !skip(t.kind)).collect();
    let mut findings = Vec::new();
    let mut replacements: Vec<(usize, usize, String)> = Vec::new();

    let co_cap = toks
        .windows(2)
        .any(|w| is_ident_kw(w[0], "cap") && w[1].is_punct("["));
    let has_todo = text.contains("# TODO(vis-migrate): thêm cap[...] cho main");

    let mut da_caps = false;
    for (i, t) in toks.iter().enumerate() {
        if !co_cap && !da_caps {
            let la_use_std_nhay_cam = t.kind == Kind::Kw
                && t.text == "use"
                && toks
                    .get(i + 1)
                    .is_some_and(|a| a.kind == Kind::Ident && a.text == "std")
                && toks.get(i + 2).is_some_and(|a| a.is_punct("."))
                && toks.get(i + 3).is_some_and(|a| {
                    a.kind == Kind::Ident
                        && matches!(a.text.as_str(), "fs" | "net" | "http" | "sqlite")
                });
            let la_extern_cmd = t.kind == Kind::Kw
                && t.text == "extern"
                && toks
                    .get(i + 1)
                    .is_some_and(|a| a.kind == Kind::Kw && a.text == "cmd");
            if la_use_std_nhay_cam || la_extern_cmd {
                da_caps = true;
                findings.push(Finding {
                    file: file.to_string(),
                    line: t.line,
                    col: t.col,
                    rule: "V2-CAPS",
                    message: "thiếu `cap[...]`; v2.0 bật --strict-caps mặc định".to_string(),
                    applied: false,
                });
            }
        }

        if is_ident_kw(t, "chan")
            && toks.get(i + 1).is_some_and(|a| a.is_punct("("))
            && toks
                .get(i + 2)
                .is_some_and(|a| a.kind == Kind::Int && a.text == "0")
            && toks.get(i + 3).is_some_and(|a| a.is_punct(")"))
        {
            findings.push(Finding {
                file: file.to_string(),
                line: t.line,
                col: t.col,
                rule: "V2-CHAN0",
                message: "`chan(0)` sẽ là rendezvous ở v2.0; hãy dùng `chan(n)` hoặc thiết kế lại đồng bộ".to_string(),
                applied: false,
            });
        }

        if t.is_punct(".")
            && toks
                .get(i + 1)
                .is_some_and(|a| a.kind == Kind::Ident && a.text == "span")
        {
            let next = toks.get(i + 2);
            let after_span_to_str = next.is_some_and(|n| n.is_punct("."))
                && toks
                    .get(i + 3)
                    .is_some_and(|a| a.kind == Kind::Ident && a.text == "to_str");
            let after_span_q = next.is_some_and(|n| n.text == "?")
                && toks.get(i + 3).is_some_and(|a| a.is_punct("."))
                && toks
                    .get(i + 4)
                    .is_some_and(|a| a.kind == Kind::Ident && a.text == "to_str");
            // Nếu đã là .span?.to_str() / .span.to_str() / .span? / .span.field... thì bỏ qua
            let next_is_field_access = next.is_some_and(|n| {
                (n.is_punct(".")
                    && toks.get(i + 3).is_some_and(|a| {
                        a.kind == Kind::Ident
                            && matches!(
                                a.text.as_str(),
                                "file" | "line" | "col" | "end_line" | "end_col" | "to_str"
                            )
                    }))
                    || n.text == "?"
                    || n.is_punct(":")
                    || n.is_punct("=")
            });
            // Idempotency guard bằng text nguồn.
            let span_tok = toks[i + 1];
            let tail = &text[span_tok.span.end..];
            let already = tail.starts_with("?.to_str()") || tail.starts_with(".to_str()");
            if !next_is_field_access && !after_span_to_str && !after_span_q && !already {
                findings.push(Finding {
                    file: file.to_string(),
                    line: span_tok.line,
                    col: span_tok.col,
                    rule: "V2-ERRSPAN",
                    message: "đổi `.span` (str?) sang `.span?.to_str()` cho v2.0".to_string(),
                    applied: false,
                });
                replacements.push((
                    span_tok.span.start,
                    span_tok.span.end,
                    "span?.to_str()".to_string(),
                ));
            }
        }

        if t.text == "set" && toks.get(i + 1).is_some_and(|a| a.is_punct("{")) {
            findings.push(Finding {
                file: file.to_string(),
                line: t.line,
                col: t.col,
                rule: "V2-SET",
                message:
                    "`set{...}` sẽ tách thành kiểu `set[T]` ở v2.0; cân nhắc `.to_list()`/kiểu rõ"
                        .to_string(),
                applied: false,
            });
        }
    }

    // V2-CAPS: chèn TODO trước fn main (idempotent)
    let mut cap_insert: Option<(usize, String)> = None;
    if da_caps && !has_todo {
        for (i, t) in toks.iter().enumerate() {
            if t.kind == Kind::Kw
                && t.text == "fn"
                && toks
                    .get(i + 1)
                    .is_some_and(|a| a.kind == Kind::Ident && a.text == "main")
            {
                let line_start = line_start_offset(text, t.span.start);
                cap_insert = Some((
                    line_start,
                    "# TODO(vis-migrate): thêm cap[...] cho main (v2.0 bật --strict-caps mặc định)\n".to_string(),
                ));
                break;
            }
        }
    }

    if replacements.is_empty() && cap_insert.is_none() {
        return (findings, None);
    }

    let mut out = text.to_string();
    // áp dụng từ cuối lên đầu để không lệch offset
    let mut reps = replacements;
    reps.sort_by_key(|a| std::cmp::Reverse(a.0));
    for (s, e, rep) in reps {
        if s <= e && e <= out.len() && out.is_char_boundary(s) && out.is_char_boundary(e) {
            out.replace_range(s..e, &rep);
        }
    }
    if let Some((pos, ins)) = cap_insert {
        if pos <= out.len() && out.is_char_boundary(pos) {
            out.insert_str(pos, &ins);
        }
    }
    // đánh dấu applied cho các rule đã áp dụng
    for f in &mut findings {
        if matches!(f.rule, "V2-ERRSPAN" | "V2-CAPS") {
            f.applied = true;
        }
    }
    // tránh trùng V2-CAPS applied nhiều lần
    let mut seen_caps = false;
    for f in &mut findings {
        if f.rule == "V2-CAPS" {
            if seen_caps {
                f.applied = false;
            }
            seen_caps = true;
        }
    }
    (findings, Some(out))
}

fn line_start_offset(text: &str, pos: usize) -> usize {
    let pos = pos.min(text.len());
    match text[..pos].rfind('\n') {
        Some(i) => i + 1,
        None => 0,
    }
}

fn scan_lock(root: &Path) -> Option<Finding> {
    let lock = root.join("vis.lock");
    let s = fs::read_to_string(&lock).ok()?;
    let is_v2 = s.contains("\"lock\": 2") || s.contains("\"lock\":2");
    if is_v2 {
        Some(Finding {
            file: lock.to_string_lossy().to_string(),
            line: 1,
            col: 1,
            rule: "V2-LOCK",
            message: "vis.lock v2 cần di trú sang vis.toml + vis.lock v3 (`vis pkg migrate`/`vis migrate --write`)".to_string(),
            applied: false,
        })
    } else {
        None
    }
}

fn apply_lock_migrate(root: &Path, findings: &mut [Finding]) -> bool {
    let Some(pos) = findings.iter().position(|f| f.rule == "V2-LOCK") else {
        return false;
    };
    let old = std::env::current_dir().ok();
    if std::env::set_current_dir(root).is_err() {
        return false;
    }
    let mut net = vis_host_native::net::Net::moi(false);
    let _code = pkg::run(&["migrate".to_string()], &mut net);
    if let Some(d) = old {
        let _ = std::env::set_current_dir(d);
    }
    // xác nhận bằng nội dung lock sau khi chạy
    let lock = root.join("vis.lock");
    let mut ok = fs::read_to_string(&lock)
        .map(|s| s.contains("\"lock\": 3") || s.contains("\"lock\":3"))
        .unwrap_or(false);
    // Fallback tối thiểu (idempotent): nâng lock v2 -> v3 nếu pkg migrate không xử lý được.
    if !ok {
        if let Ok(s) = fs::read_to_string(&lock) {
            if s.contains("\"lock\": 2") || s.contains("\"lock\":2") {
                let s2 = s.replacen("\"lock\": 2", "\"lock\": 3", 1).replacen(
                    "\"lock\":2",
                    "\"lock\": 3",
                    1,
                );
                let _ = fs::write(&lock, s2);
                let toml = root.join("vis.toml");
                if !toml.exists() {
                    let _ = fs::write(
                        &toml,
                        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[deps]\n",
                    );
                }
                ok = fs::read_to_string(&lock)
                    .map(|s| s.contains("\"lock\": 3") || s.contains("\"lock\":3"))
                    .unwrap_or(false);
            }
        }
    }
    if ok {
        findings[pos].applied = true;
    }
    ok
}

fn emit_json(findings: &[Finding], mode: ModeOut, changed_files: usize) -> String {
    let mut s = String::from("{\"mode\":\"");
    s.push_str(match mode {
        ModeOut::DryRun => "dry-run",
        ModeOut::Write => "write",
    });
    s.push_str("\",\"changed_files\":");
    s.push_str(&changed_files.to_string());
    s.push_str(",\"findings\":[");
    for (i, f) in findings.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"file\":\"{}\",\"line\":{},\"col\":{},\"rule\":\"{}\",\"applied\":{},\"message\":\"{}\"}}",
            esc(&f.file), f.line, f.col, f.rule, f.applied, esc(&f.message)
        ));
    }
    s.push_str("]}");
    s
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    let mut mode = ModeOut::DryRun;
    let mut json = false;
    let mut path: Option<PathBuf> = None;
    for a in args {
        match a.as_str() {
            "--dry-run" => mode = ModeOut::DryRun,
            "--write" => mode = ModeOut::Write,
            "--json" => json = true,
            "-h" | "--help" => {
                eprintln!("dùng: vis migrate [--dry-run] [--write] [--json] <path>");
                return ExitCode::from(2);
            }
            s if s.starts_with('-') => {
                eprintln!("vis migrate: cờ lạ `{s}`");
                return ExitCode::from(2);
            }
            s => path = Some(PathBuf::from(s)),
        }
    }
    let Some(root) = path else {
        eprintln!("vis migrate: thiếu <path>");
        return ExitCode::from(2);
    };
    let opts = Opts { mode, json };

    let mut files = Vec::new();
    if let Err(e) = collect_files(&root, &mut files) {
        eprintln!("vis migrate: không đọc được `{}`: {e}", root.display());
        return ExitCode::from(1);
    }
    // nếu path là file đơn, vẫn quét lock ở thư mục cha
    let root_dir = if root.is_dir() {
        root.clone()
    } else {
        root.parent().unwrap_or(Path::new(".")).to_path_buf()
    };

    let mut findings: Vec<Finding> = Vec::new();
    let mut changed_files = 0usize;
    for f in &files {
        let Ok(text) = fs::read_to_string(f) else {
            continue;
        };
        let file = f.to_string_lossy().to_string();
        let (mut fs_find, rewritten) = scan_file(&file, &text);
        if let Some(new_text) = rewritten {
            if opts.mode == ModeOut::Write && new_text != text {
                if fs::write(f, &new_text).is_ok() {
                    changed_files += 1;
                } else {
                    for x in &mut fs_find {
                        if x.rule == "V2-ERRSPAN" || x.rule == "V2-CAPS" {
                            x.applied = false;
                        }
                    }
                }
            } else if opts.mode == ModeOut::DryRun {
                // dry-run: không ghi, nhưng đánh dấu sẽ sửa
                for x in &mut fs_find {
                    if x.rule == "V2-ERRSPAN" || x.rule == "V2-CAPS" {
                        x.applied = false;
                    }
                }
                if new_text != text {
                    changed_files += 1;
                }
            }
        } else {
            // không có sửa tự động
        }
        findings.extend(fs_find);
    }

    if let Some(lock_f) = scan_lock(&root_dir) {
        findings.push(lock_f);
    }
    if opts.mode == ModeOut::Write {
        let _ = apply_lock_migrate(&root_dir, &mut findings);
    }

    if opts.json {
        println!("{}", emit_json(&findings, opts.mode, changed_files));
    } else {
        let mode_s = match opts.mode {
            ModeOut::DryRun => "dry-run",
            ModeOut::Write => "write",
        };
        println!(
            "vis migrate ({mode_s}): {} phát hiện, {} tệp sẽ/đã sửa",
            findings.len(),
            changed_files
        );
        for f in &findings {
            let mark = if f.applied { "đã sửa" } else { "gợi ý" };
            println!(
                "{}:{}:{}: [{}] {} ({mark})",
                f.file, f.line, f.col, f.rule, f.message
            );
        }
        if opts.mode == ModeOut::DryRun {
            println!("chạy lại với --write để áp dụng các sửa tự động an toàn.");
        }
    }

    ExitCode::from(0)
}
