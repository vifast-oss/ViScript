// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296c** — phần đầu `impl Lowerer`: khởi tạo, chạy, khung tên, khai báo builtin/kiểu.

use super::*;

impl<'a> Lowerer<'a> {
    pub(crate) fn new(
        cst: &'a Cst,
        lex: &'a LexOutput,
        opts: LowerOptions,
        symbols: &'a mut Symbols,
        tbl: &'a mut TypeTable,
    ) -> Self {
        // ST-25: kiểu **công khai** của các module đã `use` được nhập vào bảng tên của tệp này.
        let mut rec_names: Vec<(String, RecId)> = Vec::new();
        let mut enum_names: Vec<(String, EnumId)> = Vec::new();
        let mut aliases: Vec<(String, Type)> = Vec::new();
        let mut newtypes: Vec<(String, Type)> = Vec::new();
        for (n, t) in &opts.imported_types {
            match t {
                Type::Record(id) => rec_names.push((n.clone(), *id)),
                Type::Enum(id) => enum_names.push((n.clone(), *id)),
                other => aliases.push((n.clone(), other.clone())),
            }
        }
        // **ST-868 (VD-894)**: nạp kiểu từ `from <mod> use <item>` vào bảng tên cục bộ.
        let mut trait_ngoai = opts.trait_ngoai.clone();
        let mut kieu_ngoai: Vec<String> =
            opts.imported_types.iter().map(|(n, _)| n.clone()).collect();
        for fi in &opts.from_imports {
            let Some(ex) = opts
                .exports
                .iter()
                .find(|e| matches!(&fi.target, ImportTarget::Mod(m) if *m == e.mod_id))
            else {
                continue;
            };
            if let Some((_, t, _)) = ex.types.iter().find(|(n, _, _)| n == &fi.item) {
                match t {
                    Type::Record(id) => rec_names.push((fi.local.clone(), *id)),
                    Type::Enum(id) => enum_names.push((fi.local.clone(), *id)),
                    other => aliases.push((fi.local.clone(), other.clone())),
                }
                // **ST-872**: giữ ctor/pattern newtype `from ... use Email`.
                if ex.newtypes.iter().any(|n| n == &fi.item) {
                    newtypes.push((fi.local.clone(), t.clone()));
                }
                if !kieu_ngoai.contains(&fi.local) {
                    kieu_ngoai.push(fi.local.clone());
                }
            }
            if let Some(tr) = ex.traits.iter().find(|t| t.name == fi.item) {
                let mut tr2 = tr.clone();
                tr2.name = fi.local.clone();
                tr2.cung_goi = !fi.from_pkg && ex.owner == opts.owner;
                trait_ngoai.push(tr2);
            }
        }
        // Namespace local `use ./a` — trait/kiểu nhìn thấy dưới tên `a.Trait` / `a.Type`;
        // **ST-880d (ADR-033)**: đệ quy qua sub-namespace `pub use`/`pub(pkg) use`, lọc theo
        // cùng gói (`owner`) cho `Visibility::Package`.
        for ns in &opts.ns_imports {
            let mut stack = Vec::new();
            thu_thap_ns(
                &opts,
                &ns.target,
                &ns.alias,
                ns.from_pkg,
                0,
                &mut stack,
                &mut trait_ngoai,
                &mut kieu_ngoai,
                &mut newtypes,
            );
        }
        // **ST-868 (VD-894)**: trait nhập qua namespace / `from ... use` (có thể đổi bí danh)
        // phải có hàng chữ ký trong `TypeTable.trait_methods` dưới đúng tên cục bộ để
        // `dyn m.Trait` / ràng buộc generic / tyck gọi phương thức thấy được.
        for tr in &trait_ngoai {
            for (mn, _arity, ret, params, co_than, is_async) in &tr.methods {
                let da_co = tbl
                    .trait_methods
                    .iter()
                    .any(|(t, m, _)| t == &tr.name && m == mn);
                if !da_co {
                    tbl.trait_methods.push((
                        tr.name.clone(),
                        mn.clone(),
                        vis_hir::TraitMethodSig {
                            // `TraitSig.methods` giữ cả `self` ở đầu (mirror `pub_traits`);
                            // `TraitMethodSig.params` chỉ chứa tham số sau `self` như bảng gốc.
                            params: params
                                .get(1..)
                                .map(|p| p.to_vec())
                                .unwrap_or_else(|| params.clone()),
                            origin: tr.name.clone(),
                            ret: ret.clone(),
                            co_than: *co_than,
                            is_async: *is_async,
                        },
                    ));
                }
            }
        }
        Self {
            file: opts.file,
            generic_scope: Vec::new(),
            impls: Vec::new(),
            traits: Vec::new(),
            traits_ngoai: trait_ngoai,
            impl_pairs: Vec::new(),
            kieu_ngoai,
            derived: Vec::new(),
            derive_gen: Vec::new(),
            derive_inst_done: Vec::new(),
            rec_tmpl: Vec::new(),
            enum_tmpl: Vec::new(),
            inst_cache: Vec::new(),
            sym_generic: false,
            cmd_sigs: vis_hir::cmdsig::BuiltinSigs::mac_dinh().sigs().to_vec(),
            tam_n: 0,
            file_long: None,
            prelude_recs: Vec::new(),
            last_stage_ty: Type::Error,
            type_env: std::collections::HashMap::new(),
            cur_impl: None,
            cur_impl_ty: None,
            impl_method_syms: std::collections::HashMap::new(),
            cur_impl_generics: Vec::new(),
            self_ty: std::collections::HashMap::new(),
            cur_trait: None,
            trait_defaults: std::collections::HashMap::new(),
            cho_wrapper: Vec::new(),
            cst,
            text: &lex.text,
            opts,
            diags: Vec::new(),
            error: None,
            symbols,
            tbl,
            scope: Vec::new(),
            items: Vec::new(),
            stmts: Vec::new(),
            rec_names,
            enum_names,
            variant_index: Vec::new(),
            aliases,
            newtypes,
            item_syms: std::collections::HashMap::new(),
            suppress_dup: false,
            suppress_name_diag: false,
            expect: None,
            cur_ret: None,
            fn_params: std::collections::HashMap::new(),
            fn_ret: std::collections::HashMap::new(),
            do_sau_noi_suy: 0,
            dich_stack: Vec::new(),
        }
    }

    /// **ST-868 (VD-894)** — bảo đảm khung tệp riêng cho module đang hạ (cô lập `mod_id`).
    /// Khung `0` là khung dựng sẵn + module gốc; module khác nhận khung File riêng.
    pub(crate) fn ensure_mod_frame(&mut self) -> u32 {
        if self.symbols.frames.is_empty() {
            self.symbols.frames.push(HFrame {
                parent: None,
                span: self.cst.root.span,
                kind: FrameKind::File,
            });
        }
        let m = self.opts.mod_id as usize;
        while self.symbols.mod_frames.len() <= m {
            self.symbols.mod_frames.push(u32::MAX);
        }
        if m == 0 {
            if self.symbols.mod_frames[0] == u32::MAX {
                self.symbols.mod_frames[0] = 0;
            }
            return 0;
        }
        if self.symbols.mod_frames[m] == u32::MAX {
            let id = self.symbols.frames.len() as u32;
            self.symbols.frames.push(HFrame {
                parent: Some(0),
                span: self.cst.root.span,
                kind: FrameKind::File,
            });
            self.symbols.mod_frames[m] = id;
        }
        self.symbols.mod_frames[m]
    }

    pub(crate) fn run(&mut self) {
        // **ST-868 (VD-894)**: mỗi module có khung File riêng (khung 0 giữ dựng sẵn + module gốc).
        let file_frame = self.ensure_mod_frame();
        self.scope.push(0);
        if file_frame != 0 {
            self.scope.push(file_frame);
        }
        if self.command_mode() {
            // ST-18 (VD-22 pha 2): `.vish`/`cmd { … }` hạ xuống **cùng HIR** — `cmd_lower`.
            // **ST-873 (VD-896)**: bản ghi dựng sẵn (`Error`/`RowSet`/`Span`/`ProcOut`) phải nằm
            // **trước** prelude `.vish` (`FileEntry`/`FileEntryLong`/`ProcEntry`) để `RecId`
            // 0..=3 ổn định khớp `Ty::sang_type()` (trước đây prelude chiếm 0..=2 rồi builtins
            // thành 3..=5, làm `ProcOut`/`Error` lệch kiểu trên `.vish`).
            self.declare_builtins();
            self.declare_kieu_dung_san();
            // ST-40a: prelude bản ghi **chỉ** cho chế độ lệnh, đăng ký **trước** khi hạ item để
            // `type FileEntry` của người dùng trùng tên bị `VS0302`.
            let prelude = self.dang_ky_prelude();
            // **ST-85b (VD-109)**: dòng cấp tệp thụt lề **không** thuộc khối nào ⇒ `VS0201` rõ
            // (trước đây bị `khai::tach` nuốt im lặng). `.vis` (script) không đi nhánh này.
            for (line, col) in khai::dong_thut_sai(self.text) {
                let sp = Lowerer::span_dong_cot(self.text, line, col, self.file);
                self.diag(
                    &vis_diag::SYNTAX_CODES[0],
                    "câu lệnh cấp tệp không được thụt lề (`.vish` không có block cấp tệp)",
                    sp,
                );
            }
            // ST-44: **vùng khai báo** ở đầu tệp (type/enum/cmd/let…) hạ trước, vào **cùng**
            // bảng ký hiệu/kiểu; stage chạy sau với mốc tách để **bỏ** các dòng đã hạ.
            let (moc, co_khai) = khai::tach(self.text);
            // ST-48: thân `cmd` **lệnh** thay bằng `()` trong bản sao tiền tố (giữ nguyên byte).
            // **ST-134**: phân loại thân cần biết **tên lệnh** (bảng chuẩn + `cmd` khai trong tệp)
            // để một dòng `ls /tmp/x` là **lệnh**, không bị đọc thành phép chia `tmp` (lỗi ca iv).
            let mut ten_lenh = vis_hir::cmdsig::ten_mac_dinh();
            ten_lenh.extend(khai::ten_cmd_khai(self.text));
            let ds_than = khai::than_cmd(self.text, &ten_lenh);
            let tien_to = khai::filler(self.text, &ds_than);
            if co_khai && moc > 0 {
                self.ha_tien_to_khai(moc, &prelude, &tien_to);
                self.ha_than_cmd(&ds_than);
            } else if let Some((line, col)) = khai::khai_sau_stage(self.text, 0) {
                // Tệp **không** mở đầu bằng khai báo nhưng có khai báo ở cột 1 ⇒ lỗi rõ.
                let sp = Lowerer::span_dong_cot(self.text, line, col, self.file);
                self.diag(
                    &vis_diag::SYNTAX_CODES[0],
                    "khai báo phải đứng **trước** stage đầu tiên (`.vish`: item ở đầu tệp, rồi mới\
                     tới pipeline)",
                    sp,
                );
            }
            self.run_shell_tu(moc);
            return;
        }
        self.declare_builtins();
        self.declare_kieu_dung_san();
        // Lượt 1 — "khai báo trước" (§14.3): tên item + id kiểu, để thân hàm gọi được hàm khai
        // sau nó và `type` tham chiếu được kiểu khai sau.
        for child in self.cst.root.children() {
            if is_item(child.kind) {
                self.predeclare_item(child);
            }
        }
        self.check_from_conflicts();
        // ST-29: **lượt 1b** — thu thập `trait`/`impl` + sym phương thức (sau khi mọi `type`/`enum`
        // đã khai ⇒ `impl Show for Hop` phân giải được kể cả khi `type Hop` viết sau).
        for child in self.cst.root.children() {
            match child.kind {
                NodeKind::TraitDecl => self.collect_trait(child),
                NodeKind::ImplDecl => self.collect_impl(child),
                _ => {}
            }
        }
        // **ST-57 (VD-93/VD-98 (3))**: lượt **1c** — `derives Show/Eq` sinh `impl` **thật** **trước**
        // mọi lượt hạ thân (câu `p.show()` trước khai báo vẫn phân giải).
        // **ST-60c (B3)**: lượt 1c chạy **trước** khi kiểm siêu trait ⇒ `impl` **sinh từ `derives`**
        // đã nằm trong `impl_pairs` (trước: `impl TraitCon for T` bị `VS0403` oan).
        self.sinh_derives();
        // **ST-57 (VD-98 (2))**: siêu trait kiểm **một tầng**, **sau** 1b+1c ⇒ thứ tự `impl` tự do.
        self.kiem_sieu_trait();
        // **Dynlit lát trait mặc định**: đăng ký sym wrapper cho method có thân
        // mà impl chưa ghi đè (thân lắp ở cuối lượt hạ từ kho `trait_defaults`).
        self.dang_ky_wrapper_mac_dinh();
        // **VD-265**: pre-pass template generic + chữ ký **mọi** hàm/phương thức — call-site
        // trước khai báo vẫn biết `Box[int?]`/kiểu trả về (không phát chẩn đoán).
        self.chuan_bi_chu_ky();
        // Lượt 2 — thân item + câu lệnh cấp tệp, **theo đúng thứ tự nguồn**.
        for child in self.cst.root.children() {
            if is_item(child.kind) {
                for it in self.build_item(child) {
                    self.items.push(it);
                }
            } else if let Some(s) = self.lower_stmt(child) {
                self.stmts.push(s);
            }
        }
        // **ST-516 S5 (#231)**: thân mặc định đã hạ xong (kho `trait_defaults` chỉ có
        // từ lượt 2) ⇒ quét `self.<m>` gọi trait khác mà kiểu chưa cài (xem `sieu.rs`).
        self.kiem_than_mac_dinh_goi_trait_khac();
        self.sinh_wrapper_mac_dinh();
        // **ST-57**: `impl` sinh từ `derives` nối **cuối** (sym/bảng `impls` đã có từ lượt 1c).
        self.items.append(&mut self.derived);
    }

    pub(crate) fn finish(mut self) -> HirOutput {
        // **ST-514 flatten #228**: sao hàng tổ tiên vào `trait_methods` trước khi clone.
        self.flatten_sieu_trait();
        let symbols = self.symbols.clone();
        let types = self.tbl.clone();
        HirOutput {
            hir: Hir {
                items: self.items,
                stmts: self.stmts,
                span: self.cst.root.span,
            },
            diagnostics: self.diags,
            symbols,
            types,
            error: self.error,
        }
    }

    // ----- tiện ích đọc CST -----

    pub(crate) fn tok(&self, i: u32) -> Option<&'a Token> {
        self.cst.tokens.get(i as usize)
    }

    pub(crate) fn text_of(&self, span: Span) -> &'a str {
        self.text.get(span.start..span.end).unwrap_or("")
    }

    /// Tên khai báo = token `Ident` đầu tiên của node (bỏ qua `pub`/`async`/từ khoá).
    pub(crate) fn decl_name(&self, node: &Node) -> Option<String> {
        // **ST-880d (ADR-033)**: bỏ modifier `pub(pkg)` trước khi lấy định danh tên — `pkg`
        // bên trong ngoặc là định danh theo ngữ cảnh, không phải tên khai báo.
        let toks: Vec<&vis_syntax::Token> = node.tokens(&self.cst.tokens).collect();
        let mut i = 0;
        while i < toks.len() {
            let t = toks[i];
            if t.kind == Kind::Kw
                && t.text == "pub"
                && toks.get(i + 1).is_some_and(|x| x.is_punct("("))
            {
                i += 2;
                while i < toks.len() && !toks[i].is_punct(")") {
                    i += 1;
                }
                i += 1;
                continue;
            }
            if t.kind == Kind::Ident {
                return Some(t.text.clone());
            }
            i += 1;
        }
        None
    }

    /// Token `Ident` đầu tiên + vị trí (dùng cho `var`/`scope`/pattern).
    pub(crate) fn first_ident(&self, node: &Node) -> Option<(String, Span)> {
        node.tokens(&self.cst.tokens)
            .find(|t| t.kind == Kind::Ident)
            .map(|t| (t.text.clone(), t.span))
    }

    pub(crate) fn has_token(&self, node: &Node, kw: &str) -> bool {
        node.tokens(&self.cst.tokens)
            .any(|t| t.kind == Kind::Kw && t.text == kw)
    }

    /// Vị trí `dòng:cột` (1-based; cột theo scalar, tab = 4 — SPEC-lex §4.7).
    pub(crate) fn pos(&self, span: Span) -> (u32, u32) {
        let end = span.start.min(self.text.len());
        let head = self.text.get(..end).unwrap_or("");
        let mut line = 1u32;
        let mut col = 1u32;
        for ch in head.chars() {
            match ch {
                '\n' => {
                    line += 1;
                    col = 1;
                }
                '\t' => col += 4,
                _ => col += 1,
            }
        }
        (line, col)
    }

    pub(crate) fn diag(
        &mut self,
        code: &'static vis_diag::Code,
        msg: impl Into<String>,
        span: Span,
    ) {
        let (line, col) = self.pos(span);
        self.diags.push(Diagnostic {
            code,
            message: msg.into(),
            span,
            line,
            col,
            suggestion: None,
            msg_id: None,
            args: Vec::new(),
        });
    }

    /// **ST-825** — chẩn đoán tầng hạ có `MsgId`/`args` cho renderer đa ngữ.
    pub(crate) fn diag_msg(
        &mut self,
        code: &'static vis_diag::Code,
        msg: impl Into<String>,
        span: Span,
        id: vis_diag::MsgId,
        args: Vec<String>,
    ) {
        let (line, col) = self.pos(span);
        self.diags.push(Diagnostic {
            code,
            message: msg.into(),
            span,
            line,
            col,
            suggestion: None,
            msg_id: Some(id),
            args,
        });
    }

    pub(crate) fn command_mode(&self) -> bool {
        self.cst.cmd_sexp.is_some()
            || self
                .cst
                .root
                .children()
                .any(|n| n.kind == NodeKind::CmdShell || n.kind == NodeKind::CmdItems)
    }

    // ----- khung và ký hiệu -----

    pub(crate) fn push_frame(&mut self, kind: FrameKind, span: Span) {
        let parent = self.scope.last().copied();
        let id = self.symbols.frames.len() as u32;
        self.symbols.frames.push(HFrame { parent, span, kind });
        self.scope.push(id);
    }

    pub(crate) fn pop_frame(&mut self) {
        if self.scope.len() > 1 {
            self.scope.pop();
        }
    }

    pub(crate) fn current_frame(&self) -> u32 {
        self.scope.last().copied().unwrap_or(0)
    }

    pub(crate) fn declare_builtins(&mut self) {
        if self.symbols.syms.iter().any(|s| s.kind == SymKind::Builtin) {
            return;
        }
        for name in BUILTIN_VALUE_NAMES {
            self.symbols.push_sym(HSym {
                name: name.to_string(),
                kind: SymKind::Builtin,
                frame: 0,
                span: Span::new(0, 0),
                ty: None,
            });
            // Dựng sẵn **luôn** thấy, không phụ thuộc module.
            self.symbols.mod_of.push(u16::MAX);
            self.symbols.pub_of.push(Visibility::Public);
        }
    }

    /// Khai một tên trong khung hiện tại; khai lại **cùng khung** ⇒ `VS0302` (VD-44 #2).
    ///
    /// **R16 (VD-178)**: `let` **được che tên** trong cùng phạm vi (`PatBind` không báo trùng);
    /// `var` **không** khai lại (`SymKind::Var` vẫn báo).
    pub(crate) fn declare(
        &mut self,
        name: &str,
        kind: SymKind,
        span: Span,
        ty: Option<Type>,
    ) -> u32 {
        let frame = self.current_frame();
        // **VD-204 (Q9 (4))**: tên của enum std (`Option`/`Result`) và biến thể dựng sẵn của
        // chúng (`Some`/`None`/`Ok`/`Err`) là **tên dự trữ ở phạm vi toàn cục** — khai lại hay
        // che tên ở đó ⇒ **VS0302** (mã `NAME_CODES[1]`, thông điệp nêu rõ lý do). Chỉ áp ở
        // khung tệp (`FrameKind::File`); trong hàm vẫn tự do. Khai báo dựng sẵn của chính trình
        // biên dịch (`SymKind::Builtin`, nạp **trước** mọi mục người dùng) được miễn.
        if kind != SymKind::Builtin
            && matches!(
                name,
                "Option"
                    | "Result"
                    | "Some"
                    | "None"
                    | "Ok"
                    | "Err"
                    | "Json"
                    | "Error"
                    | "AnyError"
                    | "Show"
                    // **VD-241 (Gate 1)**: enum/record dựng sẵn của module `std.sqlite`.
                    | "SqlValue"
                    | "RowSet"
                    | "Span"
                    | "ProcOut"
            )
            && self
                .symbols
                .frames
                .get(frame as usize)
                .is_some_and(|f| f.kind == FrameKind::File)
        {
            self.diag(
                &NAME_CODES[1],
                format!(
                    "`{name}` là tên dự trữ của chuẩn dựng sẵn (`Option`/`Result`/`Json`/`Error`/`Span`) — không được khai lại ở phạm vi toàn cục"
                ),
                span,
            );
        }
        // **VD-223 / ST-868 (VD-894)** — tên biến/tham số trùng namespace đã `use` ⇒ cảnh báo `VS0211`.
        let la_ns_import = self.opts.ns_imports.iter().any(|n| n.alias == name)
            || (self.opts.ns_imports.is_empty() && self.opts.std_mods.iter().any(|m| m == name));
        if matches!(kind, SymKind::Var | SymKind::Param | SymKind::PatBind) && la_ns_import {
            self.diag(
                &vis_diag::SYNTAX_CODES[7], // VD-585: VS0211 sau huỷ VS0205
                format!(
                    "tên `{name}` là namespace module đã import — `{name}.xxx(...)` được hiểu là thành viên của giá trị, không phải module"
                ),
                span,
            );
        }
        if kind != SymKind::PatBind && !self.suppress_dup {
            if let Some(prev) = self.symbols.in_frame(frame, name) {
                // ST-412c: cho phép nhiều impl khác type cùng tên method.
                let allow_impl_dup =
                    kind == SymKind::Item && prev.kind == SymKind::Item && self.cur_impl.is_some();
                if !allow_impl_dup {
                    let (pl, pc) = self.pos(prev.span);
                    let msg =
                        format!("khai báo trùng `{name}` trong cùng phạm vi (đã khai ở {pl}:{pc})");
                    self.diag(&NAME_CODES[1], msg, span);
                }
            }
        }
        let id = self.symbols.push_sym(HSym {
            name: name.to_string(),
            kind,
            frame,
            span,
            ty,
        });
        self.symbols.mod_of.push(self.opts.mod_id);
        self.symbols.pub_of.push(Visibility::Private);
        id
    }

    /// Khai tên cho **vế sau** của or-pattern: đã có trong khung ⇒ dùng lại chỉ số, **không**
    /// báo `VS0302` (các vế or-pattern dùng chung một binding — §4.3).
    pub(crate) fn declare_or_reuse(&mut self, name: &str, span: Span) -> u32 {
        let frame = self.current_frame();
        // **ST-316b (`#199`)**: tra chỉ mục `(khung, tên)` thay vì quét ngược cả `syms`.
        if let Some(i) = self.symbols.last_id_in_frame(frame, name) {
            return i;
        }
        self.declare(name, SymKind::PatBind, span, None)
    }

    /// Giải tên **giá trị** từ khung trong ra ngoài. `None` = chưa phân giải (tên tự do).
    ///
    /// ST-25: tên thuộc **module khác** chỉ thấy khi tệp hiện tại `use` module đó **và** mục có `pub`
    /// (mô hình "chỉ `pub`", §7.10). Tên dựng sẵn (`mod_of == u16::MAX`) luôn thấy.
    ///
    /// **ST-316b (`#199`)**: tra chỉ mục `(khung, tên)` — `O(1)` thay cho quét ngược toàn bộ
    /// `syms` ở mỗi lần dùng tên. Chỉ mục giữ bản **cuối**; nếu bản cuối không nằm trong tầm
    /// nhìn (module khác, không `pub`) mới quét lại đúng khung đó để tìm bản gần nhất thấy được
    /// — kết quả y hệt đường cũ.
    pub(crate) fn resolve(&self, name: &str) -> Option<u32> {
        for frame in self.scope.iter().rev() {
            let Some(i) = self.symbols.last_id_in_frame(*frame, name) else {
                continue;
            };
            if self.duoc_thay(i as usize) {
                return Some(i);
            }
            for (k, s) in self.symbols.syms.iter().enumerate().rev() {
                if s.frame == *frame && s.name == name && self.duoc_thay(k) {
                    return Some(k as u32);
                }
            }
        }
        None
    }

    /// Ký hiệu thứ `i` có nằm trong tầm nhìn của tệp đang hạ không.
    pub(crate) fn duoc_thay(&self, i: usize) -> bool {
        let m = match self.symbols.mod_of.get(i) {
            Some(m) => *m,
            // Bảng cũ/không đồng bộ: coi như cùng module (an toàn cho API một tệp).
            None => return true,
        };
        if m == u16::MAX || m == self.opts.mod_id {
            return true;
        }
        self.opts.imports.contains(&m) && self.symbols.visibility_of(i).is_pub()
    }

    /// **ST-868 (VD-894)**: `SqlValue`/`RowSet` chỉ thấy bằng tên trần khi đã `from std/sqlite
    /// use <item>` — `use std/sqlite` chỉ ràng namespace `sqlite`, không đổ tên kiểu ra tệp.
    pub(crate) fn sqlite_item_duoc_nhap(&self, item: &str) -> bool {
        self.opts
            .from_imports
            .iter()
            .any(|f| matches!(&f.target, ImportTarget::Std(m) if m == "sqlite") && f.item == item)
    }

    /// **VD-258** — `true` nếu tên là kiểu dựng sẵn đã có trong bảng tên của lượt hạ này
    /// (`Json`, `SqlValue`, `Error`, `RowSet`). Dùng để **không** báo `VS0301` khi tên xuất hiện
    /// làm **tiền tố ctor** (`Json.Arr(…)`, `SqlValue.Integer(…)`) dưới `NamePolicy::Strict` —
    /// `maybe_enum_lit` sẽ phân giải tiếp. Tên **trần** vẫn đi đường cũ.
    pub(crate) fn la_ten_kieu_dung_san(&self, name: &str) -> bool {
        if !matches!(
            name,
            "Json" | "SqlValue" | "Error" | "RowSet" | "Span" | "ProcOut"
        ) {
            return false;
        }
        self.enum_names.iter().any(|(n, _)| n == name)
            || self.rec_names.iter().any(|(n, _)| n == name)
    }

    /// Id enum dựng sẵn `SqlValue` (nếu bảng đã dựng).
    pub(crate) fn sqlvalue_id(&self) -> Option<EnumId> {
        self.enum_names
            .iter()
            .find(|(n, _)| n == "SqlValue")
            .map(|(_, id)| *id)
    }

    /// Tên module sở hữu ký hiệu đầu tiên mang `name` (dùng cho thông điệp `VS0301`).
    pub(crate) fn module_cua_ten(&self, name: &str) -> Option<&str> {
        let i = self.symbols.last_id_by_name(name)?;
        let m = *self.symbols.mod_of.get(i as usize)?;
        if m == u16::MAX {
            return None;
        }
        self.symbols.mods.get(m as usize).map(|x| x.name.as_str())
    }

    /// Hạ **một lần dùng tên giá trị**: phân giải + `VS0301` theo chính sách.
    ///
    /// **ST-823**: `expect` là `Enum` và tên khớp đúng một **unit variant** chưa bind ⇒
    /// `HExpr::EnumLit` (`let m: Mau = Do`, `f(Do)`); `resolve` vẫn **thắng** trước.
    pub(crate) fn lower_var_use(&mut self, name: &str, span: Span, expect: Option<&Type>) -> HExpr {
        match self.resolve(name) {
            Some(sym) => HExpr::Var {
                name: name.to_string(),
                sym: Some(sym),
                span,
            },
            None => {
                // **ST-868 (VD-894)**: tên nhập chọn lọc `from ... use`.
                if let Some(fi) = self.nhap_from(name).cloned() {
                    if let Some(e) = self.expr_nhap_from(name, span) {
                        return e;
                    }
                    // **ST-880d (ADR-033)**: mục `pub(pkg)` nhập bằng `from` nhưng dùng
                    // xuyên gói ⇒ `VS0301` nêu rõ lý do.
                    if let ImportTarget::Mod(m) = fi.target {
                        if let Some((_sym, vis)) = self.xuat_item_mod(m, &fi.item) {
                            if vis == Visibility::Package
                                && !self.vis_duoc_thay_mod(m, vis, fi.from_pkg)
                            {
                                self.bao_pub_pkg(&fi.local, span);
                            }
                        }
                    }
                    // Loader đã báo `VS0301` đúng mục `from` nếu thiếu/không visible.
                    return HExpr::Var {
                        name: name.to_string(),
                        sym: None,
                        span,
                    };
                }
                // Gọi/dùng trần namespace module ⇒ VS0301 nêu rõ cách gọi đúng.
                if self.la_ns_alias(name) {
                    self.diag(
                        &NAME_CODES[0],
                        format!(
                            "`{name}` là namespace module (không phải hàm) — dùng `{name}.<tên>` để gọi thành viên"
                        ),
                        span,
                    );
                    return HExpr::Var {
                        name: name.to_string(),
                        sym: None,
                        span,
                    };
                }
                if let Some(e) = self.unit_variant_theo_expect(name, span, expect) {
                    return e;
                }
                // **ST-130 (VD-124)**: tên **module `std`** đã `use` (`fs`, `net`, …) không phải biến —
                // nó là **tiền tố** của lời gọi `fs.exists(…)` nên phải **im lặng** cả dưới Strict.
                // Trước ST-130, tệp vừa `use pkg.*` (⇒ Strict) vừa `use std/fs` bị `VS0301` ở `fs`,
                // tức chương trình dùng gói **không thể** chạm fs/net ⇒ không kiểm được VD-124.
                // **ST-409e (`ADR-014` #143)**: chế độ **lệnh** (`.vish`) tự phân giải module
                // `std.*` (`time.now()`, `fs.exists(…)`) nên không áp luật `use std/<m>` ở đây —
                // nếu không, mọi dòng ViShell hợp lệ sẽ bị `VS0301` oan dưới `Strict`.
                let la_module_std = (self.opts.ns_imports.is_empty()
                    && self.opts.std_mods.iter().any(|m| m == name))
                    || (self.opts.che_do_lenh && vis_hir::stdlib::module_ho_tro(name));
                // **ST-409e (`ADR-014` #143)**: chế độ **lệnh** (`.vish`) coi tên trần ở **vị trí
                // câu lệnh** là *chương trình ngoài* (chạy lúc runtime, `VS0501` nếu không có) —
                // không báo `VS0301` ở tầng hạ. Biến chưa khai vẫn bị `tyck` (VD-260) bắt.
                if self.opts.names == NamePolicy::Strict
                    && !self.suppress_name_diag
                    && !la_module_std
                    && !self.opts.che_do_lenh
                {
                    // ST-25: nếu tên **có** ở module khác thì nêu tên module và lý do bị chặn.
                    // **ST-409e (`ADR-014` #143)**: tên trùng module `std` (`fs`, `net`, …) nhưng tệp
                    // chưa `use std/<name>` ⇒ nêu đúng nguyên nhân "module chưa được `use`" (một
                    // chẩn đoán duy nhất; nhánh `Field` không báo lại khi đang `Strict`).
                    let msg = match self.module_cua_ten(name) {
                        Some(m) => {
                            // Tên module nội bộ dạng `std/list` đã đúng dạng hiển thị.
                            let m_hien = match m.strip_prefix("std/") {
                                Some(r) => format!("std/{r}"),
                                None => m.to_string(),
                            };
                            format!(
                                "không thấy tên `{name}`: module `{m_hien}` chưa được `use` hoặc mục không `pub`"
                            )
                        }
                        None
                            if self.opts.kiem_tra_use_std
                                && !self.opts.che_do_lenh
                                && vis_hir::stdlib::module_ho_tro(name) =>
                        {
                            format!("không thấy tên `{name}`: module `std/{name}` chưa được `use`")
                        }
                        // **ST-629 (VD-695)**: gợi ý tên quen thuộc từ Python/JS/Rust.
                        None => match name {
                            "println" => {
                                "tên không tồn tại: `println` — gợi ý: dùng `print(...)`".to_string()
                            }
                            "null" => {
                                "tên không tồn tại: `null` — gợi ý: dùng `None`".to_string()
                            }
                            "range" => {
                                "tên không tồn tại: `range` — gợi ý: dùng range `0..n` hoặc `0..=n`"
                                    .to_string()
                            }
                            "sorted" => "tên không tồn tại: `sorted` — gợi ý: dùng `list.sort(xs)` (trả list mới)".to_string(),
                            "sum" => "tên không tồn tại: `sum` — gợi ý: dùng `list.sum(xs)` hoặc `xs.sum()`".to_string(),
                            "min" => "tên không tồn tại: `min` — gợi ý: dùng `math.min(a, b)` hoặc `list.min(xs)`".to_string(),
                            "max" => "tên không tồn tại: `max` — gợi ý: dùng `math.max(a, b)` hoặc `list.max(xs)`".to_string(),
                            "zip" => "tên không tồn tại: `zip` — gợi ý: dùng `list.zip(xs, ys)`".to_string(),
                            "enumerate" => "tên không tồn tại: `enumerate` — gợi ý: dùng `xs.enumerate()` (phương thức của `list`, trả `list[tuple[int, T]]`)".to_string(),
                            "True" => "tên không tồn tại: `True` — gợi ý: dùng `true` (chữ thường)".to_string(),
                            "False" => "tên không tồn tại: `False` — gợi ý: dùng `false` (chữ thường)".to_string(),
                            "nil" | "undefined" => format!("tên không tồn tại: `{name}` — gợi ý: dùng `None`"),
                            _ => match self.goi_y_unit_variant(name) {
                                Some(e) => format!(
                                    "tên không tồn tại: `{name}` — gợi ý: dùng `{e}.{name}`"
                                ),
                                None => format!("tên không tồn tại: `{name}`"),
                            },
                        },
                    };
                    if msg == format!("tên không tồn tại: `{name}`") {
                        self.diag_msg(
                            &NAME_CODES[0],
                            msg,
                            span,
                            vis_diag::MsgId::NameNotExist,
                            vec![name.to_string()],
                        );
                    } else {
                        self.diag(&NAME_CODES[0], msg, span);
                    }
                }
                HExpr::Var {
                    name: name.to_string(),
                    sym: None,
                    span,
                }
            }
        }
    }

    /// **ST-823** — gợi ý `Enum.BiếnThể` khi `name` là unit variant của **đúng một** enum
    /// (dùng cho thông điệp `VS0301` khi thiếu kiểu đích). Trùng tên giữa nhiều enum ⇒ `None`.
    fn goi_y_unit_variant(&self, name: &str) -> Option<String> {
        let mut ens: Vec<EnumId> = Vec::new();
        for (n, eid, idx) in &self.variant_index {
            if n != name {
                continue;
            }
            if !self
                .tbl
                .enum_def(*eid)
                .and_then(|d| d.variants.get(*idx))
                .is_some_and(|v| v.fields.is_empty())
            {
                continue;
            }
            if self.sqlvalue_id() == Some(*eid) && !self.sqlite_item_duoc_nhap("SqlValue") {
                continue;
            }
            if !ens.contains(eid) {
                ens.push(*eid);
            }
        }
        let [eid] = ens.as_slice() else {
            return None;
        };
        self.enum_names
            .iter()
            .find(|(_, id)| id == eid)
            .map(|(n, _)| n.clone())
    }

    pub(crate) fn item_sym(&self, name: &str) -> u32 {
        // **ST-316b (`#199`)**: tra `HashMap` thay quét ngược `Vec` (cùng ngữ nghĩa "bản cuối").
        self.item_syms.get(name).copied().unwrap_or(0)
    }

    // ----- kiểu -----
}

/// **ST-880d (ADR-033)**: thu trait/kiểu/newtype nhìn thấy qua namespace (đệ quy `pub use`/
/// `pub(pkg) use`). Quyền thấy `Visibility::Package` tính theo chủ sở hữu gói của từng module
/// xuất (`ex.owner == opts.owner && !from_pkg`).
#[allow(clippy::too_many_arguments)]
fn thu_thap_ns(
    opts: &LowerOptions,
    target: &ImportTarget,
    prefix: &str,
    from_pkg: bool,
    depth: usize,
    stack: &mut Vec<u16>,
    trait_ngoai: &mut Vec<TraitSig>,
    kieu_ngoai: &mut Vec<String>,
    newtypes: &mut Vec<(String, Type)>,
) {
    fn duoc_thay(vis: Visibility, ex_owner: &str, opts: &LowerOptions, from_pkg: bool) -> bool {
        match vis {
            Visibility::Public => true,
            Visibility::Package => !from_pkg && ex_owner == opts.owner,
            Visibility::Private => false,
        }
    }
    if depth > 12 {
        return;
    }
    let ImportTarget::Mod(m) = target else {
        return;
    };
    if stack.contains(m) {
        return;
    }
    let Some(ex) = opts.exports.iter().find(|e| e.mod_id == *m) else {
        return;
    };
    stack.push(*m);
    for tr in &ex.traits {
        let cung_goi = !from_pkg && ex.owner == opts.owner;
        let mut tr2 = tr.clone();
        tr2.name = format!("{prefix}.{}", tr.name);
        tr2.cung_goi = cung_goi;
        if !trait_ngoai.iter().any(|t| t.name == tr2.name) {
            trait_ngoai.push(tr2);
        }
    }
    for (tn, t, tvis) in &ex.types {
        if *tvis == Visibility::Private {
            continue;
        }
        if depth == 0 && !kieu_ngoai.contains(tn) {
            kieu_ngoai.push(tn.clone());
        }
        let q = format!("{prefix}.{tn}");
        if !kieu_ngoai.contains(&q) {
            kieu_ngoai.push(q.clone());
        }
        if ex.newtypes.iter().any(|n| n == tn) {
            newtypes.push((q, t.clone()));
        }
    }
    let subs: Vec<(String, ImportTarget, Visibility)> = ex.namespaces.clone();
    for (sub, st, nvis) in subs {
        if !duoc_thay(nvis, &ex.owner, opts, from_pkg) {
            continue;
        }
        let q = format!("{prefix}.{sub}");
        thu_thap_ns(
            opts,
            &st,
            &q,
            from_pkg,
            depth + 1,
            stack,
            trait_ngoai,
            kieu_ngoai,
            newtypes,
        );
    }
    stack.pop();
}
