// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — helper gắn chú thích/sexp tách cơ cấu từ `cst.rs`.
use super::*;

/// **ST-923** — điều kiện chạy đường gắn chú thích một lượt: mọi span hợp lệ; phần tử
/// trong từng node có `start` không giảm; node con liên tiếp không chồng lấn; `start` của
/// `pending` tăng nghiêm ngặt. Sai bất kỳ điều nào ⇒ dự phòng oracle cũ nguyên văn.
pub(super) fn cay_hop_le(
    node: &Node,
    toks: &[Token],
    pending: &std::collections::VecDeque<u32>,
) -> bool {
    fn de(node: &Node, toks: &[Token]) -> bool {
        if node.span.start > node.span.end {
            return false;
        }
        let mut truoc: Option<usize> = None;
        let mut dau_node: Option<usize> = None;
        for e in &node.elems {
            let bat_dau = match e {
                Elem::Token(i) => match toks.get(*i as usize) {
                    Some(t) if t.span.start <= t.span.end => t.span.start,
                    _ => return false,
                },
                Elem::Node(n) => n.span.start,
            };
            if let Some(p) = truoc {
                if bat_dau < p {
                    return false;
                }
            }
            truoc = Some(bat_dau);
            if let Elem::Node(n) = e {
                if let Some(pe) = dau_node {
                    if pe > n.span.start {
                        return false;
                    }
                }
                dau_node = Some(n.span.end);
                if !de(n, toks) {
                    return false;
                }
            }
        }
        true
    }
    if !de(node, toks) {
        return false;
    }
    let mut truoc: Option<usize> = None;
    for &i in pending {
        let Some(t) = toks.get(i as usize) else {
            return false;
        };
        if t.span.start > t.span.end {
            return false;
        }
        if let Some(p) = truoc {
            if t.span.start <= p {
                return false;
            }
        }
        truoc = Some(t.span.start);
    }
    true
}

/// **ST-923** — một lượt DFS dựng lại `elems`; `pending` đã lọc `existing`, sắp theo
/// `span.start` tăng nghiêm ngặt và mọi chú thích đều thỏa `node.span` chứa trọn.
pub(super) fn gan_mot_luot(
    node: &mut Node,
    mut pending: std::collections::VecDeque<u32>,
    toks: &[Token],
) {
    if pending.is_empty() {
        return;
    }
    let cu = std::mem::take(&mut node.elems);
    let mut moi: Vec<Elem> = Vec::with_capacity(cu.len() + pending.len());
    let mut tri_hoan: std::collections::VecDeque<u32> = std::collections::VecDeque::new();
    for e in cu {
        let bat_dau = match &e {
            Elem::Token(i) => toks[*i as usize].span.start,
            Elem::Node(n) => n.span.start,
        };
        while matches!(tri_hoan.front(), Some(&c) if toks[c as usize].span.start < bat_dau) {
            moi.push(Elem::Token(tri_hoan.pop_front().unwrap()));
        }
        while matches!(pending.front(), Some(&c) if toks[c as usize].span.start < bat_dau) {
            moi.push(Elem::Token(pending.pop_front().unwrap()));
        }
        match e {
            Elem::Token(_) => moi.push(e),
            Elem::Node(mut con) => {
                let (cs, ce) = (con.span.start, con.span.end);
                let mut trong: std::collections::VecDeque<u32> = std::collections::VecDeque::new();
                let mut lac: Vec<u32> = Vec::new();
                while let Some(&c) = pending.front() {
                    let sp = toks[c as usize].span;
                    if sp.start < cs || !(sp.start < ce || (sp.start == ce && sp.end <= ce)) {
                        break;
                    }
                    pending.pop_front();
                    if sp.end <= ce {
                        trong.push_back(c);
                    } else {
                        lac.push(c);
                    }
                }
                gan_mot_luot(&mut con, trong, toks);
                moi.push(Elem::Node(con));
                tri_hoan.extend(lac);
            }
        }
    }
    while let Some(c) = tri_hoan.pop_front() {
        moi.push(Elem::Token(c));
    }
    while let Some(c) = pending.pop_front() {
        moi.push(Elem::Token(c));
    }
    node.elems = moi;
}

pub(super) fn next_node<'a, I>(it: &mut I, cst: &'a Cst) -> String
where
    I: Iterator<Item = &'a Elem>,
{
    for e in it.by_ref() {
        if let Elem::Node(n) = e {
            return cst.sexp(n);
        }
    }
    String::new()
}

pub(super) fn next_token<'a, I>(it: &mut I, cst: &'a Cst) -> String
where
    I: Iterator<Item = &'a Elem>,
{
    for e in it.by_ref() {
        if let Elem::Token(i) = e {
            return cst.tokens[*i as usize].text.clone();
        }
    }
    String::new()
}
