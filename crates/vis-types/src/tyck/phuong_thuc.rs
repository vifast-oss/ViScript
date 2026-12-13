// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-262** — thân **phương thức `impl`** được checker đi qua với **cùng ngữ cảnh** như hàm cấp
//! tệp: kiểu trả, tham số/`self`, phạm vi cục bộ, độ sâu vòng lặp (`break`/`continue`) và tên
//! chưa khai. Tách khỏi `mod.rs` để giữ R1 (≤1.500 dòng/tệp).
//!
//! Hai lượt:
//!   1. [`Checker::kiem_impl`] (lượt khai báo) — **đích gán** như ST-56b/VD-97, chạy **trước**
//!      codegen để interp ↔ `--vm` không lệch.
//!   2. [`Checker::kiem_impl_than`] (lượt kiểm) — toàn thân phương thức qua `flow.rs`/`EnvSnap`;
//!      phép gán đã do lượt 1 kiểm nên lượt 2 **lược chẩn đoán gán** (`bo_qua_gan_pt`) để không
//!      báo trùng, nhưng vẫn kiểm biểu thức hai bên.

use std::collections::HashSet;

use vis_hir::hir::{HExpr, HImpl, HStmt};

use super::{pat, vd238, Checker, GAN_BAT_BIEN, MISMATCH};

impl<'a> Checker<'a> {
    /// **ST-56b (VD-97)**: thân **phương thức `impl`** (khung VS1) — **phép gán** phải chặn
    /// **trước** để interp ↔ `--vm` không lệch:
    ///   * `self` **không** `var` là **tham số bất biến** ⇒ `self.x = v` / `self[i] = v` ⇒ **`VS0412`**
    ///     tại **phép gán**; `var self` **được** (rebind cục bộ, VD-97 (2)).
    ///   * `let`/tham số thường bất biến; `var` (kể cả biến cục bộ trong thân) **được**.
    ///   * gán ghép `+=` trên trường/phần tử **chưa** hỗ trợ ⇒ `VS0412`.
    pub(crate) fn kiem_impl(&mut self, im: &HImpl) {
        for m in &im.methods {
            let mut duoc_gan: HashSet<u32> = HashSet::new();
            for p in &m.params {
                if p.is_var_self {
                    duoc_gan.insert(p.sym);
                }
            }
            self.kiem_gan_than(&m.body, &mut duoc_gan);
        }
    }

    /// Duyệt thân phương thức, chỉ kiểm **đích gán**; theo dõi biến `var` để **không** báo oan.
    fn kiem_gan_than(&mut self, body: &[HStmt], duoc_gan: &mut HashSet<u32>) {
        for s in body {
            match s {
                HStmt::Var { sym, .. } => {
                    duoc_gan.insert(*sym);
                }
                HStmt::Assign { target, span, .. } => {
                    // **ST-60b**: gốc đi **xuống** qua `Field`/`Index` (không chỉ `Var` trực tiếp).
                    let goc_la_var = |t: &HExpr| {
                        vd238::goc_dich(t)
                            .map(|id| duoc_gan.contains(&id))
                            .unwrap_or(false)
                    };
                    // **VD-268**: đích lồng (`a.b.f`, `xs[0].f`, …) và gán ghép trên lá **được**
                    // hỗ trợ; ở lượt khai báo chỉ chặn **hình dạng gốc** (bất biến/tạm/`?.`).
                    // Kiểu từng bước: lượt kiểm thân (`kiem_impl_than`, `kiem_expr` trên đích)
                    // hoặc runtime — hai engine dùng **cùng** thông điệp nên không lệch.
                    match target {
                        HExpr::Var { sym: Some(id), .. } => {
                            if !duoc_gan.contains(id) {
                                self.diag(
                                    GAN_BAT_BIEN,
                                    "không gán được cho `let`/tham số (chỉ `var` mới gán được, §4.1)",
                                    *span,
                                );
                            }
                        }
                        HExpr::Field { .. } | HExpr::Index { .. } => {
                            if let Some(sp) = super::gan::diem_optional(target) {
                                self.diag(MISMATCH, super::gan::GAN_OPTIONAL, sp);
                            } else if !goc_la_var(target) {
                                if vd238::goc_dich(target).is_some() {
                                    let msg = match target {
                                        HExpr::Field { .. } => GAN_TRUONG_LET,
                                        _ => GAN_PHAN_TU_LET,
                                    };
                                    self.diag(GAN_BAT_BIEN, msg, *span);
                                } else {
                                    self.diag(MISMATCH, super::gan::GAN_TAM, *span);
                                }
                            }
                        }
                        HExpr::Error { .. } => {}
                        _ => self.diag(MISMATCH, super::gan::GAN_TAM, *span),
                    }
                }
                HStmt::If {
                    then, elifs, else_, ..
                } => {
                    self.kiem_gan_than(then, duoc_gan);
                    for (_, b) in elifs {
                        self.kiem_gan_than(b, duoc_gan);
                    }
                    if let Some(b) = else_ {
                        self.kiem_gan_than(b, duoc_gan);
                    }
                }
                HStmt::For { body, .. }
                | HStmt::While { body, .. }
                | HStmt::Loop { body, .. }
                | HStmt::Scope { body, .. }
                | HStmt::Block { body, .. } => self.kiem_gan_than(body, duoc_gan),
                HStmt::Match { arms, .. } => {
                    for a in arms {
                        self.kiem_gan_than(&a.body, duoc_gan);
                    }
                }
                _ => {}
            }
        }
    }

    /// **VD-262 + ST-806**: kiểm **toàn thân** phương thức với ngữ cảnh hàm — tham số/`self`, kiểu trả,
    /// phạm vi cục bộ (`EnvSnap`), `loop_depth = 0` (break không xuyên biên hàm) và use-set riêng.
    /// Phép gán đã do [`Self::kiem_impl`] kiểm gốc bất biến ở lượt khai báo; lượt này lược báo trùng
    /// bất biến (`bo_qua_gan_pt`) nhưng vẫn kiểm đủ kiểu đường đích và vế phải. Mọi `ImplMethod` nay
    /// nhận kiểu `self` thật từ `im.ty` (kể cả record/enum/nguyên thuỷ/container không-generic); riêng
    /// wrapper thân mặc định (`FnKind::TraitMethod`) giữ `{error}` để lời gọi nội bộ giữa các trait
    /// (đã kiểm tĩnh ở ST-516 S5) không báo oan.
    pub(crate) fn kiem_impl_than(&mut self, im: &HImpl) {
        for m in &im.methods {
            self.kiem_khai_bounds(&m.generic_bounds, m.span);
            let luu = std::mem::take(&mut self.generic_scope);
            self.generic_scope = m.generics.clone();
            let luu_gens = std::mem::replace(&mut self.gens_than, m.generics.clone());
            let bounds = self.bounds_cho_impl(Some(&im.ty), &m.generic_bounds);
            let luu_bounds = std::mem::replace(&mut self.bounds_than, bounds);
            for p in &m.params {
                let raw =
                    if p.is_self && p.ty.is_error() && m.kind == vis_hir::hir::FnKind::ImplMethod {
                        self.quiet += 1;
                        let t = self.resolve_ann(&im.ty, p.span);
                        self.quiet -= 1;
                        t
                    } else {
                        self.resolve_ann(&p.ty, p.span)
                    };
                let co = super::ty_chua_gen(&raw, &m.generics);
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
            let raw_ret = self.resolve_ann(&m.ret, m.span);
            let ret = if self.la_than(&raw_ret) {
                raw_ret.clone()
            } else {
                self.chuan(&raw_ret)
            };
            // **ST-591 (VD-659, nợ #249)**: giữ scope suốt thân (như hàm) để annot `T` trong
            // method generic phân giải được; trả lại sau `kiem_than`.
            let saved_ret = self.cur_ret.replace(ret.clone());
            let saved_raw = self.cur_ret_raw.replace(m.ret.clone());
            // **VD-259/VD-262**: `break`/`continue` không xuyên biên hàm — đặt lại ngữ cảnh.
            let saved_loop = std::mem::replace(&mut self.loop_depth, 0);
            let saved_value = std::mem::replace(&mut self.in_value, false);
            let saved_uses = std::mem::replace(&mut self.fn_uses, pat::than_uses(&m.body));
            let saved_gan = std::mem::replace(&mut self.bo_qua_gan_pt, true);
            self.kiem_than(&m.body, &ret, m.span);
            self.bo_qua_gan_pt = saved_gan;
            self.fn_uses = saved_uses;
            self.in_value = saved_value;
            self.loop_depth = saved_loop;
            self.cur_ret = saved_ret;
            self.cur_ret_raw = saved_raw;
            self.bounds_than = luu_bounds;
            self.gens_than = luu_gens;
            self.generic_scope = luu;
        }
    }
}

/// **ST-56b (VD-97)**: thông điệp gán **trường** của `let`/tham số.
pub(crate) const GAN_TRUONG_LET: &str =
    "không gán được trường của `let`/tham số — chỉ `var` mới gán được (§4.1)";
/// Thông điệp gán **phần tử** của `let`/tham số.
pub(crate) const GAN_PHAN_TU_LET: &str =
    "chỉ gán được phần tử của `var` — `let`/tham số là bất biến (§4.1)";
