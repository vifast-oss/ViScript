// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-868 (VD-894)** — phân giải namespace / `from ... use` trong tầng hạ.
//! **ST-872b (VD-896)** — mở rộng chuỗi sub-namespace `pub use` nhiều tầng (`a.b.c.Item`),
//! item re-export qua facade.
//! **ST-880d (ADR-033)** — tầm nhìn 3 mức `Private`/`Package`/`Public` theo chủ sở hữu gói;
//! `pub(pkg) use`/`pub(pkg) from` cùng gói, ẩn tuyệt đối xuyên gói.

use super::*;
use vis_hir::symbols::Visibility;

/// Đích đã đi qua đường dẫn namespace (kể cả các đoạn `pub use`/`pub(pkg) use`).
struct DichNs {
    target: ImportTarget,
    from_pkg: bool,
}

/// Lỗi giải đường namespace: không có, hoặc gặp sub-namespace `pub(pkg)` bị ẩn.
enum LoiNs {
    KhongCo,
    An(String),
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

    /// **ST-880d**: cùng gói `ChuSoHuu` với module đích `m`? (`!from_pkg && owner_imp == owner_mod`)
    pub(crate) fn cung_goi_mod(&self, m: u16, from_pkg: bool) -> bool {
        !from_pkg
            && self
                .exports_cua(m)
                .is_some_and(|e| e.owner == self.opts.owner)
    }

    /// **ST-880d**: tầm nhìn hiệu lực `vis` của mục trong module `m` có thấy từ tệp hiện tại không.
    pub(crate) fn vis_duoc_thay_mod(&self, m: u16, vis: Visibility, from_pkg: bool) -> bool {
        match vis {
            Visibility::Public => true,
            Visibility::Package => self.cung_goi_mod(m, from_pkg),
            Visibility::Private => false,
        }
    }

    /// **ST-880d**: như trên với ngữ cảnh `cung_goi` đã tính sẵn (dùng cho `TraitSig`).
    pub(crate) fn vis_duoc_thay_ctx(&self, vis: Visibility, cung_goi: bool) -> bool {
        match vis {
            Visibility::Public => true,
            Visibility::Package => cung_goi,
            Visibility::Private => false,
        }
    }

    /// **ST-880d**: chẩn đoán chuẩn khi gặp mục `pub(pkg)` ngoài gói.
    pub(crate) fn bao_pub_pkg(&mut self, ten: &str, span: Span) {
        self.diag(
            &NAME_CODES[0],
            format!(
                "mục `{ten}` là `pub(pkg)` — chỉ dùng nội bộ trong cùng gói, không thấy từ ngoài gói"
            ),
            span,
        );
    }

    /// Tra `segs` (bắt đầu bằng bí danh namespace đã `use`) qua các sub-namespace
    /// `pub use`/`pub(pkg) use`; kiểm `Visibility::Package` theo chủ sở hữu từng module.
    fn ns_duong(&self, segs: &[String]) -> Result<DichNs, LoiNs> {
        let dau = segs.first().ok_or(LoiNs::KhongCo)?;
        let ns = self
            .opts
            .ns_imports
            .iter()
            .find(|n| &n.alias == dau)
            .ok_or(LoiNs::KhongCo)?;
        let mut dich = DichNs {
            target: ns.target.clone(),
            from_pkg: ns.from_pkg,
        };
        for seg in &segs[1..] {
            let ImportTarget::Mod(m) = dich.target else {
                return Err(LoiNs::KhongCo);
            };
            let ex = self.exports_cua(m).ok_or(LoiNs::KhongCo)?;
            let (_, t, nvis) = ex
                .namespaces
                .iter()
                .find(|(n, _, _)| n == seg)
                .cloned()
                .ok_or(LoiNs::KhongCo)?;
            if !self.vis_duoc_thay_mod(m, nvis, dich.from_pkg) {
                return Err(LoiNs::An(seg.clone()));
            }
            dich.target = t;
        }
        Ok(dich)
    }

    /// **ST-880d**: tìm ký hiệu xuất `name` của module `m` kèm tầm nhìn hiệu lực tại `m`
    /// (ưu tiên bảng xuất kể cả re-export `pub from`/`pub(pkg) from`; fallback bảng ký hiệu).
    pub(crate) fn xuat_item_mod(&self, m: u16, name: &str) -> Option<(u32, Visibility)> {
        if let Some(ex) = self.exports_cua(m) {
            if let Some((_, s, v)) = ex.items.iter().find(|(n, _, _)| n == name) {
                return Some((*s, *v));
            }
        }
        let s = self.symbols.find_in_mod(m, name)?;
        Some((s, self.symbols.visibility_of(s as usize)))
    }

    /// **ST-880d**: quyền thấy ký hiệu `sym` (tầm nhìn hiệu lực `vis`) qua đường namespace `dich`.
    fn sym_duoc_thay_ns(
        &self,
        target: &ImportTarget,
        sym: u32,
        vis: Visibility,
        dich: &DichNs,
    ) -> bool {
        let ImportTarget::Mod(m) = target else {
            return true;
        };
        let i = sym as usize;
        let mh = self.symbols.mod_of.get(i).copied().unwrap_or(u16::MAX);
        if mh == u16::MAX || mh == self.opts.mod_id || *m == self.opts.mod_id {
            return true;
        }
        self.vis_duoc_thay_mod(*m, vis, dich.from_pkg)
    }

    /// Quyền thấy kiểu/trait tên `name` của đích `dich` (kiểm ký hiệu nếu có).
    fn ten_xuat_duoc_thay(&self, dich: &DichNs, name: &str) -> bool {
        if let ImportTarget::Mod(m) = &dich.target {
            if let Some((sym, vis)) = self.xuat_item_mod(*m, name) {
                return self.sym_duoc_thay_ns(&dich.target, sym, vis, dich);
            }
        }
        true
    }

    /// **ST-880d**: là pattern newtype nhìn thấy qua namespace (kiểm tầm nhìn hiệu lực).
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
        let Ok(dich) = self.ns_duong(&path[..path.len() - 1]) else {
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

    /// **ST-880d**: trait nhập từ module khác bị ẩn vì `pub(pkg)` ngoài gói.
    pub(crate) fn trait_khong_thay(&self, name: &str) -> bool {
        self.traits_ngoai
            .iter()
            .any(|t| t.name == name && !self.vis_duoc_thay_ctx(t.vis, t.cung_goi))
    }

    /// Tìm ký hiệu cấp tệp `name` trong module đích theo phép kiểm visibility hiệu lực.
    fn sym_xuat(&self, target: &ImportTarget, name: &str, from_pkg: bool) -> Option<u32> {
        let ImportTarget::Mod(m) = target else {
            return None;
        };
        let (sym, vis) = self.xuat_item_mod(*m, name)?;
        if self.vis_duoc_thay_mod(*m, vis, from_pkg) {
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
                    .find(|(n, _, _)| n == name)
                    .map(|(_, t, _)| t.clone())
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
        let dich = match self.ns_duong(&segs[..segs.len() - 1]) {
            Ok(d) => d,
            Err(LoiNs::An(seg)) => {
                self.bao_pub_pkg(&seg, span);
                return Some(Type::Error);
            }
            Err(LoiNs::KhongCo) => return None,
        };
        let last = segs[segs.len() - 1].clone();
        if let ImportTarget::Mod(m) = &dich.target {
            if let Some((sym, vis)) = self.xuat_item_mod(*m, &last) {
                if !self.sym_duoc_thay_ns(&dich.target, sym, vis, &dich) {
                    if vis == Visibility::Package {
                        self.bao_pub_pkg(&last, span);
                    } else {
                        self.diag(
                            &NAME_CODES[0],
                            format!(
                                "mục `{last}` không phải `pub` hoặc không xuất hiện ở namespace này"
                            ),
                            span,
                        );
                    }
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
        let dich = self.ns_duong(&segs[..segs.len() - 1]).ok()?;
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
        let dich = self.ns_duong(&segs[..segs.len() - 1]).ok()?;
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
                        name: format!("std/{full}"),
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
            match self.ns_duong(&names[..1]) {
                Ok(d) => d,
                Err(LoiNs::An(seg)) => {
                    self.bao_pub_pkg(&seg, name_span);
                    return Some(HExpr::Error { span });
                }
                Err(LoiNs::KhongCo) => return None,
            }
        } else {
            match self.ns_duong(&names[..names.len() - 1]) {
                Ok(d) => d,
                Err(LoiNs::An(seg)) => {
                    self.bao_pub_pkg(&seg, name_span);
                    return Some(HExpr::Error { span });
                }
                Err(LoiNs::KhongCo) => return None,
            }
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
                    .is_some_and(|e| e.types.iter().any(|(n, _, _)| n == &last));
                if let Some((sym, vis)) = sym_opt {
                    if !self.sym_duoc_thay_ns(&dich.target, sym, vis, &dich) {
                        if vis == Visibility::Package {
                            self.bao_pub_pkg(&last, name_span);
                        } else {
                            self.diag(
                                &NAME_CODES[0],
                                format!(
                                    "module `{first}` ({duong}) không có mục `{last}` hoặc mục không `pub`"
                                ),
                                name_span,
                            );
                        }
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
                let msg = format!(
                    "module `{first}` ({duong}) không có mục `{last}` hoặc mục không `pub`"
                );
                self.diag(&NAME_CODES[0], msg, name_span);
                Some(HExpr::Error { span })
            }
            ImportTarget::Std(sm) => {
                if path.len() != 2 {
                    return None;
                }
                // **ST-888**: `sqlite.SqlValue`/`sqlite.RowSet` là tên kiểu dựng sẵn dùng làm
                // tiền tố ctor (`SqlValue.Integer(…)`) — giữ nguyên dạng `Field` cũ.
                if sm == "sqlite" && matches!(last.as_str(), "SqlValue" | "RowSet") {
                    let base = HExpr::Var {
                        name: sm.clone(),
                        sym: None,
                        span: base_span,
                    };
                    return Some(HExpr::Field {
                        base: Box::new(base),
                        name: last,
                        optional: false,
                        span,
                        name_span,
                    });
                }
                let ngan = format!("{sm}.{last}");
                if vis_hir::stdlib::la_std(&ngan) {
                    return Some(HExpr::Var {
                        name: format!("std/{ngan}"),
                        sym: None,
                        span,
                    });
                }
                if vis_hir::stdlib::hoan(&ngan) {
                    self.diag(&NAME_CODES[0], format!("`{ngan}` chưa hỗ trợ (VS1b)"), span);
                } else {
                    self.diag(
                        &NAME_CODES[0],
                        format!("module `std/{sm}` không có hàm `{last}`"),
                        span,
                    );
                }
                Some(HExpr::Error { span })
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
            .filter(|n| n.vis != Visibility::Private)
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
