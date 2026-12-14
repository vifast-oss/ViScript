// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-868 (VD-894)** — phân giải namespace / `from ... use` trong tầng hạ.
//!
//! Mọi `use` trong Module v2 ràng đúng một namespace (mặc định đoạn cuối đường dẫn hoặc `as`);
//! `from <mod> use <item> [as local]` nhập chọn lọc một tên gọi trần. Tệp này gom toàn bộ phép
//! tra cứu đó để `co_so`, `expr`, `kieu`, `goi` dùng chung và không phình các tệp chính.

use super::*;
use vis_hir::symbols::Visibility;

impl<'a> Lowerer<'a> {
    pub(crate) fn ns_target(&self, alias: &str) -> Option<&ImportTarget> {
        self.opts
            .ns_imports
            .iter()
            .find(|n| n.alias == alias)
            .map(|n| &n.target)
    }

    pub(crate) fn nhap_from(&self, name: &str) -> Option<&FromImport> {
        self.opts.from_imports.iter().find(|f| f.local == name)
    }

    pub(crate) fn exports_cua(&self, m: u16) -> Option<&ModExports> {
        self.opts.exports.iter().find(|e| e.mod_id == m)
    }

    /// Tên có phải namespace module đã `use` không (để cảnh báo `VS0211` / báo gọi trần).
    pub(crate) fn la_ns_alias(&self, name: &str) -> bool {
        self.ns_target(name).is_some()
    }

    /// **ST-869 (VD-894)**: `pub(test)` chỉ thấy trong `test fn` / `vis test` cục bộ, không
    /// bao giờ qua `pkg.*`.
    pub(crate) fn test_only_duoc_thay(&self, from_pkg: bool) -> bool {
        !from_pkg && (self.trong_test || self.opts.cho_pub_test)
    }

    /// **ST-872**: đường dẫn pattern newtype (`Email` hoặc `u.Email`) có phải newtype nhập
    /// được thấy trong ngữ cảnh hiện tại không (tôn trọng `pub(test)` của namespace).
    pub(crate) fn la_newtype_pattern(&self, path: &[String]) -> bool {
        match path {
            [n] => self.newtypes.iter().any(|(x, _)| x == n),
            [alias, member] => {
                let Some(ns) = self.opts.ns_imports.iter().find(|n| &n.alias == alias) else {
                    return false;
                };
                if !self.xuat_duoc_thay(&ns.target, member, ns.from_pkg) {
                    return false;
                }
                let ten = format!("{alias}.{member}");
                self.newtypes.iter().any(|(x, _)| x == &ten)
            }
            _ => false,
        }
    }

    /// **ST-869 (VD-894)**: trait nhập từ module khác là `pub(test)` và bị ẩn ở ngữ cảnh hiện tại.
    pub(crate) fn trait_bi_an(&self, name: &str) -> bool {
        self.traits_ngoai
            .iter()
            .any(|t| t.name == name && t.test_only && !self.test_only_duoc_thay(t.from_pkg))
    }

    /// Quyền thấy ký hiệu `sym` của module đích từ tệp hiện tại.
    pub(crate) fn thay_sym_module(&self, target: &ImportTarget, sym: u32, from_pkg: bool) -> bool {
        let ImportTarget::Mod(m) = target else {
            return true;
        };
        let i = sym as usize;
        let mh = self.symbols.mod_of.get(i).copied().unwrap_or(u16::MAX);
        if mh == u16::MAX || mh == self.opts.mod_id || *m == self.opts.mod_id {
            return true;
        }
        match self.symbols.visibility_of(i) {
            Visibility::Public => true,
            Visibility::TestOnly => self.test_only_duoc_thay(from_pkg),
            Visibility::Private => false,
        }
    }

    /// **ST-869 (VD-894)**: kiểu/trait xuất `name` của `target` có được thấy không.
    fn xuat_duoc_thay(&self, target: &ImportTarget, name: &str, from_pkg: bool) -> bool {
        let ImportTarget::Mod(m) = target else {
            return true;
        };
        match self.symbols.find_in_mod(*m, name) {
            Some(sym) => self.thay_sym_module(target, sym, from_pkg),
            None => true,
        }
    }

    /// Tìm ký hiệu cấp tệp `name` trong module đích theo phép kiểm visibility.
    fn sym_xuat(&self, target: &ImportTarget, name: &str, from_pkg: bool) -> Option<u32> {
        let ImportTarget::Mod(m) = target else {
            return None;
        };
        let sym = self.symbols.find_in_mod(*m, name)?;
        if self.thay_sym_module(target, sym, from_pkg) {
            Some(sym)
        } else {
            None
        }
    }

    /// Tra kiểu xuất của module đích (dùng cho `ns.Type` / `from ... use Type`).
    pub(crate) fn kieu_xuat(&self, target: &ImportTarget, name: &str) -> Option<Type> {
        match target {
            ImportTarget::Mod(m) => self.exports_cua(*m).and_then(|e| {
                e.types
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, t)| t.clone())
            }),
            ImportTarget::Std(m) => {
                if m != "sqlite" {
                    return None;
                }
                let id_e = self
                    .enum_names
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, id)| Type::Enum(*id));
                id_e.or_else(|| {
                    self.rec_names
                        .iter()
                        .find(|(n, _)| n == name)
                        .map(|(_, id)| Type::Record(*id))
                })
            }
        }
    }

    /// Phân giải `ns.Type` (tên có dấu chấm) ở vị trí chú thích kiểu.
    pub(crate) fn ns_qualified_type(
        &mut self,
        name: &str,
        args: Vec<Type>,
        span: Span,
    ) -> Option<Type> {
        let (alias, member) = name.split_once('.')?;
        let ns = self
            .opts
            .ns_imports
            .iter()
            .find(|n| n.alias == alias)?
            .clone();
        let target = ns.target.clone();
        if !self.xuat_duoc_thay(&target, member, ns.from_pkg) {
            self.diag(
                &NAME_CODES[0],
                format!(
                    "mục `{member}` là `pub(test)` — chỉ dùng trong `test fn`/`vis test` cục bộ, không thấy ở mã sản phẩm"
                ),
                span,
            );
            return Some(Type::Error);
        }
        let t = self.kieu_xuat(&target, member)?;
        let kq = match t {
            Type::Record(id) => {
                if args.is_empty() {
                    Type::Record(id)
                } else {
                    self.inst_rec(member, id, args)
                        .map(Type::Record)
                        .unwrap_or(Type::Record(id))
                }
            }
            Type::Enum(id) => {
                if args.is_empty() {
                    Type::Enum(id)
                } else {
                    self.inst_enum(member, id, args)
                        .map(Type::Enum)
                        .unwrap_or(Type::Enum(id))
                }
            }
            other => other,
        };
        let _ = span;
        Some(kq)
    }

    /// Tìm `RecId`/`EnumId` của tên kiểu (chấp nhận tên trần trong tệp hoặc `alias.Type`).
    pub(crate) fn rec_ten(&self, name: &str) -> Option<RecId> {
        if let Some((_, id)) = self.rec_names.iter().find(|(n, _)| n == name) {
            return Some(*id);
        }
        let (alias, member) = name.split_once('.')?;
        let ns = self.opts.ns_imports.iter().find(|n| n.alias == alias)?;
        if !self.xuat_duoc_thay(&ns.target, member, ns.from_pkg) {
            return None;
        }
        match self.kieu_xuat(&ns.target, member)? {
            Type::Record(id) => Some(id),
            _ => None,
        }
    }

    pub(crate) fn enum_ten(&self, name: &str) -> Option<EnumId> {
        if let Some((_, id)) = self.enum_names.iter().find(|(n, _)| n == name) {
            return Some(*id);
        }
        let (alias, member) = name.split_once('.')?;
        let ns = self.opts.ns_imports.iter().find(|n| n.alias == alias)?;
        if !self.xuat_duoc_thay(&ns.target, member, ns.from_pkg) {
            return None;
        }
        match self.kieu_xuat(&ns.target, member)? {
            Type::Enum(id) => Some(id),
            _ => None,
        }
    }

    /// Nhập chọn lọc `from ... use item`: trả biểu thức tên đã ràng buộc (giá trị/hàm/hằng/kiểu).
    pub(crate) fn expr_nhap_from(&mut self, name: &str, span: Span) -> Option<HExpr> {
        let fi = self.nhap_from(name)?.clone();
        match &fi.target {
            ImportTarget::Mod(m) => {
                // Kiểu (record/enum) vẫn giữ symbol của module đích để ctor/pattern hoạt động.
                let sym = self.sym_xuat(&fi.target, &fi.item, fi.from_pkg)?;
                let _ = m;
                Some(HExpr::Var {
                    name: fi.local.clone(),
                    sym: Some(sym),
                    span,
                })
            }
            ImportTarget::Std(sm) => {
                if sm == "sqlite" && matches!(fi.item.as_str(), "SqlValue" | "RowSet") {
                    return None;
                }
                let full = format!("{sm}.{}", fi.item);
                if vis_hir::stdlib::la_std(&full) || vis_hir::stdlib::hoan(&full) {
                    Some(HExpr::Var {
                        name: format!("std.{full}"),
                        sym: None,
                        span,
                    })
                } else {
                    None
                }
            }
        }
    }

    /// Phân giải `alias.member` trong biểu thức. Trả `None` khi không phải namespace alias.
    pub(crate) fn ns_member_expr(
        &mut self,
        alias: &str,
        member: &str,
        base_span: Span,
        name_span: Span,
        span: Span,
    ) -> Option<HExpr> {
        let ns = self
            .opts
            .ns_imports
            .iter()
            .find(|n| n.alias == alias)?
            .clone();
        match &ns.target {
            ImportTarget::Mod(m) => {
                let xuat_type = self
                    .exports_cua(*m)
                    .is_some_and(|e| e.types.iter().any(|(n, _)| n == member))
                    && self.xuat_duoc_thay(&ns.target, member, ns.from_pkg);
                if xuat_type {
                    let sym = self.symbols.find_in_mod(*m, member);
                    return Some(HExpr::Var {
                        name: format!("{alias}.{member}"),
                        sym,
                        span: name_span,
                    });
                }
                if self.sym_xuat(&ns.target, member, ns.from_pkg).is_some() {
                    let sym = self.sym_xuat(&ns.target, member, ns.from_pkg);
                    return Some(HExpr::Var {
                        name: member.to_string(),
                        sym,
                        span: name_span,
                    });
                }
                if self.xuat_duoc_thay(&ns.target, member, ns.from_pkg) {
                    if let Some(t) = self.kieu_xuat(&ns.target, member) {
                        if matches!(t, Type::Record(_) | Type::Enum(_)) {
                            let sym = self.symbols.find_in_mod(*m, member);
                            return Some(HExpr::Var {
                                name: format!("{alias}.{member}"),
                                sym,
                                span: name_span,
                            });
                        }
                    }
                }
                let duong = self
                    .symbols
                    .mods
                    .get(*m as usize)
                    .map(|x| x.path.clone())
                    .unwrap_or_default();
                let chi_test = self.symbols.find_in_mod(*m, member).is_some_and(|sym| {
                    self.symbols.visibility_of(sym as usize) == Visibility::TestOnly
                        && !self.test_only_duoc_thay(ns.from_pkg)
                });
                let msg = if chi_test {
                    format!(
                        "mục `{member}` là `pub(test)` — chỉ dùng trong `test fn`/`vis test` cục bộ, không thấy ở mã sản phẩm"
                    )
                } else {
                    format!(
                        "module `{alias}` ({duong}) không có mục `{member}` hoặc mục không `pub`"
                    )
                };
                self.diag(&NAME_CODES[0], msg, name_span);
                Some(HExpr::Error { span })
            }
            ImportTarget::Std(sm) => {
                let base = HExpr::Var {
                    name: sm.clone(),
                    sym: None,
                    span: base_span,
                };
                Some(HExpr::Field {
                    base: Box::new(base),
                    name: member.to_string(),
                    optional: false,
                    span,
                    name_span,
                })
            }
        }
    }

    /// **ST-868** — kiểm trùng giữa `from ... use` với item cùng tệp / các `from` khác (`VS0302`).
    pub(crate) fn check_from_conflicts(&mut self) {
        let fis = self.opts.from_imports.clone();
        for (i, fi) in fis.iter().enumerate() {
            if let Some(_sym) = self.item_syms.get(&fi.local) {
                self.diag(
                    &NAME_CODES[1],
                    format!(
                        "khai báo trùng `{}`: item trong tệp đã dùng tên này và `from` cũng nhập — dùng `as` hoặc gọi qua namespace",
                        fi.local
                    ),
                    fi.span,
                );
                continue;
            }
            if let Some(prev) = fis[..i].iter().find(|p| p.local == fi.local) {
                if prev.target == fi.target && prev.item == fi.item {
                    self.diag(
                        &vis_diag::MODULE_CODES[2],
                        format!("trùng mục `{}` trong cùng `from` — bỏ bản lặp", fi.local),
                        fi.span,
                    );
                } else {
                    let (pl, pc) = self.pos(prev.span);
                    self.diag(
                        &NAME_CODES[1],
                        format!(
                            "khai báo trùng `{}` từ hai `from` khác nhau (đã nhập ở {pl}:{pc}) — dùng `as` hoặc gọi qua namespace",
                            fi.local
                        ),
                        fi.span,
                    );
                }
            }
        }
    }
}
