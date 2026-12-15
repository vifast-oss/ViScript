// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-868 (VD-894)** — phân giải namespace / `from ... use` trong tầng hạ.
//! **ST-872b (VD-896)** — mở rộng chuỗi sub-namespace `pub use` nhiều tầng (`a.b.c.Item`),
//! item re-export qua facade và visibility `pub(test)` xuyên namespace.

use super::*;
use vis_hir::symbols::Visibility;

/// Đích đã đi qua đường dẫn namespace (kể cả các đoạn `pub use ./sub`).
struct DichNs {
    target: ImportTarget,
    from_pkg: bool,
    /// Đã đi qua ít nhất một sub-namespace re-export `pub use` ⇒ chỉ thấy mục `pub`.
    qua_pub_ns: bool,
}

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

    /// **ST-872b (VD-896)**: tra `segs` (bắt đầu bằng bí danh namespace đã `use`) qua các
    /// sub-namespace `pub use`; trả đích cuối + cờ visibility.
    fn ns_duong(&self, segs: &[String]) -> Option<DichNs> {
        let dau = segs.first()?;
        let ns = self.opts.ns_imports.iter().find(|n| &n.alias == dau)?;
        let mut dich = DichNs {
            target: ns.target.clone(),
            from_pkg: ns.from_pkg,
            qua_pub_ns: false,
        };
        for seg in &segs[1..] {
            let ImportTarget::Mod(m) = dich.target else {
                return None;
            };
            let ex = self.exports_cua(m)?;
            let (_, t) = ex.namespaces.iter().find(|(n, _)| n == seg)?;
            dich.target = t.clone();
            dich.qua_pub_ns = true;
        }
        Some(dich)
    }

    /// **ST-872b**: tìm ký hiệu xuất `name` của module `m` (ưu tiên bảng xuất kể cả re-export).
    pub(crate) fn xuat_item_mod(&self, m: u16, name: &str) -> Option<u32> {
        if let Some(ex) = self.exports_cua(m) {
            if let Some((_, s)) = ex.items.iter().find(|(n, _)| n == name) {
                return Some(*s);
            }
        }
        self.symbols.find_in_mod(m, name)
    }

    /// **ST-872b**: quyền thấy ký hiệu `sym` qua đường namespace `dich`.
    fn sym_duoc_thay_ns(&self, target: &ImportTarget, sym: u32, dich: &DichNs) -> bool {
        if dich.qua_pub_ns {
            return self.symbols.visibility_of(sym as usize) == Visibility::Public;
        }
        self.thay_sym_module(target, sym, dich.from_pkg)
    }

    /// Quyền thấy kiểu/trait tên `name` của đích `dich` (kiểm ký hiệu nếu có).
    fn ten_xuat_duoc_thay(&self, dich: &DichNs, name: &str) -> bool {
        if let ImportTarget::Mod(m) = &dich.target {
            if let Some(sym) = self.xuat_item_mod(*m, name) {
                return self.sym_duoc_thay_ns(&dich.target, sym, dich);
            }
        }
        true
    }

    /// **ST-869 (VD-894)**: `pub(test)` chỉ thấy trong `test fn` / `vis test` cục bộ, không
    /// bao giờ qua `pkg.*`.
    pub(crate) fn la_newtype_pattern(&self, path: &[String]) -> bool {
        if path.len() == 1 {
            return self.newtypes.iter().any(|(x, _)| x == &path[0]);
        }
        if path.is_empty() {
            return false;
        }
        let joined = path.join(".");
        if self.newtypes.iter().any(|(x, _)| x == &joined) {
            return true;
        }
        let Some(dich) = self.ns_duong(&path[..path.len() - 1]) else {
            return false;
        };
        let ImportTarget::Mod(m) = &dich.target else {
            return false;
        };
        let last = &path[path.len() - 1];
        let co_newtype = self
            .exports_cua(*m)
            .is_some_and(|e| e.newtypes.iter().any(|n| n == last));
        co_newtype && self.ten_xuat_duoc_thay(&dich, last)
    }

    /// **ST-872b**: tên trong biểu thức có phải newtype (kể cả đường dẫn namespace nhiều tầng).
    pub(crate) fn la_newtype_name(&self, name: &str) -> bool {
        if self.newtypes.iter().any(|(x, _)| x == name) {
            return true;
        }
        if !name.contains('.') {
            return false;
        }
        let path: Vec<String> = name.split('.').map(str::to_string).collect();
        self.la_newtype_pattern(&path)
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

    /// Tìm ký hiệu cấp tệp `name` trong module đích theo phép kiểm visibility.
    fn sym_xuat(&self, target: &ImportTarget, name: &str, from_pkg: bool) -> Option<u32> {
        let ImportTarget::Mod(m) = target else {
            return None;
        };
        let sym = self.xuat_item_mod(*m, name)?;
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

    /// Phân giải `a.b.Type` / `a.Type` (nhiều đoạn) ở vị trí chú thích kiểu.
    pub(crate) fn ns_qualified_type(
        &mut self,
        name: &str,
        args: Vec<Type>,
        span: Span,
    ) -> Option<Type> {
        let segs: Vec<String> = name.split('.').map(str::to_string).collect();
        if segs.len() < 2 {
            return None;
        }
        if !self.la_ns_alias(&segs[0]) {
            return None;
        }
        let dich = self.ns_duong(&segs[..segs.len() - 1])?;
        let last = segs[segs.len() - 1].clone();
        if let ImportTarget::Mod(m) = &dich.target {
            if let Some(sym) = self.xuat_item_mod(*m, &last) {
                if !self.sym_duoc_thay_ns(&dich.target, sym, &dich) {
                    let msg = if self.symbols.visibility_of(sym as usize) == Visibility::TestOnly {
                        format!(
                            "mục `{last}` là `pub(test)` — chỉ dùng trong `test fn`/`vis test` cục bộ, không thấy ở mã sản phẩm"
                        )
                    } else {
                        format!(
                            "mục `{last}` không phải `pub` hoặc không xuất hiện ở namespace này"
                        )
                    };
                    self.diag(&NAME_CODES[0], msg, span);
                    return Some(Type::Error);
                }
            }
        }
        let t = self.kieu_xuat(&dich.target, &last)?;
        let kq = match t {
            Type::Record(id) => {
                if args.is_empty() {
                    Type::Record(id)
                } else {
                    self.inst_rec(&last, id, args)
                        .map(Type::Record)
                        .unwrap_or(Type::Record(id))
                }
            }
            Type::Enum(id) => {
                if args.is_empty() {
                    Type::Enum(id)
                } else {
                    self.inst_enum(&last, id, args)
                        .map(Type::Enum)
                        .unwrap_or(Type::Enum(id))
                }
            }
            other => other,
        };
        let _ = span;
        Some(kq)
    }

    /// Tìm `RecId`/`EnumId` của tên kiểu (chấp nhận tên trần trong tệp hoặc `a.b.Type`).
    pub(crate) fn rec_ten(&self, name: &str) -> Option<RecId> {
        if let Some((_, id)) = self.rec_names.iter().find(|(n, _)| n == name) {
            return Some(*id);
        }
        if !name.contains('.') {
            return None;
        }
        let segs: Vec<String> = name.split('.').map(str::to_string).collect();
        let dich = self.ns_duong(&segs[..segs.len() - 1])?;
        let last = &segs[segs.len() - 1];
        if !self.ten_xuat_duoc_thay(&dich, last) {
            return None;
        }
        match self.kieu_xuat(&dich.target, last)? {
            Type::Record(id) => Some(id),
            _ => None,
        }
    }

    pub(crate) fn enum_ten(&self, name: &str) -> Option<EnumId> {
        if let Some((_, id)) = self.enum_names.iter().find(|(n, _)| n == name) {
            return Some(*id);
        }
        if !name.contains('.') {
            return None;
        }
        let segs: Vec<String> = name.split('.').map(str::to_string).collect();
        let dich = self.ns_duong(&segs[..segs.len() - 1])?;
        let last = &segs[segs.len() - 1];
        if !self.ten_xuat_duoc_thay(&dich, last) {
            return None;
        }
        match self.kieu_xuat(&dich.target, last)? {
            Type::Enum(id) => Some(id),
            _ => None,
        }
    }

    /// Nhập chọn lọc `from ... use item`: trả biểu thức tên đã ràng buộc (giá trị/hàm/hằng/kiểu).
    pub(crate) fn expr_nhap_from(&mut self, name: &str, span: Span) -> Option<HExpr> {
        let fi = self.nhap_from(name)?.clone();
        match &fi.target {
            ImportTarget::Mod(m) => {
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

    /// **ST-872b**: phân giải `a.b.c.member` trong biểu thức. `path` gồm cả bí danh gốc.
    /// Trả `None` khi tiền tố không phải chuỗi namespace (để tầng hạ Field xử lý bình thường).
    pub(crate) fn ns_member_path_expr(
        &mut self,
        path: &[(String, Span)],
        span: Span,
    ) -> Option<HExpr> {
        if path.len() < 2 {
            return None;
        }
        let first = &path[0].0;
        if !self.la_ns_alias(first) {
            return None;
        }
        let names: Vec<String> = path.iter().map(|(n, _)| n.clone()).collect();
        let (_, name_span) = *path.last()?;
        let last = names[names.len() - 1].clone();
        let dich = if path.len() == 2 {
            self.ns_duong(&names[..1])?
        } else {
            self.ns_duong(&names[..names.len() - 1])?
        };
        let base_span = path[0].1;
        match &dich.target {
            ImportTarget::Mod(m) => {
                let m = *m;
                let duong = self
                    .symbols
                    .mods
                    .get(m as usize)
                    .map(|x| x.path.clone())
                    .unwrap_or_default();
                let sym_opt = self.xuat_item_mod(m, &last);
                let xuat_type = self
                    .exports_cua(m)
                    .is_some_and(|e| e.types.iter().any(|(n, _)| n == &last));
                if let Some(sym) = sym_opt {
                    if !self.sym_duoc_thay_ns(&dich.target, sym, &dich) {
                        let vis = self.symbols.visibility_of(sym as usize);
                        let msg = if vis == Visibility::TestOnly {
                            format!(
                                "mục `{last}` là `pub(test)` — chỉ dùng trong `test fn`/`vis test` cục bộ, không thấy ở mã sản phẩm"
                            )
                        } else {
                            format!(
                                "module `{first}` ({duong}) không có mục `{last}` hoặc mục không `pub`"
                            )
                        };
                        self.diag(&NAME_CODES[0], msg, name_span);
                        return Some(HExpr::Error { span });
                    }
                    if xuat_type {
                        return Some(HExpr::Var {
                            name: names.join("."),
                            sym: Some(sym),
                            span: name_span,
                        });
                    }
                    return Some(HExpr::Var {
                        name: last,
                        sym: Some(sym),
                        span: name_span,
                    });
                }
                if xuat_type && self.ten_xuat_duoc_thay(&dich, &last) {
                    return Some(HExpr::Var {
                        name: names.join("."),
                        sym: None,
                        span: name_span,
                    });
                }
                let chi_test = self.xuat_item_mod(m, &last).is_some_and(|sym| {
                    self.symbols.visibility_of(sym as usize) == Visibility::TestOnly
                        && !self.sym_duoc_thay_ns(&dich.target, sym, &dich)
                });
                let msg = if chi_test {
                    format!(
                        "mục `{last}` là `pub(test)` — chỉ dùng trong `test fn`/`vis test` cục bộ, không thấy ở mã sản phẩm"
                    )
                } else {
                    format!("module `{first}` ({duong}) không có mục `{last}` hoặc mục không `pub`")
                };
                self.diag(&NAME_CODES[0], msg, name_span);
                Some(HExpr::Error { span })
            }
            ImportTarget::Std(sm) => {
                if path.len() != 2 {
                    return None;
                }
                let base = HExpr::Var {
                    name: sm.clone(),
                    sym: None,
                    span: base_span,
                };
                Some(HExpr::Field {
                    base: Box::new(base),
                    name: last,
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
                        &NAME_CODES[1],
                        format!(
                            "khai báo trùng facade `{}` — hai `from` cùng đích; bỏ bản lặp",
                            fi.local
                        ),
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
        // **ST-872b (VD-896)**: `pub use` trùng tên item công khai cùng tệp ⇒ facade trùng.
        let ns_pub: Vec<String> = self
            .opts
            .ns_imports
            .iter()
            .filter(|n| n.is_pub)
            .map(|n| n.alias.clone())
            .collect();
        for alias in ns_pub {
            if let Some(sym) = self.item_syms.get(&alias).copied() {
                let sp = self
                    .symbols
                    .get(sym)
                    .map(|s| s.span)
                    .unwrap_or(Span::new(0, 0));
                self.diag(
                    &NAME_CODES[1],
                    format!(
                        "khai báo trùng facade `{}` — item trong tệp đã dùng tên này và `pub use` cũng lộ namespace",
                        alias
                    ),
                    sp,
                );
            }
        }
    }
}
