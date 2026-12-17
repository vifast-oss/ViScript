// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — dấu `let` cấp tệp tách cơ cấu từ `tyck/mod.rs`.
use super::*;

/// **ST-316b (`#186`)** — đánh dấu mọi `sym` do pattern của `let` cấp tệp ràng buộc.
pub(super) fn ghi_nhan_let_cap_tep(pat: &HPat, ra: &mut [bool]) {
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
