// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-303 (VD-283)** + **ST-401b (ADR-009)** — `vis doc <path>|--std [--format md|json|html] [--out <thư-mục>] [--public-only]`:
//! trích tài liệu `##` gắn với item cấp tệp bằng **CST** của `vis-syntax` (không regex trên văn bản thô).
//! Hỗ trợ tệp đơn (tương thích ngược) và thư mục (mục lục + liên kết chéo `use ./`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vis_syntax::{Elem, Kind, Mode, NodeKind};

fn usage_text() -> &'static str {
    "dùng: vis doc <path>|--std [--format md|json|html] [--out <thư-mục>] [--public-only] [--module <tên>]"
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

fn esc_html(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

const HTML_STYLE: &str = "body{font-family:system-ui,-apple-system,'Segoe UI',sans-serif;max-width:56rem;margin:2rem auto;padding:0 1rem;line-height:1.55;color:#1f2328;background:#fff}@media (prefers-color-scheme:dark){body{color:#e6edf3;background:#0d1117}a{color:#58a6ff}}h1,h2,h3{line-height:1.25}h1{border-bottom:1px solid #d0d7de;padding-bottom:.4rem}code{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;background:#f6f8fa;padding:.1rem .3rem;border-radius:4px}@media (prefers-color-scheme:dark){code{background:#161b22}}nav ul{columns:2}nav a{text-decoration:none}section{margin-top:2rem}p{margin:.4rem 0}";

fn html_trang(tieu_de: &str, than: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"vi\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{HTML_STYLE}</style>\n</head>\n<body>\n{than}</body>\n</html>\n",
        esc_html(tieu_de)
    )
}

fn html_item(m: &Muc) -> String {
    let mut s = format!("<h3><code>{}</code></h3>\n", esc_html(&m.signature));
    if m.docs.is_empty() {
        s.push_str("<p>(không có chú thích <code>##</code>)</p>\n");
    } else {
        for d in &m.docs {
            s.push_str(&format!("<p>{}</p>\n", esc_html(d)));
        }
    }
    s
}

fn html_uses(f: &TaiLieuTep, files: &[TaiLieuTep]) -> Option<String> {
    if f.uses.is_empty() {
        return None;
    }
    let mut links: Vec<String> = Vec::new();
    for u in &f.uses {
        let found = tim_tep_use(u, &f.path, files).map(|g| anchor_tep(&g.path));
        links.push(match found {
            Some(a) => format!("<a href=\"#{a}\">{}</a>", esc_html(u)),
            None => esc_html(u),
        });
    }
    Some(format!("<p>Phụ thuộc nội bộ: {}</p>\n", links.join(", ")))
}

fn in_html_don(path: &str, items: &[Muc], public_only: bool) -> String {
    let mut b = format!("<h1>{}</h1>\n", esc_html(path));
    let hien: Vec<&Muc> = items
        .iter()
        .filter(|m| !m.docs.is_empty() || public_only)
        .collect();
    if hien.is_empty() {
        b.push_str("<p>(không có tài liệu <code>##</code>)</p>\n");
    }
    for m in hien {
        b.push_str(&html_item(m));
    }
    html_trang(path, &b)
}

fn in_html_thu_muc(dir: &str, files: &[TaiLieuTep], public_only: bool) -> String {
    let mut b = format!("<h1>{}</h1>\n", esc_html(dir));
    b.push_str("<nav>\n<h2>Mục lục</h2>\n");
    if files.is_empty() {
        b.push_str("<p>(không có tệp nguồn <code>.vis</code>/<code>.vish</code>)</p>\n");
    } else {
        b.push_str("<ul>\n");
        for f in files {
            b.push_str(&format!(
                "<li><a href=\"#{}\">{}</a></li>\n",
                anchor_tep(&f.path),
                esc_html(&f.path)
            ));
        }
        b.push_str("</ul>\n</nav>\n");
        for f in files {
            b.push_str(&format!(
                "<section id=\"{}\">\n<h2>{}</h2>\n",
                anchor_tep(&f.path),
                esc_html(&f.path)
            ));
            if let Some(u) = html_uses(f, files) {
                b.push_str(&u);
            }
            let hien: Vec<&Muc> = f
                .items
                .iter()
                .filter(|m| !m.docs.is_empty() || public_only)
                .collect();
            if hien.is_empty() {
                b.push_str("<p>(không có tài liệu <code>##</code>)</p>\n");
            }
            for m in hien {
                b.push_str(&html_item(m));
            }
            b.push_str("</section>\n");
        }
    }
    html_trang(dir, &b)
}

fn ten_trang(rel: &str) -> String {
    format!("{}.html", anchor_slug(rel))
}

fn ghi_trang(p: &Path, noi_dung: &str) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    if let Ok(md) = std::fs::symlink_metadata(p) {
        if md.file_type().is_symlink() {
            return Err(format!("`{}` là symlink — từ chối ghi trang", p.display()));
        }
    }
    std::fs::write(p, noi_dung).map_err(|e| format!("không ghi được `{}`: {e}", p.display()))
}

fn html_uses_trang(f: &TaiLieuTep, files: &[TaiLieuTep]) -> Option<String> {
    if f.uses.is_empty() {
        return None;
    }
    let mut links: Vec<String> = Vec::new();
    for u in &f.uses {
        let found = tim_tep_use(u, &f.path, files).map(|g| ten_trang(&g.path));
        links.push(match found {
            Some(h) => format!("<a href=\"{h}\">{}</a>", esc_html(u)),
            None => esc_html(u),
        });
    }
    Some(format!("<p>Phụ thuộc nội bộ: {}</p>\n", links.join(", ")))
}

fn in_html_tep(f: &TaiLieuTep, files: &[TaiLieuTep], public_only: bool) -> String {
    let mut b = format!(
        "<h1>{}</h1>\n<p><a href=\"index.html\">← Mục lục</a></p>\n",
        esc_html(&f.path)
    );
    if let Some(u) = html_uses_trang(f, files) {
        b.push_str(&u);
    }
    let hien: Vec<&Muc> = f
        .items
        .iter()
        .filter(|m| !m.docs.is_empty() || public_only)
        .collect();
    if hien.is_empty() {
        b.push_str("<p>(không có tài liệu <code>##</code>)</p>\n");
    }
    for m in hien {
        b.push_str(&html_item(m));
    }
    html_trang(&f.path, &b)
}

fn ghi_html_thu_muc(out: &Path, files: &[TaiLieuTep], public_only: bool) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("không tạo được `{}`: {e}", out.display()))?;
    let mut idx = String::from("<h1>Mục lục</h1>\n<ul>\n");
    for f in files {
        idx.push_str(&format!(
            "<li><a href=\"{}\">{}</a></li>\n",
            ten_trang(&f.path),
            esc_html(&f.path)
        ));
    }
    idx.push_str("</ul>\n");
    ghi_trang(&out.join("index.html"), &html_trang("Mục lục", &idx))?;
    for f in files {
        ghi_trang(
            &out.join(ten_trang(&f.path)),
            &in_html_tep(f, files, public_only),
        )?;
    }
    Ok(())
}

struct NhomStd {
    module: String,
    items: Vec<(String, String)>,
}

fn gom_std() -> Vec<NhomStd> {
    use vis_hir::stdlib::{chu_ky, FUNCS, MODULES};
    let mut out: Vec<NhomStd> = MODULES
        .iter()
        .map(|m| NhomStd {
            module: (*m).to_string(),
            items: Vec::new(),
        })
        .collect();
    for f in FUNCS {
        let module = f.name.split('.').next().unwrap_or("");
        let sig = chu_ky(f.name).unwrap_or_else(|| f.name.to_string());
        if let Some(n) = out.iter_mut().find(|n| n.module == module) {
            n.items.push((f.name.to_string(), sig));
        }
    }
    for n in &mut out {
        n.items.sort_by(|a, b| a.0.cmp(&b.0));
    }
    out.retain(|n| !n.items.is_empty());
    out
}

fn tong_std(nhom: &[NhomStd]) -> usize {
    nhom.iter().map(|n| n.items.len()).sum()
}

fn in_md_std(nhom: &[NhomStd]) -> String {
    let mut s = format!(
        "# API std ViScript\n\nTổng: {} hàm / {} module (sinh từ bảng `FUNCS`, không cần mã nguồn).\n",
        tong_std(nhom),
        nhom.len()
    );
    for n in nhom {
        s.push_str(&format!("\n## std.{}\n", n.module));
        for (_, sig) in &n.items {
            s.push_str(&format!("\n### {sig}\n"));
        }
    }
    s
}

fn in_json_std(nhom: &[NhomStd]) -> String {
    let mut s = format!(
        "{{\"total\":{},\"module_count\":{},\"modules\":[",
        tong_std(nhom),
        nhom.len()
    );
    for (i, n) in nhom.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!("{{\"module\":\"{}\",\"items\":[", esc(&n.module)));
        for (j, (name, sig)) in n.items.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"signature\":\"{}\"}}",
                esc(name),
                esc(sig)
            ));
        }
        s.push_str("]}");
    }
    s.push_str("]}\n");
    s
}

fn in_html_std(nhom: &[NhomStd]) -> String {
    let mut b = format!(
        "<h1>API std ViScript</h1>\n<p>Tổng: {} hàm / {} module (sinh từ bảng <code>FUNCS</code>).</p>\n",
        tong_std(nhom),
        nhom.len()
    );
    b.push_str("<nav>\n<h2>Module</h2>\n<ul>\n");
    for n in nhom {
        b.push_str(&format!(
            "<li><a href=\"#std-{}\">std.{}</a> ({} hàm)</li>\n",
            esc(&n.module),
            esc(&n.module),
            n.items.len()
        ));
    }
    b.push_str("</ul>\n</nav>\n");
    for n in nhom {
        b.push_str(&format!(
            "<section id=\"std-{}\">\n<h2>std.{}</h2>\n",
            esc(&n.module),
            esc(&n.module)
        ));
        for (_, sig) in &n.items {
            b.push_str(&format!("<h3><code>{}</code></h3>\n", esc_html(sig)));
        }
        b.push_str("</section>\n");
    }
    html_trang("API std ViScript", &b)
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

fn trich_tep(path: &str, text: &str, mode: Mode, public_only: bool) -> Result<TaiLieuTep, String> {
    let parsed = vis_syntax::parse(text, mode);
    if !parsed.diagnostics.is_empty() {
        let mut msg = String::new();
        for d in &parsed.diagnostics {
            msg.push_str(&format!(
                "{}:{}:{}: {}\n",
                d.line, d.col, d.code.short, d.message
            ));
        }
        msg.push_str(&format!("vis doc: `{path}` không parse được"));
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
    let mut module: Option<String> = None;
    let mut out: Option<String> = None;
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
            "--module" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                module = Some(v.clone());
                i += 2;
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
    if std_api {
        if path.is_some() {
            eprintln!("vis doc: `--std` không nhận thêm <path>");
            return usage();
        }
        let mut nhom = gom_std();
        if let Some(m) = &module {
            let m = m.trim_start_matches("std.");
            nhom.retain(|n| n.module == m);
            if nhom.is_empty() {
                eprintln!("vis doc: không có module `std.{m}` (xem `vis doc --std` để liệt kê)");
                return ExitCode::from(2);
            }
        }
        let noi_dung = match format.as_str() {
            "json" => in_json_std(&nhom),
            "html" => in_html_std(&nhom),
            _ => in_md_std(&nhom),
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
            match trich_tep(&rel, &text, mode_tu_path(fp), public_only) {
                Ok(td) => files.push(td),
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
    match trich_tep(&path_s, &text, mode, public_only) {
        Ok(td) => {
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
