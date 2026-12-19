// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-839 (`ST-824b`)** — phiên chạy có state bền cho REPL.
//!
//! Tách khỏi `lib.rs` để giữ trần R1-mềm (≤ 1.000 dòng/tệp nguồn). API công khai vẫn là
//! [`run_voi_env`], re-export ở gốc crate.

use vis_core::{RunOutput, Value};
use vis_hir::hir::Hir;
use vis_hir::{Symbols, TypeTable};

use crate::interp;

/// **ST-839 (`ST-824b`)** — chuyển `Interp` đã chạy thành `RunOutput` + env cấp tệp cuối
/// (REPL dùng env để giữ đột biến bên trong hàm/vòng lặp qua lượt).
pub(crate) fn ket_qua_chay<'a>(
    mut it: interp::Interp<'a>,
    text: &str,
    args: &[String],
) -> (RunOutput, vis_core::value::Env) {
    let res = it.run_program(args);
    let stdout = it.take_stdout();
    let steps = it.steps;
    let env = it.env.clone();
    let out = match res {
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
    };
    (out, env)
}

/// **ST-839 (`ST-824b`)** — chạy một lượt REPL với **state bền**: khôi phục `env` cấp tệp
/// của lượt trước, bỏ qua các câu lệnh cấp tệp đã chạy (`bo_qua_truoc` = độ dài prefix),
/// rồi trả `(RunOutput, env cuối)` để phiên lưu cho lượt sau.
///
/// `text`/`hir` vẫn là **toàn bộ** prefix + khối mới để kiểu/`fn`/`let` nhìn thấy nhau;
/// chỉ phần câu lệnh trước mốc là không chạy lại. Item (`fn`/`const`/`enum`/…) vẫn được
/// `Interp::new` nạp lại theo HIR mới.
pub fn run_voi_env(
    text: &str,
    hir: &Hir,
    symbols: &Symbols,
    types: &TypeTable,
    args: &[String],
    env_theo_ten: Option<&std::collections::HashMap<String, Value>>,
    bo_qua_truoc: usize,
) -> (RunOutput, std::collections::HashMap<String, Value>) {
    crate::rt::fee::bat_dau_phien();
    let mut it = interp::Interp::new(hir, symbols, types);
    // **ST-1372**: REPL không dùng `fn main` làm entry point tự động; `main` chỉ callable.
    it.bo_qua_main();
    if let Some(ten) = env_theo_ten {
        // Khoá theo **tên** rồi ánh xạ sang `sym` của HIR hiện tại: `sym` không ổn định
        // khi thêm `fn`/item ở lượt sau, còn tên cấp tệp thì ổn định.
        let env: vis_core::value::Env =
            std::rc::Rc::new(std::cell::RefCell::new(nap_env_theo_ten(hir, ten)));
        it.dat_env_phien(env);
        it.dat_bo_qua_truoc(bo_qua_truoc);
    }
    let (out, env) = ket_qua_chay(it, text, args);
    (out, gom_env_theo_ten(hir, &env))
}

/// Gom binding cấp tệp của `pat` có giá trị trong `env` (đệ quy pattern).
fn gom_pat_ten(
    pat: &vis_hir::hir::HPat,
    env: &std::collections::HashMap<u32, Value>,
    out: &mut std::collections::HashMap<String, Value>,
) {
    use vis_hir::hir::HPat;
    match pat {
        HPat::Bind { name, sym, .. } => {
            if let Some(v) = env.get(sym) {
                out.insert(name.clone(), v.clone());
            }
        }
        HPat::Ctor { args, .. }
        | HPat::Tuple { items: args, .. }
        | HPat::List { items: args, .. } => {
            for p in args {
                gom_pat_ten(p, env, out);
            }
        }
        HPat::Record { fields, .. } => {
            for (_, p) in fields {
                if let Some(p) = p {
                    gom_pat_ten(p, env, out);
                }
            }
        }
        HPat::Or { alts, .. } => {
            for p in alts {
                gom_pat_ten(p, env, out);
            }
        }
        HPat::Range { lo, hi, .. } => {
            for p in [lo, hi].into_iter().flatten() {
                gom_pat_ten(p, env, out);
            }
        }
        HPat::Wild { .. } | HPat::Lit { .. } | HPat::Rest { .. } => {}
    }
}

/// Ảnh chụp `tên → Value` của các binding **cấp tệp** (bỏ local/params đã restore).
fn gom_env_theo_ten(
    hir: &Hir,
    env: &vis_core::value::Env,
) -> std::collections::HashMap<String, Value> {
    use vis_hir::hir::{HItem, HStmt};
    let e = env.borrow();
    let mut out = std::collections::HashMap::new();
    for s in &hir.stmts {
        match s {
            HStmt::Let { pat, .. } => gom_pat_ten(pat, &e, &mut out),
            HStmt::Var { sym, name, .. } => {
                if let Some(v) = e.get(sym) {
                    out.insert(name.clone(), v.clone());
                }
            }
            _ => {}
        }
    }
    for it in &hir.items {
        if let HItem::Const(c) = it {
            if let Some(v) = e.get(&c.sym) {
                out.insert(c.name.clone(), v.clone());
            }
        }
    }
    out
}

/// Dựng `sym → Value` cho HIR hiện tại từ ảnh chụp theo tên.
fn nap_env_theo_ten(
    hir: &Hir,
    ten: &std::collections::HashMap<String, Value>,
) -> std::collections::HashMap<u32, Value> {
    use vis_hir::hir::{HItem, HStmt};
    fn nap_pat(
        pat: &vis_hir::hir::HPat,
        ten: &std::collections::HashMap<String, Value>,
        out: &mut std::collections::HashMap<u32, Value>,
    ) {
        use vis_hir::hir::HPat;
        match pat {
            HPat::Bind { name, sym, .. } => {
                if let Some(v) = ten.get(name) {
                    out.insert(*sym, v.clone());
                }
            }
            HPat::Ctor { args, .. }
            | HPat::Tuple { items: args, .. }
            | HPat::List { items: args, .. } => {
                for p in args {
                    nap_pat(p, ten, out);
                }
            }
            HPat::Record { fields, .. } => {
                for (_, p) in fields {
                    if let Some(p) = p {
                        nap_pat(p, ten, out);
                    }
                }
            }
            HPat::Or { alts, .. } => {
                for p in alts {
                    nap_pat(p, ten, out);
                }
            }
            HPat::Range { lo, hi, .. } => {
                for p in [lo, hi].into_iter().flatten() {
                    nap_pat(p, ten, out);
                }
            }
            HPat::Wild { .. } | HPat::Lit { .. } | HPat::Rest { .. } => {}
        }
    }
    let mut out = std::collections::HashMap::new();
    for s in &hir.stmts {
        match s {
            HStmt::Let { pat, .. } => nap_pat(pat, ten, &mut out),
            HStmt::Var { sym, name, .. } => {
                if let Some(v) = ten.get(name) {
                    out.insert(*sym, v.clone());
                }
            }
            _ => {}
        }
    }
    for it in &hir.items {
        if let HItem::Const(c) = it {
            if let Some(v) = ten.get(&c.name) {
                out.insert(c.sym, v.clone());
            }
        }
    }
    out
}
