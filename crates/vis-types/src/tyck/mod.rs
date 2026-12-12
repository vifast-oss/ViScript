// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Kiểm kiểu VS0** (ST-12) — chạy trên HIR của ST-11, báo mã `04xx` (VD-42) và `VS0301` cho
//! tên **kiểu** không tồn tại; tên **giá trị** chưa khai vẫn theo VD-45 (`Permissive`).
//!
//! # Hợp đồng
//!
//! - Đầu vào: HIR đã hạ ([`vis_hir::hir::Hir`]) + [`crate::lower::Symbols`] + [`vis_hir::TypeTable`].
//! - **Không** panic trên HIR hợp lệ; `Type::Error` lan truyền **im lặng** (thiết kế §14.3) và
//!   tương thích với mọi kiểu.
//! - Mã: `VS0401` sai số/thứ tự đối số, `VS0402` `match` không xét hết, `VS0403` trường/kiểu
//!   không tồn tại, `VS0412` kiểu không khớp, `VS0301` tên **kiểu** không tồn tại.
//! - `%`/`/` cho 0 là **runtime** (ST-13), **không** báo ở đây (VD-43 #2).
//!
//! # Phân tầng
//!
//! `mod`: khung/môi trường/câu lệnh · `num`: bảng toán tử số học/so sánh · `expr`: biểu thức · `pat`: pattern + **xét hết** · `hop`: hợp nhất/so khớp/tự nâng kiểu + phân giải tên kiểu (ST-311d).

mod const_cycle;
mod expr;
mod flow;
mod gan;
mod hop;
mod hop_khoa;
mod hop_phantom;
mod main_sig;
mod num;
mod pat;
mod phuong_thuc;
mod sig;
mod truong;
mod tuy_chon;
mod vd238;

use std::collections::{BTreeSet, HashMap, HashSet};

use sig::FnSig;

use vis_diag::{NAME_CODES, TYPE_CODES};
use vis_syntax::{Diagnostic, Span};

use crate::lower::Symbols;
use vis_hir::hir::{HExpr, HFn, HItem, HPat, HStmt, Hir};
use vis_hir::ty::{EnumId, RecId, Type, TypeTable};

/// Mã `VS0401` — sai số lượng/thứ tự đối số.
pub(crate) const ARG_COUNT: &vis_diag::Code = &TYPE_CODES[0];
/// Mã `VS0402` — `match` không xét hết.
pub(crate) const NON_EXHAUSTIVE: &vis_diag::Code = &TYPE_CODES[1];
/// Mã `VS0403` — trường/kiểu không tồn tại.
pub(crate) const NO_FIELD: &vis_diag::Code = &TYPE_CODES[2];
/// Mã `VS0412` — kiểu không khớp (ST-50: `04xx` có **5** mã, 0412 ở **index 4**).
pub(crate) const MISMATCH: &vis_diag::Code = &TYPE_CODES[4];
/// Mã `VS0301` — tên **kiểu** không tồn tại (ST-12; ST-11 không báo).
pub(crate) const NO_TYPE: &vis_diag::Code = &NAME_CODES[0];
/// Mã `VS0303` — **kiểu** không tồn tại (R9/VD-178: tách khỏi `VS0301` tên giá trị).
pub(crate) const NO_TYPE_NAME: &vis_diag::Code = &NAME_CODES[2];
/// Mã `VS0304` — **chu trình phụ thuộc `const`** (ST-315d/VD-291 §3.4), bắt tĩnh ở `vis-types`.
pub(crate) const CONST_CYCLE: &vis_diag::Code = &NAME_CODES[3];
/// Mã `VS0413` — gán vào ràng buộc bất biến (`let`/tham số) — R9 (VD-178).
pub(crate) const GAN_BAT_BIEN: &vis_diag::Code = &TYPE_CODES[5];
/// Mã `VS0414` — toán tử không hỗ trợ cho kiểu — R9 (VD-178).
pub(crate) const TOAN_TU: &vis_diag::Code = &TYPE_CODES[6];
/// Mã `VS0415` — `async` sai chỗ — R9 (VD-178).
pub(crate) const ASYNC_SAI_CHO: &vis_diag::Code = &TYPE_CODES[7];
/// Mã `VS0416` — range không `int` — R9 (VD-178).
pub(crate) const RANGE_KHONG_INT: &vis_diag::Code = &TYPE_CODES[8];
/// **VD-266**: literal `int` không biểu diễn được — dùng lại `VS0104` của tầng từ vựng cho
/// literal **dương** `i64::MAX + 1` (lexer cho qua độ lớn 2^63 để gộp `-` thành `i64::MIN`).
pub(crate) const INT_LIT: &vis_diag::Code = &vis_diag::CODES[3];
/// Mã `VS0206` — khối `else` của `let … else` phải thoát trên **mọi nhánh** (sổ cú pháp 02xx;
/// mã đã có sẵn đúng nghĩa, VD-263 dùng lại thay vì thêm mã mới).
pub(crate) const ELSE_KHONG_THOAT: &vis_diag::Code = &vis_diag::SYNTAX_CODES[4]; // VD-585: VS0205 huỷ ⇒ VS0206 lệch −1

/// Kết quả một lượt kiểm kiểu.
#[derive(Debug, Clone, Default)]
pub struct CheckOutput {
    pub diags: Vec<Diagnostic>,
    /// Kiểu của **mọi** biểu thức, theo thứ tự duyệt (tiền tự).
    pub types_of_expr: Vec<Type>,
    /// Kiểu của các biểu thức **cấp tệp**, theo thứ tự nguồn.
    pub file_expr_types: Vec<Type>,
    /// Kiểu của từng item cấp tệp (`fn`/`const`/…).
    pub item_types: Vec<(String, Type)>,
    /// **B′**: record literal ẩn danh được tyck ép thành công vào bản ghi có tên
    /// thì ghi ngược id đích theo khóa `(file, start, end)` của span, để engine
    /// dựng giá trị mang đúng tên kiểu. Span xung đột khác id bị bỏ entry.
    pub rec_ghi: HashMap<(u16, usize, usize), RecId>,
}

impl CheckOutput {
    /// `true` nếu không có chẩn đoán.
    pub fn is_clean(&self) -> bool {
        self.diags.is_empty()
    }

    /// Mã chẩn đoán theo thứ tự.
    pub fn codes(&self) -> Vec<&'static str> {
        self.diags.iter().map(|d| d.code.short).collect()
    }

    /// Kiểu "giá trị của chương trình": biểu thức cấp tệp **cuối**, không có thì `()`.
    pub fn value_type(&self) -> Type {
        self.file_expr_types.last().cloned().unwrap_or(Type::Unit)
    }
}

/// ST-28 — **xoá kiểu**: thay mọi `TypeRef` trỏ tới tham số kiểu bằng `{error}` (không còn thông tin
/// tĩnh), đệ quy vào list/map/optional/Result/hàm. Dùng cho thân hàm generic và mọi chỗ khác.
pub(crate) fn erase_gen(ty: &Type, gens: &[String]) -> Type {
    match ty {
        Type::TypeRef { name, args } if args.is_empty() && gens.iter().any(|g| g == name) => {
            Type::Error
        }
        Type::TypeRef { name, args } => Type::TypeRef {
            name: name.clone(),
            args: args.iter().map(|a| erase_gen(a, gens)).collect(),
        },
        Type::List(t) => Type::List(Box::new(erase_gen(t, gens))),
        Type::Set(t) => Type::Set(Box::new(erase_gen(t, gens))),
        Type::Stream(t) => Type::Stream(Box::new(erase_gen(t, gens))),
        Type::DynTrait(n) => Type::DynTrait(n.clone()),
        Type::Map(k, v) => Type::Map(Box::new(erase_gen(k, gens)), Box::new(erase_gen(v, gens))),
        Type::Opt(t) => Type::Opt(Box::new(erase_gen(t, gens))),
        Type::Result(a, b) => {
            Type::Result(Box::new(erase_gen(a, gens)), Box::new(erase_gen(b, gens)))
        }
        Type::Fn(ps, r) => Type::Fn(
            ps.iter()
                .map(|p| erase_gen(p, gens))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            Box::new(erase_gen(r, gens)),
        ),
        other => other.clone(),
    }
}

/// ST-28 — **thay** tham số kiểu bằng kiểu đã suy: `T` → `int`; chưa suy ⇒ `{error}`.
pub(crate) fn thay_gen(ty: &Type, bang: &[(String, Type)]) -> Type {
    match ty {
        Type::TypeRef { name, args } if args.is_empty() => {
            match bang.iter().find(|(n, _)| n == name) {
                Some((_, t)) => t.clone(),
                None => Type::Error,
            }
        }
        Type::TypeRef { name, args } => Type::TypeRef {
            name: name.clone(),
            args: args.iter().map(|a| thay_gen(a, bang)).collect(),
        },
        Type::List(t) => Type::List(Box::new(thay_gen(t, bang))),
        Type::Set(t) => Type::Set(Box::new(thay_gen(t, bang))),
        Type::Stream(t) => Type::Stream(Box::new(thay_gen(t, bang))),
        Type::DynTrait(n) => Type::DynTrait(n.clone()),
        Type::Map(k, v) => Type::Map(Box::new(thay_gen(k, bang)), Box::new(thay_gen(v, bang))),
        Type::Opt(t) => Type::Opt(Box::new(thay_gen(t, bang))),
        Type::Result(a, b) => {
            Type::Result(Box::new(thay_gen(a, bang)), Box::new(thay_gen(b, bang)))
        }
        Type::Fn(ps, r) => Type::Fn(
            ps.iter()
                .map(|p| thay_gen(p, bang))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            Box::new(thay_gen(r, bang)),
        ),
        other => other.clone(),
    }
}

/// **#224(P)**: kiểu có chứa tham số kiểu (trong `gens`) ở bất kỳ độ sâu nào không —
/// đối tác đọc của [`erase_gen`] (cùng hình đệ quy, `DynTrait` tường minh `false`).
pub(crate) fn ty_chua_gen(ty: &Type, gens: &[String]) -> bool {
    match ty {
        Type::TypeRef { name, args } if args.is_empty() => gens.iter().any(|g| g == name),
        Type::TypeRef { args, .. } => args.iter().any(|a| ty_chua_gen(a, gens)),
        Type::List(t) | Type::Set(t) | Type::Stream(t) | Type::Opt(t) => ty_chua_gen(t, gens),
        Type::DynTrait(_) => false,
        Type::Map(k, v) => ty_chua_gen(k, gens) || ty_chua_gen(v, gens),
        Type::Result(a, b) => ty_chua_gen(a, gens) || ty_chua_gen(b, gens),
        Type::Fn(ps, r) => ps.iter().any(|p| ty_chua_gen(p, gens)) || ty_chua_gen(r, gens),
        _ => false,
    }
}

/// Kiểm kiểu một chương trình đã hạ.
pub fn check(hir: &Hir, symbols: &Symbols, types: &TypeTable) -> CheckOutput {
    // **VD-269**: bảng phương thức `impl` (kiểu nhận + tên → `sym`) để `recv?.m(…)` phân giải
    // được phương thức — lowering **không** dispatch callee `Field` optional.
    let mret = vis_hir::MethodRet::from_hir_voi_bang(hir, types);
    let mut c = Checker::new(symbols, types, mret);
    c.nap_impl_traits(hir);
    c.run(hir);
    // **ST-315d (VD-291 §3.4)** — `const` phụ thuộc vòng bị bắt **tĩnh** (`VS0304`); hàng rào
    // runtime (`ConstCycle`/trap) vẫn giữ cho artifact không qua `vis check`.
    const_cycle::kiem(hir, &mut c.diags);
    // **ST-321a (`#200`/`#201`)**: chữ ký `main` sai bị chặn tĩnh, trước khi tra cache bytecode.
    main_sig::kiem(hir, &mut c);
    c.finish()
}

pub(crate) struct Checker<'a> {
    symbols: &'a Symbols,
    types: &'a TypeTable,
    diags: Vec<Diagnostic>,
    /// `env[sym]` = kiểu của ký hiệu `sym` (chỉ số trong [`Symbols::syms`]).
    env: Vec<Option<Type>>,
    /// `mutable[sym]` = gán được (`var`, `var self`).
    mutable: Vec<bool>,
    /// **ST-316b (`#186`)** — `sym` là ràng buộc **`let` cấp tệp** (bất biến). Cần cờ riêng vì
    /// thân hàm được kiểm **trước** câu lệnh cấp tệp ⇒ `ty_of(sym)` còn `{error}`; nếu chỉ dựa
    /// vào `mutable`/kiểu thì phép gán trong `fn main` lọt qua (interp mới trap lúc chạy).
    let_cap_tep: Vec<bool>,
    /// **ST-514 #224(P)**: `gen_sym[sym]` = kiểu của sym **chứa tham số kiểu generic
    /// chưa giải** (provenance song song `env`, chỉ ghi — lát #223 mới đọc).
    /// **Phải** vào [`EnvSnap`](super::flow::EnvSnap) như `env` (khác `let_cap_tep`
    /// đơn điệu cấp tệp): cờ binding nhánh chết khi ra khỏi nhánh.
    gen_sym: Vec<bool>,
    /// **#223 A1**: `empty_sym[sym]` = giá trị của sym **sinh từ container literal
    /// rỗng** (provenance, không xoá khi push) — cổng cuối #223 miễn trừ nguồn này.
    empty_sym: Vec<bool>,
    /// **ST-515 #242**: `pat_err_sym[sym]` = biến được pattern-bind **trích ra
    /// `{error}` trần** (subject chưa suy — vd `Result[{error},{error}]` từ
    /// lambda không chú thích). Provenance song song `env` như `gen_sym`;
    /// **phải** vào `EnvSnap`. Cổng `kiem_kieu_cuoi` đọc cờ này cho vế trần.
    pat_err_sym: Vec<bool>,
    types_of_expr: Vec<Type>,
    file_expr_types: Vec<Type>,
    item_types: Vec<(String, Type)>,
    /// Kiểu trả về của hàm đang kiểm (`None` = đang ở cấp tệp).
    cur_ret: Option<Type>,
    /// **ST-514 lát B′**: kiểu trả **khai báo gốc** (chưa erase/resolve — `TypeRef{Hop,[T]}`)
    /// của hàm/method đang kiểm, làm đích cổng chặt khi ghi B′ ở return. `None` trong lambda.
    cur_ret_raw: Option<Type>,
    /// **ST-514 #223**: cờ generic của đuôi thân vừa kiểm (capture trước `tra_env`
    /// trong `kiem_than_ngu_canh`, đọc ngay sau bởi biên return/lambda). **Không**
    /// vào `EnvSnap` — scratch đọc-ngay, khôi phục sẽ ghi đè chính capture.
    cuoi_co_gen: bool,
    /// **ST-515 #242**: cờ pat-ẩn của đuôi thân vừa kiểm (capture trước
    /// `tra_env` trong `kiem_than_ngu_canh`, như `cuoi_co_gen`). Không vào EnvSnap.
    cuoi_pat_err: bool,
    /// **ST-517 #245 R1**: cờ gộp các arm if/match vừa kiểm có đuôi bẩn theo
    /// `pat_err` (tích lũy trước `tra_env` từng arm). Scratch đọc-ngay, không vào EnvSnap.
    arm_pat_ban: bool,
    /// >0 ⇒ **không** ghi chẩn đoán (lượt khai báo trước, tránh báo trùng — ST-12b).
    quiet: u32,
    /// Chữ ký đầy đủ của hàm **khai trong tệp** (tên tham số + có mặc định), theo `sym`.
    sigs: Vec<Option<FnSig>>,
    /// Tham số kiểu đang có hiệu lực (ST-28) — `resolve_ann` giữ `TypeRef{"T"}` thay vì `VS0301`.
    generic_scope: Vec<String>,
    /// **ST-515 lát E** — tham số kiểu của thân hàm/method **đang kiểm** (`fn f[T]` → `["T"]`;
    /// method của `impl Hop[T]` → `["T"]` vì tầng hạ đã gộp `generics` của `impl`).
    /// Chỉ để các carve hẹp (toán tử/`bind_pat` Lit/`xet_het`/`elem_of_iter`) nhận biết
    /// `TypeRef{T}` trần; **không** vào `EnvSnap`, không cho `resolve_ann` đọc (annot `T`
    /// trong thân vẫn `VS0303`). Đặt/khôi phục tại biên `kiem_item`/`kiem_impl_than`.
    gens_than: Vec<String>,
    /// **ST-530a (#251)** — contextual typing cho lambda: chồng kiểu tham số kỳ
    /// vọng do HOF (`map`/`filter`/`any`/`all`/`find`/`each` trên `list`/`stream`)
    /// đẩy vào trước khi kiểm đối số; nhánh `HExpr::Lambda` lấy ra cho tham số
    /// chưa chú thích (chú thích tường minh thắng). Scratch thuần, không vào
    /// `EnvSnap`; mỗi lần `kiem_method` truncate về độ dài cũ để cân bằng.
    muc_tieu_lambda: Vec<Type>,
    /// **VD-259** — độ sâu vòng lặp **tĩnh** trong hàm hiện tại (`break`/`continue` ngoài vòng ⇒
    /// `VS0412`). Đặt lại **0** khi vào hàm/lambda: `break` không xuyên qua biên hàm.
    loop_depth: u32,
    /// **VD-259** — đang kiểm câu lệnh ở **vị trí cần giá trị** (câu cuối của khối cho giá trị,
    /// thân nhánh `match`, nhánh `if` biểu thức). `break`/`continue` ở đây ⇒ `VS0412`.
    in_value: bool,
    /// **VD-259** — use-set của thân hàm hiện tại (cho or-pattern trong `let`).
    fn_uses: BTreeSet<u32>,
    /// **VD-262** — đang kiểm thân phương thức: phép gán đã do `kiem_impl` (lượt khai báo) kiểm
    /// đích nên lượt này lược chẩn đoán gán để không báo trùng (vẫn kiểm biểu thức hai bên).
    bo_qua_gan_pt: bool,
    /// **VD-269** — bảng phương thức người dùng (`impl`) theo kiểu nhận + tên.
    mret: vis_hir::MethodRet,
    /// **ST-412f (VD-485)** — tập `(tên_kiểu, tên_trait)` đã `impl` tường minh.
    impl_traits: HashSet<(String, String)>,
    /// **B′**: bảng ghi ngược literal ẩn danh → id bản ghi đích (xem `CheckOutput::rec_ghi`).
    rec_ghi: HashMap<(u16, usize, usize), RecId>,
    /// Các khóa span đã xung đột id khác nhau — không ghi lại nữa.
    rec_xung_dot: HashSet<(u16, usize, usize)>,
}

impl<'a> Checker<'a> {
    fn new(symbols: &'a Symbols, types: &'a TypeTable, mret: vis_hir::MethodRet) -> Self {
        let n = symbols.syms.len();
        Self {
            generic_scope: Vec::new(),
            gens_than: Vec::new(),
            muc_tieu_lambda: Vec::new(),
            symbols,
            types,
            diags: Vec::new(),
            env: vec![None; n],
            mutable: vec![false; n],
            let_cap_tep: vec![false; n],
            gen_sym: vec![false; n],
            empty_sym: vec![false; n],
            pat_err_sym: vec![false; n],
            types_of_expr: Vec::new(),
            file_expr_types: Vec::new(),
            item_types: Vec::new(),
            cur_ret: None,
            cur_ret_raw: None,
            cuoi_co_gen: false,
            cuoi_pat_err: false,
            arm_pat_ban: false,
            quiet: 0,
            sigs: vec![None; n],
            loop_depth: 0,
            in_value: false,
            fn_uses: BTreeSet::new(),
            bo_qua_gan_pt: false,
            mret,
            impl_traits: HashSet::new(),
            rec_ghi: HashMap::new(),
            rec_xung_dot: HashSet::new(),
        }
    }

    fn nap_impl_traits(&mut self, hir: &Hir) {
        for it in &hir.items {
            if let HItem::Impl(im) = it {
                let Some(tr) = im.trait_name.as_ref() else {
                    continue;
                };
                let tn = match &im.ty {
                    Type::Int => "int".to_string(),
                    Type::Float => "float".to_string(),
                    Type::Str => "str".to_string(),
                    Type::Bool => "bool".to_string(),
                    Type::Unit => "()".to_string(),
                    // **ST-517b (S3b/#250)**: đăng ký impl trên container theo tên trần.
                    Type::List(_) => "list".to_string(),
                    Type::Map(..) => "map".to_string(),
                    Type::Set(_) => "set".to_string(),
                    Type::Stream(_) => "stream".to_string(),
                    Type::Record(id) => self
                        .types
                        .rec(*id)
                        .and_then(|r| r.name.clone())
                        .unwrap_or_default(),
                    Type::Enum(id) => self
                        .types
                        .enum_def(*id)
                        .map(|e| e.name.clone())
                        .unwrap_or_default(),
                    Type::TypeRef { name, .. } => name.clone(),
                    _ => continue,
                };
                if !tn.is_empty() {
                    self.impl_traits.insert((tn, tr.clone()));
                }
            }
        }
    }

    fn finish(self) -> CheckOutput {
        CheckOutput {
            diags: self.diags,
            types_of_expr: self.types_of_expr,
            file_expr_types: self.file_expr_types,
            item_types: self.item_types,
            rec_ghi: self.rec_ghi,
        }
    }

    /// **B′**: ghi ngược id đích cho record literal ẩn danh tại `span` khi tyck đã
    /// ép thành công vào bản ghi có tên. Bỏ qua ở lượt pre-pass (`quiet`),
    /// span đã xung đột, và khi cùng span bị ghi hai id khác nhau.
    pub(crate) fn ghi_rec_ghi(&mut self, span: Span, id: RecId) {
        if self.quiet > 0 {
            return;
        }
        let k = (span.file, span.start, span.end);
        if self.rec_xung_dot.contains(&k) {
            return;
        }
        match self.rec_ghi.get(&k) {
            Some(old) if *old != id => {
                self.rec_ghi.remove(&k);
                self.rec_xung_dot.insert(k);
            }
            _ => {
                self.rec_ghi.insert(k, id);
            }
        }
    }

    // ----- chẩn đoán + tiện ích -----

    /// Ghi chẩn đoán. `line`/`col` để **0**: `check` chỉ có HIR (không có văn bản nguồn) —
    /// tầng `vis` (ST-14) tính lại từ `span` khi in. Ghi rõ ở `JOURNAL` ST-12.
    pub(crate) fn diag(
        &mut self,
        code: &'static vis_diag::Code,
        msg: impl Into<String>,
        span: Span,
    ) {
        self.diags.push(Diagnostic {
            code,
            message: msg.into(),
            span,
            line: 0,
            col: 0,
        });
    }

    /// **VD-266**: literal `int` phải biểu diễn được trong `i64` **sau khi gộp dấu**. Lexer cho
    /// qua độ lớn `2^63` để `-2^63` thành `i64::MIN`; literal **dương** `2^63` (không dấu, hoặc
    /// bị `--` đảo lại) vẫn là `VS0104` **tĩnh** — cả `vis check` lẫn hai engine dừng trước runtime.
    pub(crate) fn kiem_int_lit(&mut self, lit: &vis_hir::hir::Lit, span: Span) {
        if lit.kind == vis_hir::hir::LitKind::Int
            && vis_syntax::lit::decode_signed_int(&lit.text).is_err()
        {
            self.diag(INT_LIT, vis_diag::CODES[3].message_vi, span);
        }
    }

    /// Chữ ký của hàm theo `sym` (nếu là hàm khai trong tệp).
    pub(crate) fn sig_of(&self, sym: u32) -> Option<&FnSig> {
        self.sigs.get(sym as usize).and_then(|s| s.as_ref())
    }

    pub(crate) fn note(&mut self, ty: Type) -> Type {
        self.types_of_expr.push(ty.clone());
        ty
    }

    // ----- thăm dò môi trường -----

    pub(crate) fn ty_of(&self, sym: u32) -> Type {
        self.env
            .get(sym as usize)
            .and_then(|t| t.clone())
            .unwrap_or(Type::Error)
    }

    pub(crate) fn set_ty(&mut self, sym: u32, ty: Type) {
        if let Some(slot) = self.env.get_mut(sym as usize) {
            *slot = Some(ty);
        }
    }

    pub(crate) fn set_mutable(&mut self, sym: u32) {
        if let Some(slot) = self.mutable.get_mut(sym as usize) {
            *slot = true;
        }
    }

    /// **#224(P)**: ghi cờ provenance cho một sym (overwrite cả hai chiều, guard như `set_ty`).
    pub(crate) fn set_gen(&mut self, sym: u32, co: bool) {
        if let Some(slot) = self.gen_sym.get_mut(sym as usize) {
            *slot = co;
        }
    }

    /// **#224(P)**: đặt cờ cho mọi sym của pattern khi nguồn mang cờ (set-only-true,
    /// tái dùng walker của `let_cap_tep`).
    pub(crate) fn dat_co_pat(&mut self, pat: &HPat, co: bool) {
        if co {
            ghi_nhan_let_cap_tep(pat, &mut self.gen_sym);
        }
    }

    /// **#223 A1**: ghi cờ sinh-từ-rỗng cho một sym (overwrite, guard như `set_gen`).
    pub(crate) fn set_rong(&mut self, sym: u32, rong: bool) {
        if let Some(slot) = self.empty_sym.get_mut(sym as usize) {
            *slot = rong;
        }
    }

    /// **#223 A1**: đặt cờ rỗng cho mọi sym của pattern (set-only-true).
    pub(crate) fn dat_rong_pat(&mut self, pat: &HPat, rong: bool) {
        if rong {
            ghi_nhan_let_cap_tep(pat, &mut self.empty_sym);
        }
    }

    /// **ST-515 #246**: đặt cờ trích-{error} cho mọi sym của pattern khi biểu-thức
    /// nguồn mang cờ (set-only-true, tái dùng walker `let_cap_tep` như `dat_co_pat`).
    /// Phủ đường plain-bind ở gốc (`let y = x_cờ`, match/for/if-let bind trần) mà
    /// lá `Bind` trong cấu trúc không tới được — chỉ đúng khi nguồn chứa biến đã cờ.
    pub(crate) fn dat_pat_err_pat(&mut self, pat: &HPat, co: bool) {
        if co {
            ghi_nhan_let_cap_tep(pat, &mut self.pat_err_sym);
        }
    }

    /// **ST-515 #242**: ghi cờ trích-{error}-trần cho một sym (overwrite, guard như `set_gen`).
    pub(crate) fn set_pat_err(&mut self, sym: u32, co: bool) {
        if let Some(slot) = self.pat_err_sym.get_mut(sym as usize) {
            *slot = co;
        }
    }

    /// **ST-515 lát E** — `t` có phải chính một tham số kiểu của thân đang kiểm không
    /// (`TypeRef{T}` trần, `T` thuộc `gens_than`). Đối tác của hàm tự do `ty_chua_gen`
    /// (kiểm chứa ở mọi độ sâu) — carve Lit dùng bản chứa, toán tử/`xet_het`/`for` dùng bản trần này.
    pub(crate) fn la_than(&self, t: &Type) -> bool {
        matches!(t, Type::TypeRef { name, args }
            if args.is_empty() && self.gens_than.iter().any(|g| g == name))
    }

    fn is_mutable(&self, sym: u32) -> bool {
        self.mutable.get(sym as usize).copied().unwrap_or(false)
    }

    fn run(&mut self, hir: &Hir) {
        self.quiet += 1;
        self.khai_bao_item(hir);
        self.quiet -= 1;
        // **ST-316b (`#186`)**: đánh dấu ràng buộc `let` **cấp tệp** trước khi kiểm thân hàm —
        // để `x = 2` trong `fn main` (x khai `let` ở cấp tệp) bị `VS0413` **tĩnh**, cùng mã/
        // thông điệp/vị trí với đường interp, thay vì interp trap lúc chạy còn VM im lặng ghi.
        for stmt in &hir.stmts {
            if let HStmt::Let { pat, .. } = stmt {
                ghi_nhan_let_cap_tep(pat, &mut self.let_cap_tep);
            }
        }
        for item in &hir.items {
            self.kiem_item(item);
        }
        // **VD-259**: or-pattern trong `let` cấp tệp dùng use-set của toàn bộ câu lệnh cấp tệp.
        self.fn_uses = pat::than_uses(&hir.stmts);
        for stmt in &hir.stmts {
            let t = self.kiem_stmt(stmt);
            if let HStmt::Expr(_) = stmt {
                self.file_expr_types.push(t);
            }
        }
    }

    /// Lượt 1 — chữ ký item vào môi trường (để gọi được hàm khai sau).
    fn khai_bao_item(&mut self, hir: &Hir) {
        for item in &hir.items {
            match item {
                HItem::Fn(f) => {
                    // ST-28: chữ ký giữ `TypeRef{"T"}` để hợp nhất ở call-site…
                    let luu = std::mem::take(&mut self.generic_scope);
                    self.generic_scope = f.generics.clone();
                    let raw_params: Vec<Type> = f
                        .params
                        .iter()
                        .map(|p| self.resolve_ann(&p.ty, p.span))
                        .collect();

                    let raw_ret = self.resolve_ann(&f.ret, f.span);
                    self.generic_scope = luu;
                    // …nhưng thân hàm và mọi chỗ khác dùng bản **đã xoá kiểu** (`{error}`).
                    // ST-35: sau khi xoá generic, `Hop[?]` phải quay về **bản ghi gốc** `Hop`
                    // (không để `TypeRef{Hop}` lửng ⇒ trường không tra được trong thân hàm).
                    let params: Vec<Type> = raw_params
                        .iter()
                        .map(|t| self.chuan(&erase_gen(t, &f.generics)))
                        .collect();
                    let ret = self.chuan(&erase_gen(&raw_ret, &f.generics));
                    let ty = Type::Fn(params.clone().into_boxed_slice(), Box::new(ret.clone()));
                    self.set_ty(f.sym, ty.clone());
                    self.item_types.push((f.name.clone(), ty));
                    if let Some(slot) = self.sigs.get_mut(f.sym as usize) {
                        *slot = Some(FnSig {
                            name: f.name.clone(),
                            is_async: f.is_async,
                            params: f
                                .params
                                .iter()
                                .zip(params.iter())
                                .map(|(p, t)| {
                                    (p.name.clone(), t.clone(), p.default.is_some(), p.named)
                                })
                                .collect(),
                            ret,
                            variadic: f.params.last().map(|p| p.variadic).unwrap_or(false),
                            generics: f.generics.clone(),
                            raw_params,
                            raw_ret,
                        });
                    }
                }
                HItem::Rec(r) => {
                    let ty = Type::Record(r.id);
                    self.set_ty(r.sym, ty.clone());
                    self.item_types.push((r.name.clone(), ty));
                }
                HItem::Enum(e) => {
                    let ty = Type::Enum(e.id);
                    self.set_ty(e.sym, ty.clone());
                    self.item_types.push((e.name.clone(), ty));
                }
                HItem::Alias(a) => {
                    // **P0 (VD-170)**: `newtype` chưa hạ ⇒ báo **ngay dòng khai báo**, không im
                    // lặng (trước P0: khai một mình xanh, dùng mới `VS0301` ở dòng dùng).
                    // Chỉ ở tầng tyck ⇒ `vis check --syntax` (cổng tài liệu QD §7.4) vẫn xanh.
                    // **R12a (VD-178)**: `type Email(str)` là cú pháp **mới** — không còn `VS0203`
                    // (từ khoá `newtype` bị parser chặn). Newtype **trong suốt**: kiểu = kiểu trong.
                    let _ = a.is_newtype;
                    let ty = self.resolve_ann(&a.ty, a.span);
                    self.set_ty(a.sym, ty.clone());
                    self.item_types.push((a.name.clone(), ty));
                }
                HItem::Const(c) => {
                    let ty = self.resolve_ann(&c.ty, c.span);
                    self.set_ty(c.sym, ty.clone());
                    self.item_types.push((c.name.clone(), ty));
                }
                HItem::Extern(x) => {
                    let params: Vec<Type> = x
                        .params
                        .iter()
                        .map(|p| self.resolve_ann(&p.ty, p.span))
                        .collect();
                    let ty = Type::Fn(params.into_boxed_slice(), Box::new(Type::Error));
                    self.set_ty(x.sym, ty);
                }
                // **ST-56b (VD-97)**: thân phương thức `impl` kiểm **đích gán** (xem `kiem_impl`).
                //
                // **VD-265**: phương thức cũng có **chữ ký** như hàm cấp tệp — trước đây `sigs`
                // để trống nên `recv.m(…)` (kể cả `self.m()`) trả `{error}` trong checker; nhờ
                // vậy `let x = if …: self.m() else: 5` biết `x: T?` và `match` trên nó hợp lệ.
                HItem::Impl(im) => {
                    for m in &im.methods {
                        self.dang_ky_sig_phuong_thuc(m, Some(&im.ty));
                    }
                    self.kiem_impl(im);
                }
                HItem::Trait(_) | HItem::Use(_) => {}
            }
        }
    }

    fn kiem_item(&mut self, item: &HItem) {
        match item {
            HItem::Fn(f) => {
                // **VD-284/ST-302 (#13)**: `async` cho method `impl` và `cmd` đã hỗ trợ;
                // trait method async vẫn ngoài phạm vi (không có trait async).
                if f.is_async && f.kind == vis_hir::hir::FnKind::TraitMethod {
                    self.diag(
                        ASYNC_SAI_CHO,
                        "`async` chưa hỗ trợ cho phương thức trait (chỉ `fn`/`impl`/`cmd`)",
                        f.span,
                    );
                }
                // **ST-515 lát E (E-b)**: trong thân hàm, tham số kiểu `T` **giữ nguyên**
                // `TypeRef{T}` (không xoá thành `{error}`) — return/gán `T` vào kiểu cụ thể
                // bị chối tĩnh; phép toán/method chạm `T` đi qua carve của E-a và runtime
                // phân xử (trap `VS0501` khi instantiation sai). Sig call-site giữ nguyên
                // bản đã xoá ở lượt khai báo.
                let luu = std::mem::take(&mut self.generic_scope);
                self.generic_scope = f.generics.clone();
                let luu_gens = std::mem::replace(&mut self.gens_than, f.generics.clone());
                for p in &f.params {
                    let raw = self.resolve_ann(&p.ty, p.span);
                    let co = ty_chua_gen(&raw, &f.generics);
                    let ty = if self.la_than(&raw) {
                        raw.clone()
                    } else {
                        self.chuan(&raw)
                    };
                    self.set_ty(p.sym, ty.clone());
                    self.set_gen(p.sym, co);
                    if p.is_var_self {
                        self.set_mutable(p.sym);
                    }
                    if let Some(d) = &p.default {
                        let dty = self.kiem_expr(d);
                        self.coerce_cuoi(d, &dty, &ty, "giá trị mặc định");
                    }
                }
                let raw_ret = self.resolve_ann(&f.ret, f.span);
                let ret = if self.la_than(&raw_ret) {
                    raw_ret.clone()
                } else {
                    self.chuan(&raw_ret)
                };
                // **ST-591 (VD-659, nợ #249)**: giữ `generic_scope` suốt thân để annot
                // `let y: T`/`Hop[T]` trong thân generic phân giải được (trước đây restore
                // trước `kiem_than` ⇒ `T` rơi VS0303). Trả lại sau thân.
                let saved = self.cur_ret.replace(ret.clone());
                let saved_raw = self.cur_ret_raw.replace(f.ret.clone());
                // **VD-259**: `break`/`continue` không xuyên biên hàm — đặt lại ngữ cảnh.
                let saved_loop = std::mem::replace(&mut self.loop_depth, 0);
                let saved_value = std::mem::replace(&mut self.in_value, false);
                let saved_uses = std::mem::replace(&mut self.fn_uses, pat::than_uses(&f.body));
                self.kiem_than(&f.body, &ret, f.span);
                self.fn_uses = saved_uses;
                self.in_value = saved_value;
                self.loop_depth = saved_loop;
                self.cur_ret = saved;
                self.cur_ret_raw = saved_raw;
                self.gens_than = luu_gens;
                self.generic_scope = luu;
            }
            HItem::Rec(r) => truong::kiem_khai_rec(self, r),
            HItem::Enum(e) => truong::kiem_khai_enum(self, e),
            HItem::Const(c) => truong::kiem_const(self, c),
            // **VD-262**: thân phương thức `impl` được kiểm như hàm (ngữ cảnh + luồng + tên).
            HItem::Impl(im) => self.kiem_impl_than(im),
            _ => {}
        }
    }

    /// Kiểu **giá trị** của một thân: kiểu biểu thức **cuối**, không có thì `()` (§5.1).
    pub(crate) fn than_value(&mut self, body: &[HStmt]) -> Type {
        self.kiem_than_ngu_canh(body, true)
    }

    /// Kiểm một câu lệnh; trả "kiểu giá trị" (chỉ `HStmt::Expr` có giá trị).
    pub(crate) fn kiem_stmt(&mut self, s: &HStmt) -> Type {
        match s {
            HStmt::Let {
                pat,
                ty,
                init,
                else_,
                ..
            } => {
                // ST-412c: khi đích là list[dyn Trait], kiểm từng phần tử với trait.
                let got = if let (Some(ann), vis_hir::hir::HExpr::List { items, .. }) =
                    (ty.as_ref(), init)
                {
                    let ann_r = self.resolve_ann(ann, init.span());
                    if let Type::List(inner) = &ann_r {
                        if let Type::DynTrait(tr) = inner.as_ref() {
                            let mut bad = false;
                            for it in items {
                                let t = self.kiem_expr(it);
                                if !self.thoa_dyn_trait(&t, tr) {
                                    self.diag(
                                        MISMATCH,
                                        format!(
                                            "phần tử `list`: kiểu `{}` không thoả `dyn {tr}`",
                                            self.show(&t)
                                        ),
                                        it.span(),
                                    );
                                    bad = true;
                                }
                            }
                            if bad {
                                Type::Error
                            } else {
                                ann_r
                            }
                        } else {
                            self.kiem_expr(init)
                        }
                    } else {
                        self.kiem_expr(init)
                    }
                } else {
                    self.kiem_expr(init)
                };
                // **R3b (VD-178)**: `let x = r else:` — bóc `Result[T, E]`/`T?` cho ràng buộc;
                // khối `else` nhận lỗi (`E`) hoặc không có ràng buộc (`T?`).
                // **VD-263**: binder của `else e` xác định theo *pattern*, không theo kiểu vế phải:
                // `Ok(x)`/tên trần trên `Result` ⇒ payload `Err` (E); `Err(e)`/`Some(x)`/`None`/
                // pattern khác ⇒ `()`; `let x = o` trên Option ⇒ `()`. Interp + VM dùng cùng luật
                // (`HPat::else_binds_err`) nên không còn giá trị sai kiểu/không bind.
                let (declared, loi) = match else_ {
                    Some(_) => match &got {
                        Type::Result(t, e) => {
                            let binder = if pat.else_binds_err() {
                                (**e).clone()
                            } else {
                                Type::Unit
                            };
                            ((**t).clone(), binder)
                        }
                        Type::Opt(t) => ((**t).clone(), Type::Unit),
                        Type::Error => (Type::Error, Type::Error),
                        Type::Unknown => (Type::Unknown, Type::Unknown),
                        other => {
                            let o = other.clone();
                            self.diag(
                                MISMATCH,
                                format!(
                                    "`let … else` cần `Result[T, E]` hoặc `T?`, được `{}`",
                                    self.show(&o)
                                ),
                                init.span(),
                            );
                            (Type::Error, Type::Error)
                        }
                    },
                    None => (got.clone(), Type::Unit),
                };
                let declared = match ty {
                    Some(ann) => {
                        let raw = self.resolve_ann(ann, init.span());
                        // **ST-591 (VD-659)**: annot chứa generic (`Hop[T]`) chuẩn hoá như
                        // tham số (không `la_than`) để không rơi VS0403 khi đọc trường.
                        let ann = if self.la_than(&raw) {
                            raw
                        } else {
                            self.chuan(&raw)
                        };
                        self.coerce_cuoi(init, &declared, &ann, "khai báo `let`");
                        ann
                    }
                    None => declared,
                };
                // **VD-260**: pattern bác được (`Some`, `Ok`, literal, …) phải khớp theo **kiểu đầy
                // đủ** của giá trị (`T?`/`Result`), không phải kiểu đã bóc của `let … else`.
                // `let x = r else:` (tên trần) vẫn nhận kiểu đã bóc theo R3b.
                let pat_subj = if matches!(
                    pat,
                    vis_hir::hir::HPat::Bind { .. } | vis_hir::hir::HPat::Wild { .. }
                ) {
                    declared.clone()
                } else if else_.is_some() {
                    got.clone()
                } else {
                    declared.clone()
                };
                // **VD-259**: or-pattern trong `let` — kiểm theo use-set của thân hàm.
                let uses = self.fn_uses.clone();
                self.kiem_or_bind(pat, &pat_subj, &uses);
                // **VD-260**: `let` không có `else` chỉ nhận pattern **phủ hết**.
                if else_.is_none() {
                    self.kiem_let_phu_het(pat, &pat_subj);
                }
                // **VD-263**: ảnh chụp **trước** khi bind pattern — khối `else` phải được kiểm
                // bằng môi trường trước binding; tên pattern không sống trong `else`.
                // Chỉ chụp khi thật có `else` (không làm chậm mọi `let` thường).
                let truoc = else_.as_ref().map(|_| self.luu_env());
                let co_init = self.expr_co_gen(init);
                let rong_init = self.expr_rong_sym(init);
                // **ST-517 #245 R1 (p9)**: `let v = match/if …` — cờ arm-local đã
                // restore env, chuyển sang provenance của chính `v` để lần annot sau
                // (`let w: int = v`) còn thấy dấu bẩn.
                let arm_ban = std::mem::take(&mut self.arm_pat_ban);
                let pat_init = self.expr_pat_err(init)
                    || (matches!(
                        init,
                        vis_hir::hir::HExpr::If { .. } | vis_hir::hir::HExpr::Match { .. }
                    ) && arm_ban)
                    || (else_.is_some()
                        && ty.is_none()
                        && pat_subj.is_error_or_unknown()
                        && matches!(got, Type::Result(..) | Type::Opt(..)));
                self.bind_pat(pat, &pat_subj);
                self.dat_co_pat(pat, co_init);
                self.dat_rong_pat(pat, rong_init);
                self.dat_pat_err_pat(pat, pat_init);
                if let Some(e) = else_ {
                    if let Some(truoc) = truoc {
                        self.tra_env(truoc);
                    }
                    // Tên lỗi của `else` chỉ sống trong khối `else`.
                    if let Some(sym) = e.bind_sym {
                        let pat_e = loi.is_error_or_unknown()
                            && matches!(got, Type::Result(..) | Type::Opt(..));
                        self.set_ty(sym, loi);
                        self.set_gen(sym, co_init);
                        self.set_pat_err(sym, pat_e);
                    }
                    let _ = self.kiem_than_ngu_canh(&e.body, false);
                    // **VD-263**: khối `else` phải phân kỳ trên **mọi** nhánh; nếu rơi xuống cuối
                    // thì pattern không có giá trị và hai engine từng lệch nhau (`VS0501` ↔ `()`).
                    if !flow::than_luon_thoat(&e.body) {
                        self.diag(
                            ELSE_KHONG_THOAT,
                            "`let … else`: khối `else` phải thoát trên **mọi nhánh** \
                             (`return`/`break`/`continue`, hoặc `if`/`match` mọi nhánh thoát); \
                             nếu rơi xuống cuối, biến của pattern không có giá trị (VD-263)",
                            e.span,
                        );
                    }
                    // Trả binding của nhánh khớp để các câu sau không báo `VS0301` oan khi
                    // chính khối `else` đã bị từ chối.
                    self.bind_pat(pat, &pat_subj);
                    self.dat_co_pat(pat, co_init);
                    self.dat_rong_pat(pat, rong_init);
                    self.dat_pat_err_pat(pat, pat_init);
                }
                Type::Unit
            }
            HStmt::Var {
                name,
                span,
                sym,
                ty,
                init,
                ..
            } => {
                let got = self.kiem_expr(init);
                let declared = match ty {
                    Some(ann) => {
                        let raw = self.resolve_ann(ann, init.span());
                        let ann = if self.la_than(&raw) {
                            raw
                        } else {
                            self.chuan(&raw)
                        };
                        self.coerce_cuoi(init, &got, &ann, "khai báo `var`");
                        ann
                    }
                    None => got,
                };
                let _ = name;
                let co_init = self.expr_co_gen(init);
                let rong_init = self.expr_rong_sym(init);
                // **ST-517 #245 R1 (p9)**: như nhánh `let` — `var v = match/if …` giữ
                // provenance bẩn cho các lần gán/annot sau.
                let arm_ban = std::mem::take(&mut self.arm_pat_ban);
                let pat_init = self.expr_pat_err(init)
                    || (matches!(
                        init,
                        vis_hir::hir::HExpr::If { .. } | vis_hir::hir::HExpr::Match { .. }
                    ) && arm_ban);
                self.set_ty(*sym, declared);
                self.set_gen(*sym, co_init);
                self.set_rong(*sym, rong_init);
                self.set_pat_err(*sym, pat_init);
                self.set_mutable(*sym);
                let _ = span;
                Type::Unit
            }
            HStmt::Assign {
                target,
                op,
                value,
                span,
            } => {
                // **#224(P) B9**: cập nhật cờ provenance theo giá trị gán mới — tính
                // TRƯỚC khi ghi (capture-before-write) và đặt trước nhánh bỏ qua
                // thân method (nếu không nằm ở đây thì idempotent hai lượt vẫn đúng
                // vì helper thuần đọc; đặt trước để lượt method cũng ghi).
                if matches!(*op, vis_hir::hir::AssignOp::Set) {
                    if let HExpr::Var { sym: Some(id), .. } = target {
                        let co = self.expr_co_gen(value);
                        let rong = self.expr_rong_sym(value);
                        let pat = self.expr_pat_err(value);
                        self.set_gen(*id, co);
                        self.set_rong(*id, rong);
                        self.set_pat_err(*id, pat);
                    }
                }
                // **VD-262**: thân phương thức — đích gán đã do `kiem_impl` (lượt khai báo) kiểm;
                // ở đây chỉ kiểm biểu thức (bắt tên lạ) để không báo trùng.
                if self.bo_qua_gan_pt {
                    self.kiem_expr(target);
                    self.kiem_expr(value);
                    return Type::Unit;
                }
                let wanted = self.kiem_dich(target, *op);
                let got = self.kiem_expr(value);
                let _ = span;
                match op {
                    vis_hir::hir::AssignOp::Set => {
                        self.coerce_cuoi(value, &got, &wanted, "gán");
                    }
                    _ => {
                        // `+=` … ⇒ kiểm như `target + value` rồi ép về kiểu đích.
                        let op2 = match op {
                            vis_hir::hir::AssignOp::Add => vis_hir::hir::BinOp::Add,
                            vis_hir::hir::AssignOp::Sub => vis_hir::hir::BinOp::Sub,
                            vis_hir::hir::AssignOp::Mul => vis_hir::hir::BinOp::Mul,
                            vis_hir::hir::AssignOp::Div => vis_hir::hir::BinOp::Div,
                            // **R7-fix (VD-178)**: `//=` kiểm như `//` (trước đây rơi vào `%`).
                            vis_hir::hir::AssignOp::FloorDiv => vis_hir::hir::BinOp::FloorDiv,
                            _ => vis_hir::hir::BinOp::Rem,
                        };
                        let v_lit = vd238::is_int_lit(value);
                        if let Some(res) = num::so_hoc(op2, &wanted, &got, false, v_lit) {
                            self.coerce(&res, &wanted, value.span(), "gán ghép");
                        } else if op2 == vis_hir::hir::BinOp::FloorDiv {
                            // **R7-fix (VD-178)**: `//=` chỉ có cho `int` — kiểu khác ⇒ `VS0414`.
                            self.diag(
                                TOAN_TU,
                                format!(
                                    "`//=` không hỗ trợ cho `{}` và `{}` (chỉ `int`)",
                                    self.show(&wanted),
                                    self.show(&got)
                                ),
                                value.span(),
                            );
                        } else {
                            self.coerce_e(value, &got, &wanted, "gán ghép");
                        }
                    }
                }
                Type::Unit
            }
            HStmt::Expr(e) => self.kiem_expr(e),
            HStmt::If {
                cond,
                then,
                elifs,
                else_,
                span,
            } => {
                // VD-47: `if` ở vị trí câu lệnh **vẫn cho giá trị** (`if x: 1 else: 2` là `int`);
                // không có `else` ⇒ `()`. **VD-259**: ngữ cảnh giá trị do `flow.rs` quyết định.
                self.kiem_if_stmt(cond, then, elifs, else_.as_deref(), *span)
            }
            HStmt::For {
                pat, iter, body, ..
            } => {
                let it = self.kiem_expr(iter);
                let elem = self.elem_of_iter(&it, iter.span());
                // **VD-260**: binding của `for` chỉ sống trong vòng; pattern bác được ⇒ từ chối.
                let snap = self.luu_env();
                // **VD-259**: or-pattern trong `for` — use-set là thân vòng lặp.
                let uses = pat::than_uses(body);
                self.kiem_or_bind(pat, &elem, &uses);
                self.kiem_for_phu_het(pat, &elem);
                let co_iter = self.expr_co_gen(iter);
                let rong_iter = self.expr_rong_sym(iter);
                let pat_iter = self.expr_pat_err(iter);
                self.bind_pat(pat, &elem);
                self.dat_co_pat(pat, co_iter);
                self.dat_rong_pat(pat, rong_iter);
                self.dat_pat_err_pat(pat, pat_iter);
                // ST-13b (mục 3): thân vòng lặp **bỏ** giá trị cuối, không ép `unit`.
                self.loop_depth += 1;
                self.kiem_than_bo(body);
                self.loop_depth -= 1;
                self.tra_env(snap);
                Type::Unit
            }
            HStmt::While { cond, body, .. } => {
                // **ST-226 (R18b)**: `while let` dùng chung `kiem_cond` với `if let`.
                let snap = self.luu_env();
                self.loop_depth += 1;
                self.kiem_cond(cond, body);
                self.kiem_than_bo(body);
                self.loop_depth -= 1;
                self.tra_env(snap);
                Type::Unit
            }
            HStmt::Loop { body, .. } => {
                self.loop_depth += 1;
                self.kiem_than_bo(body);
                self.loop_depth -= 1;
                Type::Unit
            }
            HStmt::Scope { body, .. } => {
                // ST-13b (mục 3): `scope` **cho giá trị khối** — thống nhất với interp.
                // **VD-259**: câu cuối chỉ ở vị trí cần giá trị khi chính `scope` đang ở đó.
                let value = self.in_value;
                self.kiem_than_ngu_canh(body, value)
            }
            HStmt::Return { value, span } => {
                let want = self.cur_ret.clone().unwrap_or(Type::Error);
                match value {
                    Some(e) => {
                        let t = self.kiem_expr(e);
                        // **VD-238** (giữ) + **VD-241 §7**: `None` trả về hợp lệ khi kiểu đích **ngoài cùng** là `Option`.
                        if vd238::la_none_bare(e) && !vd238::la_none_dich_opt(&want) {
                            self.diag(
                                MISMATCH,
                                format!(
                                    "`return`: `None` chỉ hợp lệ ở `T?`, được `{}` (VD-238)",
                                    self.types.show(&want)
                                ),
                                *span,
                            );
                        } else if !want.is_error() {
                            let dest_raw = self.cur_ret_raw.clone();
                            self.coerce_e_dest_cuoi(
                                e,
                                &t,
                                &want,
                                dest_raw.as_ref(),
                                "`return`",
                                None,
                                None,
                            );
                        }
                    }
                    None => {
                        if !want.is_error() && want != Type::Unit {
                            self.coerce(&Type::Unit, &want, *span, "`return`");
                        }
                    }
                }
                // ST-13b (mục 1): `return` **phân kỳ** — kiểu `never`, nhận mọi kiểu trả về.
                Type::Never
            }
            HStmt::Break { span } | HStmt::Continue { span } => {
                // **VD-259**: chỉ trong vòng lặp cùng hàm + ở vị trí câu lệnh (`flow.rs`).
                self.kiem_nhay(matches!(s, HStmt::Break { .. }), *span)
            }
            HStmt::Match {
                subject,
                arms,
                span,
            } => {
                let subj = self.kiem_expr(subject);
                let co_subj = self.expr_co_gen(subject);
                let rong_subj = self.expr_rong_sym(subject);
                let pat_subj = self.expr_pat_err(subject);
                let value = self.in_value;
                let mut acc: Option<Type> = None;
                let mut arm_pat_ban = false;
                for arm in arms {
                    // **VD-260**: binding của mỗi nhánh `match` chỉ sống trong nhánh đó.
                    let snap = self.luu_env();
                    let uses = pat::arm_uses(arm.guard.as_ref(), &arm.body);
                    self.kiem_or_bind(&arm.pat, &subj, &uses); // ST-239 / VD-259
                    self.bind_pat(&arm.pat, &subj);
                    self.dat_co_pat(&arm.pat, co_subj);
                    self.dat_rong_pat(&arm.pat, rong_subj);
                    self.dat_pat_err_pat(&arm.pat, pat_subj);
                    if let Some(g) = &arm.guard {
                        let gt = self.kiem_expr(g);
                        self.coerce(&gt, &Type::Bool, g.span(), "guard `if`");
                    }
                    // **VD-259**: thân nhánh chỉ ở vị trí cần giá trị khi `match` đang ở đó.
                    let t = self.kiem_than_ngu_canh(&arm.body, value);
                    arm_pat_ban |= self.cuoi_pat_err | std::mem::take(&mut self.arm_pat_ban);
                    self.tra_env(snap);
                    match &mut acc {
                        None => acc = Some(t),
                        Some(a) => self.unify_branch(a, &t, arm.span),
                    }
                }
                self.xet_het(&subj, Some(subject), arms, *span);
                self.arm_pat_ban = arm_pat_ban;
                // VD-47: `match` ở vị trí câu lệnh vẫn cho giá trị (hợp nhất các arm).
                acc.unwrap_or(Type::Unit)
            }
            HStmt::Block { body, .. } => {
                // VD-47: khối con ở đuôi **cho giá trị** của nó.
                // **VD-259**: chỉ khi chính khối đang ở vị trí cần giá trị.
                let value = self.in_value;
                self.kiem_than_ngu_canh(body, value)
            }
        }
    }

    /// Kiểm thân khối **bỏ giá trị cuối** (vòng lặp — ST-13b mục 3).
    pub(crate) fn kiem_than_bo(&mut self, body: &[HStmt]) {
        let _ = self.kiem_than_ngu_canh(body, false);
    }
}

/// **ST-316b (`#186`)** — đánh dấu mọi `sym` do pattern của `let` cấp tệp ràng buộc.
fn ghi_nhan_let_cap_tep(pat: &HPat, ra: &mut [bool]) {
    match pat {
        HPat::Bind { sym, .. } => {
            if let Some(slot) = ra.get_mut(*sym as usize) {
                *slot = true;
            }
        }
        HPat::Ctor { args, .. } | HPat::Tuple { items: args, .. } => {
            for p in args {
                ghi_nhan_let_cap_tep(p, ra);
            }
        }
        HPat::List { items, rest, .. } => {
            for p in items {
                ghi_nhan_let_cap_tep(p, ra);
            }
            if let Some(r) = rest {
                ghi_nhan_let_cap_tep(r, ra);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, p) in fields {
                if let Some(p) = p {
                    ghi_nhan_let_cap_tep(p, ra);
                }
            }
        }
        HPat::Range { lo, hi, .. } => {
            for p in [lo, hi].into_iter().flatten() {
                ghi_nhan_let_cap_tep(p, ra);
            }
        }
        HPat::Or { alts, .. } => {
            for p in alts {
                ghi_nhan_let_cap_tep(p, ra);
            }
        }
        HPat::Wild { .. } | HPat::Lit { .. } | HPat::Rest { .. } => {}
    }
}
