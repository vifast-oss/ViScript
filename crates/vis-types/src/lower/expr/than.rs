// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — gom chuỗi trường tách cơ cấu từ `lower/expr.rs`.
use super::*;

impl<'a> Lowerer<'a> {
    /// **ST-872b (VD-896)**: gom chuỗi `Field`/`Ident` đơn giản (`a.b.c`) thành đường dẫn + span.
    pub(super) fn duong_field_chain(&self, node: &Node) -> Option<Vec<(String, Span)>> {
        match node.kind {
            NodeKind::Ident => {
                let ten = self.text_of(node.span).trim().to_string();
                if ten.is_empty() || !ten.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    return None;
                }
                Some(vec![(ten, node.span)])
            }
            NodeKind::Field => {
                let base = node.children().next()?;
                let mut path = self.duong_field_chain(base)?;
                let (ten, sp) = node.elems.iter().rev().find_map(|e| match e {
                    Elem::Token(i) => self.tok(*i).map(|t| (t.text.clone(), t.span)),
                    _ => None,
                })?;
                path.push((ten, sp));
                Some(path)
            }
            _ => None,
        }
    }

    /// **ST-818** — đường dẫn chấm của một `WithField` (`b.c.d`), trả kèm span từng đoạn.
    pub(super) fn with_path(&self, f: &Node) -> Vec<(String, Span)> {
        let mut out = Vec::new();
        for t in f.tokens(&self.cst.tokens) {
            if t.text == ":" {
                break;
            }
            if t.kind == vis_syntax::lex::Kind::Ident {
                out.push((t.text.clone(), t.span));
            }
        }
        out
    }
}
