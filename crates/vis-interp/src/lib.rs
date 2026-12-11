// SPDX-License-Identifier: MIT OR Apache-2.0
#![forbid(unsafe_code)]
//! **`vis-interp` — thông dịch cây trên HIR (ST-13, VS0).**
//!
//! Chạy chương trình đã hạ (`vis_hir::hir::Hir`) theo ngữ nghĩa VD-43: `let` bất biến / `var` gán
//! được; `if/while/for/match`; `return`; `?` (Result/Option, trả sớm); `??`; `|>`; `with`; chỉ số;
//! gọi hàm (tham số tên `--b` + mặc định), closure; 8 tên dựng sẵn + bộ phương thức lõi.
//!
//! # Lỗi runtime — sổ `05xx` (VD-42)
//!
//! `VS0501` chung (tràn `i64`, phép/tính năng chưa hỗ trợ ở VS0), `VS0502` chia/lấy dư cho 0,
//! `VS0503` chỉ số ngoài phạm vi. **Không panic** trên dữ liệu người dùng; chẩn đoán có `span` +
//! `line`/`col` **thật** tính từ `text` + `span` (VD-46 bắt buộc ở tầng này).
//!
//! # API
//!
//! `run(text, &hir, &symbols, &types, &args) -> RunOutput` — chạy `main` nếu có (đối số `args`),
//! không có thì chạy các câu lệnh cấp tệp theo thứ tự. `text` cần cho `line`/`col` của chẩn đoán.
//!
//! ```
//! use vis_interp::run;
//! use vis_syntax::{lex, parse, Mode};
//! use vis_types::lower;
//!
//! let src = "print(1 + 2)";
//! let p = parse(src, Mode::Script);
//! let h = lower(&p.cst, &lex(src, Mode::Script));
//! let out = run(src, &h.hir, &h.symbols, &h.types, &[]);
//! assert!(out.is_clean());
//! assert_eq!(out.stdout, "3\n");
//! assert_eq!(out.exit, 0);
//! ```
//!
//! Chia 0 ⇒ một chẩn đoán `VS0502` (không panic):
//!
//! ```
//! # use vis_interp::run;
//! # use vis_syntax::{lex, parse, Mode};
//! # use vis_types::lower;
//! let src = "print(1 / 0)";
//! let p = parse(src, Mode::Script);
//! let h = lower(&p.cst, &lex(src, Mode::Script));
//! let out = run(src, &h.hir, &h.symbols, &h.types, &[]);
//! assert_eq!(out.codes(), ["VS0502"]);
//! assert_eq!(out.exit, 1);
//! ```

/// **ST-312a (VD-289)**: kiểu/trait lõi dùng trực tiếp từ `vis_core`; re-export nội bộ `pub(crate)`.
mod gan;
mod host;
pub mod rt;
pub mod value;

/// Tên ngắn cho **bảng ngữ nghĩa dùng chung** (ST-20): `ops::bin`, `ops::un`.
pub mod ops {
    pub use vis_runtime::builtin::{bin, un};
}

/// **ST-313a (VD-289)**: `builtin`/`stdlib`/`render`/`Host` nay ở `vis-runtime`; giữ
/// re-export tại gốc để API `vis_interp::{SIGS, Host}` cũ không đổi trong giai đoạn chuyển.
pub use vis_runtime::builtin;
/// **ST-311d (VD-286)** — 6 tệp phẳng `builtin_*.rs` nay ở `builtin/`; re-export giữ nguyên
/// đường dẫn công khai cũ (`builtin_assert`/`builtin_list`/`builtin_panic`).
pub use vis_runtime::builtin::{
    assert as builtin_assert, list as builtin_list, panic as builtin_panic,
};
/// **ST-267/VD-251 (chỉ test/debug)** — frame scheduler nối vào đường interp thật.
#[doc(hidden)]
pub mod frame;
pub mod interp;
mod pat;

pub(crate) use value::Value;
pub use vis_runtime::builtin::{BuiltinSig, Host, SIGS};
/// **ST-313a**: tiện ích thuần nay ở `vis-runtime`; alias nội bộ cho đường gọi cũ.
pub(crate) use vis_runtime::lift;

use std::sync::Arc;

use vis_core::RunOutput;
use vis_hir::hir::Hir;
use vis_hir::Symbols;
use vis_hir::TypeTable;

/// Chạy một chương trình đã hạ. `RunOutput` nay ở `vis_core` (ST-312a/VD-289).
pub fn run(
    text: &str,
    hir: &Hir,
    symbols: &Symbols,
    types: &TypeTable,
    args: &[String],
) -> RunOutput {
    run_with_ngoai(text, hir, symbols, types, args, None)
}

/// Như [`run`] nhưng gắn **host chương trình ngoài** (ST-27). `None` ⇒ lệnh ngoài ⇒ `VS0604`.
pub fn run_with_ngoai<'a>(
    text: &'a str,
    hir: &'a Hir,
    symbols: &'a Symbols,
    types: &'a TypeTable,
    args: &[String],
    ngoai: Option<&'a mut dyn vis_core::host::Ngoai>,
) -> RunOutput {
    run_with_hosts(text, hir, symbols, types, args, ngoai, None, None)
}

/// Như [`run`] nhưng gắn **cả ba** host: chương trình ngoài (ST-27), hệ thống tệp (ST-33) và mạng
/// (ST-63, VD-105). `None` ở host nào ⇒ tính năng đó ⇒ `VS0604`. **VD-241**: DB host `None`.
#[allow(clippy::too_many_arguments)]
pub fn run_with_hosts<'a>(
    text: &'a str,
    hir: &'a Hir,
    symbols: &'a Symbols,
    types: &'a TypeTable,
    args: &[String],
    ngoai: Option<&'a mut dyn vis_core::host::Ngoai>,
    fs: Option<&'a mut dyn vis_core::host::FsHost>,
    net: Option<&'a mut dyn vis_core::host::NetHost>,
) -> RunOutput {
    run_with_hosts_caps(text, hir, symbols, types, args, ngoai, fs, net, None, &[])
}

/// **ST-72b (VD-103/VD-106)**: như [`run_with_hosts`] nhưng gắn **giá trị quyền** `cap` cho `main`
/// (`(chỉ số tham số, giá trị)`); CLI tính từ CST. Đường cũ giữ nguyên chữ ký qua wrapper trên.
/// **VD-241 (Gate 1)**: nhận thêm **host cơ sở dữ liệu** (`None` ⇒ `std.sqlite.*` ⇒ `VS0604`).
#[allow(clippy::too_many_arguments)]
pub fn run_with_hosts_caps<'a>(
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
) -> RunOutput {
    run_with_hosts_caps_sys(
        text, hir, symbols, types, args, ngoai, fs, net, db, None, None, None, caps,
    )
}

/// **Sóng 118 (VD-515)** — như [`run_with_hosts_caps`] nhưng nhận thêm host `EnvHost`/`IoHost`
/// (`None` ở host nào ⇒ `std.env.*`/`std.io.*` ⇒ `VS0604`). Giữ hàm cũ làm wrapper để không
/// phá chữ ký của test/host hiện có.
#[allow(clippy::too_many_arguments)]
fn run_with_hosts_caps_sys_noi<'a>(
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

#[allow(clippy::too_many_arguments)]
pub fn run_with_hosts_caps_sys<'a>(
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
) -> RunOutput {
    run_with_hosts_caps_sys_noi(
        text, hir, symbols, types, args, ngoai, fs, net, db, env, io, rand, caps, None,
    )
}

/// **B′** — như [`run_with_hosts_caps_sys`] nhưng nhận bảng ghi ngược literal→đích từ tyck.
#[allow(clippy::too_many_arguments)]
pub fn run_with_hosts_caps_sys_voi_bang_ghi<'a>(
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
    rec_ghi: &std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>,
) -> RunOutput {
    run_with_hosts_caps_sys_noi(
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
        Some(rec_ghi),
    )
}

/// **VS3-3b/W5 (P1)** — thân chung `run_with_hosts_caps` + chọn chế độ evaluator.
/// `Off` (mặc định) giữ nguyên hành vi; `Local` chỉ đánh dấu scheduler để W=1 chạy caller.
#[allow(clippy::too_many_arguments)]
fn run_with_hosts_caps_mode<'a>(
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
    let res = it.run_program(args);
    let stdout = it.take_stdout();
    let steps = it.steps;
    match res {
        Ok(value) => {
            // **VD-241 §3/T5 (A0, 2026-11-19)** — `Ok`/`Result::Ok` ⇒ `exit_code` (Err ⇒ 1).
            let exit = match &value {
                Some(v) => crate::value::exit_code(v),
                None => 0,
            };
            RunOutput {
                stdout,
                diagnostics: Vec::new(),
                value,
                exit,
                steps,
            }
        }
        Err(interp::Abort::Ret(value)) => RunOutput {
            stdout,
            diagnostics: Vec::new(),
            value: Some(value.clone()),
            exit: crate::value::exit_code(&value),
            steps,
        },
        Err(interp::Abort::Trap(trap)) => RunOutput {
            stdout,
            diagnostics: vec![trap.to_diag(text)],
            value: None,
            exit: 1,
            steps,
        },
        // Chỉ test/frame: `run_program` mặc định không bật frame ⇒ không xảy ra;
        // driver frame dùng entry point riêng và tự xử lý `Pending`.
        Err(interp::Abort::Pending(_)) => RunOutput {
            stdout,
            diagnostics: Vec::new(),
            value: None,
            exit: 1,
            steps,
        },
    }
}

/// **VS3-3b/W5 (P1)** — chạy non-frame ở chế độ evaluator **W=1 Local** (test/opt-in).
///
/// Hành vi phải **byte-identical** với [`run`]: cùng `Scheduler` một luồng, shared env, in trực
/// tiếp, cùng `VS0501`/`VS0505`/`VS0506`. Không tạo thread, không snapshot, không đổi default.
#[doc(hidden)]
pub fn run_workers_local(
    text: &str,
    hir: &Hir,
    symbols: &Symbols,
    types: &TypeTable,
    args: &[String],
) -> RunOutput {
    run_workers_local_with_hosts_caps(text, hir, symbols, types, args, None, None, None, None, &[])
}

/// Như [`run_workers_local`] nhưng gắn đủ host/caps như [`run_with_hosts_caps`].
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn run_workers_local_with_hosts_caps<'a>(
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
        crate::rt::exec::WorkerMode::Local,
        None,
        false,
        None,
        None,
    )
}

/// **VS3-3b/W5 (P2)** — chạy non-frame ở chế độ **`Parallel(n)`** (test/opt-in, CPU thuần).
///
/// Mỗi task spawn được đẩy lên `WorkerPool`; evaluator HIR dựng **trong worker** từ ảnh
/// `Arc<HirImage>`, env là snapshot top-level `SendValue::Map`. Output merge spawn order.
/// Không host/`chan(0)`/frame: task dùng các đường đó sẽ lỗi rõ (không fallback).
#[doc(hidden)]
pub fn run_workers_parallel(
    text: &str,
    hir: &Hir,
    symbols: &Symbols,
    types: &TypeTable,
    args: &[String],
    workers: usize,
) -> RunOutput {
    run_workers_parallel_mode(text, hir, symbols, types, args, workers, None, false, None)
}

/// Như [`run_workers_parallel`] nhưng dùng `SharedBudget` atomic; caller giữ `Arc` để đọc
/// `snapshot()` sau khi chạy (mọi lease đã drop).
#[doc(hidden)]
/// **ST-292 (P4)** — `Parallel(n)` có đủ host/caps (CLI `vis run --workers`).
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
fn run_workers_parallel_with_hosts_caps_noi<'a>(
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
pub fn run_workers_parallel_with_hosts_caps<'a>(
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
) -> RunOutput {
    run_workers_parallel_with_hosts_caps_noi(
        text, hir, symbols, types, args, ngoai, fs, net, db, caps, workers, budget, None,
    )
}

/// **B′** — như [`run_workers_parallel_with_hosts_caps`] nhưng nhận bảng ghi ngược.
#[allow(clippy::too_many_arguments)]
pub fn run_workers_parallel_with_hosts_caps_voi_bang_ghi<'a>(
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
    rec_ghi: &std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>,
) -> RunOutput {
    run_workers_parallel_with_hosts_caps_noi(
        text,
        hir,
        symbols,
        types,
        args,
        ngoai,
        fs,
        net,
        db,
        caps,
        workers,
        budget,
        Some(rec_ghi),
    )
}

pub fn run_workers_parallel_with_budget(
    text: &str,
    hir: &Hir,
    symbols: &Symbols,
    types: &TypeTable,
    args: &[String],
    workers: usize,
    budget: Arc<crate::rt::fee::SharedBudget>,
) -> RunOutput {
    run_workers_parallel_mode(
        text,
        hir,
        symbols,
        types,
        args,
        workers,
        Some(budget),
        false,
        None,
    )
}

/// **Test hook P2**: huỷ mọi task **trước khi** worker chạy (cancel hợp tác ở biên job).
#[doc(hidden)]
pub fn run_workers_parallel_cancel_before(
    text: &str,
    hir: &Hir,
    symbols: &Symbols,
    types: &TypeTable,
    args: &[String],
    workers: usize,
) -> RunOutput {
    run_workers_parallel_mode(text, hir, symbols, types, args, workers, None, true, None)
}

/// **Test hook P2**: huỷ các task đang chạy sau `ms` mili giây (safe point mỗi 1.024 bước).
#[doc(hidden)]
pub fn run_workers_parallel_cancel_after(
    text: &str,
    hir: &Hir,
    symbols: &Symbols,
    types: &TypeTable,
    args: &[String],
    workers: usize,
    ms: u64,
) -> RunOutput {
    run_workers_parallel_mode(
        text,
        hir,
        symbols,
        types,
        args,
        workers,
        None,
        false,
        Some(ms),
    )
}

#[allow(clippy::too_many_arguments)]
fn run_workers_parallel_mode(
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

/// **VS3-1d** — chạy chương trình **có async** bằng frame scheduler thật (không phải test
/// harness). Cùng host/args/caps với [`run_with_hosts_caps`]; caller (CLI) chỉ chọn hàm này khi
/// HIR có `async fn`. Sync vẫn đi `run`/`run_with_hosts_caps` nguyên vẹn.
///
/// Giới hạn đã biết: `std.net` read/accept/connect/write trên đường frame cần
/// `FrameReactorBackend` thật; API này không tự cấp adapter (W2/W3 sở hữu host). Không fallback
/// đồng bộ — thiếu backend sẽ là trap `VS0505` rõ, không chạy sai.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn run_async_with_hosts_caps<'a>(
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
) -> RunOutput {
    run_async_with_hosts_caps_sys(
        text, hir, symbols, types, args, ngoai, fs, net, db, None, None, caps,
    )
}

/// **Sóng 118 (VD-515)** — như [`run_async_with_hosts_caps`] nhưng nhận thêm host
/// `EnvHost`/`IoHost` cho đường async (không backend reactor).
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn run_async_with_hosts_caps_sys<'a>(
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
    caps: &[(u32, Value)],
) -> RunOutput {
    run_async_with_hosts_caps_backend_sys(
        text, hir, symbols, types, args, ngoai, fs, net, db, env, io, caps, None,
    )
}

/// **B′** — như [`run_async_with_hosts_caps_sys`] nhưng nhận bảng ghi ngược.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn run_async_with_hosts_caps_sys_voi_bang_ghi<'a>(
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
    caps: &[(u32, Value)],
    rec_ghi: &std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>,
) -> RunOutput {
    run_async_with_hosts_caps_backend_sys_voi_bang_ghi(
        text, hir, symbols, types, args, ngoai, fs, net, db, env, io, caps, None, rec_ghi,
    )
}

/// **VS3-1d/W1f** — như [`run_async_with_hosts_caps`] nhưng gắn thêm reactor backend production
/// (async net). Backend chia sẻ token/deadline với scheduler; `None` giữ đường test/fake.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn run_async_with_hosts_caps_backend<'a>(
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
    backend: Option<std::rc::Rc<std::cell::RefCell<dyn crate::rt::FrameReactorBackend>>>,
) -> RunOutput {
    run_async_with_hosts_caps_backend_sys(
        text, hir, symbols, types, args, ngoai, fs, net, db, None, None, caps, backend,
    )
}

/// **Sóng 118 (VD-515)** — như [`run_async_with_hosts_caps_backend`] nhưng nhận thêm host
/// `EnvHost`/`IoHost` cho đường async (main frame).
#[allow(clippy::too_many_arguments)]
fn run_async_with_hosts_caps_backend_sys_noi<'a>(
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
    caps: &[(u32, Value)],
    backend: Option<std::rc::Rc<std::cell::RefCell<dyn crate::rt::FrameReactorBackend>>>,
    rec_ghi: Option<&std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>>,
) -> RunOutput {
    // **ST-290 (VD-273)**: frame path dùng **cùng** ngân sách phiên (mặc định bật).
    crate::rt::fee::bat_dau_phien();
    let mut it = interp::Interp::new(hir, symbols, types);
    if let Some(bang) = rec_ghi {
        it.dat_bang_ghi(bang);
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
    if let Some(i) = io {
        it.set_io(i);
    }
    let fo = frame::run_frame_driver(
        &mut it,
        text,
        hir,
        symbols,
        types,
        args,
        frame::FrameConfig {
            backend,
            ..Default::default()
        },
    );
    RunOutput {
        stdout: fo.stdout,
        diagnostics: fo.diagnostics,
        value: fo.value,
        exit: fo.exit,
        steps: it.steps,
    }
}

#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn run_async_with_hosts_caps_backend_sys<'a>(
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
    caps: &[(u32, Value)],
    backend: Option<std::rc::Rc<std::cell::RefCell<dyn crate::rt::FrameReactorBackend>>>,
) -> RunOutput {
    run_async_with_hosts_caps_backend_sys_noi(
        text, hir, symbols, types, args, ngoai, fs, net, db, env, io, caps, backend, None,
    )
}

/// **B′** — như [`run_async_with_hosts_caps_backend_sys`] nhưng nhận bảng ghi ngược.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn run_async_with_hosts_caps_backend_sys_voi_bang_ghi<'a>(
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
    caps: &[(u32, Value)],
    backend: Option<std::rc::Rc<std::cell::RefCell<dyn crate::rt::FrameReactorBackend>>>,
    rec_ghi: &std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>,
) -> RunOutput {
    run_async_with_hosts_caps_backend_sys_noi(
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
        caps,
        backend,
        Some(rec_ghi),
    )
}

/// **ST-292 (P4)** — như [`run_async_with_hosts_caps_backend`] nhưng chạy frame + evaluator
/// **`Parallel(workers)`** (main frame đẩy `spawn` lên pool, task frame chạy local).
#[allow(clippy::too_many_arguments)]
fn run_async_workers_with_hosts_caps_noi<'a>(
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
    backend: Option<std::rc::Rc<std::cell::RefCell<dyn crate::rt::FrameReactorBackend>>>,
    rec_ghi: Option<&std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>>,
) -> RunOutput {
    crate::rt::fee::bat_dau_phien();
    let mut it = interp::Interp::new(hir, symbols, types);
    if let Some(bang) = rec_ghi {
        it.dat_bang_ghi(bang);
    }
    {
        let mut s = it.sched.borrow_mut();
        s.exec.mode = crate::rt::exec::WorkerMode::Parallel(workers.max(2));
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
    let fo = frame::run_frame_driver(
        &mut it,
        text,
        hir,
        symbols,
        types,
        args,
        frame::FrameConfig {
            backend,
            ..Default::default()
        },
    );
    RunOutput {
        stdout: fo.stdout,
        diagnostics: fo.diagnostics,
        value: fo.value,
        exit: fo.exit,
        steps: it.steps,
    }
}

#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn run_async_workers_with_hosts_caps<'a>(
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
    backend: Option<std::rc::Rc<std::cell::RefCell<dyn crate::rt::FrameReactorBackend>>>,
) -> RunOutput {
    run_async_workers_with_hosts_caps_noi(
        text, hir, symbols, types, args, ngoai, fs, net, db, caps, workers, budget, backend, None,
    )
}

/// **B′** — như [`run_async_workers_with_hosts_caps`] nhưng nhận bảng ghi ngược.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn run_async_workers_with_hosts_caps_voi_bang_ghi<'a>(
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
    backend: Option<std::rc::Rc<std::cell::RefCell<dyn crate::rt::FrameReactorBackend>>>,
    rec_ghi: &std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>,
) -> RunOutput {
    run_async_workers_with_hosts_caps_noi(
        text,
        hir,
        symbols,
        types,
        args,
        ngoai,
        fs,
        net,
        db,
        caps,
        workers,
        budget,
        backend,
        Some(rec_ghi),
    )
}
