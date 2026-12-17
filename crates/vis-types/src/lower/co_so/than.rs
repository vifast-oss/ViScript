// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1240** — thu thập namespace tách cơ cấu từ `lower/co_so.rs`.
use super::*;

/// **ST-880d (ADR-033)**: thu trait/kiểu/newtype nhìn thấy qua namespace (đệ quy `pub use`/
/// `pub(pkg) use`). Quyền thấy `Visibility::Package` tính theo chủ sở hữu gói của từng module
/// xuất (`ex.owner == opts.owner && !from_pkg`).
#[allow(clippy::too_many_arguments)]
pub(super) fn thu_thap_ns(
    opts: &LowerOptions,
    target: &ImportTarget,
    prefix: &str,
    from_pkg: bool,
    depth: usize,
    stack: &mut Vec<u16>,
    trait_ngoai: &mut Vec<TraitSig>,
    kieu_ngoai: &mut Vec<String>,
    newtypes: &mut Vec<(String, Type)>,
) {
    fn duoc_thay(vis: Visibility, ex_owner: &str, opts: &LowerOptions, from_pkg: bool) -> bool {
        match vis {
            Visibility::Public => true,
            Visibility::Package => !from_pkg && ex_owner == opts.owner,
            Visibility::Private => false,
        }
    }
    if depth > 12 {
        return;
    }
    let ImportTarget::Mod(m) = target else {
        return;
    };
    if stack.contains(m) {
        return;
    }
    let Some(ex) = opts.exports.iter().find(|e| e.mod_id == *m) else {
        return;
    };
    stack.push(*m);
    for tr in &ex.traits {
        let cung_goi = !from_pkg && ex.owner == opts.owner;
        let mut tr2 = tr.clone();
        tr2.name = format!("{prefix}.{}", tr.name);
        tr2.cung_goi = cung_goi;
        if !trait_ngoai.iter().any(|t| t.name == tr2.name) {
            trait_ngoai.push(tr2);
        }
    }
    for (tn, t, tvis) in &ex.types {
        if *tvis == Visibility::Private {
            continue;
        }
        if depth == 0 && !kieu_ngoai.contains(tn) {
            kieu_ngoai.push(tn.clone());
        }
        let q = format!("{prefix}.{tn}");
        if !kieu_ngoai.contains(&q) {
            kieu_ngoai.push(q.clone());
        }
        if ex.newtypes.iter().any(|n| n == tn) {
            newtypes.push((q, t.clone()));
        }
    }
    let subs: Vec<(String, ImportTarget, Visibility)> = ex.namespaces.clone();
    for (sub, st, nvis) in subs {
        if !duoc_thay(nvis, &ex.owner, opts, from_pkg) {
            continue;
        }
        let q = format!("{prefix}.{sub}");
        thu_thap_ns(
            opts,
            &st,
            &q,
            from_pkg,
            depth + 1,
            stack,
            trait_ngoai,
            kieu_ngoai,
            newtypes,
        );
    }
    stack.pop();
}
