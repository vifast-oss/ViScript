// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-270 / ST-399c (ADR-007)** — `textDocument/codeAction` cho LSP.
//!
//! - `source.fixAll`: "Định dạng tài liệu" — full-document format bằng `vis_fmt::format_mode`.
//! - `quickfix`: thêm `use std.<mod>` cho 10 module stdlib khi chẩn đoán VS0301 gợi ý module đó.

use std::collections::BTreeSet;

use vis_core::value::Value;
use vis_syntax::Mode;

use super::dinh_dang::edit_toan_tep;
use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::KetQua;

const TIEU_DE: &str = "Định dạng tài liệu";
const LOAI_FIXALL: &str = "source.fixAll";
const LOAI_QUICKFIX: &str = "quickfix";
const STD_MODULES: &[&str] = &[
    "fs", "http", "json", "list", "map", "net", "path", "sqlite", "str", "time",
];

/// `codeActionProvider` của `initialize`.
pub fn provider() -> Value {
    m(vec![(
        "codeActionKinds",
        Value::list(vec![s(LOAI_FIXALL), s(LOAI_QUICKFIX)]),
    )])
}

fn cho_phep(only: Option<&[String]>, kind: &str) -> bool {
    let Some(only) = only else { return true };
    if only.is_empty() {
        return true;
    }
    only.iter().any(|o| {
        o == kind
            || kind.starts_with(&(o.clone() + "."))
            || o.starts_with(&(kind.to_string() + "."))
    })
}

fn chen_use(text: &str, module: &str) -> String {
    let dong = format!("use std.{module}\n");
    let mut byte = 0usize;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start_matches([' ', '\t']);
        if trimmed.starts_with('#') {
            byte += line.len();
        } else {
            break;
        }
    }
    // handle file with no trailing newline and only comments
    if byte == 0
        && text
            .lines()
            .all(|l| l.trim_start_matches([' ', '\t']).starts_with('#'))
        && !text.is_empty()
    {
        // all comment lines but maybe last has no \n
        byte = text.len();
        if !text.ends_with('\n') {
            return format!("{text}\n{dong}");
        }
    }
    let mut out = String::with_capacity(text.len() + dong.len());
    out.push_str(&text[..byte]);
    out.push_str(&dong);
    out.push_str(&text[byte..]);
    out
}

fn da_co_use(text: &str, module: &str) -> bool {
    let needle = format!("use std.{module}");
    for line in text.lines() {
        let t = line.trim();
        if t == needle
            || t.starts_with(&format!("{needle} "))
            || t.starts_with(&format!("{needle}\t"))
        {
            return true;
        }
    }
    false
}

fn quickfix_use_std(kq: &KetQua, uri: &str, ctx_diags: &[Value]) -> Vec<Value> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut actions = Vec::new();
    let mut pairs: Vec<(String, String)> = kq
        .ds
        .iter()
        .map(|d| (d.ma.to_string(), d.message.clone()))
        .collect();
    for v in ctx_diags {
        if let Value::Map(m) = v {
            let ma = super::jsonrpc::lay(m, "code")
                .and_then(|c| match c {
                    Value::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            let msg = super::jsonrpc::lay(m, "message")
                .and_then(|c| match c {
                    Value::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            if !ma.is_empty() || !msg.is_empty() {
                pairs.push((ma, msg));
            }
        }
    }
    for (ma, msg) in &pairs {
        if ma != "VS0301" {
            continue;
        }
        for &module in STD_MODULES {
            let pat = format!("std.{module}");
            if !msg.contains(&pat) {
                continue;
            }
            if da_co_use(&kq.text, module) {
                continue;
            }
            if !seen.insert(module.to_string()) {
                continue;
            }
            let new_text = chen_use(&kq.text, module);
            let (l0, c0) = (0u32, 0u32);
            let (l1, c1) = super::vi_tri::vi_tri_utf16(&kq.text, kq.text.len());
            actions.push(m(vec![
                ("title", s(&format!("Thêm `use std.{module}`"))),
                ("kind", s(LOAI_QUICKFIX)),
                (
                    "edit",
                    m(vec![(
                        "changes",
                        m(vec![(
                            uri,
                            Value::list(vec![m(vec![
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
                                ("newText", s(&new_text)),
                            ])]),
                        )]),
                    )]),
                ),
            ]));
        }
    }
    actions
}

/// Phản hồi `textDocument/codeAction`.
pub fn tra_loi(
    kq: &KetQua,
    uri: &str,
    mode: Mode,
    only: Option<&[String]>,
    ctx_diags: &[Value],
    id: &Value,
) -> Vec<u8> {
    let mut actions: Vec<Value> = Vec::new();

    if cho_phep(only, LOAI_FIXALL) {
        if let Some(edit) = edit_toan_tep(kq, mode) {
            actions.push(m(vec![
                ("title", s(TIEU_DE)),
                ("kind", s(LOAI_FIXALL)),
                (
                    "edit",
                    m(vec![("changes", m(vec![(uri, Value::list(vec![edit]))]))]),
                ),
            ]));
        }
    }

    if cho_phep(only, LOAI_QUICKFIX) {
        actions.extend(quickfix_use_std(kq, uri, ctx_diags));
    }

    phan_hoi(id, Value::list(actions))
}
