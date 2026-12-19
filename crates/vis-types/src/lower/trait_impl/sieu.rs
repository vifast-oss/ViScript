// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-311d (VD-286)** — kiểm **siêu trait** một tầng cho `impl Trait for Type` (ST-57/VD-98).
//!
//! Tách **nguyên văn** khỏi `lower/trait_impl.rs` để giữ mỗi tệp ≤ 1.150 dòng.

use super::*;
use std::collections::HashSet;
use vis_hir::hir::{HBody, HCond, HStmt, InterpPart};

// ---------------------------------------------------------------------------
// ST-57 (VD-98 (2)) — siêu trait
// ---------------------------------------------------------------------------

impl<'a> Lowerer<'a> {
    /// **ST-514 flatten #228**: sao hàng chữ ký của tổ tiên vào khóa trait con trong
    /// `trait_methods` để `dyn Sub` gọi được method siêu-trait. BFS theo đồ thị
    /// `traits`/`traits_ngoai` (kể cả nút builtin Error→Show), nguồn chỉ là hàng
    /// **trực tiếp** (`origin` == tổ tiên) + hàng tổng hợp Show/Error dựng từ
    /// `TraitSig`; dedup `(trait, method)` nên chạy lại ở mọi `finish()` là
    /// idempotent. Không push hàng khóa `Show`/`Error` (dyn Show đi nhánh cứng,
    /// dyn Error giữ `VS0301` theo VD-597 Q4). Hàng trực tiếp luôn trước hàng copy
    /// (append cuối) ⇒ mọi reader `find` đầu tiên thấy hàng trực tiếp.
    pub(crate) fn flatten_sieu_trait(&mut self) {
        use std::collections::HashSet;
        // Đồ thị siêu-trait theo tên (traits nội thắng traits ngoài cùng tên).
        let mut do_thi: Vec<(String, Vec<String>)> = Vec::new();
        for t in self.traits.iter().chain(self.traits_ngoai.iter()) {
            if !do_thi.iter().any(|(n, _)| n == &t.name) {
                do_thi.push((t.name.clone(), t.supertraits.clone()));
            }
        }
        let sieu_cua = |ten: &str, do_thi: &[(String, Vec<String>)]| -> Vec<String> {
            do_thi
                .iter()
                .find(|(n, _)| n == ten)
                .map(|(_, ss)| ss.clone())
                .unwrap_or_default()
        };
        // Hàng trực tiếp nguồn (snapshot trước khi push hàng flatten).
        let nguon_truc_tiep: Vec<(String, String, vis_hir::TraitMethodSig)> =
            self.tbl.trait_methods.to_vec();
        let hang_cua = |ten: &str,
                        nguon: &[(String, String, vis_hir::TraitMethodSig)],
                        traits: &[super::TraitSig]|
         -> Vec<(String, vis_hir::TraitMethodSig)> {
            if ten == "Show" || ten == "Error" {
                // Hàng tổng hợp từ TraitSig dựng sẵn: bỏ ô self giả đầu
                // (`vec![Type::Error]`), ret lấy nguyên văn (đã hiệu chỉnh id).
                let Some(ts) = traits.iter().find(|t| t.name == ten) else {
                    return Vec::new();
                };
                return ts
                    .methods
                    .iter()
                    .map(|(mn, _, ret, params, _, _)| {
                        let bth: &[Type] = if params.is_empty() {
                            &params[..]
                        } else {
                            &params[1..]
                        };
                        (
                            mn.clone(),
                            vis_hir::TraitMethodSig {
                                params: bth.to_vec(),
                                origin: ten.to_string(),
                                ret: ret.clone(),
                                co_than: ten == "Show",
                                is_async: false,
                            },
                        )
                    })
                    .collect();
            }
            nguon
                .iter()
                .filter(|(t, _, sig)| t == ten && sig.origin == ten)
                .map(|(_, m, sig)| (m.clone(), sig.clone()))
                .collect()
        };
        let cac_trait: Vec<String> = do_thi.iter().map(|(n, _)| n.clone()).collect();
        for dich in &cac_trait {
            if dich == "Show" || dich == "Error" {
                continue;
            }
            let mut da_tham: HashSet<String> = HashSet::from([dich.clone()]);
            let mut hang_doi: Vec<String> = sieu_cua(dich, &do_thi);
            let mut da_copy: HashSet<String> = HashSet::new();
            while let Some(to_tien) = hang_doi.first().cloned() {
                hang_doi.remove(0);
                if !da_tham.insert(to_tien.clone()) {
                    continue;
                }
                for st in sieu_cua(&to_tien, &do_thi) {
                    if !da_tham.contains(&st) {
                        hang_doi.push(st);
                    }
                }
                for (mn, mut sig) in hang_cua(&to_tien, &nguon_truc_tiep, &self.traits) {
                    if !da_copy.insert(mn.clone()) {
                        continue;
                    }
                    let da_co = self
                        .tbl
                        .trait_methods
                        .iter()
                        .any(|(t, m, _)| t == dich && m == &mn);
                    if da_co {
                        continue;
                    }
                    sig.origin = to_tien.clone();
                    self.tbl.trait_methods.push((dich.clone(), mn, sig));
                }
            }
        }
    }

    /// **ST-57 (VD-98 (2))**: mỗi `impl Trait for Type`, mọi **siêu trait** của `Trait` phải có
    /// `impl` cùng kiểu — kiểm **một tầng** (bắc cầu = nợ), `VS0403` (không cấp mã mới).
    pub(crate) fn kiem_sieu_trait(&mut self) {
        let pairs = self.impl_pairs.clone();
        for (ty, tn, span) in &pairs {
            let sieu: Vec<String> = self
                .traits
                .iter()
                .find(|t| &t.name == tn)
                .or_else(|| self.traits_ngoai.iter().find(|t| &t.name == tn))
                .map(|t| t.supertraits.clone())
                .unwrap_or_default();
            for st in sieu {
                if !pairs.iter().any(|(t2, n2, _)| n2 == &st && t2 == ty) {
                    self.diag_mau(
                        &vis_diag::TYPE_CODES[2],
                        "t0075",
                        *span,
                        &[(tn).to_string(), (st).to_string()],
                    );
                }
            }
        }
    }
    /// **ST-516 S5 (#231)** — thân mặc định của trait `A` gọi `self.<m>` với `<m>`
    /// thuộc trait `B` khác (không phải siêu trait): kiểu `T` cài `A` mà không cài
    /// `B` (và không có bản cung cấp `<m>` nào khác) ⇒ `VS0403` tại `impl`.
    /// Chỉ xét các wrapper **thật sự chờ lắp** trong `cho_wrapper` — method mà
    /// `impl` đã ghi đè không nằm trong danh sách này nên thân mặc định của nó
    /// không bao giờ bị xét (chạy lúc này cũng không tới được thân đó).
    /// Phải gọi **sau** lượt hạ thân (kho `trait_defaults` mới có thân) và
    /// **trước** `sinh_wrapper_mac_dinh` — xem điểm gọi trong `lower/co_so.rs`.
    pub(crate) fn kiem_than_mac_dinh_goi_trait_khac(&mut self) {
        let cho = self.cho_wrapper.clone();
        for (ty, tn, mn, _sym, span_impl) in &cho {
            let Some(ten_ty) = self.ten_chuan(ty) else {
                continue;
            };
            // Nguồn thân: gương đúng thứ tự của `sinh_wrapper_mac_dinh`.
            let Some(than) = self
                .trait_defaults
                .get(&(tn.clone(), mn.clone()))
                .cloned()
                .or_else(|| {
                    self.traits_ngoai
                        .iter()
                        .find(|t| &t.name == tn)
                        .and_then(|t| t.bodies.iter().find(|b| b.name == *mn).cloned())
                })
            else {
                continue;
            };
            let Some(self_sym) = than.params.iter().find(|p| p.is_self).map(|p| p.sym) else {
                continue;
            };
            let mut goi: Vec<String> = Vec::new();
            for p in &than.params {
                if let Some(d) = &p.default {
                    quet_expr(d, self_sym, &mut goi);
                }
            }
            for s in &than.body {
                quet_stmt(s, self_sym, &mut goi);
            }
            if goi.is_empty() {
                continue;
            }
            let duoc_phep = self.phuong_thuc_trait_va_to_tien(tn);
            let mut da_bao: HashSet<String> = HashSet::new();
            for m in goi {
                if !da_bao.insert(m.clone()) {
                    continue;
                }
                // `show` phổ quát luôn có đường chạy (runtime thử impl của
                // người dùng trước rồi mới rơi xuống in theo giá trị);
                // method của A + tổ tiên thì đương nhiên được phép gọi.
                if m == "show" || duoc_phep.contains(&m) {
                    continue;
                }
                if la_method_loi(ty, &ten_ty, &m) {
                    continue;
                }
                // Inherent/derives/impl trait khác đã cung cấp `m` cho `T`
                // ⇒ lời gọi động lúc chạy sẽ trúng ⇒ giữ nguyên chương trình.
                if self.co_cung_cap_cho(ty, &ten_ty, &m) {
                    continue;
                }
                let chu = self.chu_cua(&m);
                if chu.is_empty() {
                    continue;
                }
                if chu.iter().any(|b| self.co_cai_trait(ty, &ten_ty, b)) {
                    continue;
                }
                let chu_txt = chu
                    .iter()
                    .map(|b| format!("`{b}`"))
                    .collect::<Vec<_>>()
                    .join("/");
                self.diag_mau(
                    &vis_diag::TYPE_CODES[2],
                    "t0076",
                    *span_impl,
                    &[
                        (tn).to_string(),
                        (chu_txt).to_string(),
                        (mn).to_string(),
                        (m).to_string(),
                    ],
                );
            }
        }
    }

    fn sig_trait(&self, ten: &str) -> Option<super::TraitSig> {
        self.traits
            .iter()
            .chain(self.traits_ngoai.iter())
            .find(|t| t.name == ten)
            .cloned()
    }

    /// Tên method của `tn` + **toàn bộ tổ tiên** (BFS — cùng đồ thị như
    /// `flatten_sieu_trait`, bắc cầu chứ không một tầng như `kiem_sieu_trait`)
    /// + hàng trực tiếp (`origin` == chính trait) trong `trait_methods`.
    fn phuong_thuc_trait_va_to_tien(&self, tn: &str) -> HashSet<String> {
        let mut ra: HashSet<String> = HashSet::new();
        let mut hang_doi: Vec<String> = vec![tn.to_string()];
        let mut da_tham: HashSet<String> = HashSet::new();
        while let Some(cur) = hang_doi.pop() {
            if !da_tham.insert(cur.clone()) {
                continue;
            }
            if let Some(sig) = self.sig_trait(&cur) {
                for (mn, ..) in &sig.methods {
                    ra.insert(mn.clone());
                }
                for st in &sig.supertraits {
                    if !da_tham.contains(st) {
                        hang_doi.push(st.clone());
                    }
                }
            }
            for (t, m, s) in &self.tbl.trait_methods {
                if t == &cur && s.origin == cur {
                    ra.insert(m.clone());
                }
            }
        }
        ra
    }

    /// Mọi trait (nội tệp, nhập từ module khác, dựng sẵn) **khai trực tiếp**
    /// method `m`. Hàng flatten của trait con bị loại bằng điều kiện `origin`.
    fn chu_cua(&self, m: &str) -> Vec<String> {
        let mut ra: Vec<String> = Vec::new();
        for sig in self.traits.iter().chain(self.traits_ngoai.iter()) {
            if sig.methods.iter().any(|(mn, ..)| mn.as_str() == m) && !ra.contains(&sig.name) {
                ra.push(sig.name.clone());
            }
        }
        for (t, mm, s) in &self.tbl.trait_methods {
            if mm == m && s.origin == *t && !ra.contains(t) {
                ra.push(t.clone());
            }
        }
        ra
    }

    /// `T` đã cài trait `b` chưa? Cùng tệp tra `impl_pairs` theo **kiểu**
    /// nguyên văn trước (chính xác như `kiem_sieu_trait`), xuyên tệp tra
    /// `symbols.impls` theo tên chuẩn hoá. Derives đã nằm trong cả hai bảng.
    fn co_cai_trait(&self, ty: &Type, ten_ty: &str, b: &str) -> bool {
        self.impl_pairs.iter().any(|(t2, n2, _)| {
            n2.as_str() == b && (t2 == ty || self.ten_chuan(t2).as_deref() == Some(ten_ty))
        }) || self.symbols.impls.iter().any(|r| {
            r.trait_name.as_deref() == Some(b) && self.ten_chuan(&r.ty).as_deref() == Some(ten_ty)
        })
    }

    /// Đã có **bản cung cấp** `m` cho `T` (inherent thật, derives, impl trait
    /// khác, wrapper mặc định khác) chưa? — runtime tra theo `(tên kiểu, tên
    /// method)` nên có bản cung cấp là lời gọi chạy được.
    fn co_cung_cap_cho(&self, ty: &Type, ten_ty: &str, m: &str) -> bool {
        self.impls.iter().any(|(t2, mn2, _)| t2 == ty && mn2 == m)
            || self
                .symbols
                .impls
                .iter()
                .any(|r| r.method == m && self.ten_chuan(&r.ty).as_deref() == Some(ten_ty))
    }
}

/// Tên method trong `<recv>.<tên>(…)` khi `<recv>` là đúng tham số `self`
/// của thân mặc định đang quét. So theo **sym** (lambda lồng có tham số tên
/// `self` khác sym sẽ bị loại); `sym = None` (chưa phân giải) chấp nhận
/// theo tên. Field đọc trần không qua đây — chỉ callee của `Call`/`Spawn`.
fn ten_goi_self(callee: &HExpr, self_sym: u32) -> Option<String> {
    let HExpr::Field { base, name, .. } = callee else {
        return None;
    };
    let HExpr::Var { name: bn, sym, .. } = &**base else {
        return None;
    };
    if bn == "self" && sym.is_none_or(|s| s == self_sym) {
        Some(name.clone())
    } else {
        None
    }
}

fn quet_goi(
    callee: &HExpr,
    args: &[HExpr],
    named: &[(String, HExpr)],
    self_sym: u32,
    ra: &mut Vec<String>,
) {
    if let Some(m) = ten_goi_self(callee, self_sym) {
        ra.push(m);
    }
    quet_expr(callee, self_sym, ra);
    for a in args {
        quet_expr(a, self_sym, ra);
    }
    for (_, v) in named {
        quet_expr(v, self_sym, ra);
    }
}

/// Duyệt vét cạn một biểu thức, thu tên mọi `self.<m>(…)` (kể cả trong chuỗi
/// nội suy, `match`, lambda lồng). `HPat` không chứa biểu thức nên không
/// duyệt pattern; `CmdBlock` là văn bản thô — cố ý bỏ qua (sót có ghi).
fn quet_expr(e: &HExpr, self_sym: u32, ra: &mut Vec<String>) {
    match e {
        HExpr::Lit { .. } | HExpr::Var { .. } | HExpr::Error { .. } | HExpr::CmdBlock { .. } => {}
        HExpr::Bin { lhs, rhs, .. } => {
            quet_expr(lhs, self_sym, ra);
            quet_expr(rhs, self_sym, ra);
        }
        HExpr::Un { expr, .. }
        | HExpr::Try { expr, .. }
        | HExpr::Ref { expr, .. }
        | HExpr::Await { expr, .. } => {
            quet_expr(expr, self_sym, ra);
        }
        HExpr::Call {
            callee,
            args,
            named,
            ..
        } => quet_goi(callee, args, named, self_sym, ra),
        HExpr::Spawn {
            callee,
            args,
            named,
            ..
        } => quet_goi(callee, args, named, self_sym, ra),
        HExpr::Field { base, .. } => quet_expr(base, self_sym, ra),
        HExpr::Index { base, index, .. } => {
            quet_expr(base, self_sym, ra);
            quet_expr(index, self_sym, ra);
        }
        HExpr::List { items, .. } | HExpr::Set { items, .. } | HExpr::Tuple { items, .. } => {
            for it in items {
                quet_expr(it, self_sym, ra);
            }
        }
        HExpr::Map { entries, .. } => {
            for (k, v) in entries {
                quet_expr(k, self_sym, ra);
                quet_expr(v, self_sym, ra);
            }
        }
        HExpr::Record { fields, .. } => {
            for (_, v) in fields {
                quet_expr(v, self_sym, ra);
            }
        }
        HExpr::EnumLit { args, .. } => {
            for a in args {
                quet_expr(a, self_sym, ra);
            }
        }
        HExpr::Opt { value, .. } => {
            if let Some(v) = value {
                quet_expr(v, self_sym, ra);
            }
        }
        HExpr::With { base, fields, .. } => {
            quet_expr(base, self_sym, ra);
            for (_, v) in fields {
                quet_expr(v, self_sym, ra);
            }
        }
        HExpr::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            quet_cond(cond, self_sym, ra);
            for s in then {
                quet_stmt(s, self_sym, ra);
            }
            for (c, b) in elifs {
                quet_cond(c, self_sym, ra);
                for s in b {
                    quet_stmt(s, self_sym, ra);
                }
            }
            for s in else_ {
                quet_stmt(s, self_sym, ra);
            }
        }
        HExpr::Match { subject, arms, .. } => {
            quet_expr(subject, self_sym, ra);
            for a in arms {
                if let Some(g) = &a.guard {
                    quet_expr(g, self_sym, ra);
                }
                for s in &a.body {
                    quet_stmt(s, self_sym, ra);
                }
            }
        }
        HExpr::Lambda { params, body, .. } => {
            for p in params {
                if let Some(d) = &p.default {
                    quet_expr(d, self_sym, ra);
                }
            }
            match body {
                HBody::Expr(x) => quet_expr(x, self_sym, ra),
                HBody::Stmts(ss) => {
                    for s in ss {
                        quet_stmt(s, self_sym, ra);
                    }
                }
            }
        }
        HExpr::ChanNew { cap, .. } => quet_expr(cap, self_sym, ra),
        HExpr::Interp { parts, .. } => {
            for p in parts {
                match p {
                    InterpPart::Str(_) => {}
                    InterpPart::Expr(x) => quet_expr(x, self_sym, ra),
                    InterpPart::ExprSpec { expr, .. } => quet_expr(expr, self_sym, ra),
                }
            }
        }
    }
}

fn quet_stmt(s: &HStmt, self_sym: u32, ra: &mut Vec<String>) {
    match s {
        HStmt::Let { init, else_, .. } => {
            quet_expr(init, self_sym, ra);
            if let Some(el) = else_ {
                for x in &el.body {
                    quet_stmt(x, self_sym, ra);
                }
            }
        }
        HStmt::Var { init, .. } => quet_expr(init, self_sym, ra),
        HStmt::Assign { target, value, .. } => {
            quet_expr(target, self_sym, ra);
            quet_expr(value, self_sym, ra);
        }
        HStmt::Expr(x) | HStmt::Defer { expr: x, .. } => quet_expr(x, self_sym, ra),
        HStmt::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            quet_cond(cond, self_sym, ra);
            for x in then {
                quet_stmt(x, self_sym, ra);
            }
            for (c, b) in elifs {
                quet_cond(c, self_sym, ra);
                for x in b {
                    quet_stmt(x, self_sym, ra);
                }
            }
            if let Some(el) = else_ {
                for x in el {
                    quet_stmt(x, self_sym, ra);
                }
            }
        }
        HStmt::For { iter, body, .. } => {
            quet_expr(iter, self_sym, ra);
            for x in body {
                quet_stmt(x, self_sym, ra);
            }
        }
        HStmt::While { cond, body, .. } => {
            quet_cond(cond, self_sym, ra);
            for x in body {
                quet_stmt(x, self_sym, ra);
            }
        }
        HStmt::Loop { body, .. } | HStmt::Scope { body, .. } | HStmt::Block { body, .. } => {
            for x in body {
                quet_stmt(x, self_sym, ra);
            }
        }
        HStmt::Return { value, .. } => {
            if let Some(v) = value {
                quet_expr(v, self_sym, ra);
            }
        }
        HStmt::Break { .. } | HStmt::Continue { .. } => {}
        HStmt::Match { subject, arms, .. } => {
            quet_expr(subject, self_sym, ra);
            for a in arms {
                if let Some(g) = &a.guard {
                    quet_expr(g, self_sym, ra);
                }
                for x in &a.body {
                    quet_stmt(x, self_sym, ra);
                }
            }
        }
    }
}

fn quet_cond(c: &HCond, self_sym: u32, ra: &mut Vec<String>) {
    match c {
        HCond::Expr(x) => quet_expr(x, self_sym, ra),
        HCond::Let { value, .. } => quet_expr(value, self_sym, ra),
    }
}

/// Method lõi **trên chính kiểu `T`** (chỉ áp khi `T` cụ thể đã biết tại điểm
/// đăng ký impl). Danh sách chép đúng các `match` ở `tyck/expr/goi.rs`
/// (`kiem_method`) và `tyck/expr/kenh.rs` (`kiem_chan_method`) — khi bảng
/// `vis_hir::builtin_method` (S2) phủ đủ 51 method lõi thì thay toàn bộ
/// `match` dưới đây bằng một phép tra bảng đó. Hàng record dựng sẵn đã có
/// trong bảng dùng chung nên tra trước.
fn la_method_loi(ty: &Type, ten_ty: &str, m: &str) -> bool {
    if vis_hir::builtin_method::tra(ten_ty, m).is_some() {
        return true;
    }
    match ty {
        Type::List(_) => matches!(
            m,
            "len"
                | "get"
                | "first"
                | "last"
                | "push"
                | "map"
                | "filter"
                | "enumerate"
                | "any"
                | "all"
                | "find"
                | "stream"
                | "each"
                | "is_empty"
                | "sum"
                | "join"
                | "to_set"
        ),
        Type::Str => matches!(
            m,
            "len" | "upper" | "lower" | "is_empty" | "chars" | "contains" | "split"
        ),
        Type::Map(..) => matches!(m, "len" | "get" | "has" | "is_empty" | "keys" | "values"),
        Type::Set(_) => matches!(
            m,
            "len"
                | "is_empty"
                | "has"
                | "add"
                | "remove"
                | "to_list"
                | "stream"
                | "union"
                | "intersect"
                | "diff"
                | "symmetric_diff"
                | "is_subset"
                | "is_superset"
        ),
        Type::Stream(_) => matches!(
            m,
            "map"
                | "filter_map"
                | "filter"
                | "flat_map"
                | "take"
                | "skip"
                | "take_while"
                | "drop_while"
                | "enumerate"
                | "chain"
                | "zip"
                | "fold"
                | "any"
                | "all"
                | "find"
                | "last"
                | "nth"
                | "collect"
                | "count"
                | "first"
        ),
        Type::TypeRef { name, args } if name == "Chan" && args.len() == 1 => matches!(
            m,
            "send" | "recv" | "recv_timeout" | "send_timeout" | "close"
        ),
        _ => false,
    }
}
