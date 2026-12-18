// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296c** — literal chuỗi/nội suy/escape của `lower::expr`.

use super::*;
use crate::lower::DichManh;

/// **ST-514 lát 2**: chuẩn hoá text số nguyên (thập phân/hex/bin, bỏ `_`) về thập
/// phân để phát lại thành literal `Float`. `Err` (dương `2^63`) ⇒ giữ `Int` để tyck
/// vẫn báo `VS0104` như cũ.
pub(super) fn so_nguyen_thap_phan(text: &str) -> Option<String> {
    vis_syntax::lit::decode_signed_int(text)
        .ok()
        .map(|n| n.to_string())
}

impl<'a> Lowerer<'a> {
    pub(super) fn lower_literal(&mut self, node: &Node, expect: Option<Type>) -> HExpr {
        let span = node.span;
        let Some(t) = node.tokens(&self.cst.tokens).next() else {
            return HExpr::Error { span };
        };
        if t.kind == Kind::Kw {
            return match t.text.as_str() {
                // **R2 (VD-178)**: từ khoá `none` đã **bỏ** — dùng `None` (`VS0203`).
                // Hạ vẫn tạo Opt(None) để biên dịch tiếp (chẩn đoán là cổng chặn).
                "none" => {
                    self.diag_mau(&vis_diag::SYNTAX_CODES[2], "t0047", span, &[]);
                    HExpr::Opt {
                        value: None,
                        ty: Type::Opt(Box::new(Type::Error)),
                        span,
                    }
                }
                "true" | "false" => HExpr::Lit {
                    lit: Lit {
                        kind: LitKind::Bool,
                        text: t.text.clone(),
                    },
                    ty: Type::Bool,
                    span,
                },
                _ => HExpr::Error { span },
            };
        }
        let Some(kind) = lit_kind(t.kind) else {
            return HExpr::Error { span };
        };
        // ST-14 (VD-47a): chuỗi có `{expr}` ⇒ hạ **từng mảnh** thành `HExpr::Interp`.
        // **R6a (VD-178)**: `p"…"` cũng **có** nội suy (nhưng **không** escape).
        if (kind == LitKind::Str || kind == LitKind::Path)
            && t.kind != Kind::RawStr
            && t.kind != Kind::RawMulti
            && t.text.contains('{')
        {
            let (dau, cuoi) = match t.kind {
                Kind::MultiStr => (3, 3),
                Kind::Path => (2, 1),
                _ => (1, 1),
            };
            if t.text.len() >= dau + cuoi {
                let trong = &t.text[dau..t.text.len() - cuoi];
                let e = self.chuoi_noi_suy(trong, dau, t.kind == Kind::Path, span);
                // **ST-1292 (VD-950)**: `p"…{expr}…"` là literal `path` có nội suy — hạ thành
                // `path(<chuỗi nội suy>)` để giữ kiểu `path` nhất quán ở tyck + interp + VM
                // mà không thêm opcode/VBC1. `builtin_sym` tránh gọi nhầm biến `path` cục bộ.
                if t.kind == Kind::Path && !matches!(e, HExpr::Error { .. }) {
                    let sym = self.builtin_sym("path");
                    return HExpr::Call {
                        callee: Box::new(HExpr::Var {
                            name: "path".to_string(),
                            sym,
                            span,
                        }),
                        args: vec![e],
                        named: Vec::new(),
                        span,
                    };
                }
                return e;
            }
        }
        // **ST-514 lát 2 (#227)**: expect `Float` ⇒ phát Float thật thay vì Int
        // trá hình (mở return/container theo quyết định có điều kiện của Agent 0).
        // **ST-524a (VD-617)**: nhận thêm `Opt(Float)` **một lớp** — auto-lift `T → T?`
        // của interp/codegen bọc `Some(Float)` tại let/gán/return.
        let muon_float = kind == LitKind::Int
            && match expect.as_ref() {
                Some(Type::Float) => true,
                Some(Type::Opt(inner)) => matches!(inner.as_ref(), Type::Float),
                _ => false,
            };
        let (kind, text) = if muon_float {
            match so_nguyen_thap_phan(&t.text) {
                Some(s) => (LitKind::Float, s),
                None => (kind, t.text.clone()),
            }
        } else {
            (kind, t.text.clone())
        };
        let lit = Lit { kind, text };
        let ty = lit.ty();
        HExpr::Lit { lit, ty, span }
    }

    /// Hạ chuỗi **có nội suy** (ST-14): tách mảnh chữ + `{expr}`, hạ từng `{expr}` **bằng chính
    /// `Lowerer` này** (chia sẻ `symbols`/`scope` ⇒ tên trong nội suy giải đúng ngữ cảnh), với CST
    /// của mảnh được **đệm khoảng trắng** tới đúng **offset tuyệt đối** trong tệp để `span` (và do đó
    /// `dòng:cột`) trỏ **đúng chỗ**.
    pub(super) fn chuoi_noi_suy(
        &mut self,
        trong: &str,
        ngoac: usize,
        no_escape: bool,
        span: Span,
    ) -> HExpr {
        // **ST-899** — mỗi mảnh `{…}` được parse lại bằng Parser mới nên trần độ sâu parser
        // không cộng dồn; chặn độ sâu nội suy ở đây để nguồn lồng sâu báo VS0201 thay vì abort.
        const TRAN_NOI_SUY: u32 = 128;
        if self.do_sau_noi_suy >= TRAN_NOI_SUY {
            self.diag_mau(
                &vis_diag::SYNTAX_CODES[0],
                "t0096",
                span,
                std::slice::from_ref(&(TRAN_NOI_SUY).to_string()),
            );
            return HExpr::Error { span };
        }
        self.do_sau_noi_suy += 1;
        let out = self.chuoi_noi_suy_ben_trong(trong, ngoac, no_escape, span);
        self.do_sau_noi_suy -= 1;
        out
    }

    fn chuoi_noi_suy_ben_trong(
        &mut self,
        trong: &str,
        ngoac: usize,
        no_escape: bool,
        span: Span,
    ) -> HExpr {
        let mut parts: Vec<InterpPart> = Vec::new();
        let mut chu = String::new();
        let mut i = 0usize;
        let mut hong = false;
        while i < trong.len() {
            let c = trong[i..].chars().next().unwrap();
            let n = c.len_utf8();
            let sau = &trong[i + n..];
            match c {
                '{' if sau.starts_with('{') => {
                    chu.push('{');
                    i += n + 1;
                }
                '}' if sau.starts_with('}') => {
                    chu.push('}');
                    i += n + 1;
                }
                '{' => {
                    // quét tới `}` cân bằng (cho phép `{ f({a: 1}) }` ở mức ngoặc)
                    let start = i + n;
                    let mut depth = 1usize;
                    let mut j = start;
                    let mut end = None;
                    // **ST-786**: `}` bên trong literal chuỗi **trần** (`f("a}b")`) không đóng
                    // nội suy; `\x` trong chuỗi bỏ qua để `\"` không đóng sớm.
                    // **ST-945**: nguồn gốc quote (bare/escaped) quyết công thức đóng.
                    let mut quote: Option<(char, bool)> = None;
                    while j < trong.len() {
                        let d = trong[j..].chars().next().unwrap();
                        if let Some((q, escaped_form)) = quote {
                            if d == '\\' {
                                // **ST-797**: đếm cụm `\` — lẻ ⇒ nháy escape (nội dung),
                                // chẵn ⇒ nháy đóng chuỗi lồng.
                                let mut nbs = 0usize;
                                let mut k = j;
                                while trong[k..].starts_with('\\') {
                                    nbs += 1;
                                    k += 1;
                                }
                                let sau = trong[k..].chars().next();
                                j = k;
                                if let Some(c) = sau {
                                    j += c.len_utf8();
                                }
                                let dong = if escaped_form {
                                    (nbs / 2).is_multiple_of(2)
                                } else {
                                    nbs.is_multiple_of(2)
                                };
                                if sau == Some(q) && dong {
                                    quote = None;
                                }
                                continue;
                            }
                            if d == q {
                                quote = None;
                            }
                            j += d.len_utf8();
                            continue;
                        }
                        match d {
                            // **ST-795**: `\"`/`\'` mở chuỗi lồng; `\x` khác bỏ qua.
                            '\\' => {
                                let next = trong[j + d.len_utf8()..].chars().next();
                                j += d.len_utf8();
                                if let Some(n) = next {
                                    j += n.len_utf8();
                                }
                                if matches!(next, Some('"') | Some('\'')) {
                                    quote = Some((next.unwrap(), true));
                                }
                                continue;
                            }
                            '"' | '\'' => quote = Some((d, false)),
                            '{' => depth += 1,
                            '}' => {
                                depth -= 1;
                                if depth == 0 {
                                    end = Some(j);
                                    break;
                                }
                            }
                            _ => {}
                        }
                        j += d.len_utf8();
                    }
                    let Some(end) = end else {
                        let a = self.vi_tuyet_doi_trong_token(span.start, ngoac + i);
                        let b = self.vi_tuyet_doi_trong_token(span.start, ngoac + trong.len());
                        self.diag_mau(
                            &vis_diag::SYNTAX_CODES[0],
                            "t0097",
                            Span::new_file(self.file, a, b),
                            &[],
                        );
                        hong = true;
                        break;
                    };
                    if !chu.is_empty() {
                        parts.push(InterpPart::Str(std::mem::take(&mut chu)));
                    }
                    let off = self.goc_cha_cua_token(span.start, ngoac + start);
                    // **R6c (VD-178)**: tách `:spec` ở độ sâu ngoặc 0 (`.N` = N chữ số thập phân).
                    // **ST-784**: `"…{f(\"abc\")}…"` — giải mã escape của chuỗi ngoài trước khi
                    // parse mảnh; nếu không, `\"` thành backslash lạ trong mã nguồn mảnh.
                    let (manh, ban_do) = giai_escape_ngoai(&trong[start..end]);
                    // **ST-786**: `:` của `if`/`match` **không** phải `:spec`. Thử parse **cả**
                    // mảnh trước; parse sạch ⇒ không tách spec. Chỉ tách khi cả mảnh không parse
                    // được (khi đó `:N` mới là spec).
                    let ca_manh = vis_syntax::parse(&manh, vis_syntax::Mode::Script);
                    let (src, spec) = if ca_manh.diagnostics.is_empty()
                        && ca_manh.cst.root.children().count() == 1
                    {
                        (manh.as_str(), None)
                    } else {
                        tach_spec(&manh)
                    };
                    match self.ha_manh(src, off, &ban_do) {
                        Some(e) => match spec {
                            Some(sp) => parts.push(InterpPart::ExprSpec {
                                expr: Box::new(e),
                                spec: sp,
                            }),
                            None => parts.push(InterpPart::Expr(Box::new(e))),
                        },
                        None => {
                            hong = true;
                            break;
                        }
                    }
                    i = end + 1;
                }
                '\\' if !no_escape => match giai_escape(sau) {
                    Ok((c2, dung)) => {
                        chu.push(c2);
                        i += n + dung;
                    }
                    Err(_) => {
                        let file = self.file;
                        let a = self.vi_tuyet_doi_trong_token(span.start, ngoac + i);
                        let b = self.vi_tuyet_doi_trong_token(span.start, ngoac + i + n);
                        self.diag_mau(
                            &vis_diag::CODES[1],
                            "t0098",
                            Span::new_file(file, a, b),
                            &[],
                        );
                        hong = true;
                        i += n + 1;
                    }
                },
                _ => {
                    chu.push(c);
                    i += n;
                }
            }
        }
        if !chu.is_empty() {
            parts.push(InterpPart::Str(chu));
        }
        if hong && parts.is_empty() {
            return HExpr::Error { span };
        }
        HExpr::Interp { parts, span }
    }

    /// **ST-945** — toạ độ trong hệ cha của vị trí `rel` tính từ đầu token chuỗi có
    /// `span.start` đã dịch `start_da_dich`. Ngăn xếp rỗng (token tệp gốc): hệ cha là tệp.
    fn goc_cha_cua_token(&self, start_da_dich: usize, rel: usize) -> usize {
        match self.dich_stack.last() {
            None => start_da_dich + rel,
            Some(f) => match f.tok_map.binary_search_by_key(&start_da_dich, |e| e.0) {
                Ok(i) => f.tok_map[i].1 + rel,
                Err(_) => {
                    debug_assert!(false, "token chuỗi ngoài tok_map: start={start_da_dich}");
                    start_da_dich + rel
                }
            },
        }
    }

    /// **ST-945** — hợp toạ độ trong hệ cha hiện hành xuống toạ độ tệp gốc F qua mọi
    /// khung dịch đang hoạt động (khung trên cùng trước).
    fn dich_tuyet_doi(&self, mut c: usize) -> usize {
        for f in self.dich_stack.iter().rev() {
            let idx = f.dem_dau + c;
            debug_assert!(idx < f.ban_do.len(), "chỉ số bản đồ vượt biên");
            let r = f
                .ban_do
                .get(idx)
                .copied()
                .unwrap_or_else(|| f.ban_do.last().copied().unwrap_or(0));
            c = f.goc + r as usize;
        }
        c
    }

    /// **ST-945** — toạ độ tuyệt đối trong tệp của vị trí `rel` bên trong token chuỗi.
    fn vi_tuyet_doi_trong_token(&self, token_start: usize, rel: usize) -> usize {
        let goc = self.goc_cha_cua_token(token_start, rel);
        self.dich_tuyet_doi(goc)
    }

    /// Hạ **một** mảnh `{…}` tại offset `off` trong hệ cha; span của CST được dịch bằng
    /// bản đồ `ban_do` (C → R) thay vì đệm khoảng trắng O(off) (**ST-945**).
    pub(super) fn ha_manh(&mut self, manh: &str, off: usize, ban_do: &[u32]) -> Option<HExpr> {
        // **ST-783**: `"{ a }"` — khoảng trắng **đầu** mảnh từng nằm ở cột 1 dòng 2 nên lexer
        // phát `INDENT` giả ⇒ `VS0201 … thật ' ' (INDENT)`. Cắt khoảng trắng đầu và dời chỉ
        // số bản đồ tương ứng: span của mọi token/node vẫn trỏ về offset tuyệt đối trong tệp.
        let dem_dau = manh.len() - manh.trim_start().len();
        let manh = &manh[dem_dau..];
        let dich = |p: usize| -> usize {
            let idx = dem_dau + p;
            debug_assert!(idx < ban_do.len(), "chỉ số bản đồ vượt biên");
            let r = ban_do
                .get(idx)
                .copied()
                .unwrap_or_else(|| ban_do.last().copied().unwrap_or(0));
            self.dich_tuyet_doi(off + r as usize)
        };
        let sp_manh = Span::new_file(self.file, dich(0), dich(manh.len()));
        let mut parsed = parse(manh, Mode::Script);
        if !parsed.diagnostics.is_empty() {
            for d in &parsed.diagnostics {
                // **ST-592 (VD-660, nợ UX)**: JSON inline kiểu `"{\"a\":1}"` làm mảnh nội suy
                // chứa `\"` ⇒ VS0101 khó hiểu. Thêm gợi ý tại chỗ, **không** đụng catalog 57 mã.
                if d.code.short == "VS0101" && manh.contains("\\\"") {
                    let inner = d.message.clone();
                    self.diag_mau(d.code, "t0344", sp_manh, &[inner]);
                } else if let Some(id) = d.msg_id {
                    self.diag_msg_msgid(d.code, d.message.clone(), sp_manh, id, d.args.clone());
                } else {
                    let code_msg = d.code.message_vi.to_string();
                    if d.message == code_msg {
                        self.diag_canon(d.code, sp_manh);
                    } else {
                        self.diag_mau(d.code, "t0344", sp_manh, &[String::new()]);
                    }
                }
            }
            return None;
        }
        // **ST-945**: dịch mọi `Token.span`/`Node.span` từ toạ độ C của mảnh về toạ độ R
        // tuyệt đối của tệp. `Token.line/.col` cố ý giữ tương đối-theo-mảnh: không consumer
        // nào trong `lower/` đọc chúng (chẩn đoán đi qua `pos()` tính lại từ `self.text`).
        fn dich_cay(node: &mut Node, file: u16, f: &impl Fn(usize) -> usize) {
            node.span = Span::new_file(file, f(node.span.start), f(node.span.end));
            for e in &mut node.elems {
                if let vis_syntax::Elem::Node(c) = e {
                    dich_cay(c, file, f);
                }
            }
        }
        let file = self.file;
        let mut tok_map: Vec<(usize, usize)> = Vec::new();
        for t in &mut parsed.cst.tokens {
            let local = t.span.start;
            let abs_start = dich(local);
            let abs_end = dich(t.span.end);
            if !t.text.is_empty() {
                tok_map.push((abs_start, local));
            }
            t.span = Span::new_file(file, abs_start, abs_end);
        }
        tok_map.sort_unstable_by_key(|e| e.0);
        tok_map.dedup_by_key(|e| e.0);
        dich_cay(&mut parsed.cst.root, file, &dich);
        let cst: &'static Cst = Box::leak(Box::new(parsed.cst));
        let cu_cst = self.cst;
        self.cst = cst;
        self.dich_stack.push(DichManh {
            dem_dau,
            ban_do: ban_do.to_vec(),
            goc: off,
            tok_map,
        });
        let mut ket_qua = None;
        let con: Vec<Node> = self.cst.root.children().cloned().collect();
        // Mảnh phải là **đúng một** câu lệnh biểu thức.
        match con.as_slice() {
            // **ST-786**: `("{if true: 1 else: 2}")` — parser cho `IfStmt`; hạ theo **biểu thức**.
            [child] if child.kind == NodeKind::IfStmt => {
                ket_qua = Some(self.lower_if_expr(child, None))
            }
            [child] => match self.lower_stmt(child) {
                Some(vis_hir::hir::HStmt::Expr(expr)) => ket_qua = Some(expr),
                _ => self.diag_mau(&vis_diag::SYNTAX_CODES[0], "t0099", sp_manh, &[]),
            },
            _ => self.diag_mau(&vis_diag::SYNTAX_CODES[0], "t0099", sp_manh, &[]),
        }
        self.dich_stack.pop();
        self.cst = cu_cst;
        ket_qua
    }
}
