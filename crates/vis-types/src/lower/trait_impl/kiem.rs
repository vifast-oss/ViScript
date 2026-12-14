// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-318c** — thu thập `trait`/`impl` và kiểm `derives`/`impl` khớp trait (nguyên văn từ
//! `lower/trait_impl.rs`; 0 đổi hành vi/chẩn đoán).

use super::super::SymKind;
use super::sinh::co_float_sau;
use super::*;
use vis_diag::{NAME_CODES, TYPE_CODES};
use vis_hir::hir::HFn;
use vis_syntax::NodeKind;

impl<'a> Lowerer<'a> {
    /// Lượt 1b — thu thập `trait` (tên + **siêu trait** + chữ ký phương thức).
    pub(crate) fn collect_trait(&mut self, node: &Node) {
        let Some(name) = self.decl_name(node) else {
            return;
        };
        // **ST-57**: `trait T: A, B:` — các `DottedPath` trước dấu `:` cuối (parser đã sẵn).
        let supertraits: Vec<String> = node
            .children()
            .filter(|n| n.kind == NodeKind::DottedPath)
            .map(|p| self.dotted_text(p))
            .collect();
        let mut methods = Vec::new();
        for m in node.children().filter(|n| n.kind == NodeKind::TraitItem) {
            let Some(mn) = self.decl_name(m) else {
                continue;
            };
            let params: Vec<Type> = m
                .child(NodeKind::Params)
                .map(|p| {
                    p.children()
                        .filter(|n| n.kind == NodeKind::Param)
                        .map(|p| {
                            p.child(NodeKind::Type)
                                .map(|t| self.resolve_type(t))
                                .unwrap_or(Type::Error)
                        })
                        .collect()
                })
                .unwrap_or_default();
            let ret = m
                .child(NodeKind::Type)
                .map(|t| self.resolve_type(t))
                .unwrap_or(Type::Unit);
            let co_than = m.child(NodeKind::Suite).is_some();
            methods.push((
                mn,
                params.len(),
                ret,
                params,
                co_than,
                self.has_token(m, "async"),
            ));
        }
        self.traits.push(TraitSig {
            name,
            supertraits,
            methods,
            bodies: Vec::new(),
            test_only: false,
            from_pkg: false,
        });
    }

    /// Lượt 1b — thu thập `impl`: khai sym cho từng phương thức + ghi bảng `(kiểu, tên) → sym`.
    pub(crate) fn collect_impl(&mut self, node: &Node) {
        let ty = node
            .child(NodeKind::Type)
            .map(|t| self.resolve_type(t))
            .unwrap_or(Type::Error);
        // **ST-57 (VD-98 (2))**: ghi cặp `(kiểu, trait)` để kiểm **siêu trait** sau vòng 1b.
        // Lát 3: nâng tên trait ra trước vòng lặp để điểm B dùng làm phía mới `Some(tb)`.
        let trait_name: Option<String> = node
            .child(NodeKind::DottedPath)
            .map(|p| self.dotted_text(p));
        if let Some(tn) = &trait_name {
            self.impl_pairs.push((ty.clone(), tn.clone(), node.span));
        }
        for m in node.children().filter(|n| n.kind == NodeKind::FnDecl) {
            let Some(mn) = self.decl_name(m) else {
                continue;
            };
            let saved = self.suppress_dup;
            // ST-412c: cho phép nhiều impl khác type cùng tên method,
            // nhưng vẫn báo VS0302 khi trùng cùng type + cùng tên.
            let same_type_dup = self
                .impls
                .iter()
                .any(|(ty2, mn2, _)| mn2 == &mn && ty2 == &ty);
            let diff_type_same_name =
                !same_type_dup && self.impls.iter().any(|(_, mn2, _)| mn2 == &mn);
            // **Lát 3 (VD-597 Q3), điểm B**: phía mới `Some(tb)`, prior `Some(ta)≠tb` và prior là
            // wrapper (`la_mac_dinh`) **hoặc** derives (`la_derives`) ⇒ VS0302 phân biệt hai
            // trait + dập E1 kép bằng `suppress_dup`. Prior inherent/Json-`None` bị loại bởi
            // mẫu `Some(ta)`; prior thật viết tay không bắn (giữ E1/VS0403 như hôm nay).
            let mut da_phat_b = false;
            if let Some(tb) = &trait_name {
                if let Some(ten) = self.ten_chuan(&ty) {
                    if let Some((prior_tr, mac, der, sym_cu, mod_cu)) =
                        self.tim_cung_cap_ty(&ty, &mn)
                    {
                        match prior_tr {
                            Some(ta) if ta.as_str() != tb.as_str() => {
                                // **ST-529a (VD-623)**: prior của trait khác (kể cả ghi-đè thật,
                                // wrapper hay derives) đều phải `VS0302`.
                                let vt = self.vi_tri_khai(sym_cu, mod_cu);
                                let msg = if der {
                                    format!(
                                        "phương thức `{mn}` cho kiểu `{ten}` đã có bản `derives {ta}`{vt} — không khai thêm bản ghi đè của trait `{tb}` cùng tên"
                                    )
                                } else if mac {
                                    format!(
                                        "phương thức `{mn}` cho kiểu `{ten}` đã có thân mặc định của trait `{ta}`{vt} — không khai thêm bản ghi đè của trait `{tb}` cùng tên"
                                    )
                                } else {
                                    format!(
                                        "phương thức `{mn}` cho kiểu `{ten}` đã có bản ghi đè của trait `{ta}`{vt} — không khai thêm bản ghi đè của trait `{tb}` cùng tên"
                                    )
                                };
                                self.diag(&NAME_CODES[1], msg, m.span);
                                da_phat_b = true;
                            }
                            Some(ta) if diff_type_same_name || mod_cu != self.opts.mod_id => {
                                // **ST-807 (#225)**: trùng cùng trait xuyên module hoặc bị
                                // `diff_type_same_name` che `declare` ⇒ vẫn phải `VS0302`.
                                let vt = self.vi_tri_khai(sym_cu, mod_cu);
                                self.diag(
                                    &NAME_CODES[1],
                                    format!(
                                        "phương thức `{mn}` cho kiểu `{ten}` đã có bản của trait `{ta}`{vt} — không khai trùng"
                                    ),
                                    m.span,
                                );
                                da_phat_b = true;
                            }
                            None if !der && (diff_type_same_name || mod_cu != self.opts.mod_id) => {
                                // **ST-807 (#225)**: prior là inherent thật (không phải derives)
                                // xuyên module hoặc có kiểu khác trùng tên `mn` làm `suppress_dup`
                                // bật ⇒ phải chặn `VS0302`, không để ghi đè bảng `dyn_methods`.
                                let vt = self.vi_tri_khai(sym_cu, mod_cu);
                                self.diag(
                                    &NAME_CODES[1],
                                    format!(
                                        "phương thức `{mn}` cho kiểu `{ten}` đã có bản inherent{vt} — không khai thêm bản ghi đè của trait `{tb}` cùng tên"
                                    ),
                                    m.span,
                                );
                                da_phat_b = true;
                            }
                            _ => {}
                        }
                    }
                }
            } else if let Some(ten) = self.ten_chuan(&ty) {
                // **ST-516 (#236 hàng 19) + ST-807 (#225)**: phía mới inherent gặp prior của
                // trait (wrapper mặc định hoặc ghi-đè thật khi xuyên module/`diff_type_same_name`)
                // hoặc inherent trùng xuyên module ⇒ `VS0302`. Prior `derives` (`der`) luôn miễn
                // để giữ luật VD-93 "inherent thắng derives lặng".
                if let Some((prior_tr, mac, der, sym_cu, mod_cu)) = self.tim_cung_cap_ty(&ty, &mn) {
                    if !der {
                        match prior_tr {
                            Some(ta) if mac => {
                                let vt = self.vi_tri_khai(sym_cu, mod_cu);
                                let msg = format!(
                                    "phương thức `{mn}` cho kiểu `{ten}` đã có thân mặc định của trait `{ta}`{vt} — không dùng chung tên với bản inherent"
                                );
                                self.diag(&NAME_CODES[1], msg, m.span);
                                da_phat_b = true;
                            }
                            Some(ta) if diff_type_same_name || mod_cu != self.opts.mod_id => {
                                let vt = self.vi_tri_khai(sym_cu, mod_cu);
                                let msg = format!(
                                    "phương thức `{mn}` cho kiểu `{ten}` đã có bản ghi đè của trait `{ta}`{vt} — không dùng chung tên với bản inherent"
                                );
                                self.diag(&NAME_CODES[1], msg, m.span);
                                da_phat_b = true;
                            }
                            None if diff_type_same_name || mod_cu != self.opts.mod_id => {
                                let vt = self.vi_tri_khai(sym_cu, mod_cu);
                                let msg = format!(
                                    "phương thức `{mn}` cho kiểu `{ten}` đã có bản inherent{vt} — không khai trùng"
                                );
                                self.diag(&NAME_CODES[1], msg, m.span);
                                da_phat_b = true;
                            }
                            _ => {}
                        }
                    }
                }
            }
            self.suppress_dup = diff_type_same_name || da_phat_b;
            let sym = self.declare(&mn, SymKind::Item, m.span, None);
            self.suppress_dup = saved;
            // **ST-807 (đóng #235)**: khoá cứng `FnDecl.span -> sym` để `chuan_bi_impl`/`lower_fn`
            // tra O(1) không bao giờ dùng chung sym giữa hai `impl`.
            self.impl_method_syms.insert(m.span, sym);
            // Đăng ký cả trường hợp trùng để dispatch còn báo "mơ hồ" (VD-270).
            self.dang_ky_impl(&ty, &mn, sym, trait_name.clone(), false, false);
        }
    }

    /// Lượt 1d — đăng ký sym cho wrapper của phương thức mặc định mà `impl`
    /// chưa ghi đè (thân được lắp ở cuối lượt hạ). Chạy sau 1b+1c để cả cặp
    /// `impl` viết tay lẫn cặp sinh từ `derives` đều được xét.
    pub(crate) fn dang_ky_wrapper_mac_dinh(&mut self) {
        let pairs = self.impl_pairs.clone();
        for (ty, tn, span) in &pairs {
            let Some(sig) = self
                .traits
                .iter()
                .chain(self.traits_ngoai.iter())
                .find(|t| &t.name == tn)
                .cloned()
            else {
                continue;
            };
            // Kiểu nguyên thủy không có trong `rec_names`/`enum_names` nên
            // `ten_kieu` trả None — dùng thẳng tên kiểu (`int`, `str`, ...) để
            // wrapper vẫn đăng ký được (dispatch tra theo tên runtime).
            let ten = match self.ten_kieu(ty) {
                Some(t) => t,
                None => match ty {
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
                    | Type::Unit => ty.name(),
                    _ => continue,
                },
            };
            for (mn, _, _, _, co_than, _) in &sig.methods {
                if !co_than {
                    continue;
                }
                // **Lát 3 (VD-597 Q3), điểm A**: prior trên `(ten, mn)` trong sổ **toàn cục**
                // với trait khác (mọi loại) **hoặc** inherent-thật ⇒ VS0302 có hai tên
                // trait, rồi `continue` (không đăng ký wrapper thứ hai). Prior derives Json
                // `(None, la_derives=true)` và cùng-trait ⇒ không chấm, rơi xuống lặng.
                if let Some((prior_trait, prior_mac, prior_der, prior_sym, prior_mod)) =
                    self.tim_cung_cap_ty(ty, mn)
                {
                    let cham = match &prior_trait {
                        Some(tb) => tb != tn,
                        None => !prior_der,
                    };
                    if cham {
                        let vt = self.vi_tri_khai(prior_sym, prior_mod);
                        let msg = match &prior_trait {
                            Some(tb) if prior_der => format!(
                                "phương thức `{mn}` cho kiểu `{ten}` đã có bản `derives {tb}`{vt} — không dùng chung tên với thân mặc định của trait `{tn}`"
                            ),
                            Some(tb) if prior_mac => format!(
                                "phương thức `{mn}` cho kiểu `{ten}` đã có thân mặc định của trait `{tb}`{vt} — không khai thêm thân mặc định của trait `{tn}` cùng tên"
                            ),
                            Some(tb) => format!(
                                "phương thức `{mn}` cho kiểu `{ten}` đã có bản ghi đè của trait `{tb}`{vt} — không dùng chung tên với thân mặc định của trait `{tn}`"
                            ),
                            None => format!(
                                "phương thức `{mn}` cho kiểu `{ten}` đã có bản inherent{vt} — không dùng chung tên với thân mặc định của trait `{tn}`"
                            ),
                        };
                        let _ = prior_mac;
                        // Khử trùng với điểm B (collect_impl) khi prior ở module khác:
                        // cùng cặp (method, kiểu) đã có VS0302 thì không phát lại ở 1d.
                        let da_co_b = self.diags.iter().any(|d| {
                            d.code.short == NAME_CODES[1].short
                                && d.message
                                    .contains(&format!("phương thức `{mn}` cho kiểu `{ten}`"))
                        });
                        if !da_co_b {
                            self.diag(&NAME_CODES[1], msg, *span);
                        }
                        continue;
                    }
                }
                // Đã có impl thật cho method này (không tính chính các wrapper đã
                // chờ của trait khác cùng tên) hoặc wrapper của trait này đã chờ.
                let da_co_thuc = self.impls.iter().any(|(ty2, mn2, sym2)| {
                    ty2 == ty
                        && mn2 == mn
                        && !self.cho_wrapper.iter().any(|(_, _, _, sw, _)| sw == sym2)
                });
                if da_co_thuc {
                    continue;
                }
                if self
                    .cho_wrapper
                    .iter()
                    .any(|(ty2, tn2, mn2, _, _)| ty2 == ty && tn2 == tn && mn2 == mn)
                {
                    continue;
                }
                let sym = self.declare(&format!("{ten}.{mn}"), SymKind::Item, *span, None);
                self.dang_ky_impl(ty, mn, sym, Some(tn.clone()), true, false);
                self.cho_wrapper
                    .push((ty.clone(), tn.clone(), mn.clone(), sym, *span));
            }
        }
    }

    /// Kiểm `derives` (ST-29): chỉ `Eq`/`Show`/`Json`; `Json` không dùng được với trường/biến thể
    /// kiểu **hàm** (closure không mã hoá được).
    pub(crate) fn kiem_derives(&mut self, node: &Node, derives: &[String], field_tys: &[Type]) {
        for d in derives {
            let hop_le = matches!(d.as_str(), "Eq" | "Show" | "Json");
            if !hop_le {
                self.diag(
                    &TYPE_CODES[2],
                    format!("không có `derives {d}` (chỉ có `Eq`, `Show`, `Json`)"),
                    node.span,
                );
                continue;
            }
            // **ST-57 (VD-93 (3))**: chưa **sinh mã** derive cho kiểu **generic** (cần dispatch theo
            // `T` — VS1b) ⇒ chẩn đoán **tĩnh**, không sinh.
            if !self.generics_of(node).is_empty() {
                self.diag(
                    &TYPE_CODES[2],
                    format!(
                        "derive `{d}` trên kiểu **generic** chưa hỗ trợ (không sinh mã — VD-98)"
                    ),
                    node.span,
                );
                break;
            }
            // Trường `float`/`Fn` với `Eq`: `==` trên số thực là **không toàn phần** ⇒ `VS0403` **tĩnh**.
            if d == "Eq" {
                for t in field_tys {
                    // **ST-60c (B5)**: đệ quy **sâu** (list/map/opt/result/tuple/generic).
                    // **ST-316b (`#7`)**: đệ quy cả **bản ghi/enum lồng** qua [`TypeTable`], có tập
                    // `đã thăm` chống vòng (kiểu tự quy chiếu `type Node: next: Node?`).
                    let mut da_tham = Vec::new();
                    let co = co_float_sau(t, self.tbl, &mut da_tham);
                    if co {
                        self.diag(
                            &TYPE_CODES[2],
                            format!(
                                "derive `Eq` không dùng được: trường `{}` (số thực/hàm so sánh không toàn phần — VD-93)",
                                self.tbl.show(t)
                            ),
                            node.span,
                        );
                        break;
                    }
                }
            }
            if d == "Json" {
                // **ST-302 (#8)**: từ chối `cap[...]`/`Chan` ngay cả khi tầng kiểu chưa phân
                // giải (permissive lower giữ `{error}`); kiểm cả văn bản khai báo.
                let txt = self.text_of(node.span);
                if txt.contains("cap[") || txt.contains("Chan[") {
                    self.diag(
                        &TYPE_CODES[4],
                        "derive `Json` không dùng được: trường/biến thể chứa `cap`/`Chan` (không mã hoá được)",
                        node.span,
                    );
                    continue;
                }
                for t in field_tys {
                    if !self.json_hop_le(t, 0) {
                        self.diag(
                            &TYPE_CODES[4],
                            "derive `Json` không dùng được: trường/biến thể chứa `cap`/`Chan`/`Task`/hàm (không mã hoá được)",
                            node.span,
                        );
                        break;
                    }
                }
            }
        }
    }

    /// Kiểm `impl Trait for Type` **khớp** chữ ký trait (ST-29): thiếu/thừa ⇒ `VS0403`; sai số đối số
    /// ⇒ `VS0401`; sai kiểu ⇒ `VS0412`; trait/kiểu ngoài tệp ⇒ mồ côi `VS0403` (§5.4).
    pub(crate) fn kiem_impl_khop(
        &mut self,
        node: &Node,
        trait_name: &Option<String>,
        ty: &Type,
        methods: &[HFn],
    ) {
        let ten_kieu = self.ten_kieu(ty);
        match trait_name {
            None => {
                // `impl Type:` — inherent: không cần trait, nhưng kiểu phải **khai trong tệp**.
                if ten_kieu.is_none() {
                    self.diag(
                        &TYPE_CODES[2],
                        "impl cho kiểu không phải record/enum khai trong tệp (VS1b)",
                        node.span,
                    );
                }
            }
            Some(tn) => {
                // **ST-57 (VD-98 (1))**: trait nội tệp **hoặc** trait `pub` nhập từ module khác.
                let noi_tep = self.traits.iter().find(|t| &t.name == tn).cloned();
                let nhap = self.traits_ngoai.iter().find(|t| &t.name == tn).cloned();
                if noi_tep.is_none()
                    && nhap
                        .as_ref()
                        .is_some_and(|t| t.test_only && !self.test_only_duoc_thay(t.from_pkg))
                {
                    self.diag(
                        &vis_diag::NAME_CODES[0],
                        format!(
                            "trait `{tn}` là `pub(test)` — chỉ dùng trong `test fn`/`vis test` cục bộ, không thấy ở mã sản phẩm"
                        ),
                        node.span,
                    );
                    return;
                }
                let Some(sig) = noi_tep.clone().or(nhap) else {
                    self.diag(
                        &TYPE_CODES[2],
                        format!(
                            "không có trait `{tn}` trong **chương trình** (mồ côi **thật** hoặc trait chưa khai `pub`/chưa `use`; VD-98)"
                        ),
                        node.span,
                    );
                    return;
                };
                // Mồ côi **thật** = trait **nhập** *và* kiểu **nhập** ⇒ `impl` phải ở tệp khai một trong hai.
                if noi_tep.is_none() {
                    if let Some(tk) = self.ten_kieu(ty) {
                        if self.kieu_ngoai.contains(&tk) {
                            self.diag(
                                &TYPE_CODES[2],
                                format!(
                                    "mồ côi: trait `{tn}` và kiểu `{tk}` đều ở module khác — `impl` phải ở tệp khai trait hoặc kiểu (VD-98)"
                                ),
                                node.span,
                            );
                            return;
                        }
                    }
                }
                let mong = sig.methods;
                // Mồ côi: `Type` không khai trong tệp ⇒ phải có trait khai trong tệp (đã có).
                let co: Vec<&str> = methods.iter().map(|m| m.name.as_str()).collect();
                for (mn, _, _, _, co_than, _) in &mong {
                    if !co_than && !co.contains(&mn.as_str()) {
                        self.diag(
                            &TYPE_CODES[2],
                            format!("`impl {tn} for …` thiếu phương thức `{mn}` của trait"),
                            node.span,
                        );
                    }
                }
                for m in methods {
                    let Some((_, so_mong, ret_mong, params_mong, _, is_async_mong)) =
                        mong.iter().find(|(n, _, _, _, _, _)| n == &m.name)
                    else {
                        self.diag(
                            &TYPE_CODES[2],
                            format!(
                                "`impl {tn} for …` có phương thức `{}` không thuộc trait",
                                m.name
                            ),
                            m.span,
                        );
                        continue;
                    };
                    let so = m.params.len();
                    if so != *so_mong {
                        self.diag(
                            &TYPE_CODES[0],
                            format!(
                                "`{}.{}` cần {} đối số như trait `{tn}`, được {so}",
                                ten_kieu.clone().unwrap_or_default(),
                                m.name,
                                so_mong
                            ),
                            m.span,
                        );
                        continue;
                    }
                    // **ST-845 (ADR-023)**: lệch `async` là lệch chữ ký ⇒ VS0412, hai chiều.
                    if m.is_async != *is_async_mong {
                        let msg = if *is_async_mong {
                            format!(
                                "`{}.{}` thiếu `async` như trait `{tn}`",
                                ten_kieu.clone().unwrap_or_default(),
                                m.name
                            )
                        } else {
                            format!(
                                "`{}.{}` thừa `async` — trait `{tn}` khai `fn` đồng bộ",
                                ten_kieu.clone().unwrap_or_default(),
                                m.name
                            )
                        };
                        self.diag(&TYPE_CODES[4], msg, m.span);
                        continue;
                    }
                    for (i, p) in m.params.iter().enumerate() {
                        let mong = &params_mong[i];
                        if !matches!(p.ty, Type::Error)
                            && !matches!(mong, Type::Error)
                            && p.ty != *mong
                        {
                            self.diag(
                                &TYPE_CODES[4],
                                format!(
                                    "`{}.{}` đối số {} sai kiểu: trait cần `{:?}`, impl có `{:?}`",
                                    ten_kieu.clone().unwrap_or_default(),
                                    m.name,
                                    i + 1,
                                    mong,
                                    p.ty
                                ),
                                m.span,
                            );
                        }
                    }
                    if !matches!(m.ret, Type::Error)
                        && !matches!(ret_mong, Type::Error)
                        && m.ret != ret_mong.clone()
                    {
                        self.diag(
                            &TYPE_CODES[4],
                            format!(
                                "`{}.{}` sai kiểu trả: trait cần `{:?}`, impl có `{:?}`",
                                ten_kieu.clone().unwrap_or_default(),
                                m.name,
                                ret_mong,
                                m.ret
                            ),
                            m.span,
                        );
                    }
                }
            }
        }
    }
}
