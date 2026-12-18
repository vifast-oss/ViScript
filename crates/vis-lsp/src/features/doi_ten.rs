// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-272** — `textDocument/rename` (đổi tên trong tệp) cho LSP.
//!
//! Chỉ đổi các token **định danh** trùng tên (lexer), nên không chạm chuỗi/chú thích/từ khoá.
//! Tên mới phải là định danh hợp lệ và không phải từ khoá; nếu không ⇒ `result:null`.
//! Trả `WorkspaceEdit` dạng `changes: { uri: TextEdit[] }`, cap 200.

use std::collections::BTreeMap;

use vis_core::value::Value;
use vis_syntax::{is_keyword, lex, Kind, Mode, Span};

use super::goi_y::tu_tai;
use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::KetQua;
use super::vi_tri::khoang;

/// Định danh ViScript: chữ cái/`_` đầu, sau đó chữ/số/`_`; không phải từ khoá.
fn ten_hop_le(ten: &str) -> bool {
    if ten.is_empty() || ten == "_" || is_keyword(ten) {
        return false;
    }
    let mut it = ten.chars();
    match it.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        _ => return false,
    }
    it.all(|c| c.is_alphanumeric() || c == '_')
}

fn sua_tep(
    text: &str,
    ten_cu: &str,
    ten_moi: &str,
    mode: Mode,
    fn_span: Option<Span>,
    hir: Option<&vis_hir::hir::Hir>,
) -> Vec<Value> {
    let lexed = lex(text, mode);
    let pos = |line: u32, character: u32| {
        m(vec![
            ("line", Value::Int(line as i64)),
            ("character", Value::Int(character as i64)),
        ])
    };
    let mut edits: Vec<Value> = Vec::new();
    for t in &lexed.tokens {
        if t.kind != Kind::Ident || t.text != ten_cu {
            continue;
        }
        let ok = if let Some(fs) = fn_span {
            fs.start <= t.span.start
                && t.span.end <= fs.end
                && !super::dinh_nghia::la_truy_cap_thanh_vien(text, t.span)
        } else if let Some(h) = hir {
            !super::dinh_nghia::bi_che_khuat_cuc_bo(h, text, ten_cu, t.span)
        } else {
            true
        };
        if !ok {
            continue;
        }
        let ((l0, c0), (l1, c1)) = khoang(text, t.span);
        edits.push(m(vec![
            (
                "range",
                m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
            ),
            ("newText", s(ten_moi)),
        ]));
        if edits.len() >= 200 {
            break;
        }
    }
    edits
}

/// **ST-1295** — dựng `TextEdit` từ các span đã phân giải theo HIR (biến cấp kịch bản).
fn sua_tu_spans(text: &str, spans: &[Span], ten_moi: &str) -> Vec<Value> {
    let pos = |line: u32, character: u32| {
        m(vec![
            ("line", Value::Int(line as i64)),
            ("character", Value::Int(character as i64)),
        ])
    };
    let mut edits: Vec<Value> = Vec::new();
    for sp in spans {
        let ((l0, c0), (l1, c1)) = khoang(text, *sp);
        edits.push(m(vec![
            (
                "range",
                m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
            ),
            ("newText", s(ten_moi)),
        ]));
        if edits.len() >= 200 {
            break;
        }
    }
    edits
}

/// **ST-399b (ADR-007)** — rename tôn trọng phạm vi cục bộ và đa tệp workspace.
#[allow(clippy::too_many_arguments)]
pub fn tra_loi_rename_ws(
    kq: &KetQua,
    uri: &str,
    byte: usize,
    ten_moi: &str,
    mode: Mode,
    root: Option<&std::path::Path>,
    tai_lieu_mo: &[(String, String)],
    id: &Value,
) -> Vec<u8> {
    if !ten_hop_le(ten_moi) {
        return phan_hoi(id, Value::none());
    }
    let (start, end) = tu_tai(&kq.text, byte);
    if start == end {
        return phan_hoi(id, Value::none());
    }
    let ten_cu = &kq.text[start..end];
    if ten_cu == ten_moi {
        return phan_hoi(id, Value::none());
    }
    let pham_vi = super::dinh_nghia::pham_vi_cuc_bo(&kq.hir, &kq.text, ten_cu, byte);
    let sym_cap_tep =
        super::bien_cap_hir::sym_bien_cap_tep(&kq.hir, &kq.text, ten_cu, Span::new(start, end));
    let mut changes: BTreeMap<String, Vec<Value>> = BTreeMap::new();

    if let Some(sym) = sym_cap_tep {
        let spans = super::bien_cap_hir::spans_bien_cap_tep(&kq.hir, &kq.text, ten_cu, sym);
        let edits = sua_tu_spans(&kq.text, &spans, ten_moi);
        if !edits.is_empty() {
            changes.insert(uri.to_string(), edits);
        }
    } else {
        let edits_hien_tai = sua_tep(&kq.text, ten_cu, ten_moi, mode, pham_vi, Some(&kq.hir));
        if !edits_hien_tai.is_empty() {
            changes.insert(uri.to_string(), edits_hien_tai);
        }

        if pham_vi.is_none() {
            let khac = super::workspace::thu_thap_van_ban_workspace(root, tai_lieu_mo, uri);
            for (u, text) in khac {
                let mode_khac = super::mode_cua(&u);
                let hir_khac = super::phan_tich::phan_tich(&text, mode_khac).hir;
                let edits = sua_tep(&text, ten_cu, ten_moi, mode_khac, None, Some(&hir_khac));
                if !edits.is_empty() {
                    changes.insert(u, edits);
                }
            }
        }
    }

    if changes.is_empty() {
        return phan_hoi(id, Value::none());
    }
    let entries: Vec<(String, Value)> = changes
        .into_iter()
        .map(|(u, ed)| (u, Value::list(ed)))
        .collect();
    phan_hoi(
        id,
        m(vec![(
            "changes",
            Value::map(
                entries
                    .into_iter()
                    .map(|(k, v)| (Value::Str(k), v))
                    .collect(),
            ),
        )]),
    )
}

/// **ST-280**: `textDocument/prepareRename` — trả `{range, placeholder}` nếu từ tại con trỏ là
/// định danh hợp lệ (không phải từ khoá), ngược lại `null`.
pub fn tra_loi_prepare(kq: &KetQua, byte: usize, mode: Mode, id: &Value) -> Vec<u8> {
    let (start, end) = tu_tai(&kq.text, byte);
    if start == end {
        return phan_hoi(id, Value::none());
    }
    let ten = &kq.text[start..end];
    if !ten_hop_le(ten) {
        return phan_hoi(id, Value::none());
    }
    let la_dinh_danh = lex(&kq.text, mode)
        .tokens
        .iter()
        .any(|t| t.kind == Kind::Ident && t.span.start == start && t.span.end == end);
    if !la_dinh_danh {
        return phan_hoi(id, Value::none());
    }
    let ((l0, c0), (l1, c1)) = khoang(&kq.text, Span::new(start, end));
    phan_hoi(
        id,
        m(vec![
            (
                "range",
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
                ]),
            ),
            ("placeholder", s(ten)),
        ]),
    )
}
