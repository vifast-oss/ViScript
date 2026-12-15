// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-868 (VD-894)** — cú pháp `use` / `from ... use` (Module v2): nhóm `,`/`:`, khối thụt lề,
//! `as`, đường dẫn `../`, chẩn đoán cấm `{}`/`*`/`.vis`/`.vish`. Tách khỏi `khai_bao.rs` cho R1.

use super::{PResult, Parser};
use crate::cst::{Elem, Node, NodeKind};
use crate::lex::token::Kind;

impl<'a> Parser<'a> {
    /// Quét thử một đường dẫn module bắt đầu ở `k` (token tương đối), trả vị trí token ngay sau.
    pub(super) fn scan_mod_path(&self, mut k: usize) -> Option<usize> {
        let t = self.tok_at(k);
        let mut tuong_doi = false;
        if t.is_punct("..") {
            tuong_doi = true;
            while self.tok_at(k).is_punct("..") {
                k += 1;
                if self.tok_at(k).is_punct("/") {
                    k += 1;
                } else {
                    break;
                }
            }
        } else if t.is_punct(".") {
            tuong_doi = true;
            k += 1;
            if self.tok_at(k).is_punct("/") {
                k += 1;
            }
        }
        if self.tok_at(k).kind != Kind::Ident && !(tuong_doi && self.tok_at(k).kind == Kind::Kw) {
            return None;
        }
        k += 1;
        loop {
            if !(self.tok_at(k).is_punct(".") || self.tok_at(k).is_punct("/")) {
                break;
            }
            k += 1;
            if !matches!(self.tok_at(k).kind, Kind::Ident | Kind::Int | Kind::Kw) {
                return None;
            }
            k += 1;
        }
        Some(k)
    }

    pub(super) fn looks_like_from_use(&self) -> bool {
        let Some(k) = self.scan_mod_path(1) else {
            return false;
        };
        self.peek_kw(k, "use")
    }

    pub(super) fn looks_like_from_import(&self) -> bool {
        let Some(k) = self.scan_mod_path(1) else {
            return false;
        };
        let t = self.tok_at(k);
        t.kind == Kind::Ident && t.text == "import"
    }

    pub(super) fn use_decl(&mut self, mut mods: Vec<Elem>) -> PResult<Node> {
        let mut elems = std::mem::take(&mut mods);
        elems.push(self.expect_kw("use")?);
        self.reject_use_wildcard_or_braces()?;
        let first = self.use_path(true, false)?;
        if self.at_punct(":") {
            elems.push(Elem::Node(Box::new(first)));
            self.elems_use_group(&mut elems, false)?;
            return Ok(self.node(NodeKind::UseDecl, elems));
        }
        let mut item_elems = vec![Elem::Node(Box::new(first))];
        self.use_alias_opt(&mut item_elems)?;
        Self::push_node(&mut elems, self.node(NodeKind::UseItem, item_elems));
        while self.at_punct(",") {
            elems.push(self.bump());
            if self.at_kind(Kind::Newline) || self.at_kind(Kind::Dedent) || self.at_eof() {
                return Err(self.err_code(
                    &vis_diag::SYNTAX_CODES[0],
                    "dấu `,` thừa cuối dòng ở danh sách `use` — bỏ dấu phẩy cuối",
                ));
            }
            if self.at_punct(":") {
                return Err(self.err_code(
                    &vis_diag::SYNTAX_CODES[0],
                    "không trộn nhóm `:` sau dấu `,` — tách thành câu `use` riêng hoặc dùng `:` ngay sau một tiền tố",
                ));
            }
            self.reject_use_wildcard_or_braces()?;
            let p = self.use_path(true, false)?;
            if self.at_punct(":") {
                return Err(self.err_code(
                    &vis_diag::SYNTAX_CODES[0],
                    "không trộn nhóm `:` sau dấu `,` — tách thành câu `use` riêng hoặc dùng `:` ngay sau một tiền tố",
                ));
            }
            let mut ie = vec![Elem::Node(Box::new(p))];
            self.use_alias_opt(&mut ie)?;
            Self::push_node(&mut elems, self.node(NodeKind::UseItem, ie));
        }
        Ok(self.node(NodeKind::UseDecl, elems))
    }

    pub(super) fn use_from_decl(&mut self, mut mods: Vec<Elem>) -> PResult<Node> {
        let mut elems = std::mem::take(&mut mods);
        elems.push(self.bump()); // `from` (Ident theo ngữ cảnh)
        let mp = self.use_path(true, true)?;
        elems.push(Elem::Node(Box::new(mp)));
        elems.push(self.expect_kw("use")?);
        if self.at_punct("{") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "`from ... use` không dùng `{}` — liệt kê bằng `,` hoặc khối thụt lề",
            ));
        }
        if self.at_punct("*") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "không hỗ trợ wildcard `*` — liệt kê rõ từng tên sau `from ... use`",
            ));
        }
        if self.at_punct(":") {
            self.elems_use_group(&mut elems, true)?;
            return Ok(self.node(NodeKind::FromUseDecl, elems));
        }
        if self.at_kind(Kind::Newline) || self.at_kind(Kind::Dedent) || self.at_eof() {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "`from ... use` rỗng — thêm ít nhất một tên mục cần nhập",
            ));
        }
        loop {
            self.reject_use_wildcard_or_braces()?;
            let mut ie = Vec::new();
            let p = self.item_from_name()?;
            Self::push_node(&mut ie, p);
            self.use_alias_opt(&mut ie)?;
            Self::push_node(&mut elems, self.node(NodeKind::UseItem, ie));
            if self.at_punct(",") {
                elems.push(self.bump());
                if self.at_kind(Kind::Newline) || self.at_kind(Kind::Dedent) || self.at_eof() {
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        "dấu `,` thừa cuối dòng ở `from ... use` — bỏ dấu phẩy cuối",
                    ));
                }
                continue;
            }
            break;
        }
        Ok(self.node(NodeKind::FromUseDecl, elems))
    }

    fn reject_use_wildcard_or_braces(&self) -> PResult<()> {
        if self.at_punct("{") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "`use` không dùng `{}` — dùng `:` cho nhóm tiền tố hoặc danh sách `,`",
            ));
        }
        if self.at_punct("*") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "không hỗ trợ wildcard `*` trong `use` — liệt kê rõ tên hoặc dùng namespace mặc định",
            ));
        }
        Ok(())
    }

    fn use_alias_opt(&mut self, elems: &mut Vec<Elem>) -> PResult<()> {
        if self.at_ident("as") {
            elems.push(self.bump());
            let t = self.tok();
            if t.kind != Kind::Ident {
                return Err(self.err_code(
                    &vis_diag::SYNTAX_CODES[0],
                    format!("mong định danh bí danh sau `as`, thật `{}`", t.text),
                ));
            }
            elems.push(self.bump());
        }
        Ok(())
    }

    /// Nhóm `:` — `elems` đã có tiền tố và sẽ nhận token `:` + mục con. `la_from` = mục là tên
    /// đơn (`from ... use`), không phải đường dẫn tương đối.
    fn elems_use_group(&mut self, elems: &mut Vec<Elem>, la_from: bool) -> PResult<()> {
        elems.push(self.expect_punct(":")?);
        if self.at_kind(Kind::Newline) {
            elems.push(self.bump());
            if !self.at_kind(Kind::Indent) {
                return Err(self.err_code(
                    &vis_diag::SYNTAX_CODES[0],
                    "nhóm `use ...:` khối thụt lề cần ít nhất một dòng mục con (INDENT)",
                ));
            }
            elems.push(self.bump());
            let mut dem = 0usize;
            while !self.at_kind(Kind::Dedent) && !self.at_eof() {
                if self.at_kind(Kind::Newline) {
                    elems.push(self.bump());
                    continue;
                }
                self.use_group_line(elems, la_from)?;
                dem += 1;
                if self.at_kind(Kind::Newline) {
                    elems.push(self.bump());
                } else if self.at_kind(Kind::Dedent) || self.at_eof() {
                } else {
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        format!(
                            "mong xuống dòng sau mục trong nhóm `use`, thật `{}`",
                            self.tok().text
                        ),
                    ));
                }
            }
            if self.at_kind(Kind::Dedent) {
                elems.push(self.bump());
            }
            if dem == 0 {
                return Err(self.err_code(
                    &vis_diag::SYNTAX_CODES[0],
                    "nhóm `use ...:` rỗng — thêm ít nhất một mục con",
                ));
            }
            return Ok(());
        }
        if self.at_kind(Kind::Dedent) || self.at_eof() || self.at_kind(Kind::Newline) {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "nhóm `use ...:` rỗng — thêm ít nhất một mục con",
            ));
        }
        loop {
            self.reject_use_wildcard_or_braces()?;
            self.use_group_entry(elems, la_from)?;
            if self.at_punct(",") {
                elems.push(self.bump());
                if self.at_kind(Kind::Newline) || self.at_kind(Kind::Dedent) || self.at_eof() {
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        "dấu `,` thừa cuối dòng ở nhóm `use` một dòng — bỏ dấu phẩy cuối",
                    ));
                }
                continue;
            }
            break;
        }
        Ok(())
    }

    fn use_group_line(&mut self, elems: &mut Vec<Elem>, la_from: bool) -> PResult<()> {
        loop {
            self.reject_use_wildcard_or_braces()?;
            self.use_group_entry(elems, la_from)?;
            if self.at_punct(",") {
                elems.push(self.bump());
                if self.at_kind(Kind::Newline) || self.at_kind(Kind::Dedent) || self.at_eof() {
                    break;
                }
                continue;
            }
            break;
        }
        Ok(())
    }

    fn use_group_entry(&mut self, elems: &mut Vec<Elem>, la_from: bool) -> PResult<()> {
        if self.at_punct(".") || self.at_punct("..") || self.at_punct("/") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "mục con trong nhóm `use <tiền tố>:` không bắt đầu bằng `.`, `..` hoặc `/` — chỉ ghi tên mục",
            ));
        }
        let mut ie = Vec::new();
        let p = if la_from {
            self.item_from_name()?
        } else {
            self.use_path(false, la_from)?
        };
        Self::push_node(&mut ie, p);
        self.use_alias_opt(&mut ie)?;
        Self::push_node(elems, self.node(NodeKind::UseItem, ie));
        Ok(())
    }

    fn item_from_name(&mut self) -> PResult<Node> {
        if self.tok().kind != Kind::Ident {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                format!(
                    "mong tên mục sau `from ... use`, thật `{}`",
                    self.tok().text
                ),
            ));
        }
        let t = self.bump();
        let span = self.elems_span(std::slice::from_ref(&t));
        Ok(Node::new(NodeKind::DottedPath, span, vec![t]))
    }

    /// Đường dẫn module trong `use` / `from` dùng duy nhất dấu `/` (`std/fs`, `pkg/web/router`,
    /// `./lib/db`, `../lib/auth`). Dạng dấu chấm cũ (`use std/fs`, `from std/math`) bị từ chối
    /// bằng `VS0201` kèm gợi ý đổi sang `/`.
    fn use_path(&mut self, allow_root: bool, la_from: bool) -> PResult<Node> {
        let mut elems: Vec<Elem> = Vec::new();
        let mut tuong_doi = false;
        if allow_root {
            if self.at_punct("..") {
                tuong_doi = true;
                while self.at_punct("..") {
                    elems.push(self.bump());
                    if self.at_punct("/") {
                        elems.push(self.bump());
                    } else {
                        break;
                    }
                }
            } else if self.at_punct(".") {
                tuong_doi = true;
                elems.push(self.bump());
                if self.at_punct("/") {
                    elems.push(self.bump());
                }
            }
        } else if self.at_punct(".") || self.at_punct("..") || self.at_punct("/") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "mục con trong nhóm `use <tiền tố>:` không bắt đầu bằng `.`, `..` hoặc `/`",
            ));
        }
        if self.at_punct("{") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "`use` không dùng `{}` — dùng `:` cho nhóm tiền tố hoặc danh sách `,`",
            ));
        }
        if self.at_punct("*") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "không hỗ trợ wildcard `*` trong `use` — liệt kê rõ tên hoặc dùng namespace mặc định",
            ));
        }
        // **ST-880d**: đường dẫn kiểu `./impl/router` có thể chứa đoạn trùng từ khoá
        // (`impl`); chỉ nới cho đoạn sau tiền tố tương đối, không đổi từ vựng.
        if self.tok().kind != Kind::Ident && !(tuong_doi && self.tok().kind == Kind::Kw) {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                format!("mong tên module trong `use`, thật `{}`", self.tok().text),
            ));
        }
        elems.push(self.bump());
        let mut da_slash = tuong_doi;
        loop {
            if self.at_punct("/") {
                elems.push(self.bump());
                if self.at_punct("{") {
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        "`use` không dùng `{}` — dùng `:` cho nhóm tiền tố hoặc danh sách `,`",
                    ));
                }
                if self.at_punct("*") {
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        "không hỗ trợ wildcard `*` trong `use` — liệt kê rõ tên hoặc dùng namespace mặc định",
                    ));
                }
                if !matches!(self.tok().kind, Kind::Ident | Kind::Int | Kind::Kw) {
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        format!(
                            "mong tên đoạn đường dẫn sau `/`, thật `{}`",
                            self.tok().text
                        ),
                    ));
                }
                elems.push(self.bump());
                da_slash = true;
            } else if self.at_punct(".") {
                // Tên thư mục có dấu chấm chỉ hợp lệ trong đường dẫn tương đối đã có `/`
                // (vd `../v1.2/util`), hoặc sau một `/` khác. Ngoài ra `.` là cú pháp cũ.
                if !tuong_doi && !da_slash {
                    let raw = self.duong_dan_cu_goi_y(&elems);
                    let goi_y = if la_from {
                        format!("from {raw} use …")
                    } else {
                        format!("use {raw}")
                    };
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        format!(
                            "đường dẫn module dùng dấu `/` (không dùng `.`) — dùng dấu `/`: `{goi_y}`"
                        ),
                    ));
                }
                elems.push(self.bump());
                if !matches!(self.tok().kind, Kind::Ident | Kind::Int | Kind::Kw) {
                    return Err(self.err_code(
                        &vis_diag::SYNTAX_CODES[0],
                        format!(
                            "mong tên đoạn đường dẫn sau dấu `.`, thật `{}`",
                            self.tok().text
                        ),
                    ));
                }
                elems.push(self.bump());
            } else {
                break;
            }
        }
        let n = self.node(NodeKind::DottedPath, elems);
        let raw = self.text.get(n.span.start..n.span.end).unwrap_or("");
        if raw.ends_with(".vis") || raw.ends_with(".vish") {
            return Err(self.err_code(
                &vis_diag::SYNTAX_CODES[0],
                "không ghi hậu tố `.vis`/`.vish` trong `use` — chỉ ghi tên module, hệ nạp tự thêm đuôi",
            ));
        }
        Ok(n)
    }

    /// Đọc lại đường dẫn cũ dạng `a.b.c` từ token đã ăn + phía trước để sinh gợi ý `/` đầy đủ.
    fn duong_dan_cu_goi_y(&self, elems: &[Elem]) -> String {
        let mut out = String::new();
        for e in elems {
            if let Elem::Token(i) = e {
                if let Some(t) = self.tok_index(*i) {
                    append_path_tok(&mut out, &t.text);
                }
            }
        }
        let mut k = 0usize;
        loop {
            let t = self.tok_at(k);
            if t.kind == Kind::Ident && t.text == "as" {
                break;
            }
            if matches!(t.kind, Kind::Ident | Kind::Int) {
                append_path_tok(&mut out, &t.text);
                k += 1;
            } else if t.is_punct(".") {
                if !out.is_empty() && !out.ends_with('/') {
                    out.push('/');
                }
                k += 1;
            } else {
                break;
            }
        }
        out
    }

    fn tok_index(&self, raw: u32) -> Option<&crate::lex::token::Token> {
        self.toks.get(raw as usize)
    }
}

fn append_path_tok(out: &mut String, text: &str) {
    match text {
        "." => {
            if out.is_empty() {
                out.push('.');
            } else if !out.ends_with('.') && !out.ends_with('/') {
                out.push('/');
            }
        }
        "/" => {
            if !out.ends_with('/') {
                out.push('/');
            }
        }
        _ => out.push_str(text),
    }
}
