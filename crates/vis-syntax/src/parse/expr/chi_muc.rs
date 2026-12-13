// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-821/822** — `in` (hai token `not in`) và cắt lát trong `[]`, tách khỏi
//! `expr.rs` để giữ R1-mềm (chỉ di chuyển mã).

use super::{PResult, Parser};
use crate::cst::{Elem, Node, NodeKind};
use crate::lex::Kind;

impl Parser<'_> {
    /// **ST-822** — biểu thức trong `[]`: nhận 4 dạng range cắt lát, còn lại `expr()` nguyên trạng.
    ///
    /// `..b`/`..=b` (thiếu vế trái) và `a..` (thiếu vế phải) chỉ hợp lệ **trong** `[]`; ngoài
    /// ngoặc `..b` vẫn `VS0201` như cũ. Duyệt độ sâu ngoặc để `xs[m["k"]..n]` không nhận nhầm.
    pub(super) fn index_expr(&mut self) -> PResult<Node> {
        if self.at_punct("..") || self.at_punct("..=") {
            let sp_op = self.tok().span;
            let op = self.bump();
            if self.at_punct("]") {
                return Ok(Node::new(NodeKind::BinOp, sp_op, vec![op]));
            }
            let rhs = self.add_expr()?;
            let span = crate::lex::token::Span::new(sp_op.start, rhs.span.end);
            return Ok(Node::new(
                NodeKind::BinOp,
                span,
                vec![op, Elem::Node(Box::new(rhs))],
            ));
        }
        if !self.index_range_ahead() {
            return self.expr();
        }
        let lhs = self.add_expr()?;
        let sp_op = self.tok().span;
        let op = self.eat_any_punct(&["..", "..="]);
        let Some(op) = op else {
            return Ok(lhs);
        };
        if self.at_punct("]") {
            let span = crate::lex::token::Span::new(lhs.span.start, sp_op.end);
            return Ok(Node::new(
                NodeKind::BinOp,
                span,
                vec![Elem::Node(Box::new(lhs)), op],
            ));
        }
        let rhs = self.add_expr()?;
        let span = crate::lex::token::Span::new(lhs.span.start, rhs.span.end);
        let n = Node::new(
            NodeKind::BinOp,
            span,
            vec![Elem::Node(Box::new(lhs)), op, Elem::Node(Box::new(rhs))],
        );
        if self.at_punct("..") || self.at_punct("..=") {
            return Err(self.err_here(
                "toán tử khoảng không kết hợp — thêm ngoặc (A.5); `a .. b .. c` là lỗi",
            ));
        }
        Ok(n)
    }

    /// **ST-822** — trong `[...]` hiện tại có `..`/`..=` ở độ sâu ngoặc 0 trước `]` khớp không.
    fn index_range_ahead(&self) -> bool {
        let mut depth = 0i32;
        let mut k = 0usize;
        loop {
            let t = self.tok_at(k);
            match t.kind {
                Kind::Eof => return false,
                Kind::Punct => match t.text.as_str() {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" | "}" => {
                        if depth == 0 {
                            return false;
                        }
                        depth -= 1;
                    }
                    ".." | "..=" if depth == 0 => return true,
                    _ => {}
                },
                Kind::SetLbrace => depth += 1,
                _ => {}
            }
            k += 1;
        }
    }

    /// **ST-821** — `BinOp` với **hai** token toán tử (`not in`); cây vẫn là
    /// `[lhs, not, in, rhs]` để Lowerer ghép chữ bằng khoảng trắng.
    pub(super) fn binop2(&self, lhs: Node, op1: Elem, op2: Elem, rhs: Node) -> Node {
        let span = crate::lex::token::Span::new(lhs.span.start, rhs.span.end);
        Node::new(
            NodeKind::BinOp,
            span,
            vec![
                Elem::Node(Box::new(lhs)),
                op1,
                op2,
                Elem::Node(Box::new(rhs)),
            ],
        )
    }
}
