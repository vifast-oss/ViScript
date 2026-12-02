// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-303 (VD-283)** + **ST-401b (ADR-009)** — `vis doc <path> [--format md|json] [--public-only]`:
//! trích tài liệu `##` gắn với item cấp tệp bằng **CST** của `vis-syntax` (không regex trên văn bản thô).
//! Hỗ trợ tệp đơn (tương thích ngược) và thư mục (mục lục + liên kết chéo `use ./`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vis_syntax::{Elem, Kind, Mode, NodeKind};

fn usage() -> ExitCode {
    eprintln!("dùng: vis doc <path> [--format md|json] [--public-only]");
    ExitCode::from(2)
}

fn la_item(k: NodeKind) -> bool {
    matches!(
        k,
        NodeKind::UseDecl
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

fn la_cong_khai(sig: &str) -> bool {
    sig.starts_with("pub ") || sig.starts_with("cmd ") || sig.starts_with("extern ")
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

fn trich_uses(text: &str, root: &vis_syntax::Node) -> Vec<String> {
    let mut uses = Vec::new();
    for e in &root.elems {
        let Elem::Node(n) = e else { continue };
        if n.kind != NodeKind::UseDecl {
            continue;
        }
        let seg = text.get(n.span.start..n.span.end).unwrap_or("");
        // tìm `./` module
        for line in seg.lines() {
            let t = line.trim();
            if let Some(pos) = t.find("./") {
                let rest = &t[pos + 2..];
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '/')
                    .collect();
                if !name.is_empty() {
                    uses.push(format!("./{name}"));
                }
            }
        }
    }
    uses.sort();
    uses.dedup();
    uses
}

fn chu_ky_cmd(text: &str, n: &vis_syntax::Node) -> String {
    // Gom header cmd đa dòng đến trước thân khối (nếu có). Lấy phần trước dòng đầu có indent thân
    // hoặc lấy dòng đầu làm fallback.
    let seg = text.get(n.span.start..n.span.end).unwrap_or("");
    let mut lines: Vec<&str> = Vec::new();
    for (i, line) in seg.lines().enumerate() {
        let t = line.trim_end();
        if i == 0 {
            lines.push(t.trim());
            if t.trim_end().ends_with(':') {
                // header có thể tiếp tục với dòng thụt lề là tham số/cờ của cmd; gom tới khi gặp dòng rỗng hoặc thân
                continue;
            } else {
                break;
            }
        } else {
            let raw = line;
            let ind = raw.len() - raw.trim_start_matches([' ', '\t']).len();
            let tr = raw.trim();
            if tr.is_empty() {
                break;
            }
            // dòng thụt lề trong header cmd: thường là `--flag ...` hoặc `ten: kieu`
            // dừng khi gặp từ khoá thân hay câu lệnh rõ ràng
            if ind == 0 {
                break;
            }
            if tr.starts_with("let ")
                || tr.starts_with("var ")
                || tr.starts_with("return")
                || tr.starts_with("if ")
                || tr.starts_with("for ")
                || tr.starts_with("while ")
                || tr.starts_with("match ")
                || tr.starts_with("print(")
            {
                break;
            }
            // gom dòng header cmd (cờ/tham số)
            lines.push(tr);
            if lines.len() >= 6 {
                break;
            }
        }
    }
    mot_dong(&lines.join(" "))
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
    let uses = trich_uses(&parsed.text, &parsed.cst.root);
    let mut ds: Vec<(u32, u32, String, NodeKind)> = Vec::new();
    for e in &parsed.cst.root.elems {
        let Elem::Node(n) = e else { continue };
        if !la_item(n.kind) {
            continue;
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
            if p.is_dir() {
                let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
                if name == ".git" || name == "target" || name == ".vis" {
                    continue;
                }
                walk(&p, out);
            } else if p
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| x == "vis" || x == "vish")
            {
                out.push(p);
            }
        }
    }
    walk(dir, &mut out);
    out.sort_by(|a, b| rel_slash(dir, a).cmp(&rel_slash(dir, b)));
    out
}

fn anchor_tep(rel: &str) -> String {
    anchor_slug(rel)
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    let mut path: Option<String> = None;
    let mut format = "md".to_string();
    let mut public_only = false;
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
            "--public-only" => {
                public_only = true;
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
    if format != "md" && format != "json" {
        eprintln!("vis doc: `--format` phải là `md` hoặc `json`");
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
            let Ok(text) = std::fs::read_to_string(fp) else {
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
        if format == "json" {
            print!("{}", in_json_thu_muc(&dir_hien, &files));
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
                            let name = u.trim_start_matches("./");
                            let mut found = None;
                            for g in &files {
                                let stem =
                                    g.path.trim_end_matches(".vis").trim_end_matches(".vish");
                                if stem == name
                                    || g.path == format!("{name}.vis")
                                    || g.path == format!("{name}.vish")
                                {
                                    found = Some(anchor_tep(&g.path));
                                    break;
                                }
                            }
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
    let Ok(text) = std::fs::read_to_string(&path_s) else {
        eprintln!("vis doc: không đọc được `{path_s}`");
        return ExitCode::from(2);
    };
    let mode = mode_tu_path(p);
    match trich_tep(&path_s, &text, mode, public_only) {
        Ok(td) => {
            if format == "json" {
                print!("{}", in_json_don(&path_s, &td.items));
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
