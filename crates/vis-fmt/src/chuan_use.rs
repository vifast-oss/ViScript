// SPDX-License-Identifier: Apache-2.0
//! **ST-879/ST-880d** — chuẩn hoá/gom khối `use`/`from`/`pub use`/`pub from`/`pub(pkg) use`/
//! `pub(pkg) from` (opt-in `normalize_use`).
//!
//! Quy tắc tất định, idempotent:
//! - tách từng node `use`/`from` thành dạng chuẩn một dòng;
//! - sắp mục theo thứ tự byte và khử trùng lặp;
//! - `use <tiền tố>:` chỉ dùng khi một node/nhóm có ≥ 2 mục cùng tiền tố; một mục giữ dạng
//!   đường dẫn đầy đủ (`use std/fs`, `use std/fs as f`);
//! - gom các node liền kề (không có chú thích/dòng trống/khai báo khác chen giữa) cùng
//!   `pub` + cùng kiểu + cùng tiền tố;
//! - node có chú thích bên trong hoặc đường dẫn đặc biệt không gom thì giữ nguyên văn.

use std::collections::BTreeMap;

use vis_syntax::use_spec::{doc_use_node, UseBinding, UseMode, Visibility};
use vis_syntax::{Node, NodeKind, ParseOutput};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Khoa {
    /// 0 = private, 1 = `pub(pkg)`, 2 = `pub` — giữ ranh giới từng nhóm visibility.
    vis: u8,
    mode: u8,
    prefix: String,
}

fn ma_vis(v: Visibility) -> u8 {
    match v {
        Visibility::Private => 0,
        Visibility::Package => 1,
        Visibility::Public => 2,
    }
}

fn tien_to_vis(v: Visibility) -> &'static str {
    match v {
        Visibility::Private => "",
        Visibility::Package => "pub(pkg) ",
        Visibility::Public => "pub ",
    }
}

impl Khoa {
    fn tu_binding(b: &UseBinding) -> Option<Self> {
        let (prefix, _) = tach_binding(b)?;
        // Tiền tố `.`/`..` trần không có dạng nhóm hợp lệ (`use .: a` bị parser từ chối).
        if matches!(prefix.as_str(), "." | "..") {
            return None;
        }
        Some(Khoa {
            vis: ma_vis(b.vis),
            mode: match b.mode {
                UseMode::Namespace => 0,
                UseMode::From => 1,
            },
            prefix,
        })
    }
}

fn tach_binding(b: &UseBinding) -> Option<(String, String)> {
    match b.mode {
        UseMode::Namespace => {
            if b.path.len() < 2 {
                return None;
            }
            let prefix = b.path[..b.path.len() - 1].join("/");
            let muc = b.path[b.path.len() - 1].clone();
            Some((prefix, muc))
        }
        UseMode::From => {
            if b.path.is_empty() {
                return None;
            }
            let prefix = b.path.join("/");
            let muc = b.item.clone()?;
            Some((prefix, muc))
        }
    }
}

fn muc_ascii(muc: &str, alias: &Option<String>) -> String {
    match alias {
        Some(a) => format!("{muc} as {a}"),
        None => muc.to_string(),
    }
}

fn duong_day_du(b: &UseBinding) -> String {
    b.path.join("/")
}

fn render_nhom(
    vis: Visibility,
    mode: UseMode,
    prefix: &str,
    items: &[(String, Option<String>)],
) -> String {
    let pub_prefix = tien_to_vis(vis);
    match mode {
        UseMode::Namespace => {
            if items.len() == 1 {
                let (muc, alias) = &items[0];
                let full = if prefix.is_empty() {
                    muc.clone()
                } else {
                    format!("{prefix}/{muc}")
                };
                match alias {
                    Some(a) => format!("{pub_prefix}use {full} as {a}"),
                    None => format!("{pub_prefix}use {full}"),
                }
            } else {
                let ds: Vec<String> = items.iter().map(|(m, a)| muc_ascii(m, a)).collect();
                format!("{pub_prefix}use {prefix}: {}", ds.join(", "))
            }
        }
        UseMode::From => {
            let ds: Vec<String> = items.iter().map(|(m, a)| muc_ascii(m, a)).collect();
            format!("{pub_prefix}from {prefix} use {}", ds.join(", "))
        }
    }
}

fn render_flat(b: &[UseBinding]) -> String {
    let vis = b.first().map(|x| x.vis).unwrap_or(Visibility::Private);
    let pub_prefix = tien_to_vis(vis);
    let mut ds: Vec<String> = b
        .iter()
        .map(|x| {
            let mut s = duong_day_du(x);
            if let Some(a) = &x.alias {
                s.push_str(" as ");
                s.push_str(a);
            }
            s
        })
        .collect();
    ds.sort();
    ds.dedup();
    format!("{pub_prefix}use {}", ds.join(", "))
}

/// Chuẩn hoá một node `use`/`from`. Trả `(Khoá gom nếu hợp lệ, dòng chuẩn)`.
fn chuan_node(n: &Node, out: &ParseOutput) -> Option<(Option<Khoa>, String)> {
    let raw = out.text.get(n.span.start..n.span.end)?;
    if raw.contains('#') {
        return None;
    }
    let binds = doc_use_node(n, &out.cst.tokens, &out.text);
    if binds.is_empty() {
        return None;
    }
    let mode = binds[0].mode;
    if binds.iter().any(|b| b.mode != mode) {
        return None;
    }
    let keys: Vec<Option<Khoa>> = binds.iter().map(Khoa::tu_binding).collect();
    let (Some(k0), true) = (
        keys.first().cloned().flatten(),
        keys.iter()
            .all(|k| k.as_ref() == keys.first().and_then(|x| x.as_ref())),
    ) else {
        // Không phải mọi binding cùng một khoá: giữ danh sách phẳng chuẩn hoá (chỉ Namespace
        // mới có hỗn hợp tiền tố; From luôn cùng đường dẫn).
        if mode == UseMode::From {
            return None;
        }
        return Some((None, render_flat(&binds)));
    };
    let mut map: BTreeMap<(String, Option<String>), ()> = BTreeMap::new();
    for b in &binds {
        let (_, muc) = tach_binding(b)?;
        map.insert((muc, b.alias.clone()), ());
    }
    let items: Vec<(String, Option<String>)> = map.into_keys().collect();
    let vis = binds[0].vis;
    Some((Some(k0.clone()), render_nhom(vis, mode, &k0.prefix, &items)))
}

fn gom_items(b: &[UseBinding]) -> Vec<(String, Option<String>)> {
    let mut map: BTreeMap<(String, Option<String>), ()> = BTreeMap::new();
    for x in b {
        if let Some((_, muc)) = tach_binding(x) {
            map.insert((muc, x.alias.clone()), ());
        }
    }
    map.into_keys().collect()
}

fn gap_cho_phep_gom(gap: &str) -> bool {
    !gap.contains('#')
        && gap.chars().filter(|c| *c == '\n').count() == 1
        && gap
            .chars()
            .all(|c| c == '\n' || c == ' ' || c == '\t' || c == '\r')
}

/// Chuẩn hoá/gom `use`/`from` của văn bản đã định dạng. Không parse được ⇒ trả nguyên bản.
pub(crate) fn chuan_use(src: &str) -> String {
    let out = vis_syntax::parse(src, vis_syntax::Mode::Script);
    if !out.diagnostics.is_empty() {
        return src.to_string();
    }
    let nodes: Vec<&Node> = out
        .cst
        .root
        .children()
        .filter(|n| matches!(n.kind, NodeKind::UseDecl | NodeKind::FromUseDecl))
        .collect();
    if nodes.is_empty() {
        return src.to_string();
    }
    struct Muc<'a> {
        node: &'a Node,
        key: Option<Khoa>,
        line: String,
        binds: Vec<UseBinding>,
        trailing_comment: bool,
    }
    let mut ds: Vec<Muc> = Vec::with_capacity(nodes.len());
    for n in &nodes {
        let binds = doc_use_node(n, &out.cst.tokens, &out.text);
        let line_end = out
            .text
            .get(n.span.end..)
            .and_then(|s| s.find('\n').map(|k| n.span.end + k))
            .unwrap_or(out.text.len());
        let trailing = out
            .text
            .get(n.span.end..line_end)
            .map(|s| s.trim().starts_with('#'))
            .unwrap_or(false);
        match chuan_node(n, &out) {
            Some((key, line)) => ds.push(Muc {
                node: n,
                key,
                line,
                binds,
                trailing_comment: trailing,
            }),
            None => {
                let raw = out
                    .text
                    .get(n.span.start..n.span.end)
                    .unwrap_or("")
                    .to_string();
                ds.push(Muc {
                    node: n,
                    key: None,
                    line: raw,
                    binds,
                    trailing_comment: trailing,
                });
            }
        }
    }
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0usize;
    while i < ds.len() {
        let dau = &ds[i];
        let Some(key) = dau.key.clone() else {
            if src.get(dau.node.span.start..dau.node.span.end) != Some(dau.line.as_str()) {
                edits.push((dau.node.span.start, dau.node.span.end, dau.line.clone()));
            }
            i += 1;
            continue;
        };
        let mut j = i + 1;
        let mut end = dau.node.span.end;
        let mut combined: Vec<UseBinding> = dau.binds.clone();
        while j < ds.len() {
            if dau.trailing_comment {
                break;
            }
            let tip = &ds[j];
            if tip.key.as_ref() != Some(&key) || tip.trailing_comment {
                break;
            }
            let gap = &src[end..tip.node.span.start];
            if !gap_cho_phep_gom(gap) {
                break;
            }
            combined.extend(tip.binds.iter().cloned());
            end = tip.node.span.end;
            j += 1;
        }
        let line = if j == i + 1 {
            dau.line.clone()
        } else {
            let items = gom_items(&combined);
            let vis = match key.vis {
                2 => Visibility::Public,
                1 => Visibility::Package,
                _ => Visibility::Private,
            };
            render_nhom(
                vis,
                if key.mode == 0 {
                    UseMode::Namespace
                } else {
                    UseMode::From
                },
                &key.prefix,
                &items,
            )
        };
        let start = dau.node.span.start;
        // Node nhóm nhiều dòng (`use std:\n …`) có thể ngậm newline/DEDENT trong span: giữ
        // nguyên hậu tố newline ở cuối, chỉ thay phần thân khai báo.
        let mut end_body = end;
        while end_body > start && src.as_bytes().get(end_body - 1) == Some(&b'\n') {
            end_body -= 1;
        }
        let old_body = src.get(start..end_body).unwrap_or("");
        if old_body != line {
            let suffix = src.get(end_body..end).unwrap_or("");
            let rep = if suffix.is_empty() {
                line
            } else {
                format!("{line}{suffix}")
            };
            edits.push((start, end, rep));
        }
        i = j;
    }
    if edits.is_empty() {
        return src.to_string();
    }
    edits.sort_by_key(|e| e.0);
    let mut dst = String::with_capacity(src.len() + 32);
    let mut pos = 0usize;
    for (a, b, rep) in edits {
        if a < pos || b > src.len() {
            continue;
        }
        dst.push_str(&src[pos..a]);
        dst.push_str(&rep);
        pos = b;
    }
    dst.push_str(&src[pos..]);
    dst
}
