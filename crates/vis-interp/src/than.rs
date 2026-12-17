// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — helper chạy interp tách cơ cấu từ `lib.rs`.
use super::*;

/// **Sóng 118 (VD-515)** — như [`run_with_hosts_caps`] nhưng nhận thêm host `EnvHost`/`IoHost`
/// (`None` ở host nào ⇒ `std.env.*`/`std.io.*` ⇒ `VS0604`). Giữ hàm cũ làm wrapper để không
/// phá chữ ký của test/host hiện có.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_with_hosts_caps_sys_noi<'a>(
    text: &'a str,
    hir: &'a Hir,
    symbols: &'a Symbols,
    types: &'a TypeTable,
    args: &[String],
    ngoai: Option<&'a mut dyn vis_core::host::Ngoai>,
    fs: Option<&'a mut dyn vis_core::host::FsHost>,
    net: Option<&'a mut dyn vis_core::host::NetHost>,
    db: Option<&'a mut dyn vis_core::host::DbHost>,
    env: Option<&'a mut dyn vis_core::host::EnvHost>,
    io: Option<&'a mut dyn vis_core::host::IoHost>,
    rand: Option<&'a mut dyn vis_core::host::RandHost>,
    caps: &[(u32, Value)],
    rec_ghi: Option<&std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>>,
) -> RunOutput {
    let out = run_with_hosts_caps_mode(
        text,
        hir,
        symbols,
        types,
        args,
        ngoai,
        fs,
        net,
        db,
        env,
        io,
        rand,
        caps,
        crate::rt::exec::WorkerMode::Off,
        None,
        false,
        None,
        rec_ghi,
    );
    let _ = vis_core::value::gc::collect();
    out
}
/// **VS3-3b/W5 (P1)** — thân chung `run_with_hosts_caps` + chọn chế độ evaluator.
/// `Off` (mặc định) giữ nguyên hành vi; `Local` chỉ đánh dấu scheduler để W=1 chạy caller.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_with_hosts_caps_mode<'a>(
    text: &'a str,
    hir: &'a Hir,
    symbols: &'a Symbols,
    types: &'a TypeTable,
    args: &[String],
    ngoai: Option<&'a mut dyn vis_core::host::Ngoai>,
    fs: Option<&'a mut dyn vis_core::host::FsHost>,
    net: Option<&'a mut dyn vis_core::host::NetHost>,
    db: Option<&'a mut dyn vis_core::host::DbHost>,
    env: Option<&'a mut dyn vis_core::host::EnvHost>,
    io: Option<&'a mut dyn vis_core::host::IoHost>,
    rand: Option<&'a mut dyn vis_core::host::RandHost>,
    caps: &[(u32, Value)],
    mode: crate::rt::exec::WorkerMode,
    budget: Option<Arc<crate::rt::fee::SharedBudget>>,
    cancel_before: bool,
    cancel_after_ms: Option<u64>,
    rec_ghi: Option<&std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>>,
) -> RunOutput {
    // **ST-290 (VD-273)**: ngân sách ngữ nghĩa bật **mặc định** cho mọi lần chạy; test-hook
    // VD-256/VD-257 đặt `explicit` thì giữ nguyên ngân sách của ca.
    crate::rt::fee::bat_dau_phien();
    let mut it = interp::Interp::new(hir, symbols, types);
    if let Some(bang) = rec_ghi {
        it.dat_bang_ghi(bang);
    }
    if mode != crate::rt::exec::WorkerMode::Off {
        let mut s = it.sched.borrow_mut();
        s.exec.mode = mode;
        if let crate::rt::exec::WorkerMode::Parallel(_) = mode {
            s.exec.image = Some(Arc::new(crate::rt::exec::HirImage {
                hir: hir.clone(),
                symbols: symbols.clone(),
                types: types.clone(),
                text: Arc::from(text),
                rec_ghi: rec_ghi
                    .map(|b| b.iter().map(|(k, v)| (*k, v.0)).collect())
                    .unwrap_or_default(),
            }));
            s.exec.budget = budget;
            s.exec.cancel_before = cancel_before;
            s.exec.cancel_deadline = cancel_after_ms
                .map(|ms| std::time::Instant::now() + std::time::Duration::from_millis(ms));
        }
    }
    if !caps.is_empty() {
        it.set_caps(caps.to_vec());
    }
    if let Some(n) = ngoai {
        it.set_ngoai(n);
    }
    if let Some(f) = fs {
        it.set_fs(f);
    }
    if let Some(g) = net {
        it.set_net(g);
    }
    if let Some(d) = db {
        it.set_db(d);
    }
    if let Some(e) = env {
        it.set_env(e);
    }
    if let Some(io) = io {
        it.set_io(io);
    }
    if let Some(r) = rand {
        it.set_rand(r);
    }
    let (out, _env) = ket_qua_chay(it, text, args);
    out
}
/// Như [`run_workers_parallel`] nhưng dùng `SharedBudget` atomic; caller giữ `Arc` để đọc
/// `snapshot()` sau khi chạy (mọi lease đã drop).
#[doc(hidden)]
/// **ST-292 (P4)** — `Parallel(n)` có đủ host/caps (CLI `vis run --workers`).
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub(super) fn run_workers_parallel_with_hosts_caps_noi<'a>(
    text: &'a str,
    hir: &'a Hir,
    symbols: &'a Symbols,
    types: &'a TypeTable,
    args: &[String],
    ngoai: Option<&'a mut dyn vis_core::host::Ngoai>,
    fs: Option<&'a mut dyn vis_core::host::FsHost>,
    net: Option<&'a mut dyn vis_core::host::NetHost>,
    db: Option<&'a mut dyn vis_core::host::DbHost>,
    caps: &[(u32, Value)],
    workers: usize,
    budget: Option<Arc<crate::rt::fee::SharedBudget>>,
    rec_ghi: Option<&std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>>,
) -> RunOutput {
    run_with_hosts_caps_mode(
        text,
        hir,
        symbols,
        types,
        args,
        ngoai,
        fs,
        net,
        db,
        None,
        None,
        None,
        caps,
        crate::rt::exec::WorkerMode::Parallel(workers.max(2)),
        budget,
        false,
        None,
        rec_ghi,
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn run_workers_parallel_mode(
    text: &str,
    hir: &Hir,
    symbols: &Symbols,
    types: &TypeTable,
    args: &[String],
    workers: usize,
    budget: Option<Arc<crate::rt::fee::SharedBudget>>,
    cancel_before: bool,
    cancel_after_ms: Option<u64>,
) -> RunOutput {
    assert!(workers >= 2, "P2 cần W>=2; W=1 dùng run_workers_local");
    run_with_hosts_caps_mode(
        text,
        hir,
        symbols,
        types,
        args,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        &[],
        crate::rt::exec::WorkerMode::Parallel(workers),
        budget,
        cancel_before,
        cancel_after_ms,
        None,
    )
}
