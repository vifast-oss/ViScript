// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-116**: nhóm khai báo cấp tệp của parser (A.1) — tách khỏi `parse/mod.rs` cho luật R1.
//! Chỉ **di chuyển** mã; logic/thứ tự/API không đổi (ST-114a `file` vẫn do lex/parse gắn).

use super::{PResult, Parser, MAX_PARSER_DIAGS};
use crate::cst::{Elem, Node, NodeKind};
use crate::lex::token::Kind;

impl<'a> Parser<'a> {
    /// `file := NEWLINE* (item | stmt)* EOF`.
    ///
    /// A.1 viết `item*`, nhưng ví dụ tài liệu chạy được (dòng 290/342/535/549) đặt **câu lệnh**
    /// ở cấp tệp — script ViScript chạy được như vậy; nên cấp tệp nhận cả `stmt` của A.2.
    pub(super) fn file(&mut self) -> Node {
        let mut elems = Vec::new();
        // **VD-584**: bất biến tiến triển — mỗi vòng hoặc ăn ≥1 token (stray-consume,
        // tai_dung/dong_bo sau lỗi), hoặc đứng tại EOF; trần thì raw-node một lần rồi dừng.
        while !self.at_eof() {
            if self.loi.len() >= MAX_PARSER_DIAGS {
                let raw = self.raw_program_from_current();
                Self::push_node(&mut elems, raw);
                break;
            }
            // **S186 review P1**: không ăn `INDENT` thừa ở đây — thụt lề sai cấp phải
            // thành chẩn đoán (qua đường Err + đồng bộ), không nuốt lặng thành lá.
            while matches!(self.tok().kind, Kind::Newline | Kind::Dedent) {
                elems.push(self.bump());
            }
            if self.at_eof() {
                break;
            }
            let start_pos = self.pos;
            let start_delim = self.delim;
            let ket = if self.at_item_start() {
                self.item()
            } else {
                self.stmt()
            };
            match ket {
                Ok(n) => {
                    Self::push_node(&mut elems, n);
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
        self.node(NodeKind::Program, elems)
    }

    /// Token bắt đầu một item A.1 (khác với câu lệnh).
    fn at_item_start(&self) -> bool {
        if self.at_ident("test") && self.peek_kw(1, "fn") {
            return true;
        }
        if self.at_ident("bench") && self.peek_kw(1, "fn") {
            return true;
        }
        if self.at_ident("from") && (self.looks_like_from_use() || self.looks_like_from_import()) {
            return true;
        }
        [
            "use", "fn", "cmd", "type", "enum", "trait", "impl", "alias", "newtype", "const",
            "extern", "pub", "async",
        ]
        .iter()
        .any(|k| self.at_kw(k))
    }

    fn item(&mut self) -> PResult<Node> {
        if self.at_ident("test") && self.peek_kw(1, "fn") {
            return self.test_decl();
        }
        if self.at_ident("bench") && self.peek_kw(1, "fn") {
            return self.bench_decl();
        }
        let mut mods: Vec<Elem> = Vec::new();
        let mut co_async = false;
        let mut pub_test = false;
        while self.at_kw("pub") || self.at_kw("async") {
            // **Sóng 169 (VD-567)**: `async` trên item không phải fn/cmd/type/enum/trait/const
            // (`use`/`impl`/`extern`/…) là `VS0415` (SPEC §"async sai chỗ"), không phải VS0201.
            if self.at_kw("pub") {
                mods.push(self.bump());
                if self.at_punct("(") {
                    pub_test = true;
                }
                self.pub_test_opt(&mut mods)?;
            } else {
                co_async = true;
                mods.push(self.bump());
            }
        }
        if self.at_kw("fn") {
            return self.fn_decl(mods);
        }
        if self.at_kw("cmd") {
            return self.cmd_decl(mods);
        }
        if self.at_kw("type") {
            return self.type_decl(mods);
        }
        if self.at_kw("enum") {
            return self.enum_decl(mods);
        }
        if self.at_kw("trait") {
            return self.trait_decl(mods);
        }
        if self.at_kw("const") {
            return self.const_decl(mods);
        }
        if !mods.is_empty() {
            if co_async {
                return Err(self.err_code(
                    &vis_diag::TYPE_CODES[7],
                    "`async` chỉ dùng cho hàm (`fn` cấp tệp, `impl`, `cmd`)",
                ));
            }
            if self.at_kw("use")
                || (self.at_ident("from")
                    && (self.looks_like_from_use() || self.looks_like_from_import()))
            {
                if pub_test {
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        "không hỗ trợ `pub(test) use`/`pub(test) from` — chỉ dùng `pub use`/`pub from` hoặc bỏ `pub`",
                    ));
                }
                if self.looks_like_from_import() {
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        "cú pháp nhập chọn lọc là `from <module> use <tên>` (ViScript không dùng `from … import …`) — bỏ `import`",
                    ));
                }
                return if self.at_kw("use") {
                    self.use_decl(mods)
                } else {
                    self.use_from_decl(mods)
                };
            }
            return Err(self.err_here(format!(
                "`pub`/`async` phải đứng trước fn/cmd/type/enum/trait/const, thật `{}`",
                self.tok().text
            )));
        }
        if self.at_kw("use") {
            return self.use_decl(Vec::new());
        }
        if self.at_ident("from") {
            if self.looks_like_from_import() {
                return Err(self.err_code(
                    &vis_diag::SYNTAX_CODES[0],
                    "cú pháp nhập chọn lọc là `from <module> use <tên>` (ViScript không dùng `from … import …`) — bỏ `import`",
                ));
            }
            if self.looks_like_from_use() {
                return self.use_from_decl(Vec::new());
            }
        }
        if self.at_kw("impl") {
            return self.impl_decl();
        }
        // **R12a (VD-178)**: `alias`/`newtype` **đã bỏ** — dùng `type X = T` / `type Email(str)`.
        if self.at_kw("alias") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[2],
                "`alias` đã bỏ — dùng `type X = T`",
            ));
        }
        if self.at_kw("newtype") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[2],
                "`newtype` đã bỏ — dùng `type Email(str)`",
            ));
        }
        if self.at_kw("extern") {
            return self.extern_decl();
        }
        Err(self.err_here(format!(
            "mong khai báo (use/fn/cmd/type/enum/trait/impl/alias/newtype/const/test/extern), thật `{}`",
            self.tok().text
        )))
    }

    /// Đường dẫn `use`: `std.fs` (chấm) **hoặc** `./util`, `./a/b` (tương đối — ST-25).
    ///
    /// Cho phép `.`/`/` làm dấu phân cách; mở đầu bằng `.` (và tuỳ chọn `/`) nghĩa là **tệp tương đối**
    /// so với tệp đang `use`. Mọi dấu đều nằm trong node `DottedPath` ⇒ hạ đọc lại được văn bản gốc.
    pub(super) fn dotted_path(&mut self) -> PResult<Node> {
        let mut elems = Vec::new();
        // Mở đầu tương đối: `.` hoặc `./`
        if self.at_punct(".") {
            elems.push(self.bump());
            if self.at_punct("/") {
                elems.push(self.bump());
            }
        }
        elems.push(self.expect_ident()?);
        while self.at_punct(".") || self.at_punct("/") {
            elems.push(self.bump());
            elems.push(self.expect_ident()?);
        }
        Ok(self.node(NodeKind::DottedPath, elems))
    }

    pub(super) fn fn_decl(&mut self, mods: Vec<Elem>) -> PResult<Node> {
        let mut elems = mods;
        elems.push(self.expect_kw("fn")?);
        elems.push(self.expect_ident()?);
        if self.at_punct("[") {
            let g = self.generics()?;
            Self::push_node(&mut elems, g);
        }
        elems.push(self.expect_punct("(")?);
        if !self.at_punct(")") {
            let p = self.params()?;
            Self::push_node(&mut elems, p);
        }
        elems.push(self.expect_punct(")")?);
        if self.eat_punct("->").is_some() {
            let t = self.parse_type()?;
            Self::push_node(&mut elems, t);
        }
        elems.push(self.expect_punct(":")?);
        let s = self.suite()?;
        Self::push_node(&mut elems, s);
        Ok(self.node(NodeKind::FnDecl, elems))
    }

    pub(super) fn cmd_decl(&mut self, mods: Vec<Elem>) -> PResult<Node> {
        let mut elems = mods;
        elems.push(self.expect_kw("cmd")?);
        elems.push(self.expect_ident()?);
        elems.push(self.expect_punct("(")?);
        if !self.at_punct(")") {
            let p = self.params()?;
            Self::push_node(&mut elems, p);
        }
        elems.push(self.expect_punct(")")?);
        if self.eat_punct("->").is_some() {
            let t = self.parse_type()?;
            Self::push_node(&mut elems, t);
        }
        elems.push(self.expect_punct(":")?);
        let s = self.suite()?;
        Self::push_node(&mut elems, s);
        Ok(self.node(NodeKind::CmdDecl, elems))
    }

    pub(super) fn extern_decl(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("extern")?, self.expect_kw("cmd")?];
        elems.push(self.expect_ident()?);
        elems.push(self.expect_punct("(")?);
        if !self.at_punct(")") {
            let p = self.params()?;
            Self::push_node(&mut elems, p);
        }
        elems.push(self.expect_punct(")")?);
        Ok(self.node(NodeKind::ExternDecl, elems))
    }

    pub(super) fn test_decl(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump()]; // `test` là IDENT (từ khoá theo ngữ cảnh)
        elems.push(self.expect_kw("fn")?);
        elems.push(self.expect_ident()?);
        elems.push(self.expect_punct("(")?);
        elems.push(self.expect_punct(")")?);
        elems.push(self.expect_punct(":")?);
        let s = self.suite()?;
        Self::push_node(&mut elems, s);
        Ok(self.node(NodeKind::TestDecl, elems))
    }

    /// **ST-878 (VD-904)**: `bench fn <tên>():` — từ khoá mềm `bench`, thân như `fn` không tham số.
    pub(super) fn bench_decl(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump()];
        elems.push(self.expect_kw("fn")?);
        elems.push(self.expect_ident()?);
        elems.push(self.expect_punct("(")?);
        elems.push(self.expect_punct(")")?);
        elems.push(self.expect_punct(":")?);
        let s = self.suite()?;
        Self::push_node(&mut elems, s);
        Ok(self.node(NodeKind::BenchDecl, elems))
    }

    pub(super) fn type_decl(&mut self, mods: Vec<Elem>) -> PResult<Node> {
        let mut elems = mods;
        elems.push(self.expect_kw("type")?);
        elems.push(self.expect_ident()?);
        if self.at_punct("[") {
            let g = self.generics()?;
            Self::push_node(&mut elems, g);
        }
        if self.at_kw("derives") {
            let d = self.derives()?;
            Self::push_node(&mut elems, d);
        }
        // **R12a (VD-178)**: `type X = T` (thay `alias`) và `type Email(str)` (thay `newtype`).
        if self.eat_punct("=").is_some() {
            let t = self.parse_type()?;
            Self::push_node(&mut elems, t);
            return Ok(self.node(NodeKind::AliasDecl, elems));
        }
        if self.eat_punct("(").is_some() {
            let t = self.parse_type()?;
            Self::push_node(&mut elems, t);
            elems.push(self.expect_punct(")")?);
            return Ok(self.node(NodeKind::NewtypeDecl, elems));
        }
        elems.push(self.expect_punct(":")?);
        elems.push(self.expect_newline()?);
        elems.push(self.expect_indent()?);
        while !self.at_kind(Kind::Dedent) && !self.at_eof() {
            let f = self.type_field()?;
            Self::push_node(&mut elems, f);
            self.require_line_end(&mut elems)?;
        }
        if let Some(d) = self.take_dedent() {
            elems.push(d);
        }
        Ok(self.node(NodeKind::TypeDecl, elems))
    }

    pub(super) fn type_field(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_ident()?, self.expect_punct(":")?];
        let t = self.parse_type()?;
        Self::push_node(&mut elems, t);
        if self.eat_punct("=").is_some() {
            let v = self.expr()?;
            Self::push_node(&mut elems, v);
        }
        Ok(self.node(NodeKind::TypeField, elems))
    }

    pub(super) fn enum_decl(&mut self, mods: Vec<Elem>) -> PResult<Node> {
        let mut elems = mods;
        elems.push(self.expect_kw("enum")?);
        elems.push(self.expect_ident()?);
        if self.at_punct("[") {
            let g = self.generics()?;
            Self::push_node(&mut elems, g);
        }
        if self.at_kw("derives") {
            let d = self.derives()?;
            Self::push_node(&mut elems, d);
        }
        // **R12a (VD-178)**: `type X = T` (thay `alias`) và `type Email(str)` (thay `newtype`).
        if self.eat_punct("=").is_some() {
            let t = self.parse_type()?;
            Self::push_node(&mut elems, t);
            return Ok(self.node(NodeKind::AliasDecl, elems));
        }
        if self.eat_punct("(").is_some() {
            let t = self.parse_type()?;
            Self::push_node(&mut elems, t);
            elems.push(self.expect_punct(")")?);
            return Ok(self.node(NodeKind::NewtypeDecl, elems));
        }
        elems.push(self.expect_punct(":")?);
        elems.push(self.expect_newline()?);
        elems.push(self.expect_indent()?);
        while !self.at_kind(Kind::Dedent) && !self.at_eof() {
            let v = self.variant()?;
            Self::push_node(&mut elems, v);
            // **R11 (VD-178)**: biến thể **cùng dòng**, ngăn bằng `,` (`Circle(float), Empty`).
            if self.eat_punct(",").is_some() {
                continue;
            }
            self.require_line_end(&mut elems)?;
        }
        if let Some(d) = self.take_dedent() {
            elems.push(d);
        }
        Ok(self.node(NodeKind::EnumDecl, elems))
    }

    pub(super) fn variant(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_ident()?];
        if self.at_punct("(") {
            elems.push(self.bump());
            while !self.at_punct(")") {
                // **R11 (VD-178)**: `Circle(float)` — trường **vị trí** (không tên);
                // `Circle(r: float)` vẫn là trường **có tên**.
                if self.tok().kind == Kind::Ident && self.peek_punct(1, ":") {
                    let mut f = vec![self.expect_ident()?, self.expect_punct(":")?];
                    let t = self.parse_type()?;
                    Self::push_node(&mut f, t);
                    Self::push_node(&mut elems, self.node(NodeKind::VariantField, f));
                } else {
                    let t = self.parse_type()?;
                    let mut f = Vec::new();
                    Self::push_node(&mut f, t);
                    Self::push_node(&mut elems, self.node(NodeKind::VariantField, f));
                }
                if self.eat_punct(",").is_none() {
                    break;
                }
            }
            elems.push(self.expect_punct(")")?);
        }
        Ok(self.node(NodeKind::Variant, elems))
    }

    pub(super) fn derives(&mut self) -> PResult<Node> {
        let mut elems = vec![self.bump()]; // derives
        let p = self.dotted_path()?;
        Self::push_node(&mut elems, p);
        while self.eat_punct(",").is_some() {
            let p = self.dotted_path()?;
            Self::push_node(&mut elems, p);
        }
        Ok(self.node(NodeKind::Derives, elems))
    }

    pub(super) fn trait_decl(&mut self, mods: Vec<Elem>) -> PResult<Node> {
        let mut elems = mods;
        elems.push(self.expect_kw("trait")?);
        elems.push(self.expect_ident()?);
        if self.at_punct("[") {
            let g = self.generics()?;
            Self::push_node(&mut elems, g);
        }
        elems.push(self.expect_punct(":")?);
        // `trait T: A, B:` — danh sách siêu trait trước dấu `:` cuối.
        if !self.at_kind(Kind::Newline) {
            loop {
                let p = self.dotted_path()?;
                Self::push_node(&mut elems, p);
                if self.eat_punct(",").is_none() {
                    break;
                }
            }
            elems.push(self.expect_punct(":")?);
        }
        elems.push(self.expect_newline()?);
        elems.push(self.expect_indent()?);
        while !self.at_kind(Kind::Dedent) && !self.at_eof() {
            let it = self.trait_item()?;
            Self::push_node(&mut elems, it);
            self.require_line_end(&mut elems)?;
        }
        if let Some(d) = self.take_dedent() {
            elems.push(d);
        }
        Ok(self.node(NodeKind::TraitDecl, elems))
    }

    pub(super) fn trait_item(&mut self) -> PResult<Node> {
        let mut elems = Vec::new();
        // **ST-845 (ADR-023/VD-875)**: `async fn` trong trait; cùng mẫu modifier cấp tệp.
        while self.at_kw("pub") || self.at_kw("async") {
            if self.at_kw("pub") {
                elems.push(self.bump());
                self.pub_test_opt(&mut elems)?;
            } else {
                elems.push(self.bump());
            }
        }
        elems.push(self.expect_kw("fn")?);
        elems.push(self.expect_ident()?);
        elems.push(self.expect_punct("(")?);
        if !self.at_punct(")") {
            let p = self.params()?;
            Self::push_node(&mut elems, p);
        }
        elems.push(self.expect_punct(")")?);
        if self.eat_punct("->").is_some() {
            let t = self.parse_type()?;
            Self::push_node(&mut elems, t);
        }
        if self.eat_punct(":").is_some() {
            let s = self.suite()?;
            Self::push_node(&mut elems, s);
        }
        Ok(self.node(NodeKind::TraitItem, elems))
    }

    /// **ST-869 (VD-894)**: hậu tố `(test)` của `pub(test)` — `test` là định danh theo ngữ cảnh;
    /// nội dung khác trong `pub(...)` ⇒ `VS0201`.
    fn pub_test_opt(&mut self, elems: &mut Vec<Elem>) -> PResult<()> {
        if self.at_punct("(") {
            elems.push(self.bump());
            if self.tok().kind == Kind::Ident && self.tok().text == "test" {
                elems.push(self.bump());
                elems.push(self.expect_punct(")")?);
                return Ok(());
            }
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "chỉ hỗ trợ `pub` hoặc `pub(test)` — nội dung khác trong `pub(...)` không hợp lệ",
            ));
        }
        Ok(())
    }

    fn looks_like_trait_for(&self) -> bool {
        if self.tok().kind != Kind::Ident {
            return false;
        }
        let mut k = 1usize;
        while self.peek_punct(k, ".") || self.peek_punct(k, "/") {
            k += 1;
            if self.tok_at(k).kind != Kind::Ident {
                return false;
            }
            k += 1;
        }
        self.peek_kw(k, "for")
    }

    pub(super) fn impl_decl(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_kw("impl")?];
        // **ST-868 (VD-894)**: trait có namespace (`impl math.Area for P:`) — nhận chuỗi chấm.
        if self.looks_like_trait_for() {
            let p = self.dotted_path()?;
            Self::push_node(&mut elems, p);
            elems.push(self.expect_kw("for")?);
        }
        let t = self.parse_type()?;
        Self::push_node(&mut elems, t);
        if self.at_punct("[") {
            let g = self.generics()?;
            Self::push_node(&mut elems, g);
        }
        elems.push(self.expect_punct(":")?);
        elems.push(self.expect_newline()?);
        elems.push(self.expect_indent()?);
        while !self.at_kind(Kind::Dedent) && !self.at_eof() {
            // **VD-284/ST-302 (#13)**: `async fn` trong `impl` (cùng cú pháp mods như cấp tệp).
            let mut mods = Vec::new();
            if self.at_kw("async") {
                mods.push(self.bump());
            }
            let m = self.fn_decl(mods)?;
            Self::push_node(&mut elems, m);
            self.require_line_end(&mut elems)?;
        }
        if let Some(d) = self.take_dedent() {
            elems.push(d);
        }
        Ok(self.node(NodeKind::ImplDecl, elems))
    }

    pub(super) fn const_decl(&mut self, mods: Vec<Elem>) -> PResult<Node> {
        let mut elems = mods;
        elems.push(self.expect_kw("const")?);
        elems.push(self.expect_ident()?);
        // **R9 (VD-178)**: gợi ý cho mẫu `const A = …`; `const` **luôn** cần kiểu tường minh
        // (`VS0204`), không suy kiểu từ literal.
        if !self.at_punct(":") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[3],
                "`const` cần ghi kiểu tường minh — gợi ý: `const A: int = 1`",
            ));
        }
        elems.push(self.expect_punct(":")?);
        let t = self.parse_type()?;
        Self::push_node(&mut elems, t);
        elems.push(self.expect_punct("=")?);
        let v = self.expr()?;
        Self::push_node(&mut elems, v);
        Ok(self.node(NodeKind::ConstDecl, elems))
    }

    // ----- tham số, generic, kiểu -----

    pub(super) fn params(&mut self) -> PResult<Node> {
        let mut elems = Vec::new();
        loop {
            let p = self.param()?;
            Self::push_node(&mut elems, p);
            if self.eat_punct(",").is_none() {
                break;
            }
        }
        Ok(self.node(NodeKind::Params, elems))
    }

    pub(super) fn param(&mut self) -> PResult<Node> {
        let mut elems = Vec::new();
        // ST-27: `...rest: str` — lexer không có token `...` (`..` rồi `.`), nhận cả hai.
        if self.at_punct("..") {
            elems.push(self.bump());
            if self.at_punct(".") {
                elems.push(self.bump());
            }
        }
        if self.at_kw("var") && self.peek_kw(1, "self") {
            elems.push(self.bump());
            elems.push(self.bump());
            return Ok(self.node(NodeKind::Param, elems));
        }
        // **ST-56 (VD-92)**: `&self` / `& self` — receiver **không mượn thật**, hạ **y như** `self`.
        // `&` **chưa** là toán tử tiền tố (SPEC-lex §4) nên chỉ nhận đúng dạng này ở vị trí tham số;
        // mọi chỗ khác `&` vẫn là lỗi cú pháp như trước.
        if self.at_punct("&") && self.peek_kw(1, "self") {
            elems.push(self.bump());
            elems.push(self.bump());
            return Ok(self.node(NodeKind::Param, elems));
        }
        if self.at_kw("self") {
            elems.push(self.bump());
            return Ok(self.node(NodeKind::Param, elems));
        }
        // Tham số có tên: `--ten` (lexer tách `-` `-` vì §1 không có token `--`).
        if self.at_punct("-") && self.peek_punct(1, "-") {
            elems.push(self.bump());
            elems.push(self.bump());
        }
        elems.push(self.expect_ident()?);
        if !self.at_punct(":") {
            return Err(self.err_here(format!(
                "mong `:`, thật `{}` — gợi ý: tham số cần kiểu, vd `x: int`",
                self.tok().text
            )));
        }
        elems.push(self.expect_punct(":")?);
        let t = self.parse_type()?;
        Self::push_node(&mut elems, t);
        // `@ path_lit` (capability) và danh sách quyền `(write)`.
        if self.eat_punct("@").is_some() {
            let t = self.tok();
            if matches!(t.kind, Kind::Path | Kind::Str) {
                elems.push(self.bump());
            } else {
                return Err(self.err_here("`@` phải theo sau là literal đường dẫn"));
            }
        }
        if self.at_punct("(") {
            let g = self.grant_list()?;
            Self::push_node(&mut elems, g);
        }
        if self.eat_punct("=").is_some() {
            let v = self.expr()?;
            Self::push_node(&mut elems, v);
        }
        Ok(self.node(NodeKind::Param, elems))
    }

    pub(super) fn grant_list(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_punct("(")?];
        loop {
            let p = self.dotted_path()?;
            Self::push_node(&mut elems, p);
            if self.eat_punct(",").is_none() {
                break;
            }
        }
        elems.push(self.expect_punct(")")?);
        Ok(self.node(NodeKind::GrantList, elems))
    }

    pub(super) fn generics(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_punct("[")?];
        loop {
            let mut g = vec![self.expect_ident()?];
            if let Some(colon) = self.eat_punct(":") {
                g.push(colon);
                if self.at_kw("has") {
                    g.push(self.bump());
                    let rt = self.record_type()?;
                    Self::push_node(&mut g, rt);
                } else {
                    let p = self.dotted_path()?;
                    Self::push_node(&mut g, p);
                    while let Some(plus) = self.eat_punct("+") {
                        g.push(plus);
                        let p = self.dotted_path()?;
                        Self::push_node(&mut g, p);
                    }
                }
            }
            Self::push_node(&mut elems, self.node(NodeKind::Generic, g));
            if let Some(comma) = self.eat_punct(",") {
                elems.push(comma);
            } else {
                break;
            }
        }
        elems.push(self.expect_punct("]")?);
        Ok(self.node(NodeKind::Generics, elems))
    }

    pub(super) fn record_type(&mut self) -> PResult<Node> {
        let mut elems = vec![self.expect_punct("{")?];
        while !self.at_punct("}") {
            let mut f = vec![self.expect_ident()?, self.expect_punct(":")?];
            let t = self.parse_type()?;
            Self::push_node(&mut f, t);
            Self::push_node(&mut elems, self.node(NodeKind::TypeField, f));
            if self.eat_punct(",").is_none() {
                break;
            }
        }
        elems.push(self.expect_punct("}")?);
        Ok(self.node(NodeKind::Type, elems))
    }
}
