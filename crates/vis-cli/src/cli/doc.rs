// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-303 (VD-283)** + **ST-401b (ADR-009)** — `vis doc <path>|--std [--format md|json|html] [--out <thư-mục>] [--public-only]`:
//! trích tài liệu `##` gắn với item cấp tệp bằng **CST** của `vis-syntax` (không regex trên văn bản thô).
//! Hỗ trợ tệp đơn (tương thích ngược) và thư mục (mục lục + liên kết chéo `use ./`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vis_diag::Lang;
use vis_syntax::{Elem, Kind, Mode, NodeKind};

#[path = "doc_html.rs"]
mod doc_html;
#[path = "doc_std.rs"]
mod doc_std;
use doc_html::{ghi_html_thu_muc, ghi_trang, in_html_don, in_html_thu_muc};
use doc_std::{
    gom_methods, gom_std, in_html_phuong, in_html_std, in_json_phuong, in_json_std, in_md_phuong,
    in_md_std, loc_std,
};

fn usage_text() -> &'static str {
    "dùng: vis doc <path>|--std [--methods] [--format md|json|html] [--out <thư-mục>] [--public-only] [--module <tên>] [--search <từ khoá>] [--lang vi|en|ja|zh|ko]"
}

fn usage() -> ExitCode {
    eprintln!("{}", usage_text());
    ExitCode::from(2)
}

pub(crate) fn usage_ok() -> ExitCode {
    println!("{}", usage_text());
    ExitCode::SUCCESS
}

fn la_item(k: NodeKind) -> bool {
    matches!(
        k,
        NodeKind::UseDecl
            | NodeKind::FromUseDecl
            | NodeKind::FnDecl
            | NodeKind::CmdDecl
            | NodeKind::ExternDecl
            | NodeKind::TypeDecl
            | NodeKind::EnumDecl
            | NodeKind::AliasDecl
            | NodeKind::NewtypeDecl
            | NodeKind::TraitDecl
            | NodeKind::ImplDecl
            | NodeKind::ConstDecl
            | NodeKind::TestDecl
            | NodeKind::BenchDecl
    )
}

struct Muc {
    line: u32,
    signature: String,
    docs: Vec<String>,
}

struct TaiLieuTep {
    path: String,
    uses: Vec<String>,
    items: Vec<Muc>,
}

fn mot_dong(s: &str) -> String {
    let s = s.trim();
    if s.chars().count() <= 160 {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(159).collect();
        out.push('…');
        out
    }
}

fn esc(s: &str) -> String {
    crate::json_esc::esc(s)
}

/// **ST-1347 (VD-986)** — lọc item tài liệu nguồn theo từ khoá: không phân biệt hoa/thường, nhiều
/// từ khoảng trắng là AND; mỗi từ khớp `path` + chữ ký + mọi dòng chú thích `##`.
fn loc_tai_lieu(items: &mut Vec<Muc>, path: &str, q: &str) -> bool {
    let terms: Vec<String> = q
        .to_lowercase()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    if terms.is_empty() {
        items.clear();
        return false;
    }
    items.retain(|m| {
        let mut s = format!("{path} {}", m.signature);
        for d in &m.docs {
            s.push(' ');
            s.push_str(d);
        }
        let low = s.to_lowercase();
        terms.iter().all(|t| low.contains(t))
    });
    !items.is_empty()
}

fn in_json_don(path: &str, items: &[Muc]) -> String {
    let mut s = format!("{{\"path\":\"{}\",\"items\":[", esc(path));
    for (i, m) in items.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"line\":{},\"signature\":\"{}\",\"doc\":[",
            m.line,
            esc(&m.signature)
        ));
        for (j, d) in m.docs.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            s.push('"');
            s.push_str(&esc(d));
            s.push('"');
        }
        s.push_str("]}");
    }
    s.push_str("]}\n");
    s
}

fn in_json_thu_muc(dir: &str, files: &[TaiLieuTep]) -> String {
    let mut s = format!("{{\"dir\":\"{}\",\"files\":[", esc(dir));
    for (i, f) in files.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!("{{\"path\":\"{}\",\"uses\":[", esc(&f.path)));
        for (j, u) in f.uses.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            s.push('"');
            s.push_str(&esc(u));
            s.push('"');
        }
        s.push_str("],\"items\":[");
        for (j, m) in f.items.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"line\":{},\"signature\":\"{}\",\"doc\":[",
                m.line,
                esc(&m.signature)
            ));
            for (k, d) in m.docs.iter().enumerate() {
                if k > 0 {
                    s.push(',');
                }
                s.push('"');
                s.push_str(&esc(d));
                s.push('"');
            }
            s.push_str("]}");
        }
        s.push_str("]}");
    }
    s.push_str("]}\n");
    s
}

fn la_cong_khai(sig: &str) -> bool {
    // **ST-880d (ADR-033)**: chỉ `pub` công khai thật (`pub ` + không phải `pub (pkg)`),
    // cùng `cmd `/`extern ` (vốn công khai). `pub(pkg)`/`pub (pkg)` bị ẩn hoàn toàn.
    if let Some(rest) = sig.strip_prefix("pub") {
        if !rest.starts_with(char::is_whitespace) {
            return false;
        }
        return rest.trim_start().chars().next().is_some_and(|c| c != '(');
    }
    sig.starts_with("cmd ") || sig.starts_with("extern ")
}

fn anchor_slug(s: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for c in s.chars() {
        let lc = c.to_ascii_lowercase();
        if lc.is_ascii_alphanumeric() || lc == '_' || lc == '-' {
            out.push(lc);
            prev_dash = false;
        } else if lc.is_whitespace() || lc == '/' || lc == '.' || lc == '\\' {
            if !prev_dash && !out.is_empty() {
                out.push('-');
                prev_dash = true;
            }
        } else {
            // giữ ký tự unicode chữ/số đơn giản bằng cách bỏ qua dấu, fallback gạch
            if c.is_alphanumeric() {
                for x in c.to_lowercase() {
                    out.push(x);
                }
                prev_dash = false;
            } else if !prev_dash && !out.is_empty() {
                out.push('-');
                prev_dash = true;
            }
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "tep".to_string()
    } else {
        out
    }
}

fn trich_uses(text: &str, cst: &vis_syntax::Cst) -> Vec<String> {
    let mut uses = Vec::new();
    for b in vis_syntax::use_spec::doc_use(&cst.root, &cst.tokens, text) {
        let root = b.path.first().map(String::as_str).unwrap_or("");
        if root == "std" || root == "pkg" || root.is_empty() {
            continue;
        }
        let mut out = String::new();
        let mut i = 0;
        while b.path.get(i).map(String::as_str) == Some("..") {
            out.push_str("../");
            i += 1;
        }
        if b.path.get(i).map(String::as_str) == Some(".") {
            out.push_str("./");
            i += 1;
        }
        out.push_str(&b.path[i..].join("/"));
        if !out.is_empty() {
            uses.push(out);
        }
    }
    uses.sort();
    uses.dedup();
    uses
}

/// Chuẩn hoá đường dẫn `use` tương đối theo thư mục của tệp đang chứa nó (`path_tep`), trả
/// đường dẫn tương đối từ gốc tài liệu (không dẫn đầu `./`). Dùng cho link chéo `../` & thư mục con.
fn giai_use_duong(use_duong: &str, path_tep: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for seg in Path::new(path_tep)
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .components()
    {
        if let std::path::Component::Normal(x) = seg {
            parts.push(x.to_string_lossy().to_string());
        }
    }
    let mut s = use_duong.trim();
    while let Some(r) = s.strip_prefix("./") {
        s = r;
    }
    for seg in s.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            x => parts.push(x.to_string()),
        }
    }
    parts.join("/")
}

fn tim_tep_use<'a>(
    use_duong: &str,
    path_tep: &str,
    files: &'a [TaiLieuTep],
) -> Option<&'a TaiLieuTep> {
    let name = giai_use_duong(use_duong, path_tep);
    files.iter().find(|g| {
        let stem = g.path.trim_end_matches(".vis").trim_end_matches(".vish");
        stem == name || g.path == format!("{name}.vis") || g.path == format!("{name}.vish")
    })
}

fn chu_ky_cmd(text: &str, n: &vis_syntax::Node) -> String {
    // Lấy phần header trước Suite thân lệnh theo CST (ADR-010/ST-401d), tránh nuốt
    // câu lệnh thân cmd khi heuristic từ khoá không nhận ra.
    let suite_start = n.elems.iter().find_map(|e| match e {
        Elem::Node(c) if c.kind == NodeKind::Suite => Some(c.span.start),
        _ => None,
    });
    let end = suite_start.unwrap_or(n.span.end);
    let header = text.get(n.span.start..end).unwrap_or("");
    let gop = header
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    mot_dong(&gop)
}

fn chu_ky_item(text: &str, n: &vis_syntax::Node) -> String {
    if n.kind == NodeKind::CmdDecl {
        return chu_ky_cmd(text, n);
    }
    mot_dong(
        text.get(n.span.start..n.span.end)
            .unwrap_or("")
            .lines()
            .next()
            .unwrap_or(""),
    )
}

/// **ST-872b (VD-896)**: hiển thị đường dẫn module dạng `/` (`./lib`, `../a/b`, `std/fs`).
fn hien_duong_module(p: &[String]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while p.get(i).map(String::as_str) == Some("..") {
        out.push_str("../");
        i += 1;
    }
    if p.get(i).map(String::as_str) == Some(".") {
        out.push_str("./");
        i += 1;
    }
    out.push_str(&p[i..].join("/"));
    out
}

/// Mở rộng một khai báo `pub use` / `pub from` thành từng mục facade (hiển thị đủ cả nhóm
/// khối thụt lề trên `vis doc --public-only`).
fn chu_ky_pub_facade(
    n: &vis_syntax::Node,
    parsed: &vis_syntax::ParseOutput,
) -> Option<Vec<String>> {
    let binds = vis_syntax::use_spec::doc_use_node(n, &parsed.cst.tokens, &parsed.text);
    if binds.is_empty()
        || !binds
            .iter()
            .all(|b| b.vis == vis_syntax::use_spec::Visibility::Public)
    {
        return None;
    }
    let mut out = Vec::new();
    for b in binds {
        let duong = hien_duong_module(&b.path);
        let alias = b
            .alias
            .as_deref()
            .map(|a| format!(" as {a}"))
            .unwrap_or_default();
        let line = match b.mode {
            vis_syntax::use_spec::UseMode::Namespace => {
                format!("pub use {duong}{alias}")
            }
            vis_syntax::use_spec::UseMode::From => {
                format!("pub from {duong} use {}{alias}", b.item.unwrap_or_default())
            }
        };
        out.push(line);
    }
    Some(out)
}

fn trich_tep(
    path: &str,
    text: &str,
    mode: Mode,
    public_only: bool,
    lang: Lang,
) -> Result<TaiLieuTep, String> {
    let parsed = vis_syntax::parse(text, mode);
    if !parsed.diagnostics.is_empty() {
        let mut msg = String::new();
        for d in &parsed.diagnostics {
            let cau = match vis_diag::lookup_str(d.code.short) {
                Some(code) => vis_diag::render_chi_tiet(code, d.msg_id, &d.args, lang, &d.message),
                None => d.message.clone(),
            };
            msg.push_str(&format!("{}:{}:{}: {}\n", d.line, d.col, d.code.short, cau));
        }
        let ket = match lang {
            Lang::Vi => format!("vis doc: `{path}` không parse được"),
            Lang::En => format!("vis doc: failed to parse `{path}`"),
            Lang::Ja => format!("vis doc: `{path}` を解析できません"),
            Lang::Zh => format!("vis doc: 无法解析 `{path}`"),
            Lang::Ko => format!("vis doc: `{path}`을(를) 구문 분석할 수 없습니다"),
        };
        msg.push_str(&ket);
        return Err(msg);
    }
    let uses = trich_uses(&parsed.text, &parsed.cst);
    let mut ds: Vec<(u32, u32, String, NodeKind)> = Vec::new();
    for e in &parsed.cst.root.elems {
        let Elem::Node(n) = e else { continue };
        if !la_item(n.kind) {
            continue;
        }
        if matches!(n.kind, NodeKind::UseDecl | NodeKind::FromUseDecl) {
            if let Some(ds_pub) = chu_ky_pub_facade(n, &parsed) {
                for sig in ds_pub {
                    ds.push((n.span.start as u32, n.span.end as u32, sig, n.kind));
                }
                continue;
            }
        }
        let sig = chu_ky_item(&parsed.text, n);
        ds.push((n.span.start as u32, n.span.end as u32, sig, n.kind));
    }
    let mut items: Vec<Muc> = ds
        .iter()
        .map(|(start, _end, sig, _k)| Muc {
            line: 1 + parsed.text[..*start as usize].matches('\n').count() as u32,
            signature: sig.clone(),
            docs: Vec::new(),
        })
        .collect();
    for t in &parsed.cst.tokens {
        if t.kind != Kind::DocComment {
            continue;
        }
        let Some(k) = ds.iter().position(|(s, _, _, _)| *s > t.span.end as u32) else {
            continue;
        };
        let d = t.text.trim_start_matches("##").trim();
        if !d.is_empty() {
            items[k].docs.push(d.to_string());
        }
    }
    if public_only {
        items.retain(|m| la_cong_khai(&m.signature));
    }
    Ok(TaiLieuTep {
        path: path.to_string(),
        uses,
        items,
    })
}

fn mode_tu_path(path: &Path) -> Mode {
    if path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e == "vish")
    {
        Mode::Command
    } else {
        Mode::Script
    }
}

fn rel_slash(base: &Path, p: &Path) -> String {
    let rel = p.strip_prefix(base).unwrap_or(p);
    rel.to_string_lossy().replace('\\', "/")
}

fn gom_tep_thu_muc(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else {
            return;
        };
        let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            // **ST-1017**: bỏ qua symlink dưới gốc (tránh vòng lặp / đọc ngoài cây).
            let Some(ft) = std::fs::symlink_metadata(&p).map(|m| m.file_type()).ok() else {
                continue;
            };
            if ft.is_dir() && !ft.is_symlink() {
                let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
                if name == ".git" || name == "target" || name == ".vis" {
                    continue;
                }
                walk(&p, out);
            } else if ft.is_file()
                && p.extension()
                    .and_then(|x| x.to_str())
                    .is_some_and(|x| x == "vis" || x == "vish")
            {
                out.push(p);
            }
        }
    }
    walk(dir, &mut out);
    out.sort_by_key(|a| rel_slash(dir, a));
    out
}

fn anchor_tep(rel: &str) -> String {
    anchor_slug(rel)
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    let args_vec;
    let args = match crate::cli::du_an::chuan_bi_doc(args) {
        Ok(r) => {
            args_vec = r;
            &args_vec[..]
        }
        Err(e) => {
            eprintln!("vis doc: {e}");
            return ExitCode::from(2);
        }
    };
    let mut path: Option<String> = None;
    let mut format = "md".to_string();
    let mut public_only = false;
    let mut std_api = false;
    let mut methods_api = false;
    let mut module: Option<String> = None;
    let mut search: Option<String> = None;
    let mut out: Option<String> = None;
    let mut lang_cli: Option<Lang> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                format = v.clone();
                i += 2;
            }
            "--out" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                out = Some(v.clone());
                i += 2;
            }
            "--public-only" => {
                public_only = true;
                i += 1;
            }
            "--std" => {
                std_api = true;
                i += 1;
            }
            "--methods" => {
                methods_api = true;
                i += 1;
            }
            "--module" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                module = Some(v.clone());
                i += 2;
            }
            "--search" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis doc: `--search` cần từ khoá không rỗng");
                    return ExitCode::from(2);
                };
                if v.trim().is_empty() || v.starts_with('-') {
                    eprintln!("vis doc: `--search` cần từ khoá không rỗng");
                    return ExitCode::from(2);
                }
                search = Some(v.trim().to_string());
                i += 2;
            }
            "--lang" => {
                i += 1;
                match args.get(i).and_then(|v| Lang::parse(v)) {
                    Some(l) => lang_cli = Some(l),
                    None => {
                        eprintln!("vis doc: `--lang` cần vi|en|ja|zh|ko");
                        return ExitCode::from(2);
                    }
                }
                i += 1;
            }
            a if a.starts_with("--lang=") => {
                match Lang::parse(&a["--lang=".len()..]) {
                    Some(l) => lang_cli = Some(l),
                    None => {
                        eprintln!("vis doc: `--lang` cần vi|en|ja|zh|ko");
                        return ExitCode::from(2);
                    }
                }
                i += 1;
            }
            a if a.starts_with('-') => {
                eprintln!("vis doc: không hỗ trợ cờ `{a}`");
                return usage();
            }
            a => {
                if path.is_some() {
                    eprintln!("vis doc: chỉ nhận một tệp hoặc một thư mục");
                    return usage();
                }
                path = Some(a.to_string());
                i += 1;
            }
        }
    }
    if !matches!(format.as_str(), "md" | "json" | "html") {
        eprintln!("vis doc: `--format` phải là `md`, `json` hoặc `html`");
        return usage();
    }
    if out.is_some() && format != "html" {
        eprintln!("vis doc: `--out` chỉ dùng với `--format html`");
        return usage();
    }
    if methods_api && !std_api {
        eprintln!("vis doc: `--methods` chỉ dùng với `--std`");
        return usage();
    }
    if search.is_some() && !std_api && path.is_none() {
        eprintln!("vis doc: `--search` cần <path> hoặc `--std`");
        return usage();
    }
    if std_api {
        if path.is_some() {
            eprintln!("vis doc: `--std` không nhận thêm <path>");
            return usage();
        }
        let mut nhom = if methods_api {
            gom_methods()
        } else {
            gom_std()
        };
        if let Some(m) = &module {
            if methods_api {
                // **ST-1322 (VD-962)** — `--module` với `--methods` lọc theo nhóm receiver
                // (không phân biệt hoa/thường; `*` là nhóm `show` phổ quát).
                let m = m.trim();
                nhom.retain(|n| n.module.eq_ignore_ascii_case(m));
                if nhom.is_empty() {
                    eprintln!(
                        "vis doc: không có receiver `{m}` (xem `vis doc --std --methods` để liệt kê)"
                    );
                    return ExitCode::from(2);
                }
            } else {
                let m = m.trim_start_matches("std.").trim_start_matches("std/");
                nhom.retain(|n| n.module == m);
                if nhom.is_empty() {
                    eprintln!(
                        "vis doc: không có module `std/{m}` (xem `vis doc --std` để liệt kê)"
                    );
                    return ExitCode::from(2);
                }
            }
        }
        if let Some(q) = &search {
            loc_std(&mut nhom, q);
        }
        let lang_std = lang_cli
            .or_else(|| std::env::var("VIS_LANG").ok().and_then(|v| Lang::parse(&v)))
            .unwrap_or(Lang::Vi);
        let noi_dung = match (format.as_str(), methods_api) {
            ("json", true) => in_json_phuong(&nhom),
            ("html", true) => in_html_phuong(&nhom, lang_std),
            (_, true) => in_md_phuong(&nhom, lang_std),
            ("json", false) => in_json_std(&nhom),
            ("html", false) => in_html_std(&nhom, lang_std),
            _ => in_md_std(&nhom, lang_std),
        };
        if let Some(out_dir) = &out {
            let p_out = Path::new(out_dir).join("index.html");
            if let Err(e) = ghi_trang(&p_out, &noi_dung) {
                eprintln!("vis doc: {e}");
                return ExitCode::from(2);
            }
            println!("đã ghi trang HTML vào `{}`", p_out.display());
        } else {
            print!("{noi_dung}");
        }
        return ExitCode::SUCCESS;
    }
    if module.is_some() {
        eprintln!("vis doc: `--module` chỉ dùng với `--std`");
        return usage();
    }
    let Some(path_s) = path else {
        return usage();
    };
    let p = Path::new(&path_s);
    // **ST-1218**: `--lang` > `VIS_LANG` > `[diagnostics] lang` gần path > `vi`.
    let lang = match lang_cli {
        Some(l) => l,
        None => std::env::var("VIS_LANG")
            .ok()
            .and_then(|v| Lang::parse(&v))
            .or_else(|| {
                let abs = if p.is_absolute() {
                    p.to_path_buf()
                } else {
                    std::env::current_dir().ok()?.join(p)
                };
                crate::cli::check::lang_tu_duong(&abs)
            })
            .unwrap_or(Lang::Vi),
    };
    if p.is_dir() {
        let dir_hien = path_s.replace('\\', "/");
        let files_p = gom_tep_thu_muc(p);
        let mut files: Vec<TaiLieuTep> = Vec::new();
        for fp in &files_p {
            let rel = rel_slash(p, fp);
            let Ok(text) = crate::cli::fmt::doc_tep_chuoi(fp, crate::cli::fmt::TRAN_STDIN_BYTES)
            else {
                eprintln!("vis doc: không đọc được `{}`", fp.display());
                return ExitCode::from(2);
            };
            match trich_tep(&rel, &text, mode_tu_path(fp), public_only, lang) {
                Ok(mut td) => {
                    if let Some(q) = &search {
                        if !loc_tai_lieu(&mut td.items, &td.path, q) {
                            continue;
                        }
                    }
                    files.push(td);
                }
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(2);
                }
            }
        }
        if let Some(out_dir) = &out {
            if let Err(e) = ghi_html_thu_muc(Path::new(out_dir), &files, public_only) {
                eprintln!("vis doc: {e}");
                return ExitCode::from(2);
            }
            println!("đã ghi {} trang HTML vào `{out_dir}`", files.len() + 1);
            return ExitCode::SUCCESS;
        }
        if format == "json" {
            print!("{}", in_json_thu_muc(&dir_hien, &files));
        } else if format == "html" {
            print!("{}", in_html_thu_muc(&dir_hien, &files, public_only));
        } else {
            println!("# {dir_hien}\n");
            println!("## Mục lục\n");
            if files.is_empty() {
                println!("(không có tệp nguồn `.vis`/`.vish`)\n");
            } else {
                for f in &files {
                    println!("- [{}](#{})", f.path, anchor_tep(&f.path));
                }
                println!();
                for f in &files {
                    println!("## {}\n", f.path);
                    if !f.uses.is_empty() {
                        let mut links: Vec<String> = Vec::new();
                        for u in &f.uses {
                            let found =
                                tim_tep_use(u, &f.path, &files).map(|g| anchor_tep(&g.path));
                            if let Some(a) = found {
                                links.push(format!("[{}](#{})", u, a));
                            } else {
                                links.push(u.clone());
                            }
                        }
                        println!("Phụ thuộc nội bộ: {}\n", links.join(", "));
                    }
                    if f.items.iter().all(|m| m.docs.is_empty()) && f.items.is_empty() {
                        println!("(không có tài liệu `##`)\n");
                    }
                    for m in f.items.iter().filter(|m| !m.docs.is_empty() || public_only) {
                        // trong chế độ thư mục, hiển thị item có doc hoặc (public_only) mọi item đã lọc
                        println!("### {}\n", m.signature);
                        if m.docs.is_empty() {
                            println!("(không có chú thích `##`)\n");
                        } else {
                            for d in &m.docs {
                                println!("{d}\n");
                            }
                        }
                    }
                }
            }
        }
        return ExitCode::SUCCESS;
    }

    // tệp đơn: giữ tương thích ngược
    let Ok(text) =
        crate::cli::fmt::doc_tep_chuoi(Path::new(&path_s), crate::cli::fmt::TRAN_STDIN_BYTES)
    else {
        eprintln!("vis doc: không đọc được `{path_s}`");
        return ExitCode::from(2);
    };
    let mode = mode_tu_path(p);
    match trich_tep(&path_s, &text, mode, public_only, lang) {
        Ok(mut td) => {
            if let Some(q) = &search {
                loc_tai_lieu(&mut td.items, &td.path, q);
            }
            if let Some(out_dir) = &out {
                let p_out = Path::new(out_dir).join("index.html");
                if let Err(e) = ghi_trang(&p_out, &in_html_don(&path_s, &td.items, public_only)) {
                    eprintln!("vis doc: {e}");
                    return ExitCode::from(2);
                }
                println!("đã ghi trang HTML vào `{}`", p_out.display());
                return ExitCode::SUCCESS;
            }
            if format == "json" {
                print!("{}", in_json_don(&path_s, &td.items));
            } else if format == "html" {
                print!("{}", in_html_don(&path_s, &td.items, public_only));
            } else {
                println!("# {path_s}\n");
                let hien: Vec<&Muc> = td
                    .items
                    .iter()
                    .filter(|m| !m.docs.is_empty() || public_only)
                    .collect();
                if hien.is_empty() {
                    println!("(không có tài liệu `##`)");
                }
                for m in hien {
                    println!("## {}\n", m.signature);
                    if m.docs.is_empty() {
                        println!("(không có chú thích `##`)\n");
                    } else {
                        for d in &m.docs {
                            println!("{d}\n");
                        }
                    }
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
