// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — helper đồng bộ biến cấp tệp tách cơ cấu từ `frame/worker.rs`.
use super::*;

/// Chép `cap` (sym → giá trị mới) vào các khung gọi **không cô lập** của `frame` (bỏ qua env
/// chính là globals).
///
/// **ST-319c2 (#206)**: chỉ khung **closure bắt biến theo giá trị** (`by_value`) sống trên
/// snapshot nên **không** nhận ghi cấp tệp của frame khác. Khung hàm tên/thường — kể cả khung
/// hàm tên nằm **trên** closure trong stack và env dựng từ `globals` — vẫn đồng bộ F2/F3.
pub(super) fn nap_vao_env(frame: &mut IFrame<'_>, globals: &Env, cap: &[(u32, Value)]) {
    let envs: Vec<Env> = frame
        .calls
        .iter()
        .filter(|cf| !cf.by_value)
        .map(|cf| cf.env.clone())
        .collect();
    for env in envs {
        if Rc::ptr_eq(&env, globals) {
            continue;
        }
        let mut e = env.borrow_mut();
        for (k, v) in cap {
            // Chỉ cập nhật ô mà frame đã có — không kéo biến top-level vào env vốn không thấy nó.
            if e.contains_key(k) {
                e.insert(*k, v.clone());
            }
        }
    }
}

/// `sym` mà work-item **có thể ghi** vào env hiện tại (gán biến, gán đường, writeback `push`).
///
/// Chỉ ba đường này ghi được biến cấp tệp: `let`/`var` top-level đã chạy trước `main` (và khi
/// không có `main` thì env chính **là** globals), còn bind pattern trong thân là sym cục bộ.
///
/// **F3 (P3-1/P3-2)**: `ApplyMethod`/`RedispatchMethod` chỉ **writeback** với `push`
/// (`method_writeback`), nên method chỉ đọc (`len`/`get`/`keys`/`first`/…) không đánh dirty.
pub(super) fn sym_ghi_cua(w: &Work<'_>) -> Option<u32> {
    match w {
        Work::ApplyAssignVar { sym, .. } => Some(*sym),
        Work::ApplyAssignPath(a) => Some(a.sym),
        Work::ApplyMethod {
            name,
            base_var: Some(sym),
            ..
        }
        | Work::RedispatchMethod {
            name,
            base_var: Some(sym),
            ..
        } if name.as_str() == "push" => Some(*sym),
        _ => None,
    }
}

/// Ghi **một** biến cấp tệp vừa đổi về `it.env` (globals) rồi cập nhật mọi khung gọi đang treo
/// của cùng frame — nhờ vậy `print(g)` ngay sau `tang()` (cùng một step) vẫn thấy giá trị mới,
/// và frame khác (task/main) thấy được khi resume.
///
/// Trả `true` nếu đúng là biến cấp tệp (đã ghi globals và cần đánh dấu dirty); `false` với tham
/// số/`let` cục bộ. Khi env chính **là** globals (chương trình không có `main`) thì lệnh ghi đã
/// vào globals từ trước, nhưng vẫn phải trả `true` để task frame khác nhận được ở lần resume.
pub(super) fn ghi_bien_cap_tep(it: &Interp<'_>, frame: &mut IFrame<'_>, sym: u32) -> bool {
    let globals = it.env.clone();
    let env = frame.cur().env.clone();
    let Some(v) = env.borrow().get(&sym).cloned() else {
        return false;
    };
    // Sym cục bộ (tham số/`let` trong thân) không có trong globals ⇒ không đụng.
    if !globals.borrow().contains_key(&sym) {
        return false;
    }
    if !Rc::ptr_eq(&env, &globals) {
        globals.borrow_mut().insert(sym, v.clone());
        let cap = [(sym, v)];
        nap_vao_env(frame, &globals, &cap);
    }
    true
}
