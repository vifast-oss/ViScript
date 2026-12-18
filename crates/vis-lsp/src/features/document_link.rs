// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1307 (VD-953)** — `textDocument/documentLink` cho module địa phương trong `use`/`from`.
//!
//! Trả `DocumentLink[]` dạng `{range, target}` cho từng đường dẫn module **tương đối** (hoặc
//! không có tiền tố `std`/`pkg`) trỏ tới tệp `.vis`/`.vish` có thật trên đĩa; bỏ qua `std`,
//! `pkg` và module không tìm thấy. `range` phủ đúng token đường dẫn (0-based UTF-16, tab = 1);
//! giữ thứ tự nguồn, tối đa **200** liên kết. Dùng chung luật `tach_duong_dan` của parser.

use std::path::{Path, PathBuf};

use vis_core::value::Value;
use vis_syntax::use_spec::{ghep_duong_dan, tach_duong_dan};
use vis_syntax::{Kind, Mode, NodeKind, Span};

use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::KetQua;
use super::vi_tri::khoang;

const TOI_DA: usize = 200;

/// Ứng viên tệp của một đoạn đường dẫn module, cùng thứ tự ưu tiên như loader (`Mode`).
fn ung_vien(goc: &Path, path: &[String], mode: Mode) -> Vec<PathBuf> {
    let Some(first) = path.first().map(String::as_str) else {
        return Vec::new();
    };
    if path.is_empty() || first == "std" || first == "pkg" {
        return Vec::new();
    }
    let mut p = goc.to_path_buf();
    for seg in path {
        match seg.as_str() {
            "" | "." => {}
            ".." => p.push(".."),
            s => p.push(s),
        }
    }
    let co_duoi = p
        .extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| x == "vis" || x == "vish");
    if co_duoi {
        return vec![p];
    }
    let (a, b) = if mode == Mode::Command {
        ("vish", "vis")
    } else {
        ("vis", "vish")
    };
    let mut pa = p.clone();
    pa.set_extension(a);
    let mut pb = p.clone();
    pb.set_extension(b);
    vec![pa, pb, p]
}

/// Giải đường dẫn tương đối từ thư mục tệp hiện tại; chỉ trả tệp **có thật** (canonicalize nếu được).
fn giai(goc: &Path, path: &[String], mode: Mode) -> Option<PathBuf> {
    for c in ung_vien(goc, path, mode) {
        if c.is_file() {
            return Some(std::fs::canonicalize(&c).unwrap_or(c));
        }
    }
    None
}

fn them_lien_ket(
    text: &str,
    goc: &Path,
    mode: Mode,
    span: Span,
    path: &[String],
    out: &mut Vec<(Span, String)>,
) {
    if out.len() >= TOI_DA || span.start >= span.end || span.end > text.len() {
        return;
    }
    let Some(dich) = giai(goc, path, mode) else {
        return;
    };
    let target = crate::duong_thanh_uri(&dich, cfg!(windows));
    if out.iter().any(|(s, _)| *s == span) {
        return;
    }
    out.push((span, target));
}

fn gom(n: &vis_syntax::Node, text: &str, goc: &Path, mode: Mode, out: &mut Vec<(Span, String)>) {
    match n.kind {
        NodeKind::UseDecl => {
            let prefix_node = n.child(NodeKind::DottedPath);
            let prefix = prefix_node
                .map(|p| tach_duong_dan(text.get(p.span.start..p.span.end).unwrap_or("")))
                .unwrap_or_default();
            let nhom = prefix_node.is_some();
            for item in n.children().filter(|c| c.kind == NodeKind::UseItem) {
                let Some(dp) = item.child(NodeKind::DottedPath) else {
                    continue;
                };
                let raw = text.get(dp.span.start..dp.span.end).unwrap_or("");
                let path = if nhom {
                    ghep_duong_dan(&prefix, raw)
                } else {
                    tach_duong_dan(raw)
                };
                them_lien_ket(text, goc, mode, dp.span, &path, out);
            }
        }
        NodeKind::FromUseDecl => {
            // Chỉ đường dẫn module sau `from`; các item sau `use` là tên mục, không phải file.
            if let Some(mp) = n.child(NodeKind::DottedPath) {
                let raw = text.get(mp.span.start..mp.span.end).unwrap_or("");
                let path = tach_duong_dan(raw);
                them_lien_ket(text, goc, mode, mp.span, &path, out);
            }
        }
        _ => {}
    }
}

fn vi_tri(text: &str, span: Span) -> Value {
    let ((l0, c0), (l1, c1)) = khoang(text, span);
    m(vec![
        (
            "start",
            m(vec![
                ("line", Value::Int(l0 as i64)),
                ("character", Value::Int(c0 as i64)),
            ]),
        ),
        (
            "end",
            m(vec![
                ("line", Value::Int(l1 as i64)),
                ("character", Value::Int(c1 as i64)),
            ]),
        ),
    ])
}

fn la_ky_tu_url(c: char) -> bool {
    !c.is_whitespace() && !matches!(c, '<' | '>' | '"' | '{' | '}' | '|' | '\\' | '^' | '`')
}

/// **ST-1314 (VD-958)** — tìm URL `http://`/`https://` trong chú thích và literal chuỗi; cắt dấu
/// câu cuối URL (`.,;:!?` và ngoặc đóng không cân bằng) để liên kết mở đúng đích.
fn them_url(text: &str, tok_span: Span, out: &mut Vec<(Span, String)>) {
    if tok_span.start >= tok_span.end || tok_span.end > text.len() {
        return;
    }
    let src = &text[tok_span.start..tok_span.end];
    let mut i = 0usize;
    while i < src.len() && out.len() < TOI_DA {
        let rest = &src[i..];
        let Some(rel) = rest.find("http://").or_else(|| rest.find("https://")) else {
            break;
        };
        let bat_dau = i + rel;
        let mut end = bat_dau;
        for (off, ch) in src[bat_dau..].char_indices() {
            if !la_ky_tu_url(ch) {
                break;
            }
            end = bat_dau + off + ch.len_utf8();
        }
        loop {
            if end <= bat_dau {
                break;
            }
            let con = &src[bat_dau..end];
            let last = con.chars().next_back().unwrap_or(' ');
            let cat = matches!(last, '.' | ',' | ';' | ':' | '!' | '?');
            let dong = matches!(last, '"' | '\'');
            let ngoac = (last == ')' && con.matches(')').count() > con.matches('(').count())
                || (last == ']' && con.matches(']').count() > con.matches('[').count())
                || (last == '}' && con.matches('}').count() > con.matches('{').count());
            if cat || dong || ngoac {
                end -= last.len_utf8();
            } else {
                break;
            }
        }
        if end > bat_dau {
            let span = Span::new(tok_span.start + bat_dau, tok_span.start + end);
            let target = text[span.start..span.end].to_string();
            if !out.iter().any(|(s, _)| *s == span) {
                out.push((span, target));
            }
        }
        i = end.max(bat_dau + 4);
    }
}

/// Danh sách liên kết thô `(span văn bản chuẩn hoá, target URI)` theo thứ tự nguồn.
pub(crate) fn lien_ket(text: &str, uri: &str, mode: Mode) -> Vec<(Span, String)> {
    let Some(duong) = crate::uri_thanh_duong(uri) else {
        return Vec::new();
    };
    let doc = Path::new(&duong);
    let goc = doc
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parsed = vis_syntax::parse(text, mode);
    let mut out = Vec::new();
    for n in parsed.cst.root.children() {
        gom(n, &parsed.text, goc, mode, &mut out);
    }
    for t in &parsed.cst.tokens {
        if matches!(
            t.kind,
            Kind::Comment
                | Kind::DocComment
                | Kind::Str
                | Kind::RawStr
                | Kind::MultiStr
                | Kind::RawMulti
        ) {
            them_url(&parsed.text, t.span, &mut out);
        }
    }
    out.sort_by_key(|(sp, _)| sp.start);
    out.truncate(TOI_DA);
    out
}

/// Phản hồi `textDocument/documentLink` (mảng `DocumentLink`).
pub fn tra_loi(kq: &KetQua, uri: &str, mode: Mode, id: &Value) -> Vec<u8> {
    let ds: Vec<Value> = lien_ket(&kq.text, uri, mode)
        .into_iter()
        .map(|(sp, target)| {
            m(vec![
                ("range", vi_tri(&kq.text, sp)),
                ("target", s(&target)),
            ])
        })
        .collect();
    phan_hoi(id, Value::list(ds))
}
