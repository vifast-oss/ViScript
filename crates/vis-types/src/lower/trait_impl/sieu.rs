// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-311d (VD-286)** — kiểm **siêu trait** một tầng cho `impl Trait for Type` (ST-57/VD-98).
//!
//! Tách **nguyên văn** khỏi `lower/trait_impl.rs` để giữ mỗi tệp ≤ 1.150 dòng.

use super::*;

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
                    .map(|(mn, _, ret, params, _)| {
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
                    self.diag(
                        &vis_diag::TYPE_CODES[2],
                        format!(
                            "`impl {tn} for …` thiếu `impl {st} for …` (siêu trait `{st}` — kiểm **một tầng**, VD-98)"
                        ),
                        *span,
                    );
                }
            }
        }
    }
}
