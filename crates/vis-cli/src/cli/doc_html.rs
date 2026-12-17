// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1218** — khối sinh HTML của `vis doc`, tách khỏi `doc.rs` để giữ trần R1.

use std::path::Path;

use super::{anchor_slug, anchor_tep, tim_tep_use, Muc, TaiLieuTep};

pub(super) fn esc_html(s: &str) -> String {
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

pub(super) fn html_trang(tieu_de: &str, than: &str) -> String {
    html_trang_ngon(tieu_de, than, "vi")
}

pub(super) fn html_trang_ngon(tieu_de: &str, than: &str, lang: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{HTML_STYLE}</style>\n</head>\n<body>\n{than}</body>\n</html>\n",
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

pub(super) fn in_html_don(path: &str, items: &[Muc], public_only: bool) -> String {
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

pub(super) fn in_html_thu_muc(dir: &str, files: &[TaiLieuTep], public_only: bool) -> String {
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

pub(super) fn ghi_trang(p: &Path, noi_dung: &str) -> Result<(), String> {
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

pub(super) fn ghi_html_thu_muc(
    out: &Path,
    files: &[TaiLieuTep],
    public_only: bool,
) -> Result<(), String> {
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
