// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — phương thức postfix/generic/args tách cơ cấu từ `parse/expr.rs`.
use super::*;

impl<'a> Parser<'a> {
    pub(super) fn postfix(&mut self) -> PResult<Node> {
        let mut base = self.primary()?;
        loop {
            self.kiem_cao(&base)?;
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

    /// Nhìn trước: `[` … `]` rồi `(` ⇒ danh sách kiểu của gọi generic (ghi chú 4 A.5).
    pub(super) fn is_generic_call_ahead(&self) -> bool {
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
    pub(super) fn args(&mut self) -> PResult<Node> {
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
}
