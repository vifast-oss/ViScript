// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-259** — gắn tham số + default cho cả hàm tên, `main`, và task `async`.
//!
//! Tách khỏi `frame.rs` để giữ luật R1 (≤1500 dòng/tệp). Đây là module con của `frame` nên
//! thấy `Interp`/`IFrame`/`eval_expr_in`/`Env` qua `super::*`; API không đổi.
use super::*;
pub(super) use crate::interp::goi::opt_depth_ty;

/// **VD-262**: khởi tạo `let`/`var` cấp tệp trước `fn main` ở đường frame.
///
/// Gọi **sau** khi `const` đã vào `globals`; đặt `it.env` dùng chung `globals` để initializer
/// thấy hằng/biến trước đó, rồi đăng ký `var` cấp tệp vào tập mutable của frame. Trả `Some(trap)`
/// khi khai báo trap; `Abort::Ret`/`Pending` (không hợp lệ ở cấp tệp) giữ hợp đồng cũ ⇒ `None`.
pub(super) fn khoi_tao_bien_cap_tep_frame<'a>(
    it: &mut Interp<'a>,
    hir: &vis_hir::hir::Hir,
    globals: &Env,
    mutable: &Rc<RefCell<crate::interp::FnvSet<u32>>>,
) -> Option<Trap> {
    it.env = globals.clone();
    // **ST-320b (#212)**: `env_module` phải trỏ cùng `globals` — nếu không, giá trị hàm tên
    // tạo trong closure chụp map rỗng của `Interp::new` (P2-2 ST-319e).
    it.dat_env_module(globals.clone());
    let loi = match it.khoi_tao_bien_cap_tep() {
        Ok(()) => None,
        Err(Abort::Trap(t)) => Some(t),
        Err(_) => None,
    };
    for s in &hir.stmts {
        if let HStmt::Var { sym, .. } = s {
            mutable.borrow_mut().insert(*sym);
        }
    }
    loi
}

/// **VD-259**: gắn tham số + default vào một env mới — **một** helper dùng chung cho hàm tên
/// (`dispatch`), `main`, và thân task `async`. Nhờ vậy default không bị bỏ qua ở hai đường sau.
#[allow(clippy::too_many_arguments)]
pub(super) fn env_for_params<'a>(
    it: &mut Interp<'a>,
    params: &'a [HParam],
    positional: &[Value],
    named: &[(String, Value)],
    globals: &Env,
    mutable: &Rc<RefCell<crate::interp::FnvSet<u32>>>,
    ten: &str,
    span: Span,
) -> R<Env> {
    let env = Rc::new(RefCell::new(globals.borrow().clone()));
    for (i, p) in params.iter().enumerate() {
        if p.variadic {
            let con: Vec<Value> = positional.iter().skip(i).cloned().collect();
            env.borrow_mut().insert(p.sym, Value::list(con));
            continue;
        }
        // **ST-844**: `gop_tham_so` để `Unit` ở chỗ trống (tham số `--tên` bị bỏ qua); VM xử lý
        // y hệt ở prologue "ô còn `()` ⇒ gán default" nên hai đường khớp.
        let v = positional
            .get(i)
            .filter(|v| !(matches!(v, Value::Unit) && p.default.is_some()))
            .cloned()
            .or_else(|| {
                named
                    .iter()
                    .find(|(n, _)| *n == p.name)
                    .map(|(_, v)| v.clone())
            });
        let v = match v {
            Some(v) => v,
            None => match &p.default {
                Some(d) => eval_expr_in(it, d, &env, mutable)?,
                None => {
                    return Err(Abort::Trap(Trap::mau(
                        RT,
                        "t0574",
                        span,
                        &[(p.name).to_string(), (ten).to_string()],
                    )))
                }
            },
        };
        let v = match &p.ty {
            vis_hir::Type::Opt(_) => crate::lift::lift_opt(v, opt_depth_ty(&p.ty)),
            _ => v,
        };
        if p.is_var_self {
            mutable.borrow_mut().insert(p.sym);
        }
        env.borrow_mut().insert(p.sym, v);
    }
    Ok(env)
}
