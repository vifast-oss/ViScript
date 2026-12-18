// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-275** — `textDocument/foldingRange` cho LSP.
//!
//! Gấp theo khai báo **nhiều dòng** trong cây ký hiệu (fn/type/enum/trait, trường/variant lồng).
//! `endLine` là dòng cuối thực sự có nội dung: span kết thúc ở đầu dòng kế ⇒ lùi một dòng.
//! **ST-1324 (VD-963)** — thêm vùng gấp cho cụm **≥ 2 dòng chú thích đứng riêng** liên tiếp
//! (`#`/`##`, kể cả sau thụt lề; không gộp dòng trong chuỗi nhiều dòng), với `kind: "comment"`.
//! **ST-1336 (VD-975)** — thêm vùng gấp cho khối điều khiển nhiều dòng (`if`/`for`/`while`/
//! `loop`/`scope`/`match`, kể cả dạng biểu thức) từ CST; **ST-1343 (VD-982)** thêm nhánh
//! `elif`/`else`/`match arm` nhiều dòng.

use vis_core::value::Value;
use vis_syntax::{Elem, Kind, Mode, Node, NodeKind, Span};

use super::jsonrpc::{m, phan_hoi};
use super::phan_tich::KetQua;
use super::vi_tri::vi_tri_utf16;

struct Khoang {
    start: u32,
    end: u32,
    /// `Some("comment")` cho cụm chú thích; `None` cho khai báo (giữ JSON cũ).
    kind: Option<&'static str>,
}

fn dong(text: &str, span: Span) -> (u32, u32) {
    let (sl, _) = vi_tri_utf16(text, span.start);
    let (mut el, ec) = vi_tri_utf16(text, span.end);
    if ec == 0 && el > sl {
        el -= 1;
    }
    (sl, el)
}

fn gom(text: &str, ds: &[super::ky_hieu::KyHieu], out: &mut Vec<Khoang>) {
    for k in ds {
        let (sl, el) = dong(text, k.span);
        if el > sl {
            out.push(Khoang {
                start: sl,
                end: el,
                kind: None,
            });
            if out.len() >= 500 {
                return;
            }
        }
        gom(text, &k.con, out);
    }
}

/// **ST-1324 (VD-963)** — cụm ≥ 2 dòng chỉ chứa chú thích `#`/`##` đứng liên tiếp (cùng block,
/// không có dòng trống/dòng mã xen giữa). Dùng lexer để bỏ qua `#` nằm trong chuỗi nhiều dòng.
fn gom_chu_thich(text: &str, out: &mut Vec<Khoang>) {
    let lexed = vis_syntax::lex(text, Mode::Script);
    let src = &lexed.text;
    let mut cur: Option<(u32, u32)> = None;
    for t in &lexed.tokens {
        if !matches!(t.kind, Kind::Comment | Kind::DocComment) {
            continue;
        }
        let start = t.span.start.min(src.len());
        let line_start = src[..start].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let doc_rieng = src[line_start..start]
            .chars()
            .all(|c| c == ' ' || c == '\t');
        if !doc_rieng {
            if let Some((s, e)) = cur.take() {
                if e > s {
                    out.push(Khoang {
                        start: s - 1,
                        end: e - 1,
                        kind: Some("comment"),
                    });
                }
            }
            continue;
        }
        let line = t.line; // 1-based
        match cur {
            Some((s, e)) if line == e + 1 => cur = Some((s, line)),
            Some((s, e)) => {
                if e > s {
                    out.push(Khoang {
                        start: s - 1,
                        end: e - 1,
                        kind: Some("comment"),
                    });
                }
                cur = Some((line, line));
            }
            None => cur = Some((line, line)),
        }
        if out.len() >= 1000 {
            return;
        }
    }
    if let Some((s, e)) = cur {
        if e > s {
            out.push(Khoang {
                start: s - 1,
                end: e - 1,
                kind: Some("comment"),
            });
        }
    }
}

/// **ST-1336 (VD-975)** — khối điều khiển nhiều dòng từ CST (If/For/While/Loop/Scope/Match,
/// gồm cả dạng biểu thức `if`/`match`), không gắn `kind`.
fn cuoi_noi_dung(n: &Node, toks: &[vis_syntax::Token]) -> usize {
    let mut end = n
        .tokens(toks)
        .filter(|t| {
            !matches!(
                t.kind,
                Kind::Newline | Kind::Indent | Kind::Dedent | Kind::Eof
            )
        })
        .map(|t| t.span.end)
        .max()
        .unwrap_or(0);
    for e in &n.elems {
        if let Elem::Node(c) = e {
            end = end.max(cuoi_noi_dung(c, toks));
        }
    }
    end
}

fn gom_khoi(n: &Node, toks: &[vis_syntax::Token], text: &str, out: &mut Vec<Khoang>) {
    if matches!(
        n.kind,
        NodeKind::IfStmt
            | NodeKind::ForStmt
            | NodeKind::WhileStmt
            | NodeKind::LoopStmt
            | NodeKind::ScopeStmt
            | NodeKind::MatchStmt
            | NodeKind::IfExpr
            | NodeKind::MatchExpr
            | NodeKind::ElifArm
            | NodeKind::ElseArm
            | NodeKind::MatchArm
    ) {
        let (sl, _) = vi_tri_utf16(text, n.span.start);
        let end = cuoi_noi_dung(n, toks);
        let (el, _) = vi_tri_utf16(text, end);
        if el > sl {
            out.push(Khoang {
                start: sl,
                end: el,
                kind: None,
            });
        }
    }
    for e in &n.elems {
        if let Elem::Node(c) = e {
            gom_khoi(c, toks, text, out);
        }
    }
}

/// Phản hồi `textDocument/foldingRange` (mảng `FoldingRange`).
pub fn tra_loi_folding(kq: &KetQua, mode: Mode, id: &Value) -> Vec<u8> {
    let mut ds = Vec::new();
    gom(&kq.text, &kq.ky_hieu, &mut ds);
    gom_chu_thich(&kq.text, &mut ds);
    let parsed = vis_syntax::parse(&kq.text, mode);
    gom_khoi(&parsed.cst.root, &parsed.cst.tokens, &kq.text, &mut ds);
    ds.sort_by_key(|k| (k.start, k.end, k.kind));
    ds.dedup_by_key(|k| (k.start, k.end, k.kind));
    ds.truncate(500);
    let out: Vec<Value> = ds
        .into_iter()
        .map(|k| {
            let mut kv = vec![
                ("startLine", Value::Int(k.start as i64)),
                ("endLine", Value::Int(k.end as i64)),
            ];
            if let Some(kind) = k.kind {
                kv.push(("kind", Value::Str(kind.to_string())));
            }
            m(kv)
        })
        .collect();
    phan_hoi(id, Value::list(out))
}
