// SPDX-License-Identifier: MIT OR Apache-2.0
//! Biểu thức theo Phụ lục A.3 + bảng ưu tiên A.5 (ST-05).
//!
//! Đệ quy xuống đúng 12 mức ưu tiên (thấp → cao): `|>` → `or` → `and` → `not` → so sánh
//! (không kết hợp) → `??` (phải) → khoảng (không kết hợp) → `+ -` → `* / %` → một ngôi `-` →
//! `**` (phải) → postfix → primary. `**` cao hơn `-` một ngôi nên `-2 ** 2` = `-(2 ** 2)`;
//! `**` kết hợp phải nên `2 ** 3 ** 2` = `2 ** (3 ** 2)` (A.5, §4.5).

use super::{PResult, Parser};
use crate::cst::{Elem, Node, NodeKind};
use crate::lex::token::Kind;

/// **VD-215 (2026-11-18)**: phân loại khoá của một entry trong `{…}` — chế độ literal quyết theo
/// **toàn bộ** khoá, không chỉ khoá đầu.
#[derive(PartialEq, Eq, Clone, Copy)]
enum KhoaKhoa {
    /// Định danh trần + `:` (`a`, `ten`) — chế độ **bản ghi**.
    Tran,
    /// Chuỗi (`"a"`) — map.
    Chuoi,
    /// `[…]` — khoá là **danh sách** (hợp lệ nhưng cảnh báo `VS0208`) — map.
    DanhSach,
    /// `(…)` — **khoá tính toán chính thức** — map.
    Ngoac,
    /// Bất kỳ biểu thức khác (`x + "_id"`, `1`, …) — map.
    BieuThuc,
}

/// Ba ca lỗi của golden cần hành vi riêng: `50%` (VS0202) và hai toán tử không kết hợp.
impl<'a> Parser<'a> {
    /// `expr := lambda | pipe_expr`.
    pub(crate) fn expr(&mut self) -> PResult<Node> {
        if self.at_lambda() {
            return self.lambda();
        }
        self.pipe_expr()
    }

    /// Lambda: `IDENT => expr`, `( a, b ) => expr`, `() => expr`, `fn(...) -> T: suite`.
    fn at_lambda(&mut self) -> bool {
        if self.at_kw("fn") {
            return true;
        }
        if self.tok().kind == Kind::Ident && self.peek_punct(1, "=>") {
            return true;
        }
        if self.at_punct("(") {
            // **VD-283/ST-301**: quét tới `)` cân bằng; là lambda params khi sau `)` là `=>`
            // hoặc `-> <type> =>` (chỉ nhìn token, không đoán nội dung — parser tham số sẽ
            // báo lỗi cú pháp nếu không phải IDENT/annot).
            let mut depth = 0usize;
            let mut k = 0usize;
            loop {
                let t = self.tok_at(k);
                if t.kind == Kind::Eof {
                    return false;
                }
                if t.is_punct("(") {
                    depth += 1;
                } else if t.is_punct(")") {
                    depth -= 1;
                    if depth == 0 {
                        if self.peek_punct(k + 1, "=>") {
                            return true;
                        }
                        if self.peek_punct(k + 1, "->") {
                            // Bỏ qua type tới `=>`. **ST-784**: type có thể chứa ngoặc nhọn
                            // (`{a: int}`) nên `:`/`;` chỉ chặn ở **độ sâu 0**; trước đây gặp
                            // `:` của trường bản ghi là bỏ cuộc ⇒ lambda trả record bị `VS0201`.
                            let mut j = k + 2;
                            let mut sau = 0usize;
                            while self.tok_at(j).kind != Kind::Eof {
                                let tj = self.tok_at(j);
                                if tj.is_punct("(") || tj.is_punct("[") || tj.is_punct("{") {
                                    sau += 1;
                                } else if tj.is_punct(")") || tj.is_punct("]") || tj.is_punct("}") {
                                    sau = sau.saturating_sub(1);
                                }
                                if sau == 0 {
                                    if self.peek_punct(j, "=>") {
                                        return true;
                                    }
                                    if self.peek_punct(j, ":") || self.peek_punct(j, ";") {
                                        return false;
                                    }
                                }
                                j += 1;
                            }
                            return false;
                        }
                        return false;
                    }
                }
                k += 1;
            }
        }
        false
    }

    fn lambda(&mut self) -> PResult<Node> {
        let mut elems: Vec<Elem> = Vec::new();
        if self.at_kw("fn") {
            // `fn(params) -> T: suite`
            elems.push(self.bump()); // fn
            elems.push(self.expect_punct("(")?);
            let mut params = Vec::new();
            while !self.at_punct(")") {
                let mut p = Vec::new();
                p.push(self.expect_ident()?);
                if self.eat_punct(":").is_some() {
                    p.push(Elem::Node(Box::new(self.parse_type()?)));
                }
                params.push(Elem::Node(Box::new(self.node(NodeKind::Param, p))));
                if self.eat_punct(",").is_none() {
                    break;
                }
            }
            elems.push(Elem::Node(Box::new(
                self.node(NodeKind::LambdaParams, params),
            )));
            elems.push(self.expect_punct(")")?);
            if self.eat_punct("->").is_some() {
                elems.push(Elem::Node(Box::new(self.parse_type()?)));
            }
            elems.push(self.expect_punct(":")?);
            elems.push(Elem::Node(Box::new(self.suite()?)));
            return Ok(self.node(NodeKind::Lambda, elems));
        }
        if self.at_punct("(") {
            elems.push(self.bump());
            let mut params = Vec::new();
            while !self.at_punct(")") {
                let mut p = Vec::new();
                p.push(self.expect_ident()?);
                if self.eat_punct(":").is_some() {
                    p.push(Elem::Node(Box::new(self.parse_type()?)));
                }
                params.push(Elem::Node(Box::new(self.node(NodeKind::Param, p))));
                if self.eat_punct(",").is_none() {
                    break;
                }
            }
            elems.push(Elem::Node(Box::new(
                self.node(NodeKind::LambdaParams, params),
            )));
            elems.push(self.expect_punct(")")?);
            // **VD-283/ST-301**: `(x: T) -> U => expr` — kiểu trả về tuỳ chọn.
            if self.eat_punct("->").is_some() {
                elems.push(Elem::Node(Box::new(self.parse_type()?)));
            }
        } else {
            let mut params = Vec::new();
            let id = self.expect_ident()?;
            params.push(Elem::Node(Box::new(self.node(NodeKind::Param, vec![id]))));
            elems.push(Elem::Node(Box::new(
                self.node(NodeKind::LambdaParams, params),
            )));
        }
        elems.push(self.expect_punct("=>")?);
        let body = self.expr()?;
        elems.push(Elem::Node(Box::new(body)));
        Ok(self.node(NodeKind::Lambda, elems))
    }

    /// `pipe_expr := or_expr ('|>' or_expr)*` — kết hợp trái.
    fn pipe_expr(&mut self) -> PResult<Node> {
        let mut lhs = self.or_expr()?;
        while let Some(op) = self.eat_punct("|>") {
            let rhs = self.or_expr()?;
            lhs = self.binop(lhs, op, rhs);
        }
        Ok(lhs)
    }

    fn or_expr(&mut self) -> PResult<Node> {
        let mut lhs = self.and_expr()?;
        while let Some(op) = self.eat_kw("or") {
            let rhs = self.and_expr()?;
            lhs = self.binop(lhs, op, rhs);
        }
        Ok(lhs)
    }

    fn and_expr(&mut self) -> PResult<Node> {
        let mut lhs = self.not_expr()?;
        while let Some(op) = self.eat_kw("and") {
            let rhs = self.not_expr()?;
            lhs = self.binop(lhs, op, rhs);
        }
        Ok(lhs)
    }

    fn not_expr(&mut self) -> PResult<Node> {
        if let Some(op) = self.eat_kw("not") {
            let x = self.not_expr()?;
            return Ok(self.unop(op, x));
        }
        self.cmp_expr()
    }

    /// `cmp_expr := coalesce [ (cmp_op | 'in' | 'not' 'in') coalesce ]` — **không kết hợp**
    /// (`1 < x < 10`, `a in b in c` là lỗi A.5). **ST-821**: `in`/`not in` cùng độ ưu tiên
    /// `==`/`<`, siết hơn `and`/`or`, lỏng hơn `not` một ngôi ở đầu (`not a in b` = `not (a in b)`).
    fn cmp_expr(&mut self) -> PResult<Node> {
        let lhs = self.coalesce()?;
        if self.at_kw("not") && self.peek_kw(1, "in") {
            let n1 = self.bump();
            let n2 = self.bump();
            let rhs = self.coalesce()?;
            let n = self.binop2(lhs, n1, n2, rhs);
            if self.at_cmp_op() || self.at_in_op() {
                return Err(self.err_chuoi_so_sanh());
            }
            return Ok(n);
        }
        if self.at_kw("in") {
            let op = self.bump();
            let rhs = self.coalesce()?;
            let n = self.binop(lhs, op, rhs);
            if self.at_cmp_op() || self.at_in_op() {
                return Err(self.err_chuoi_so_sanh());
            }
            return Ok(n);
        }
        if let Some(op) = self.eat_cmp_op() {
            let rhs = self.coalesce()?;
            let n = self.binop(lhs, op, rhs);
            if self.at_cmp_op() || self.at_in_op() {
                return Err(self.err_chuoi_so_sanh());
            }
            return Ok(n);
        }
        Ok(lhs)
    }

    fn err_chuoi_so_sanh(&mut self) -> super::PErr {
        self.err_here(format!(
            "toán tử so sánh không kết hợp — thêm ngoặc (A.5); thật `{}`",
            self.tok().text
        ))
    }

    /// `true` nếu vị trí hiện tại mở đầu `in`/`not in` (dùng bắt chuỗi so sánh).
    fn at_in_op(&self) -> bool {
        self.at_kw("in") || (self.at_kw("not") && self.peek_kw(1, "in"))
    }

    fn at_cmp_op(&self) -> bool {
        ["==", "!=", "<", "<=", ">", ">="]
            .iter()
            .any(|s| self.at_punct(s))
    }

    fn eat_cmp_op(&mut self) -> Option<Elem> {
        self.eat_any_punct(&["==", "!=", "<", "<=", ">", ">="])
    }

    /// `coalesce := range_expr ('??' range_expr)*` — kết hợp phải (A.5).
    fn coalesce(&mut self) -> PResult<Node> {
        let lhs = self.range_expr()?;
        if let Some(op) = self.eat_punct("??") {
            let rhs = self.coalesce()?;
            return Ok(self.binop(lhs, op, rhs));
        }
        Ok(lhs)
    }

    /// `range_expr := add_expr [('..' | '..=') add_expr]` — không kết hợp.
    fn range_expr(&mut self) -> PResult<Node> {
        let lhs = self.add_expr()?;
        let op = self.eat_any_punct(&["..", "..="]);
        if let Some(op) = op {
            let rhs = self.add_expr()?;
            let n = self.binop(lhs, op, rhs);
            if self.at_punct("..") || self.at_punct("..=") {
                return Err(self.err_here(
                    "toán tử khoảng không kết hợp — thêm ngoặc (A.5); `a .. b .. c` là lỗi",
                ));
            }
            return Ok(n);
        }
        Ok(lhs)
    }

    fn add_expr(&mut self) -> PResult<Node> {
        let mut lhs = self.mul_expr()?;
        loop {
            // **VD-268**: `a.b.f += 1` — cặp `+` `=` dính nhau là **gán ghép**, không phải
            // toán tử cộng; dừng để `expr_stmt` nhận vế trái làm đích gán.
            if self.aug_assign_ahead() {
                return Ok(lhs);
            }
            let op = self.eat_any_punct(&["+", "-"]);
            match op {
                Some(op) => {
                    let rhs = self.mul_expr()?;
                    lhs = self.binop(lhs, op, rhs);
                }
                None => return Ok(lhs),
            }
        }
    }

    fn mul_expr(&mut self) -> PResult<Node> {
        let mut lhs = self.unary_expr()?;
        loop {
            // **VD-268**: `xs[0].n *= 2` / `x //= 2` — dừng trước cặp gán ghép.
            if self.aug_assign_ahead() {
                return Ok(lhs);
            }
            // Ca L3 `50%`: `%` không có vế phải ⇒ VS0202 kèm gợi ý `50pct`. **ST-783**: nhận cả
            // `print(50%)` / `[50%]` (token kết thúc biểu thức), không chỉ cuối dòng.
            let sau = self.tok_at(1);
            // **ST-794**: gộp cả toán tử so sánh/logic ngay sau `%` (`if 50% > 0`) — `%`
            // không có vế phải nên đây là ý định phần trăm, không phải modulo.
            let ket_thuc = matches!(sau.kind, Kind::Newline | Kind::Eof)
                || matches!(
                    sau.text.as_str(),
                    ")" | "]"
                        | "}"
                        | ","
                        | ">"
                        | "<"
                        | ">="
                        | "<="
                        | "=="
                        | "!="
                        | "="
                        | "|"
                        | "|>"
                        | "??"
                        | "&&"
                        | "||"
                );
            if self.at_punct("%") && ket_thuc {
                return Err(self.err_code(
                    &vis_diag::SYNTAX_CODES[1],
                    "`%` chỉ là modulo; `50%` không phải phần trăm — dùng `50pct`",
                ));
            }
            let op = self.eat_any_punct(&["*", "/", "//", "%"]);
            match op {
                Some(op) => {
                    let rhs = self.unary_expr()?;
                    lhs = self.binop(lhs, op, rhs);
                }
                None => return Ok(lhs),
            }
        }
    }

    /// `unary_expr := '-' unary_expr | power_expr` — một ngôi **thấp hơn** `**`.
    fn unary_expr(&mut self) -> PResult<Node> {
        if let Some(op) = self.eat_punct("-") {
            let x = self.unary_expr()?;
            return Ok(self.unop(op, x));
        }
        self.power_expr()
    }

    /// `power_expr := postfix ['**' unary_expr]` — kết hợp phải.
    fn power_expr(&mut self) -> PResult<Node> {
        let base = self.postfix()?;
        if let Some(op) = self.eat_punct("**") {
            let rhs = self.unary_expr()?;
            return Ok(self.binop(base, op, rhs));
        }
        Ok(base)
    }

    /// **ST-821** — `BinOp` với **hai** token toán tử (`not in`); cây vẫn là
    /// `[lhs, not, in, rhs]` để Lowerer ghép chữ bằng khoảng trắng.
    fn binop2(&self, lhs: Node, op1: Elem, op2: Elem, rhs: Node) -> Node {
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

    fn binop(&self, lhs: Node, op: Elem, rhs: Node) -> Node {
        let span = crate::lex::token::Span::new(lhs.span.start, rhs.span.end);
        Node::new(
            NodeKind::BinOp,
            span,
            vec![Elem::Node(Box::new(lhs)), op, Elem::Node(Box::new(rhs))],
        )
    }

    fn unop(&self, op: Elem, x: Node) -> Node {
        let span = crate::lex::token::Span::new(
            self.elem_span(&op).map(|s| s.start).unwrap_or(x.span.start),
            x.span.end,
        );
        Node::new(NodeKind::UnOp, span, vec![op, Elem::Node(Box::new(x))])
    }

    /// `postfix := primary postfix_op*` (A.3) — `. ?. () [] ? with`, cộng gọi generic.
    fn postfix(&mut self) -> PResult<Node> {
        let mut base = self.primary()?;
        loop {
            if self.at_punct(".") {
                let mut elems = vec![Elem::Node(Box::new(base))];
                elems.push(self.bump());
                // ST-13b (mục 6): sau dấu chấm nhận cả **từ khoá** làm tên trường/phương thức
                // (`m.has(..)`, `x.type`) — từ khoá vẫn là từ khoá ở mọi vị trí khác.
                let name = if self.tok().kind == Kind::Kw {
                    self.bump()
                } else {
                    self.expect_ident()?
                };
                elems.push(name);
                base = self.node(NodeKind::Field, elems);
                continue;
            }
            if self.at_punct("?.") {
                let mut elems = vec![Elem::Node(Box::new(base))];
                elems.push(self.bump());
                let name = if self.tok().kind == Kind::Kw {
                    self.bump()
                } else {
                    self.expect_ident()?
                };
                elems.push(name);
                base = self.node(NodeKind::OptField, elems);
                continue;
            }
            // Gọi generic: `json.parse[Config](text)` — `[` types `]` rồi `(`.
            if self.at_punct("[") && self.is_generic_call_ahead() {
                let mut elems = vec![Elem::Node(Box::new(base))];
                elems.push(self.bump());
                let mut types = Vec::new();
                types.push(Elem::Node(Box::new(self.parse_type()?)));
                while self.eat_punct(",").is_some() {
                    types.push(Elem::Node(Box::new(self.parse_type()?)));
                }
                elems.push(Elem::Node(Box::new(self.node(NodeKind::Generics, types))));
                elems.push(self.expect_punct("]")?);
                elems.push(Elem::Node(Box::new(self.args()?)));
                base = self.node(NodeKind::GenericCall, elems);
                continue;
            }
            if self.at_punct("(") {
                let mut elems = vec![Elem::Node(Box::new(base))];
                elems.push(Elem::Node(Box::new(self.args()?)));
                base = self.node(NodeKind::Call, elems);
                continue;
            }
            if self.at_punct("[") {
                let mut elems = vec![Elem::Node(Box::new(base))];
                elems.push(self.bump());
                // **ST-822**: trong `[]` nhận range cắt lát (`a..b`, `..b`, `a..`, `a..=b`).
                let idx = self.index_expr()?;
                elems.push(Elem::Node(Box::new(idx)));
                // **R9 (VD-178)**: gợi ý cho mẫu `s[a:b]` (str không cắt).
                if self.at_punct(":") {
                    return Err(self.err_here(
                        "không cắt được bằng `s[a:b]` — gợi ý: dùng `s.split(...)`/`s.chars()` hoặc `list.take/drop`",
                    ));
                }
                elems.push(self.expect_punct("]")?);
                base = self.node(NodeKind::Index, elems);
                continue;
            }
            if self.at_punct("?") {
                let mut elems = vec![Elem::Node(Box::new(base))];
                elems.push(self.bump());
                base = self.node(NodeKind::TryOp, elems);
                continue;
            }
            if self.at_kw("with") {
                let mut elems = vec![Elem::Node(Box::new(base))];
                elems.push(self.bump());
                if self.tok().kind != Kind::Ident {
                    return Err(self.err_here("`with` phải có ít nhất một trường `ten: giá_trị`"));
                }
                while self.tok().kind == Kind::Ident {
                    let mut f = vec![self.bump()];
                    // **ST-818**: `a with b.c.d: expr` — đường dẫn chấm (chỉ Ident).
                    while self.at_punct(".") {
                        f.push(self.bump());
                        if self.tok().kind == Kind::Ident {
                            f.push(self.bump());
                        } else {
                            return Err(
                                self.err_here("`with` cần tên trường sau dấu `.` (`b.c: giá_trị`)")
                            );
                        }
                    }
                    f.push(self.expect_punct(":")?);
                    // `with` bám chặt hơn `|>` (golden #17): giá trị trường dừng trước `|>`.
                    let v = self.or_expr()?;
                    f.push(Elem::Node(Box::new(v)));
                    elems.push(Elem::Node(Box::new(self.node(NodeKind::WithField, f))));
                    if self.eat_punct(",").is_none() {
                        break;
                    }
                }
                base = self.node(NodeKind::WithOp, elems);
                continue;
            }
            return Ok(base);
        }
    }

    /// **ST-822** — biểu thức trong `[]`: nhận 4 dạng range cắt lát, còn lại `expr()` nguyên trạng.
    ///
    /// `..b`/`..=b` (thiếu vế trái) và `a..` (thiếu vế phải) chỉ hợp lệ **trong** `[]`; ngoài
    /// ngoặc `..b` vẫn `VS0201` như cũ. Duyệt độ sâu ngoặc để `xs[m["k"]..n]` không nhận nhầm.
    fn index_expr(&mut self) -> PResult<Node> {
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

    /// Nhìn trước: `[` … `]` rồi `(` ⇒ danh sách kiểu của gọi generic (ghi chú 4 A.5).
    fn is_generic_call_ahead(&self) -> bool {
        let mut depth = 0usize;
        let mut k = 0usize;
        loop {
            let t = self.tok_at(k);
            if t.kind == Kind::Eof {
                return false;
            }
            if t.is_punct("[") {
                depth += 1;
            } else if t.is_punct("]") {
                depth -= 1;
                if depth == 0 {
                    return self.peek_punct(k + 1, "(");
                }
            } else if t.is_punct("(")
                || t.is_punct(")")
                || t.is_punct("{")
                || t.is_punct("}")
                || t.is_punct(";")
            {
                return false;
            }
            k += 1;
        }
    }

    /// `args := positional_args? named_args?` — `--ten` là tham số có tên (A.3).
    ///
    /// Trả **một** node `Args` chứa `(` · (đối số | `,`) · `)`: dấu phẩy là lá token để CST
    /// lossless; `sexp` của `Call` duyệt node con nên không thấy dấu phẩy.
    fn args(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_punct("(")?];
        let mut seen_named = false;
        while !self.at_punct(")") {
            // **VD-266**: `--` chỉ là tham số có tên khi ngay sau là **định danh** (`--ten`).
            // `--9223372036854775808` là **hai** dấu `-` một ngôi (và là tràn dương tĩnh),
            // không phải named arg — trước đây rơi vào `expect_ident` ⇒ VS0201 oan.
            let named_arg =
                self.at_punct("-") && self.peek_punct(1, "-") && self.tok_at(2).kind == Kind::Ident;
            if named_arg {
                seen_named = true;
                let mut na = vec![self.bump(), self.bump()];
                na.push(self.expect_ident()?);
                if self.at_punct(":") {
                    na.push(self.bump());
                    let v = self.expr()?;
                    na.push(Elem::Node(Box::new(v)));
                }
                elems.push(Elem::Node(Box::new(self.node(NodeKind::NamedArg, na))));
            } else if self.tok().kind == Kind::Ident && self.peek_punct(1, ":") {
                // **R11 (VD-178)**: `U(n: 1)` — đối số **có tên** (dựng bản ghi theo tên kiểu).
                seen_named = true;
                let mut na = vec![self.expect_ident()?, self.expect_punct(":")?];
                let v = self.expr()?;
                na.push(Elem::Node(Box::new(v)));
                elems.push(Elem::Node(Box::new(self.node(NodeKind::NamedArg, na))));
            } else {
                if seen_named {
                    return Err(self.err_here(
                        "tham số có tên phải đứng **sau** tham số vị trí (A.3: `positional_args? named_args?`)",
                    ));
                }
                let a = self.expr()?;
                elems.push(Elem::Node(Box::new(a)));
            }
            if self.at_punct(",") {
                elems.push(self.bump());
            } else {
                break;
            }
        }
        elems.push(self.expect_punct(")")?);
        Ok(self.node(NodeKind::Args, elems))
    }

    /// `primary := literal | IDENT | ref(...) | () | (expr) | tuple | list | map | set | record
    /// | cmd {...} | if_expr | match_expr | await postfix` (A.3).
    fn primary(&mut self) -> PResult<Node> {
        let t = self.tok();
        match t.kind {
            Kind::Int
            | Kind::Float
            | Kind::Char
            | Kind::Str
            | Kind::RawStr
            | Kind::MultiStr
            | Kind::RawMulti
            | Kind::Bytes
            | Kind::Path
            | Kind::Size
            | Kind::Duration
            | Kind::Percent => {
                let e = self.bump();
                return Ok(self.node(NodeKind::Literal, vec![e]));
            }
            Kind::SetLbrace => {
                let mut elems = vec![self.bump()];
                let mut kids = Vec::new();
                while !self.at_punct("}") {
                    kids.push(self.expr()?);
                    if self.eat_punct(",").is_none() {
                        break;
                    }
                }
                elems.extend(kids.into_iter().map(|k| Elem::Node(Box::new(k))));
                elems.push(self.expect_punct("}")?);
                return Ok(self.node(NodeKind::SetLit, elems));
            }
            // **ST-60**: `spawn f(args)` — **soft keyword**: `spawn` + token kế là **định danh**.
            // `s.spawn(1)` giữ nguyên là **phương thức** (sau `.` là Ident, không vào nhánh này).
            // **ST-302b**: mở `spawn obj.m(args)`/`spawn self.m(args)` — sau `spawn` là một
            // **postfix** (lời gọi hàm hoặc lời gọi phương thức), không chỉ `IDENT (`.
            Kind::Ident
                if t.text == "spawn"
                    && (self.tok_at(1).kind == Kind::Ident
                        || (self.tok_at(1).kind == Kind::Kw && self.tok_at(1).text == "self")) =>
            {
                let mut elems = vec![self.bump()];
                let goi = self.postfix()?;
                if !matches!(goi.kind, NodeKind::Call | NodeKind::GenericCall) {
                    return Err(self.err_here(
                        "`spawn` cần lời gọi hàm/phương thức: `spawn f(…)` hoặc `spawn obj.m(…)`",
                    ));
                }
                elems.push(Elem::Node(Box::new(goi)));
                return Ok(self.node(NodeKind::SpawnExpr, elems));
            }
            // **ST-788**: `spawn 1` — `spawn` là từ khoá mềm nên trước đây rơi vào nhánh định
            // danh rồi báo “mong xuống dòng…, thật `1`” khó hiểu; báo đúng luật `spawn f(…)`.
            Kind::Ident
                if t.text == "spawn"
                    && matches!(
                        self.tok_at(1).kind,
                        Kind::Int
                            | Kind::Float
                            | Kind::Char
                            | Kind::Str
                            | Kind::RawStr
                            | Kind::MultiStr
                            | Kind::RawMulti
                            | Kind::Bytes
                            | Kind::Path
                            | Kind::Size
                            | Kind::Duration
                            | Kind::Percent
                    ) =>
            {
                return Err(self.err_here(
                    "`spawn` cần lời gọi hàm/phương thức: `spawn f(…)` hoặc `spawn obj.m(…)`",
                ));
            }
            // **ST-630 (VD-696)**: Python viết `f"chào {ten}"`; ViScript nội suy trực tiếp.
            Kind::Ident
                if matches!(t.text.as_str(), "f" | "F") && self.tok_at(1).kind == Kind::Str =>
            {
                return Err(self.err_here(
                    "chuỗi nội suy viết trực tiếp `\"chào {ten}\"` (không dùng tiền tố `f`)",
                ));
            }
            // **ST-646 (VD-707)**: Python `lambda x: ...` — ViScript dùng `fn(x): ...`.
            Kind::Ident
                if t.text == "lambda" && matches!(self.tok_at(1).kind, Kind::Ident | Kind::Kw) =>
            {
                return Err(self.err_here(
                    "lambda viết `fn(x): expr` hoặc `x => expr` (không dùng từ khoá `lambda`)",
                ));
            }
            Kind::Ident => {
                let e = self.bump();
                return Ok(self.node(NodeKind::Ident, vec![e]));
            }
            Kind::Kw if t.text == "true" || t.text == "false" || t.text == "none" => {
                let e = self.bump();
                return Ok(self.node(NodeKind::Literal, vec![e]));
            }
            Kind::Kw if t.text == "self" => {
                let e = self.bump();
                return Ok(self.node(NodeKind::Ident, vec![e]));
            }
            Kind::Kw if t.text == "ref" => {
                let mut elems = vec![self.bump()];
                elems.push(self.expect_punct("(")?);
                let x = self.expr()?;
                elems.push(Elem::Node(Box::new(x)));
                elems.push(self.expect_punct(")")?);
                return Ok(self.node(NodeKind::RefExpr, elems));
            }
            Kind::Kw if t.text == "await" => {
                let mut elems = vec![self.bump()];
                let x = self.postfix()?;
                elems.push(Elem::Node(Box::new(x)));
                return Ok(self.node(NodeKind::AwaitExpr, elems));
            }
            Kind::Kw if t.text == "if" => return self.if_expr(),
            Kind::Kw if t.text == "match" => return self.match_expr(),
            Kind::Kw if t.text == "cmd" && self.peek_punct(1, "{") => return self.cmd_block(),
            Kind::Kw if t.text == "fn" => return self.lambda(),
            Kind::Punct if t.text == "(" => return self.paren_or_tuple(),
            Kind::Punct if t.text == "[" => return self.list_lit(),
            Kind::Punct if t.text == "{" => return self.map_or_record(),
            // **ST-632 (VD-698)**: `||` kiểu C/JS ⇒ `or`.
            Kind::Punct if t.text == "|" && self.tok_at(1).text == "|" => {
                return Err(
                    self.err_here("phép \"hoặc\" dùng `or` (không dùng `||`) — gợi ý: `a or b`")
                );
            }
            // **R9 (VD-178)**: gợi ý cho mẫu `|x|` (closure dùng `x => expr`).
            Kind::Punct if t.text == "|" => {
                return Err(self.err_here(
                    "closure dùng `x => expr` (không dùng `|x|`) — gợi ý: `xs.map(x => x + 1)`",
                ));
            }
            // **ST-626 (VD-692)**: người quen C/Rust/JS viết `!x`; ViScript dùng `not`.
            Kind::Punct if t.text == "!" => {
                return Err(self.err_here(
                    "phủ định logic dùng `not expr` (không dùng `!expr`) — gợi ý: `not x`",
                ));
            }
            // **ST-632 (VD-698)**: dấu `;`/`&`/`|` kiểu C — nêu phép toán thay thế.
            Kind::Punct if t.text == ";" => {
                return Err(self.err_here(
                    "ViScript không dùng `;` cuối dòng — bỏ dấu `;` (mỗi câu lệnh một dòng)",
                ));
            }
            // **ST-639 (VD-701)**: `x++` kiểu C/JS — không có toán tử tăng.
            Kind::Punct if t.text == "+" && self.tok_truoc().is_some_and(|p| p.is_punct("+")) => {
                return Err(
                    self.err_here("ViScript không có `x++` — dùng `x = x + 1` (hoặc `x += 1`)")
                );
            }
            Kind::Punct if t.text == "&" => {
                return Err(self.err_here(
                    "phép `and` dùng `and` (không dùng `&&` hay `&`) — gợi ý: `a and b`",
                ));
            }
            _ => {}
        }
        Err(self.err_here(format!(
            "mong biểu thức, thật `{}` ({})",
            t.text,
            t.kind.name()
        )))
    }

    fn paren_or_tuple(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump()];
        if self.at_punct(")") {
            elems.push(self.bump());
            return Ok(self.node(NodeKind::Tuple, elems)); // unit `()`
        }
        let first = self.expr()?;
        if self.at_punct(",") {
            let mut kids = vec![first];
            while self.eat_punct(",").is_some() {
                if self.at_punct(")") {
                    break;
                }
                kids.push(self.expr()?);
            }
            if kids.len() < 2 {
                return Err(
                    self.err_here("tuple phải có ≥2 phần tử (dùng `()` cho unit, `(x)` cho nhóm)")
                );
            }
            let mut e = vec![elems.remove(0)];
            e.extend(kids.into_iter().map(|k| Elem::Node(Box::new(k))));
            e.push(self.expect_punct(")")?);
            return Ok(self.node(NodeKind::Tuple, e));
        }
        elems.push(Elem::Node(Box::new(first)));
        elems.push(self.expect_punct(")")?);
        Ok(self.node(NodeKind::Paren, elems))
    }

    fn list_lit(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump()];
        while !self.at_punct("]") {
            let e = self.expr()?;
            elems.push(Elem::Node(Box::new(e)));
            if self.eat_punct(",").is_none() {
                break;
            }
        }
        elems.push(self.expect_punct("]")?);
        Ok(self.node(NodeKind::ListLit, elems))
    }

    /// **VD-215 (2026-11-18)**: phân loại khoá của entry theo cách **ô đầu** (tokens đầu của key):
    /// `Tran` = định danh trần + `:` · `Chuoi` = chuỗi · `DanhSach` = `[…]` · `Ngoac` = `(…)` · còn lại = biểu thức.
    fn loai_khoa(&self) -> KhoaKhoa {
        match self.tok().kind {
            Kind::Ident if self.peek_punct(1, ":") => KhoaKhoa::Tran,
            Kind::Str => KhoaKhoa::Chuoi,
            Kind::Punct if self.tok().text == "[" => KhoaKhoa::DanhSach,
            Kind::Punct if self.tok().text == "(" => KhoaKhoa::Ngoac,
            _ => KhoaKhoa::BieuThuc,
        }
    }

    /// `{ IDENT ':'` ⇒ bản ghi — chế độ quyết theo **toàn bộ** khoá (VD-215): mọi khoá là
    /// định danh trần ⇒ bản ghi; còn lại ⇒ map; trộn ⇒ **VS0207** (trùng đầu tiên trong tệp).
    fn map_or_record(&mut self) -> PResult<Node> {
        let record = self.tok_at(1).kind == Kind::Ident && self.peek_punct(2, ":");
        let mut elems = vec![self.bump()];
        while !self.at_punct("}") {
            // **VD-215**: chế độ literal xét **toàn bộ** khoá — khoá nào lệch chế độ đều báo `VS0207`.
            let khoa = self.loai_khoa();
            if (khoa == KhoaKhoa::Tran) != record {
                return Err(if record {
                    self.err_code(
                        &vis_diag::SYNTAX_CODES[5], // VD-585: VS0207 sau huỷ VS0205
                        "trộn loại khoá — bản ghi cần mọi khoá là định danh; muốn map thì viết `\"ten\"` hoặc `(ten)`",
                    )
                } else {
                    self.err_code(
                        &vis_diag::SYNTAX_CODES[5], // VD-585: VS0207 sau huỷ VS0205
                        "trộn loại khoá — map cần khoá chuỗi hoặc `(expr)`; định danh trần ở đây sẽ không phải biến, hãy viết `\"ten\"` hoặc `(ten)`",
                    )
                });
            }
            if record {
                let mut f = vec![self.expect_ident()?];
                f.push(self.expect_punct(":")?);
                let v = self.expr()?;
                f.push(Elem::Node(Box::new(v)));
                elems.push(Elem::Node(Box::new(self.node(NodeKind::RecordField, f))));
            } else {
                let key = self.expr()?;
                let m = vec![
                    Elem::Node(Box::new(key)),
                    self.expect_punct(":")?,
                    Elem::Node(Box::new(self.expr()?)),
                ];
                elems.push(Elem::Node(Box::new(self.node(NodeKind::MapEntry, m))));
            }
            if self.eat_punct(",").is_none() {
                break;
            }
        }
        elems.push(self.expect_punct("}")?);
        let kind = if record {
            NodeKind::RecordLit
        } else {
            NodeKind::MapLit
        };
        Ok(self.node(kind, elems))
    }

    /// `if_expr := 'if' if_cond ':' suite elif_arm* else_arm` — **else bắt buộc** (A.3).
    fn if_expr(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("if")?];
        let cond = self.if_cond()?;
        elems.push(Elem::Node(Box::new(cond)));
        elems.push(self.expect_colon_dieu_kien()?);
        let then = self.suite()?;
        elems.push(Elem::Node(Box::new(then)));
        while self.at_kw("elif") {
            let mut arm = vec![self.bump()];
            let c = self.if_cond()?;
            arm.push(Elem::Node(Box::new(c)));
            arm.push(self.expect_colon_dieu_kien()?);
            arm.push(Elem::Node(Box::new(self.suite()?)));
            elems.push(Elem::Node(Box::new(self.node(NodeKind::ElifArm, arm))));
        }
        if self.at_kw("else") {
            let mut arm = vec![self.bump()];
            if self.at_kw("if") {
                return Err(
                    self.err_here("`else if` không có trong ViScript — dùng `elif <điều kiện>:`")
                );
            }
            arm.push(self.expect_punct(":")?);
            arm.push(Elem::Node(Box::new(self.suite()?)));
            elems.push(Elem::Node(Box::new(self.node(NodeKind::ElseArm, arm))));
        } else {
            return Err(self.err_here("`if` dùng như biểu thức phải có `else` (A.3)"));
        }
        Ok(self.node(NodeKind::IfExpr, elems))
    }

    /// `match_expr := 'match' expr ':' NEWLINE INDENT match_arm+ DEDENT` (dạng biểu thức).
    fn match_expr(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("match")?];
        let subject = self.expr()?;
        elems.push(Elem::Node(Box::new(subject)));
        elems.push(self.expect_punct(":")?);
        elems.push(Elem::Node(Box::new(self.match_body()?)));
        Ok(self.node(NodeKind::MatchExpr, elems))
    }

    /// `cmd '{' pipeline '}'` — ST-05 giữ **nguyên token** pipeline; `CmdCST` đầy đủ là ST-06.
    fn cmd_block(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("cmd")?, self.expect_punct("{")?];
        let mut depth = 1usize;
        while depth > 0 {
            if self.at_eof() {
                return Err(self.err_here("`cmd {` chưa đóng `}`"));
            }
            if self.at_punct("{") {
                depth += 1;
            } else if self.at_punct("}") {
                depth -= 1;
            }
            elems.push(self.bump());
        }
        Ok(self.node(NodeKind::CmdBlock, elems))
    }

    /// `if_cond := 'let' pattern '=' expr | expr`.
    pub(crate) fn if_cond(&mut self) -> PResult<Node> {
        if self.at_kw("let") {
            let mut elems = vec![self.bump()];
            let p = self.parse_pattern()?;
            elems.push(Elem::Node(Box::new(p)));
            elems.push(self.expect_punct("=")?);
            let e = self.expr()?;
            elems.push(Elem::Node(Box::new(e)));
            return Ok(self.node(NodeKind::Pattern, elems));
        }
        self.expr()
    }
}
