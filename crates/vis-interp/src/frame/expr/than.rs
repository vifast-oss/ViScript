// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — helper gán/gọi hàm của frame evaluator tách cơ cấu từ `frame/expr.rs`.
use super::*;

/// **VD-270** — dựng các bước gán từ **cùng** `interp::gan_long::thu_duong` (không lặp luật
/// `?.`/gốc); chỉ đổi nút HIR thành bước `NutGan` (chỉ số chưa đánh giá).
pub(crate) fn thu_duong<'a>(t: &'a HExpr, span: Span) -> R<(u32, Vec<NutGan<'a>>)> {
    let mut nut = Vec::new();
    crate::interp::gan_long::thu_duong(t, &mut nut, span)?;
    let Some(sym) = crate::interp::gan_long::goc_var(t) else {
        return Err(Abort::Trap(Trap::mau(RT, "t0568", span, &[])));
    };
    let nuts = nut
        .into_iter()
        .map(|n| match n {
            HExpr::Field { name, .. } => NutGan::Truong(name.clone()),
            HExpr::Index { index, .. } => NutGan::ChiSo(index.as_ref()),
            _ => unreachable!("`thu_duong` chỉ trả `Field`/`Index`"),
        })
        .collect();
    Ok((sym, nuts))
}

/// **VD-270** — lập work cho đích gán **đường** (`Field`/`Index`, gốc `var`).
///
/// Thứ tự thi hành (work stack LIFO): đọc gốc **một lần** → từng bước gốc→lá (mỗi chỉ số
/// đánh giá đúng thứ tự, **đọc tầng giữa ngay sau bước** để trap sớm như interp/codegen) →
/// vế phải → ghi lá rồi dựng lại từng tầng bằng [`crate::gan::gan_duong`].
pub(crate) fn schedule_assign_path<'a>(
    it: &mut Interp<'a>,
    frame: &mut IFrame<'a>,
    target: &'a HExpr,
    op: AssignOp,
    value: &'a HExpr,
    span: Span,
) -> R<()> {
    let (sym, nuts) = thu_duong(target, span)?;
    let root = frame
        .cur()
        .env
        .borrow()
        .get(&sym)
        .cloned()
        .ok_or_else(|| Abort::Trap(Trap::mau(RT, "t0566", span, &[])))?;
    // Đích `Opt` được nâng vế phải như interp/codegen (`assign_depth`/`lift_assign_set`).
    let opt_depth = it
        .expr_ty(target, &root)
        .as_ref()
        .map(opt_depth_ty)
        .unwrap_or(0);
    // Bước cuối mới đẩy `ApplyAssignPath` + `Eval(value)` (LIFO: đường chạy trước vế phải).
    frame.cur().work.push(Work::AssignPathStep(AssignPathStep {
        sym,
        nuts: Rc::new(nuts),
        k: 0,
        op,
        span,
        root,
        duong: Vec::new(),
        opt_depth,
        sau_chi_so: false,
        value,
    }));
    Ok(())
}

/// Gọi một giá trị hàm (closure/builtin value/record ctor) — mirror `call_value`.
pub(crate) fn call_value<'a>(
    it: &mut Interp<'a>,
    frame: &mut IFrame<'a>,
    f: Value,
    pos: Vec<Value>,
    named: Vec<(String, Value)>,
    span: Span,
) -> R<()> {
    match f {
        Value::Fn(c) => {
            // **ST-844c3**: `--tên` closure — hoán vị theo tham số khai báo (giá trị đã eval
            // theo thứ tự nguồn ở `ApplyCall`); trước đây frame bỏ qua `named` ⇒ VS0501 arity.
            let pos = if named.is_empty() {
                pos
            } else {
                it.xep_named_closure(&c, pos, named, span)?
            };
            if pos.len() != c.params.len() {
                return Err(Abort::Trap(crate::interp::goi::loi_arity(
                    &c.name,
                    c.params.len(),
                    pos.len(),
                    span,
                )));
            }
            if it.profile_on {
                vis_core::profile::ghi_nhan_goi(&c.name);
            }
            // **ST-319c2 (#206)**: lambda (`name` rỗng, tạo bởi `MakeLambda`) chụp biến theo
            // **giá trị** — mỗi lần gọi có env riêng từ snapshot `c.env`, gộp thay đổi về
            // `c.env` khi khung xong (không đụng `globals`).
            // **ST-320b (#212)**: giá trị hàm **tên** (`let h = tang`) không bắt biến — chạy
            // trên **env module** như `call_hfn` non-frame (ST-319e) và **không merge** ngược
            // vào `c.env`; trước đây `merge` chép snapshot hàm tên vào env closure, khiến
            // closure thấy global vừa ghi (`1,1,1` thay vì VM `0,0,1`).
            let la_closure = c.name.is_empty();
            let goc = if la_closure {
                c.env.clone()
            } else {
                it.env_module()
            };
            // **VD-258**: mỗi lần gọi closure có **env riêng** (snapshot của env bắt).
            // Trước đây dùng chung `c.env` ⇒ lần gọi B đang treo/đã xong xoá tham số của
            // lần gọi A đang treo. Gộp biến bắt về `c.env` khi khung xong (xem frame.rs).
            let env = Rc::new(RefCell::new(goc.borrow().clone()));
            let mut restore = Vec::new();
            for (i, p) in c.params.iter().enumerate() {
                restore.push((*p, env.borrow().get(p).cloned()));
                let depth = c.param_depths.get(i).copied().unwrap_or(0);
                env.borrow_mut()
                    .insert(*p, opt_lift_maybe(pos[i].clone(), depth));
            }
            // `c.body` là HBody sở hữu trong Value::Fn. Frame evaluator cần tham chiếu
            // `'static` để `Work` sống qua suspend; closure cache bản dựng **một lần cho mỗi
            // closure** (VD-259) — không còn `Box::leak` ở mỗi lần gọi.
            let body: &'static HBody = c.frame_body_static();
            // **ST-681 (VD-731)**: thân closure **biểu thức** (lambda `x => …`) phải kết thúc
            // bằng `SetLast` — bản cũ dùng `PushLast` nên giá trị vừa eval bị bỏ và khung trả
            // `()`; chỉ đường frame (chương trình có `async fn`) mắc, VM/interp thường đúng.
            let work = match body {
                HBody::Expr(e) => vec![Work::SetLast, Work::Eval(e.as_ref())],
                HBody::Stmts(st) => initial_work(st.as_slice()),
            };
            frame.calls.push(CallFrame {
                env,
                ret_depth: c.ret_depth,
                work,
                last: None,
                loops: Vec::new(),
                restore,
                merge: la_closure.then(|| c.env.clone()),
                // **ST-319c2 (#206)**: lambda bắt biến theo **giá trị** — khung này cô lập với
                // `globals`. Giá trị hàm của **hàm tên** (`let f = tang`) chạy trên env module
                // như interp/VM ⇒ `false`.
                by_value: la_closure,
                push_stmt: None,
                scopes: Vec::new(),
                defers: Vec::new(),
                defer_marks: Vec::new(),
            });
            Ok(())
        }
        Value::Builtin(name) => {
            let v = crate::builtin::call(it, name, pos, span)?;
            let _ = named;
            frame.push_val(v);
            Ok(())
        }
        Value::Record(r) if r.fields.is_empty() => {
            frame.push_val(Value::record_ten(r.name.clone(), named));
            Ok(())
        }
        other => {
            let _ = named;
            Err(Abort::Trap(crate::interp::goi::loi_khong_phai_ham(
                &other, span,
            )))
        }
    }
}

/// Tên builtin được frame evaluator chấp nhận: 8 tên ngắn (`SIGS`) **và** `std.*`.
pub(crate) fn is_builtin_name(name: &str) -> bool {
    frame_builtin_name(name).is_some() || matches!(name, "$select_wait" | "$select_take")
}

/// **ST-888**: payload ngắn (`&'static str`) của tên builtin/std — cùng dạng `builtin_name`
/// của interp (không nhận `exec.*` ở vị trí giá trị).
pub(crate) fn frame_builtin_name(name: &str) -> Option<&'static str> {
    crate::builtin::SIGS
        .iter()
        .find(|s| s.name == name)
        .map(|s| s.name)
        .or_else(|| {
            name.strip_prefix("std/")
                .and_then(vis_hir::stdlib::sig_of)
                .map(|f| f.name)
        })
}
