// SPDX-License-Identifier: MIT OR Apache-2.0
//! Khối và **câu lệnh** (A.2): `suite`, `stmt`, `let`/`var`/`return`/gán, vòng lặp, `if`, `match`.
//!
//! **ST-318f** — tách **nguyên văn** khỏi `parse/mod.rs` (R1 mềm): chỉ đổi vị trí,
//! token/AST/CST/thứ tự chẩn đoán/API không đổi.

use super::{PResult, Parser, MAX_PARSER_DIAGS};
use crate::cst::{Elem, Node, NodeKind};
use crate::lex::token::Kind;

impl<'a> Parser<'a> {
    // ----- A.2 khối và câu lệnh -----

    pub(super) fn expect_indent(&mut self) -> PResult<Elem> {
        if self.at_kind(Kind::Indent) {
            Ok(self.bump())
        } else {
            Err(self.err_here_mau(
                "t0398",
                std::slice::from_ref(&(self.tok().text).to_string()),
            ))
        }
    }

    pub(super) fn take_dedent(&mut self) -> Option<Elem> {
        if self.at_kind(Kind::Dedent) {
            Some(self.bump())
        } else {
            None
        }
    }

    /// `suite := simple_stmt NEWLINE | NEWLINE INDENT stmt+ DEDENT`.
    ///
    /// Khối một dòng nội tuyến (`if x: a else: b`) dừng ở `else`/`elif` cùng dòng — Phụ lục B
    /// dùng dạng này; A.2 viết `simple_stmt NEWLINE` nên đây là chỗ nới tối thiểu, ghi ở JOURNAL.
    ///
    /// **VD-266**: trong ngoặc (`delim > 0`) lexer **không** sinh NEWLINE/INDENT/DEDENT, nên khối
    /// một-dòng kết thúc ngầm ở dấu đóng `)`/`]`/`}`/`,` hoặc ở token đầu một dòng vật lý mới.
    pub(super) fn suite(&mut self) -> PResult<Node> {
        self.co_gioi_han(|p| p.suite_trong())
    }

    fn suite_trong(&mut self) -> PResult<Node> {
        let mut elems = Vec::new();
        if self.at_kind(Kind::Newline) {
            elems.push(self.bump());
            elems.push(self.expect_indent()?);
            // **VD-584**: thu hồi theo câu lệnh trong khối — lỗi một câu không mất
            // FnDecl/câu lành quanh nó; đồng bộ dừng trước DEDENT để `take_dedent` ăn.
            while !self.at_kind(Kind::Dedent) && !self.at_eof() {
                if self.loi.len() >= MAX_PARSER_DIAGS {
                    while !self.at_eof() && !self.at_kind(Kind::Dedent) {
                        elems.push(self.bump());
                    }
                    break;
                }
                // **S186 review P1**: `INDENT` thừa không nuốt lặng — để `stmt()` báo lỗi.
                if self.at_kind(Kind::Newline) {
                    elems.push(self.bump());
                    continue;
                }
                let start_pos = self.pos;
                let start_delim = self.delim;
                match self.stmt() {
                    Ok(s) => {
                        Self::push_node(&mut elems, s);
                        if let Err(d) = self.require_line_end(&mut elems) {
                            self.bao_loi(d.0);
                            self.dong_bo_cau_lenh(&mut elems);
                        }
                    }
                    Err(d) => {
                        self.bao_loi(d.0);
                        self.tai_dung_doan(&mut elems, start_pos, start_delim);
                        self.dong_bo_cau_lenh(&mut elems);
                    }
                }
            }
            if let Some(d) = self.take_dedent() {
                elems.push(d);
            }
        } else {
            let s = self.simple_stmt()?;
            Self::push_node(&mut elems, s);
            if self.at_kind(Kind::Newline) {
                elems.push(self.bump());
            } else if self.at_eof()
                || self.at_kind(Kind::Dedent)
                || self.at_kw("else")
                || self.at_kw("elif")
                || (self.delim > 0 && (self.at_delim_end() || self.at_new_line()))
            {
                // nhánh một dòng nội tuyến / khối đóng ở EOF (DEDENT ngầm) / khối trong ngoặc
            } else {
                return Err(self.err_here_mau(
                    "t0399",
                    std::slice::from_ref(&(self.tok().text).to_string()),
                ));
            }
        }
        Ok(self.node(NodeKind::Suite, elems))
    }

    fn simple_stmt(&mut self) -> PResult<Node> {
        if self.at_select_stmt() {
            return self.select_stmt();
        }
        match self.tok().kind {
            Kind::Kw => match self.tok().text.as_str() {
                "return" => self.return_stmt(),
                "break" => self.break_stmt(),
                "continue" => self.continue_stmt(),
                "let" => self.let_stmt(),
                "var" => self.var_stmt(),
                _ => self.expr_or_assert(),
            },
            _ => self.expr_or_assert(),
        }
    }

    /// **ST-83 (VD-109)**: `assert` là **từ khoá mềm** ở **đầu câu lệnh**; `assert(đk)` vẫn là call.
    fn expr_or_assert(&mut self) -> PResult<Node> {
        if self.at_assert() {
            self.assert_stmt()
        } else if self.at_defer() {
            self.defer_stmt()
        } else {
            self.expr_stmt()
        }
    }

    /// **0.13-1c**: `defer` là **từ khoá mềm** ở đầu câu; `defer(...)`, `defer.x`, `defer = …`
    /// giữ đường biểu thức để `defer` vẫn là identifier ở chỗ khác.
    fn at_defer(&self) -> bool {
        if self.tok().kind != Kind::Ident || self.tok().text != "defer" {
            return false;
        }
        let n = self.tok_at(1);
        if matches!(
            n.kind,
            Kind::Newline | Kind::Eof | Kind::Dedent | Kind::Indent
        ) {
            return false;
        }
        if n.kind == Kind::Punct
            && matches!(
                n.text.as_str(),
                "(" | ")"
                    | "."
                    | "["
                    | "]"
                    | "{"
                    | "}"
                    | ","
                    | ":"
                    | "="
                    | "+"
                    | "-"
                    | "*"
                    | "/"
                    | "//"
                    | "%"
                    | "<"
                    | ">"
                    | "=="
                    | "!="
                    | "<="
                    | ">="
                    | "&&"
                    | "||"
                    | "??"
                    | "|>"
                    | "?"
            )
        {
            return false;
        }
        if n.kind == Kind::Kw
            && matches!(
                n.text.as_str(),
                "and" | "or" | "in" | "is" | "as" | "else" | "elif"
            )
        {
            return false;
        }
        true
    }

    fn defer_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump()];
        let e = self.expr()?;
        Self::push_node(&mut elems, e);
        Ok(self.node(NodeKind::DeferStmt, elems))
    }

    fn at_assert(&self) -> bool {
        if self.tok().kind != Kind::Ident || self.tok().text != "assert" {
            return false;
        }
        let n = self.tok_at(1);
        if matches!(n.kind, Kind::Newline | Kind::Eof) {
            return false;
        }
        // `assert(...)`/`assert.x`/`assert[i]`/`assert = …` giữ đường **biểu thức** cũ.
        if matches!(n.text.as_str(), "(" | "." | "[" | "=") {
            return false;
        }
        // `assert += …` (gán ghép) cũng là biểu thức.
        if matches!(n.text.as_str(), "+" | "-" | "*" | "/" | "%") {
            let eq = self.tok_at(2);
            if eq.is_punct("=") && n.span.end == eq.span.start {
                return false;
            }
        }
        true
    }

    fn assert_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump()];
        let e = self.expr()?;
        Self::push_node(&mut elems, e);
        // **R20a (VD-178)**: `assert cond, "thông điệp"` — đối số thứ hai tuỳ chọn.
        if self.at_punct(",") {
            elems.push(self.bump());
            let m = self.expr()?;
            Self::push_node(&mut elems, m);
        }
        Ok(self.node(NodeKind::AssertStmt, elems))
    }

    pub(super) fn stmt(&mut self) -> PResult<Node> {
        if self.at_select_stmt() {
            return self.select_stmt();
        }
        // **ST-1709 (v0.91.0, VD-1209)**: nhãn vòng lặp `ten: for/while/loop ...`.
        if self.at_loop_label() {
            return self.loop_co_nhan();
        }
        // **ST-630 (VD-696)**: người quen Python viết `import`/`def`/`class` ở đầu câu.
        // Hai định danh liền nhau không hợp lệ trong ViScript, nên chỉ gợi ý khi chắc chắn.
        if self.tok().kind == Kind::Ident && self.tok_at(1).kind == Kind::Ident {
            match self.tok().text.as_str() {
                "import" => return Err(self.err_here_mau("t0400", &[])),
                // **ST-794**: `from std/str import upper` — cùng gợi ý `use`.
                "from" => return Err(self.err_here_mau("t0401", &[])),
                "def" => return Err(self.err_here_mau("t0402", &[])),
                "class" => return Err(self.err_here_mau("t0403", &[])),
                _ => {}
            }
        }
        // **ST-646 (VD-707)**: từ khoá quen thuộc của Python/JS/C# ở đầu câu.
        if self.tok().kind == Kind::Ident {
            match self.tok().text.as_str() {
                "switch" => return Err(self.err_here_mau("t0404", &[])),
                "case" => return Err(self.err_here_mau("t0405", &[])),
                "throw" | "raise" if matches!(self.tok_at(1).kind, Kind::Ident | Kind::Str) => {
                    return Err(self.err_here_mau("t0406", &[]))
                }
                "try" | "except" | "finally" if self.peek_punct(1, ":") => {
                    return Err(self.err_here_mau("t0407", &[]))
                }
                _ => {}
            }
        }
        // **ST-632 (VD-698)**: `elif`/`else` lạc chỗ và `//` chú thích kiểu C.
        if self.tok().kind == Kind::Punct && self.tok().text == "//" {
            return Err(self.err_here_mau("t0408", &[]));
        }
        match self.tok().kind {
            Kind::Kw => match self.tok().text.as_str() {
                "elif" | "else" => Err(self.err_here_mau(
                    "t0409",
                    std::slice::from_ref(&(self.tok().text).to_string()),
                )),
                "let" => self.let_stmt(),
                "var" => self.var_stmt(),
                "return" => self.return_stmt(),
                "break" => self.break_stmt(),
                "continue" => self.continue_stmt(),
                "for" => self.for_stmt(),
                "while" => self.while_stmt(),
                "loop" => self.loop_stmt(),
                "scope" => self.scope_stmt(),
                "if" => self.if_stmt(),
                "match" => self.match_stmt(),
                _ => self.expr_or_assert(),
            },
            _ => self.expr_or_assert(),
        }
    }

    fn let_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("let")?];
        // **ST-632 (VD-698)**: `let mut x` kiểu Rust ⇒ ViScript dùng `var x`.
        if self.tok().kind == Kind::Ident
            && self.tok().text == "mut"
            && self.tok_at(1).kind == Kind::Ident
        {
            return Err(self.err_here_mau("t0410", &[]));
        }
        let p = self.parse_pattern()?;
        Self::push_node(&mut elems, p);
        if self.eat_punct(":").is_some() {
            let t = self.parse_type()?;
            Self::push_node(&mut elems, t);
        }
        if !self.at_punct("=") {
            return Err(self.err_here_mau(
                "t0411",
                std::slice::from_ref(&(self.tok().text).to_string()),
            ));
        }
        elems.push(self.expect_punct("=")?);
        let v = self.expr()?;
        Self::push_node(&mut elems, v);
        // `else [IDENT]: suite` — giá trị dự phòng khi lỗi (A.2).
        if self.at_kw("else") {
            elems.push(self.bump());
            if self.tok().kind == Kind::Ident && self.peek_punct(1, ":") {
                elems.push(self.bump());
            }
            elems.push(self.expect_punct(":")?);
            let s = self.suite()?;
            Self::push_node(&mut elems, s);
            return Ok(self.node(NodeKind::LetStmt, elems));
        }
        Ok(self.node(NodeKind::LetStmt, elems))
    }

    fn var_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("var")?];
        if self.at_kw("self") {
            elems.push(self.bump());
        } else {
            elems.push(self.expect_ident()?);
        }
        if self.eat_punct(":").is_some() {
            let t = self.parse_type()?;
            Self::push_node(&mut elems, t);
        }
        elems.push(self.expect_punct("=")?);
        let v = self.expr()?;
        Self::push_node(&mut elems, v);
        Ok(self.node(NodeKind::VarStmt, elems))
    }

    fn return_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("return")?];
        if !self.at_kind(Kind::Newline) && !self.at_eof() {
            let v = self.expr()?;
            Self::push_node(&mut elems, v);
        }
        Ok(self.node(NodeKind::ReturnStmt, elems))
    }

    /// Gán ghép `x += 1`: lexer tách `+` `=` (SPEC-lex §1 không có token `+=`) nên parser nhận
    /// cặp **dính nhau** tại vị trí hiện tại (A.2 ghi `+=`; ghi ở JOURNAL là chỗ lệch SPEC).
    ///
    /// **VD-268**: không chỉ sau `IDENT` — đích gán là **đường** (`a.b.f += 1`, `xs[0].n += 1`)
    /// theo A.2 `lvalue := IDENT postfix_op*`. `expr.rs` dừng trước cặp `+` `=` dính nhau nhờ
    /// [`Self::aug_assign_ahead`], nên `expr_stmt` nhận ra sau khi đã parse vế trái.
    pub(super) fn aug_assign_ahead(&self) -> bool {
        let op = self.tok();
        let eq = self.tok_at(1);
        // **R7 (VD-178)**: `//=` — lexer tách `//` `=`.
        matches!(op.text.as_str(), "+" | "-" | "*" | "/" | "//" | "%")
            && op.kind == Kind::Punct
            && eq.is_punct("=")
            && op.span.end == eq.span.start
    }

    fn expr_stmt(&mut self) -> PResult<Node> {
        // **ST-639 (VD-701)**: `x--` kiểu C/JS — không có toán tử giảm; `x - -1` vẫn hợp lệ
        // vì `-1` là literal số, chỉ cặp `-` `-` rời mới là lỗi.
        if self.tok().kind == Kind::Ident
            && self.tok_at(1).is_punct("-")
            && self.tok_at(2).is_punct("-")
        {
            return Err(self.err_here_mau("t0412", &[]));
        }
        // **VD-268**: parse **đủ** vế trái (đường `a.b[i].f`, không chỉ `IDENT`), rồi nhận
        // `=` hoặc cặp gán ghép. `expr.rs` đã dừng trước `+=`/`-=`/… dính nhau.
        let e = self.expr()?;
        if self.at_punct("=") {
            let mut elems = vec![Elem::Node(Box::new(e))];
            elems.push(self.bump());
            let v = self.expr()?;
            Self::push_node(&mut elems, v);
            return Ok(self.node(NodeKind::AssignStmt, elems));
        }
        if self.aug_assign_ahead() {
            let mut elems = vec![Elem::Node(Box::new(e))];
            elems.push(self.bump()); // `+`
            elems.push(self.bump()); // `=`
            let v = self.expr()?;
            Self::push_node(&mut elems, v);
            return Ok(self.node(NodeKind::AssignStmt, elems));
        }
        let elems = vec![Elem::Node(Box::new(e))];
        Ok(self.node(NodeKind::ExprStmt, elems))
    }

    fn break_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump()];
        if self.tok().kind == Kind::Ident {
            elems.push(self.bump());
        }
        Ok(self.node(NodeKind::BreakStmt, elems))
    }

    fn continue_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump()];
        if self.tok().kind == Kind::Ident {
            elems.push(self.bump());
        }
        Ok(self.node(NodeKind::ContinueStmt, elems))
    }

    fn at_loop_label(&self) -> bool {
        if self.tok().kind != Kind::Ident || !self.peek_punct(1, ":") {
            return false;
        }
        let k = self.tok_at(2);
        k.kind == Kind::Kw && matches!(k.text.as_str(), "for" | "while" | "loop")
    }

    fn loop_co_nhan(&mut self) -> PResult<Node> {
        let elems = vec![self.bump(), self.expect_punct(":")?];
        match self.tok().text.as_str() {
            "for" => self.for_stmt_tu(elems),
            "while" => self.while_stmt_tu(elems),
            "loop" => self.loop_stmt_tu(elems),
            _ => unreachable!("at_loop_label chỉ nhận for/while/loop"),
        }
    }

    /// **ST-1441 (0.15-2A)** — `select:` là soft keyword ở đầu câu: chỉ nhận khi `select`
    /// theo sau trực tiếp bởi `:`, nên tên `select` trong biểu thức/lệnh vẫn là định danh.
    fn at_select_stmt(&self) -> bool {
        self.at_ident("select") && self.peek_punct(1, ":")
    }

    fn select_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump(), self.expect_punct(":")?];
        let body = self.select_body()?;
        Self::push_node(&mut elems, body);
        Ok(self.node(NodeKind::SelectStmt, elems))
    }

    /// `NEWLINE INDENT select_arm+ DEDENT`.
    /// `arm := (recv expr ['as' pattern] | send expr ',' expr | await expr ['as' pattern]
    ///           | timeout expr) ['if' expr] ':' suite | else ':' suite`.
    fn select_body(&mut self) -> PResult<Node> {
        let mut elems = Vec::new();
        elems.push(self.expect_newline()?);
        elems.push(self.expect_indent()?);
        while !self.at_kind(Kind::Dedent) && !self.at_eof() {
            if self.at_kind(Kind::Newline) {
                // dòng trống không sinh NEWLINE theo SPEC-lex; phòng thủ để không kẹt.
                elems.push(self.bump());
                continue;
            }
            let arm = self.select_arm()?;
            Self::push_node(&mut elems, arm);
            self.require_line_end(&mut elems)?;
        }
        if let Some(d) = self.take_dedent() {
            elems.push(d);
        }
        if !elems
            .iter()
            .any(|e| matches!(e, Elem::Node(n) if n.kind == NodeKind::SelectArm))
        {
            return Err(self.err_here_mau("t0413", &[]));
        }
        Ok(self.node(NodeKind::Suite, elems))
    }

    fn select_arm(&mut self) -> PResult<Node> {
        let mut arm = Vec::new();
        let head = if self.at_ident("recv") {
            "recv"
        } else if self.at_ident("send") {
            "send"
        } else if self.at_ident("timeout") {
            "timeout"
        } else if self.at_kw("await") {
            "await"
        } else if self.at_kw("else") {
            "else"
        } else {
            return Err(self.err_here_mau(
                "t0423",
                &[
                    "recv/send/timeout/else".to_string(),
                    self.tok().text.clone(),
                    String::new(),
                ],
            ));
        };
        arm.push(self.bump()); // từ khoá nhánh (soft keyword ident hoặc `else`)
        let mut can_guard = true;
        match head {
            "recv" => {
                let ch = self.expr()?;
                Self::push_node(&mut arm, ch);
                if self.at_ident("as") {
                    arm.push(self.bump());
                    let p = self.parse_pattern()?;
                    Self::push_node(&mut arm, p);
                }
            }
            "send" => {
                let ch = self.expr()?;
                Self::push_node(&mut arm, ch);
                arm.push(self.expect_punct(",")?);
                let v = self.expr()?;
                Self::push_node(&mut arm, v);
            }
            "timeout" => {
                let ms = self.expr()?;
                Self::push_node(&mut arm, ms);
            }
            "await" => {
                let t = self.expr()?;
                Self::push_node(&mut arm, t);
                if self.at_ident("as") {
                    arm.push(self.bump());
                    let p = self.parse_pattern()?;
                    Self::push_node(&mut arm, p);
                }
            }
            "else" => can_guard = false,
            _ => unreachable!(),
        }
        if can_guard && self.at_kw("if") {
            arm.push(self.bump());
            let g = self.expr()?;
            Self::push_node(&mut arm, g);
        }
        arm.push(self.expect_punct(":")?);
        let s = self.suite()?;
        Self::push_node(&mut arm, s);
        Ok(self.node(NodeKind::SelectArm, arm))
    }

    fn for_stmt(&mut self) -> PResult<Node> {
        self.for_stmt_tu(Vec::new())
    }

    fn for_stmt_tu(&mut self, mut elems: Vec<Elem>) -> PResult<Node> {
        elems.push(self.expect_kw("for")?);
        let p = self.parse_pattern()?;
        Self::push_node(&mut elems, p);
        elems.push(self.expect_kw("in")?);
        let e = self.expr()?;
        Self::push_node(&mut elems, e);
        elems.push(self.expect_punct(":")?);
        let s = self.suite()?;
        Self::push_node(&mut elems, s);
        Ok(self.node(NodeKind::ForStmt, elems))
    }

    fn while_stmt(&mut self) -> PResult<Node> {
        self.while_stmt_tu(Vec::new())
    }

    fn while_stmt_tu(&mut self, mut elems: Vec<Elem>) -> PResult<Node> {
        elems.push(self.expect_kw("while")?);
        // **ST-226 (R18b)**: `while let PAT = EXPR:` — dùng chung `if_cond` với `if let`/`elif`.
        let e = self.if_cond()?;
        Self::push_node(&mut elems, e);
        elems.push(self.expect_colon_dieu_kien()?);
        let s = self.suite()?;
        Self::push_node(&mut elems, s);
        Ok(self.node(NodeKind::WhileStmt, elems))
    }

    fn loop_stmt(&mut self) -> PResult<Node> {
        self.loop_stmt_tu(Vec::new())
    }

    fn loop_stmt_tu(&mut self, mut elems: Vec<Elem>) -> PResult<Node> {
        elems.push(self.expect_kw("loop")?);
        elems.push(self.expect_punct(":")?);
        let s = self.suite()?;
        Self::push_node(&mut elems, s);
        Ok(self.node(NodeKind::LoopStmt, elems))
    }

    fn scope_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("scope")?];
        if self.tok().kind == Kind::Ident && self.peek_punct(1, ":") {
            elems.push(self.bump());
        }
        elems.push(self.expect_punct(":")?);
        let s = self.suite()?;
        Self::push_node(&mut elems, s);
        Ok(self.node(NodeKind::ScopeStmt, elems))
    }

    fn if_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("if")?];
        let c = self.if_cond()?;
        Self::push_node(&mut elems, c);
        elems.push(self.expect_colon_dieu_kien()?);
        let s = self.suite()?;
        Self::push_node(&mut elems, s);
        while self.at_kw("elif") {
            let mut arm = vec![self.bump()];
            let c = self.if_cond()?;
            Self::push_node(&mut arm, c);
            arm.push(self.expect_colon_dieu_kien()?);
            let s = self.suite()?;
            Self::push_node(&mut arm, s);
            Self::push_node(&mut elems, self.node(NodeKind::ElifArm, arm));
        }
        if self.at_kw("else") {
            let mut arm = vec![self.bump()];
            if self.at_kw("if") {
                return Err(self.err_here_mau("t0364", &[]));
            }
            arm.push(self.expect_punct(":")?);
            let s = self.suite()?;
            Self::push_node(&mut arm, s);
            Self::push_node(&mut elems, self.node(NodeKind::ElseArm, arm));
        }
        Ok(self.node(NodeKind::IfStmt, elems))
    }

    fn match_stmt(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("match")?];
        let e = self.expr()?;
        Self::push_node(&mut elems, e);
        elems.push(self.expect_punct(":")?);
        let body = self.match_body()?;
        Self::push_node(&mut elems, body);
        Ok(self.node(NodeKind::MatchStmt, elems))
    }

    /// `NEWLINE INDENT match_arm+ DEDENT`; arm := pattern ['if' expr] ':' suite.
    ///
    /// **VD-266**: trong ngoặc lexer không sinh NEWLINE/INDENT/DEDENT, nên dùng
    /// [`Parser::match_body_trong_ngoac`] — nhánh `match` biểu thức lồng trong đối số/ngoặc.
    pub(super) fn match_body(&mut self) -> PResult<Node> {
        if self.delim > 0 {
            return self.match_body_trong_ngoac();
        }
        let mut elems = vec![self.expect_newline()?, self.expect_indent()?];
        while !self.at_kind(Kind::Dedent) && !self.at_eof() {
            let mut arm = Vec::new();
            let p = self.parse_pattern()?;
            Self::push_node(&mut arm, p);
            if self.at_kw("if") {
                arm.push(self.bump());
                let g = self.expr()?;
                Self::push_node(&mut arm, g);
            }
            arm.push(self.expect_punct(":")?);
            let s = self.suite()?;
            Self::push_node(&mut arm, s);
            Self::push_node(&mut elems, self.node(NodeKind::MatchArm, arm));
            self.require_line_end(&mut elems)?;
        }
        if let Some(d) = self.take_dedent() {
            elems.push(d);
        }
        Ok(self.node(NodeKind::Suite, elems))
    }

    /// **VD-266**: thân `match` khi đang trong ngoặc (`delim > 0`) — không có token xuống dòng,
    /// nên ranh giới nhánh lấy từ **dòng vật lý** + **cột** của nhánh đầu:
    ///
    /// - nhánh kế tiếp phải bắt đầu một dòng mới **cùng cột** với nhánh đầu;
    /// - cột nhỏ hơn ⇒ nhánh của `match` cha; dấu đóng `)`/`]`/`}`/`,` ⇒ hết `match`.
    ///
    /// Thân mỗi nhánh vẫn là **một** `simple_stmt` (một biểu thức) như dạng một-dòng ở cấp câu
    /// lệnh; nhiều câu lệnh trong một nhánh cần cấp câu lệnh (có NEWLINE/INDENT).
    fn match_body_trong_ngoac(&mut self) -> PResult<Node> {
        let mut elems = Vec::new();
        let mut cot = None;
        while !self.at_eof() && !self.at_delim_end() {
            let t = self.tok();
            match cot {
                None => cot = Some(t.col),
                Some(c) => {
                    if !self.at_new_line() || t.col != c {
                        break;
                    }
                }
            }
            let mut arm = Vec::new();
            let p = self.parse_pattern()?;
            Self::push_node(&mut arm, p);
            if self.at_kw("if") {
                arm.push(self.bump());
                let g = self.expr()?;
                Self::push_node(&mut arm, g);
            }
            arm.push(self.expect_punct(":")?);
            let s = self.suite()?;
            Self::push_node(&mut arm, s);
            Self::push_node(&mut elems, self.node(NodeKind::MatchArm, arm));
        }
        if elems.is_empty() {
            return Err(self.err_here_mau("t0413", &[]));
        }
        Ok(self.node(NodeKind::Suite, elems))
    }
}
