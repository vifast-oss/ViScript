// SPDX-License-Identifier: MIT OR Apache-2.0
//! **trait / `impl` / `derives`** (ST-29) — tách khỏi `lower.rs` cho luật R1 (≤ 1.500 dòng/tệp).
//!
//! Dispatch **tĩnh**: `x.m(…)` với `x` kiểu tĩnh `Record`/`Enum` ⇒ hạ thẳng `Call(impl_fn)` (chèn `self`
//! đầu) ⇒ interp và VM dùng **cùng HIR** (không bảng `impls`, không bump `VBC1`).
//! `derives Eq/Show/Json` = **kiểm + đăng ký**, ngữ nghĩa dùng cái có sẵn.
//!
//! **ST-318c** — tách tệp theo trách nhiệm (0 đổi hành vi/API): `kiem` (thu thập + kiểm),
//! `sinh` (sinh HIR cho `Eq/Show`), `json` (sinh `to_json`/`from_json`), `sieu` (siêu trait).

use super::{ImplDangKy, Lowerer};
use vis_hir::hir::{HExpr, HFn};
use vis_hir::ty::Type;
use vis_syntax::Node;

mod json;
mod kiem;
mod mo_rong;
mod sieu;
mod sinh;

/// Chữ ký một phương thức trait: `(tên, số tham số kể cả self, kiểu trả, kiểu từng
/// tham số kể cả self, có thân mặc định)` (ST-29).
pub type PhuongThucTrait = (String, usize, Type, Vec<Type>, bool, bool); // (..., co_than, is_async)

/// **ST-57 (VD-98 (1))** — chữ ký **công khai** của `trait`: dùng để **xuất qua module**
/// (`pub_traits`) và kiểm `impl`/siêu trait ở tệp khác. Thay tuple `ChuKyTrait` cũ (thêm
/// `supertraits`). `bodies` chỉ có với trait nhập từ module khác (loader điền từ HIR đã hạ);
/// trait nội tệp lấy thân từ kho `trait_defaults` của lowerer.
#[derive(Debug, Clone, PartialEq)]
pub struct TraitSig {
    pub name: String,
    /// Siêu trait khai `trait T: A, B:` — kiểm **một tầng** (VD-98 (2)).
    pub supertraits: Vec<String>,
    pub methods: Vec<PhuongThucTrait>,
    /// Thân mặc định đã hạ của trait nhập (chỉ method có thân), theo thứ tự khai báo.
    pub bodies: Vec<HFn>,
    /// **ST-880d (ADR-033)**: tầm nhìn hiệu lực tại module đang xuất trait.
    pub vis: vis_hir::symbols::Visibility,
    /// **ST-880d**: `true` khi ngữ cảnh nhập cùng gói (`ChuSoHuu`) — cần cho `Visibility::Package`.
    pub cung_goi: bool,
}

impl<'a> Lowerer<'a> {
    // ----- ST-29: trait / impl (dispatch tĩnh) -----

    /// Tên kiểu để tra `impl` (record/enum đã khai) — `None` nếu kiểu không phải record/enum.
    pub(crate) fn ten_kieu(&self, ty: &Type) -> Option<String> {
        match ty {
            Type::Record(id) => self
                .tbl
                .rec(*id)
                .and_then(|r| r.name.clone())
                .or_else(|| Some(ty.name())),
            Type::Enum(id) => self
                .tbl
                .enum_def(*id)
                .map(|e| e.name.clone())
                .or_else(|| Some(format!("enum#{}", id.0))),
            // **VD-270**: `impl Hop[T]` giữ kiểu nhận dạng `TypeRef` (đối số còn ký hiệu) —
            // vẫn phải quy về **tên kiểu gốc** để đăng ký/khớp dispatch với `Hop[int]`.
            // Chỉ nhận tên đã khai `type`/`enum`; `TypeRef{"T"}` (tham số kiểu) vẫn `None`.
            Type::TypeRef { name, .. }
                if self.rec_names.iter().any(|(n, _)| n == name)
                    || self.enum_names.iter().any(|(n, _)| n == name) =>
            {
                Some(name.clone())
            }
            _ => None,
        }
    }

    /// Tên chuẩn hoá để tra sổ toàn cục theo `(kiểu, method)` ở các điểm phát VS0302 lát 3:
    /// `ten_kieu` trước, rồi **match tường minh 11 nguyên thuỷ** mới gọi `ty.name()` —
    /// **không** `or_else(|| Some(ty.name()))` vô điều kiện (sẽ biến `TypeRef{"T"}` thành
    /// `"T"`, `Error` thành `"{error}"` — va chạm giả).
    pub(crate) fn ten_chuan(&self, ty: &Type) -> Option<String> {
        if let Some(t) = self.ten_kieu(ty) {
            return Some(t);
        }
        match ty {
            Type::Int
            | Type::Float
            | Type::Str
            | Type::Bool
            | Type::Bytes
            | Type::Path
            | Type::Char
            | Type::Size
            | Type::Duration
            | Type::Percent
            | Type::Unit => Some(ty.name()),
            _ => None,
        }
    }

    /// **Kiểu tĩnh** của một biểu thức đã hạ — chỉ dùng chú thích tường minh (không suy diễn).
    pub(crate) fn static_ty(&self, e: &HExpr) -> Option<Type> {
        match e {
            HExpr::Var { sym: Some(id), .. } => self
                .type_env
                .get(id)
                .filter(|t| !t.is_error())
                .cloned()
                .or_else(|| self.self_ty.get(id).cloned())
                .or_else(|| {
                    self.symbols
                        .get(*id)
                        .and_then(|s| s.ty.clone())
                        .filter(|t| !t.is_error())
                }),
            HExpr::Field {
                base,
                name,
                optional: false,
                ..
            } => match self.static_ty(base)? {
                Type::Record(id) => self.tbl.field(id, name).map(|f| f.ty.clone()),
                // **ST-808**: trường của `TypeRef{Box, [T]}` (như `self.val` trong `impl Box[T]`
                // hoặc `b.val` trong `fn f[T: Greet](b: Box[T])`) — tra `rec_tmpl` và thay theo
                // vị trí để `dispatch_tinh` thấy `TypeRef{T}` (đi đường CallMethod động + tyck)
                // thay vì báo oan VS0403 "kiểu không tĩnh".
                Type::TypeRef {
                    name: rname,
                    args: rargs,
                } if !rargs.is_empty() => {
                    let base_id = self.tbl.find_rec_base(&rname)?;
                    let rec = self.tbl.rec(base_id)?;
                    let idx = rec.fields.iter().position(|f| f.name == *name)?;
                    let (_, params, tmpl) = self
                        .rec_tmpl
                        .iter()
                        .find(|(n, _, _)| n == &rname)
                        .or_else(|| self.symbols.rec_tmpl.iter().find(|(n, _, _)| n == &rname))?;
                    if params.len() != rargs.len() || tmpl.len() != rec.fields.len() {
                        return None;
                    }
                    let bang: Vec<(String, Type)> = params.iter().cloned().zip(rargs).collect();
                    Some(crate::tyck::thay_gen(tmpl.get(idx)?, &bang))
                }
                _ => None,
            },
            // **VD-265**: đích `xs[i]` — phần tử `list`/`map` biết kiểu từ annot của `xs`.
            HExpr::Index { base, .. } => match self.static_ty(base)? {
                Type::List(e) => Some(*e),
                Type::Map(_, v) => Some(*v),
                _ => None,
            },
            // **VD-265**: kết quả gọi hàm/phương thức đã biết chữ ký (pre-pass) — nhờ vậy
            // `tao().lay(Box(v: 5))` / `tao() with f: Box(v: 5)` vẫn mang instantiation.
            HExpr::Call { callee, .. } => match &**callee {
                HExpr::Var { sym: Some(id), .. } => {
                    self.fn_ret
                        .get(id)
                        .cloned()
                        .or_else(|| match self.type_env.get(id) {
                            Some(Type::Fn(_, r)) => Some((**r).clone()),
                            _ => None,
                        })
                }
                HExpr::Field {
                    base,
                    name,
                    optional: false,
                    ..
                } => {
                    let ty = self.static_ty(base)?;
                    let sym = self.method_sym(&ty, name)?;
                    self.fn_ret.get(&sym).cloned()
                }
                _ => None,
            },
            // **ST-515 (#244)**: `spawn` gương arm `Call` (callee `Var` trong
            // `fn_ret`/Fn của `type_env`, phương thức qua `method_sym`) rồi
            // bọc `Task[ret]` — quy ước như `kieu_nut(Spawn)` phía tyck
            // (`hop_phantom.rs`). Thiếu nhánh này `await spawn …` lồng qua
            // container rớt tên bản ghi thành `{error}` (qua `Opt` thành
            // chối oan VS0412, sai kiểu-trả thành chấp nhận im lặng).
            // Callee `Lambda` cố ý không nhận: cú pháp spawn không tới được
            // HIR này và đối xứng arm `Call` (tyck cũng chỉ nhận `Var` async).
            HExpr::Spawn { callee, .. } => {
                let ret = match &**callee {
                    HExpr::Var { sym: Some(id), .. } => {
                        self.fn_ret
                            .get(id)
                            .cloned()
                            .or_else(|| match self.type_env.get(id) {
                                Some(Type::Fn(_, r)) => Some((**r).clone()),
                                _ => None,
                            })
                    }
                    HExpr::Field {
                        base,
                        name,
                        optional: false,
                        ..
                    } => {
                        let ty = self.static_ty(base)?;
                        let sym = self.method_sym(&ty, name)?;
                        self.fn_ret.get(&sym).cloned()
                    }
                    _ => None,
                }?;
                Some(Type::TypeRef {
                    name: "Task".into(),
                    args: vec![ret],
                })
            }
            // **ST-515 (#243)**: `await` lồng trong bản ghi phải giữ tên kiểu
            // trả của lời gọi async (quy ước như `kieu_nut` phía tyck: `Task[T]`
            // bóc một lớp, còn lại mang thẳng kiểu trả) — thiếu nhánh này trường
            // bản ghi rớt tên thành ẩn danh `{error}`.
            HExpr::Await { expr, .. } => match self.static_ty(expr)? {
                // `task` chữ thường: annot giữ nguyên ở lower (`lower/kieu.rs`
                // không có arm Task → TypeRef verbatim); tyck mới chuẩn hoá
                // "Task" ở `resolve_ann` (`tyck/hop.rs`). Spawn dựng luôn
                // "Task" viết hoa nên nhánh này chỉ ăn annot thường.
                Type::TypeRef { name, args }
                    if (name == "Task" || name == "task") && args.len() == 1 =>
                {
                    Some(args[0].clone())
                }
                t => Some(t),
            },
            HExpr::Lit { ty, .. }
            | HExpr::Record { ty, .. }
            | HExpr::EnumLit { ty, .. }
            | HExpr::Opt { ty, .. }
            | HExpr::Tuple { ty, .. } => Some(ty.clone()),
            _ => None,
        }
    }

    /// **VD-265** — sym phương thức `impl` khi kiểu bên nhận là `ty` và tên khớp **đúng một**
    /// impl (giống bộ lọc của [`Lowerer::dispatch_tinh`]).
    pub(crate) fn method_sym(&self, ty: &Type, name: &str) -> Option<u32> {
        let mut khop = self.khop_impl_ty(ty, name).into_iter();
        let first = khop.next()?;
        if khop.next().is_some() {
            None
        } else {
            Some(first)
        }
    }

    /// **ST-868 (VD-894)** — hai kiểu `impl` có cùng đích không: `Record`/`Enum` so **id**
    /// (cùng tên `Config` ở hai module là hai kiểu khác nhau); `TypeRef` generic so tên.
    pub(crate) fn cung_kieu_impl(&self, a: &Type, b: &Type) -> bool {
        match (a, b) {
            // **ST-871**: hai instantiation concrete khác đối số kiểu là hai kiểu khác nhau
            // (`Hop[int] ≠ Hop[str]`); bản khai báo gốc (không phải instantiation) vẫn khớp mọi
            // instantiation cùng họ như trước.
            (Type::Record(x), Type::Record(y)) => {
                if x == y {
                    true
                } else if self.tbl.rec_base_id(*x) != self.tbl.rec_base_id(*y) {
                    false
                } else {
                    !(self.tbl.rec_inst_of(*x).is_some() && self.tbl.rec_inst_of(*y).is_some())
                }
            }
            (Type::Enum(x), Type::Enum(y)) => {
                if x == y {
                    true
                } else if self.tbl.enum_base_id(*x) != self.tbl.enum_base_id(*y) {
                    false
                } else {
                    !(self.tbl.enum_inst_of(*x).is_some() && self.tbl.enum_inst_of(*y).is_some())
                }
            }
            (Type::TypeRef { name: n1, .. }, Type::TypeRef { name: n2, .. }) => n1 == n2,
            (Type::Record(_) | Type::Enum(_), Type::TypeRef { name, .. })
            | (Type::TypeRef { name, .. }, Type::Record(_) | Type::Enum(_)) => {
                self.ten_kieu(a).as_deref() == Some(name.as_str())
                    || self.ten_kieu(b).as_deref() == Some(name.as_str())
            }
            _ => {
                if a == b {
                    return true;
                }
                match (self.ten_kieu(a), self.ten_kieu(b)) {
                    (Some(x), Some(y)) => x == y,
                    _ => false,
                }
            }
        }
    }

    /// Như [`Self::khop_impl`] nhưng khóa theo **kiểu đích** (id `Record`/`Enum`) thay vì tên.
    pub(crate) fn khop_impl_ty(&self, ty: &Type, name: &str) -> Vec<u32> {
        let mut ra: Vec<u32> = self
            .impls
            .iter()
            .filter(|(t, n, _)| n == name && self.cung_kieu_impl(t, ty))
            .map(|(_, _, sym)| *sym)
            .collect();
        for r in &self.symbols.impls {
            if r.mod_id == self.opts.mod_id || r.method != name {
                continue;
            }
            if self.cung_kieu_impl(&r.ty, ty) {
                ra.push(r.sym);
            }
        }
        // **ST-871**: receiver là instantiation concrete ⇒ ưu tiên impl đúng id instantiation
        // (bản sinh concrete cho `derives`/impl chuyên biệt) hơn bản template `Hop[T]`.
        let exact: Vec<u32> = self
            .impls
            .iter()
            .filter(|(t, n, _)| n == name && t == ty)
            .map(|(_, _, sym)| *sym)
            .collect();
        let la_inst = matches!(ty, Type::Record(id) if self.tbl.rec_inst_of(*id).is_some())
            || matches!(ty, Type::Enum(id) if self.tbl.enum_inst_of(*id).is_some());
        if la_inst && !exact.is_empty() {
            return exact;
        }
        ra
    }

    /// **VD-270** — đăng ký một phương thức `impl` vào bảng **cục bộ** của tệp và bảng **chung**
    /// của đơn vị biên dịch (để module khác dispatch được). Bản ghi chung khử trùng theo
    /// `(module, sym)` — tệp bị hạ lại không nhân đôi.
    pub(crate) fn dang_ky_impl(
        &mut self,
        ty: &Type,
        method: &str,
        sym: u32,
        trait_name: Option<String>,
        la_mac_dinh: bool,
        la_derives: bool,
    ) {
        self.impls.push((ty.clone(), method.to_string(), sym));
        if self
            .symbols
            .impls
            .iter()
            .any(|r| r.sym == sym && r.mod_id == self.opts.mod_id)
        {
            return;
        }
        self.symbols.impls.push(ImplDangKy {
            ty: ty.clone(),
            method: method.to_string(),
            sym,
            mod_id: self.opts.mod_id,
            trait_name,
            la_mac_dinh,
            la_derives,
        });
    }

    /// Bản ghi **đầu** khớp `(ten, method)` trong sổ toàn cục `symbols.impls` (theo thứ tự
    /// đăng ký), trả bản **sở hữu** kèm `mod_id` — caller lấy dữ liệu ra rồi mới gọi
    /// `diag` (không giữ borrow vào sổ). Caveat first-match (xem checklist lát 3 §2.2).
    pub(crate) fn tim_cung_cap_ty(
        &self,
        ty: &Type,
        method: &str,
    ) -> Option<(Option<String>, bool, bool, u32, u16)> {
        self.symbols
            .impls
            .iter()
            .find(|r| r.method == method && self.cung_kieu_impl(&r.ty, ty))
            .map(|r| {
                (
                    r.trait_name.clone(),
                    r.la_mac_dinh,
                    r.la_derives,
                    r.sym,
                    r.mod_id,
                )
            })
    }

    /// Cụm vị trí "(đã khai ở {dòng}:{cột})" cho bản ghi trước — **chỉ khi cùng module**
    /// (span của prior khác module là offset của tệp khác, `pos()` cho toạ độ vô nghĩa).
    pub(crate) fn vi_tri_khai(&self, sym_cu: u32, mod_cu: u16) -> String {
        if mod_cu != self.opts.mod_id {
            return String::new();
        }
        match self.symbols.get(sym_cu) {
            Some(sy) => {
                let (d, c) = self.pos(sy.span);
                format!(" (đã khai ở {d}:{c})")
            }
            None => String::new(),
        }
    }
}

/// Nguồn một lượt sinh `derives` (gói tham số cho [`Lowerer::sinh_derive`]).
pub(super) struct DeriveNguon<'n> {
    node: &'n Node,
    ty: Type,
    ten: String,
    derives: Vec<String>,
    truong: Vec<(String, Type)>,
    la_enum: bool,
}

/// Tham số một phương thức **sinh** (gói cho [`Lowerer::sinh_pt`]).
pub(super) struct PtSinh<'a> {
    ten: &'a str,
    ten_pt: &'a str,
    /// Trait nguồn: `Some("Show"/"Eq")` cho derives Show/Eq, `None` cho derives Json
    /// (lát 3: guard phát điểm C + giá trị `trait_name` ghi sổ).
    trait_: Option<&'a str>,
    ret: Type,
    tham: Vec<(&'a str, Type)>,
    span: vis_syntax::Span,
}
