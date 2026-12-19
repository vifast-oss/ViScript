// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-322a** — helper của `vis run`, tách **nguyên văn** từ `cli/run_cmd.rs` (R1 headroom).

use super::*;

/// **ST-240 / VD-242 §4 (nợ #177)**: trap runtime mang `Span.file` của module, nhưng
/// `Trap::to_diag` tính `line/col` trên văn bản **tệp chính**. Ánh xạ lại về đúng tệp + văn bản đã
/// chuẩn hoá CRLF→LF (cùng thứ tự byte với `span`) trước khi in. Với tệp chính, giữ nguyên đường
/// dẫn người dùng nhập (`tep`) để không đổi định dạng chẩn đoán cũ.
///
/// **ST-367a (VD-396, #99)**: bytecode giờ mang `file_id` (`vis_bytecode::Span`) nên VM dựng lại
/// `Span::new_file` ở `vm/exec.rs` — `d.span.file` là **nguồn sự thật**, không cần đoán theo độ dài
/// byte nữa. Heuristic dưới chỉ còn là hàng rào cho span **tổng hợp** `(0,0)` (verify-failure,
/// frame-test) phát ra trước khi có thông tin tệp.
pub(crate) fn vi_tri_runtime(
    file_rel: &[String],
    files: &[modules::FileUnit],
    tep: &str,
    d: &vis_syntax::Diagnostic,
) -> (String, u32, u32) {
    let rel_chinh = file_rel.first().cloned().unwrap_or_default();
    let rel = file_rel
        .get(d.span.file as usize)
        .cloned()
        .unwrap_or_else(|| rel_chinh.clone());
    // **VM (#177, cũ)**: bytecode `Span` từng chỉ lưu `start/end` ⇒ trap trong module mang
    // `file = 0`. Từ ST-367a, span thật đã có `file_id` ⇒ nhánh này **chỉ** chạy cho span tổng hợp
    // `(0,0)`; với span thật ta tin `file` và bỏ qua phỏng đoán (hai module có thể trùng byte-span).
    // Điều kiện "duy nhất" tránh đoán sai khi nhiều tệp cùng đủ dài.
    let mut rel = rel;
    if d.span.file == 0 && d.span.start == 0 && d.span.end == 0 {
        let cover = |t: &str| {
            let n = vis_syntax::lex::normalize_source(t);
            d.span.end <= n.len()
                && n.is_char_boundary(d.span.start)
                && n.is_char_boundary(d.span.end)
        };
        let chinh_cover = files
            .iter()
            .find(|f| f.rel == rel_chinh)
            .map(|f| cover(&f.text))
            .unwrap_or(false);
        if !chinh_cover {
            let mut ung_vien: Vec<&modules::FileUnit> = files
                .iter()
                .filter(|f| f.rel != rel_chinh && cover(&f.text))
                .collect();
            if ung_vien.len() == 1 {
                rel = ung_vien.remove(0).rel.clone();
            }
        }
    }
    // Đường dẫn hiển thị: tệp chính giữ nguyên đối số người dùng; module ⇒ `thư_mục_chính/rel`.
    // **ST-711 (VD-762)**: chạy từ gói `.visb` ⇒ đổi tiền tố thư mục tạm thành `<gói>!<rel>`.
    let duong = if rel == rel_chinh {
        tep.to_string()
    } else {
        std::path::Path::new(tep)
            .parent()
            .unwrap_or_else(|| std::path::Path::new(""))
            .join(&rel)
            .to_string_lossy()
            .to_string()
    };
    let hien = crate::cli::bundle::ten_hien(&duong);
    let (mut line, mut col) = (d.line, d.col);
    if let Some(f) = files.iter().find(|f| f.rel == rel) {
        let norm = vis_syntax::lex::normalize_source(&f.text);
        (line, col) = modules::vi_tri(&norm, d.span);
    }
    (hien, line, col)
}

/// Ghi ra stdout **một lần**; `BrokenPipe` (vd `vis fmt … | head`) ⇒ im lặng thoát 0, không panic.
/// Lỗi I/O khác ⇒ báo stderr và trả `false` (caller thoát 2).
pub(crate) fn xuat_stdout(s: &str) -> bool {
    use std::io::Write;
    let stdout = std::io::stdout();
    let mut w = stdout.lock();
    match w.write_all(s.as_bytes()).and_then(|()| w.flush()) {
        Ok(()) => true,
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(0),
        Err(e) => {
            eprintln!("# không ghi được stdout: {e}");
            false
        }
    }
}

/// Escape ký tự điều khiển để chẩn đoán nằm gọn trên **một** dòng (TAP/stderr).
pub(crate) fn dong_chan_doan(code: &str, line: u32, col: u32, message: &str) -> String {
    format!(
        "{code} {line}:{col} {}",
        message
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}

/// **ST-238 / VD-242 (nợ #181)**: `--dry`/`--sandbox-check` không được nuốt lỗi cú pháp rồi in
/// “không khai báo quyền” với exit 0. Probes chỉ đọc CST nên trước đây bỏ qua chẩn đoán parse.
/// Ta kiểm parse ngay sau khi đọc tệp, in cùng định dạng `vis run` và trả exit 2 như đường thường.
pub(crate) fn kiem_cu_phap_probe(
    tep: &str,
    text: &str,
    mode: Mode,
    lang: Lang,
) -> Option<ExitCode> {
    let parsed = vis_syntax::parse(text, mode);
    let loi: Vec<_> = parsed
        .diagnostics
        .iter()
        .filter(|d| d.code.severity == vis_diag::Severity::Error)
        .collect();
    if loi.is_empty() {
        return None;
    }
    for d in loi {
        let msg = vis_diag::render_chi_tiet(d.code, d.msg_id, &d.args, lang, &d.message);
        eprintln!("{tep}:{}:{}: error {}: {msg}", d.line, d.col, d.code.short);
    }
    Some(ExitCode::from(2))
}

/// **VD-270 / ST-1390**: đo **đồng hồ tường** quanh **đúng một** lời gọi runtime (`f`), và
/// (khi `ho_so`) bật/tắt bộ đếm lời gọi hàm của `vis-core`.
///
/// Trả `(kết quả, Some(µs), lời gọi)` khi `bat` (`--time`) **hoặc** `ho_so` (`--profile`);
/// `(kết quả, None, rỗng)` khi không xin cả hai (đường cũ, không đo). Ranh giới: từ ngay **trước**
/// lời gọi interp/VM (sau nạp–parse–tyck–codegen–cache) tới ngay **sau** khi runtime trả về;
/// **không** tính in stdout/TAP/chẩn đoán hay dọn phiên DB.
pub(super) fn do_luong_chay<T>(
    bat: bool,
    ho_so: bool,
    f: impl FnOnce() -> T,
) -> (T, Option<u128>, Vec<(String, u64)>) {
    if !bat && !ho_so {
        return (f(), None, Vec::new());
    }
    if ho_so {
        vis_core::profile::bat_dau_thu_goi();
    }
    let t0 = std::time::Instant::now();
    let kq = f();
    let us = Some(t0.elapsed().as_micros());
    let goi = if ho_so {
        vis_core::profile::ket_thuc_thu_goi()
    } else {
        Vec::new()
    };
    (kq, us, goi)
}

/// **VS3-1d (VD-271)** — chọn frame runtime khi HIR cần frame driver. Chương trình sync không có
/// `async fn`/`chan`/`spawn`/`await` ⇒ giữ nguyên `Interp::run`/`Vm::run` (byte-identical).
///
/// **ST-409f (`ADR-012` Pha 1, `VD-476` §2.1)** — mở rộng `hir_co_async` thành **`hir_can_frame`**:
/// duyệt **đệ quy** cả `items` (`Fn`/`Impl`/`Trait`/`Const`) **và** `stmts`, trả `true` khi gặp
/// `async fn`, `HExpr::ChanNew` (kể cả `chan[T](0)` trong `fn main` **không** `async`),
/// `HExpr::Spawn`, hoặc `HExpr::Await`. Nhờ vậy `chan(0)` rendezvous đi đúng đường **frame driver**
/// (wait-set + `frame_stuck_trap` ⇒ `VS0505`) thay vì non-frame (exit 1 im lặng).
pub(crate) fn hir_can_frame(h: &vis_hir::Hir) -> bool {
    h.items.iter().any(can_frame_item) || h.stmts.iter().any(can_frame_stmt)
}

/// **Item** cần frame khi `async fn` hoặc thân/method của nó cần frame.
fn can_frame_item(it: &vis_hir::hir::HItem) -> bool {
    use vis_hir::hir::HItem;
    match it {
        HItem::Fn(f) => can_frame_fn(f),
        HItem::Impl(i) => i.methods.iter().any(can_frame_fn),
        HItem::Trait(t) => t.methods.iter().any(can_frame_fn),
        HItem::Const(c) => can_frame_expr(&c.value),
        _ => false,
    }
}

/// Hàm/method: `async fn` **hoặc** thân cần frame.
fn can_frame_fn(f: &vis_hir::hir::HFn) -> bool {
    f.is_async || f.body.iter().any(can_frame_stmt)
}

/// Duyệt **đệ quy** một câu lệnh (mọi biểu thức con + thân khối lồng).
fn can_frame_stmt(st: &vis_hir::hir::HStmt) -> bool {
    use vis_hir::hir::HStmt;
    match st {
        HStmt::Let { init, else_, .. } => {
            can_frame_expr(init)
                || else_
                    .as_ref()
                    .is_some_and(|e| e.body.iter().any(can_frame_stmt))
        }
        HStmt::Var { init, .. } => can_frame_expr(init),
        HStmt::Assign { target, value, .. } => can_frame_expr(target) || can_frame_expr(value),
        HStmt::Expr(e) | HStmt::Defer { expr: e, .. } => can_frame_expr(e),
        HStmt::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            can_frame_cond(cond)
                || then.iter().any(can_frame_stmt)
                || elifs
                    .iter()
                    .any(|(c, b)| can_frame_cond(c) || b.iter().any(can_frame_stmt))
                || else_.as_ref().is_some_and(|b| b.iter().any(can_frame_stmt))
        }
        HStmt::For { iter, body, .. } => can_frame_expr(iter) || body.iter().any(can_frame_stmt),
        HStmt::While { cond, body, .. } => can_frame_cond(cond) || body.iter().any(can_frame_stmt),
        HStmt::Loop { body, .. } => body.iter().any(can_frame_stmt),
        HStmt::Scope { body, .. } => body.iter().any(can_frame_stmt),
        HStmt::Return { value, .. } => value.as_ref().is_some_and(can_frame_expr),
        HStmt::Match { subject, arms, .. } => {
            can_frame_expr(subject)
                || arms.iter().any(|a| {
                    a.guard.as_ref().is_some_and(can_frame_expr)
                        || a.body.iter().any(can_frame_stmt)
                })
        }
        HStmt::Block { body, .. } => body.iter().any(can_frame_stmt),
        HStmt::Break { .. } | HStmt::Continue { .. } => false,
    }
}

/// `chan[T](n)` với `n` **literal số nguyên dương** ⇒ không cần frame (không thể *park* vì rendezvous).
fn la_cap_duong(cap: &vis_hir::hir::HExpr) -> bool {
    match cap {
        vis_hir::hir::HExpr::Lit { lit, .. }
            if lit.kind == vis_hir::hir::LitKind::Int && lit.ty() == vis_hir::ty::Type::Int =>
        {
            lit.text.parse::<i64>().is_ok_and(|n| n > 0)
        }
        _ => false,
    }
}

/// Điều kiện `if`/`elif` (biểu thức thường hoặc `if let`).
fn can_frame_cond(c: &vis_hir::hir::HCond) -> bool {
    match c {
        vis_hir::hir::HCond::Expr(e) => can_frame_expr(e),
        vis_hir::hir::HCond::Let { value, .. } => can_frame_expr(value),
    }
}

/// Duyệt **đệ quy** một biểu thức; `true` khi gặp `ChanNew`/`Spawn`/`Await` ở **bất kỳ** độ sâu.
fn can_frame_expr(e: &vis_hir::hir::HExpr) -> bool {
    use vis_hir::hir::{HBody, HExpr, InterpPart};
    /// Duyệt danh sách biểu thức.
    fn ds(xs: &[HExpr]) -> bool {
        xs.iter().any(can_frame_expr)
    }
    /// Duyệt các biểu thức "con" của câu lệnh trong thân khối (lambda/if/match).
    fn khoi(xs: &[vis_hir::hir::HStmt]) -> bool {
        xs.iter().any(can_frame_stmt)
    }
    match e {
        // **Ba nút quyết định** (ADR-012).
        //
        // **ST-409f**: chỉ `chan` **có thể chặn** mới cần frame driver. `chan[T](n)` với `n` **literal
        // dương** không bao giờ *park* vì rendezvous (hàng đợi có chỗ), và đường non-frame đã có
        // deadlock `VS0505` cho kênh đầy/rỗng ⇒ giữ nguyên đường cũ (byte-identical, không đổi
        // định tuyến của chương trình `chan(1)`/`chan(3)` sẵn có). `chan(0)` **rendezvous** hoặc
        // capacity **động** (`let n = 0`) ⇒ frame driver.
        HExpr::ChanNew { cap, .. } => !la_cap_duong(cap),
        // ST-410a (VD-477, ADR-013 Pha 2 / hậu kiểm ST-409f): trả true trực tiếp để không bao giờ
        // bỏ sót spawn/await dù gọi qua closure/biến hàm từ module khác.
        HExpr::Spawn { .. } => true,
        HExpr::Await { .. } => true,
        HExpr::Lit { .. } | HExpr::Var { .. } | HExpr::CmdBlock { .. } | HExpr::Error { .. } => {
            false
        }
        HExpr::Bin { lhs, rhs, .. } => can_frame_expr(lhs) || can_frame_expr(rhs),
        HExpr::Un { expr, .. } | HExpr::Try { expr, .. } | HExpr::Ref { expr, .. } => {
            can_frame_expr(expr)
        }
        HExpr::Call {
            callee,
            args,
            named,
            ..
        } => {
            // **ST-1441**: cú pháp `select:` hạ thành `$select_wait` — luôn cần frame driver.
            matches!(
                &**callee,
                HExpr::Var { name, .. } if name == "$select_wait"
            ) || can_frame_expr(callee)
                || ds(args)
                || named.iter().any(|(_, x)| can_frame_expr(x))
        }
        HExpr::Field { base, .. } => can_frame_expr(base),
        HExpr::Index { base, index, .. } => can_frame_expr(base) || can_frame_expr(index),
        HExpr::List { items, .. }
        | HExpr::Set { items, .. }
        | HExpr::Tuple { items, .. }
        | HExpr::EnumLit { args: items, .. } => ds(items),
        HExpr::Map { entries, .. } => entries
            .iter()
            .any(|(k, v)| can_frame_expr(k) || can_frame_expr(v)),
        HExpr::Record { fields, .. } | HExpr::With { fields, .. } => {
            fields.iter().any(|(_, x)| can_frame_expr(x))
        }
        HExpr::Opt { value, .. } => value.as_ref().is_some_and(|x| can_frame_expr(x)),
        HExpr::If {
            cond,
            then,
            elifs,
            else_,
            ..
        } => {
            can_frame_cond(cond)
                || khoi(then)
                || elifs.iter().any(|(c, b)| can_frame_cond(c) || khoi(b))
                || khoi(else_)
        }
        HExpr::Match { subject, arms, .. } => {
            can_frame_expr(subject)
                || arms
                    .iter()
                    .any(|a| a.guard.as_ref().is_some_and(can_frame_expr) || khoi(&a.body))
        }
        HExpr::Lambda { body, .. } => match body {
            HBody::Expr(x) => can_frame_expr(x),
            HBody::Stmts(xs) => khoi(xs),
        },
        HExpr::Interp { parts, .. } => parts.iter().any(|p| match p {
            InterpPart::Str(_) => false,
            InterpPart::Expr(x) => can_frame_expr(x),
            InterpPart::ExprSpec { expr, .. } => can_frame_expr(expr),
        }),
    }
}

/// **ST-411b (VD-479)** — áp `VIS_WORKERS` khi chưa đặt `--workers` (0/auto/`N`); lỗi ⇒ exit 2.
pub(super) fn ap_dung_vis_workers(
    workers: &mut usize,
    da_dat_workers: bool,
) -> Result<(), ExitCode> {
    if da_dat_workers {
        return Ok(());
    }
    let Ok(v) = std::env::var("VIS_WORKERS") else {
        return Ok(());
    };
    let v = v.trim();
    if v.is_empty() {
        return Ok(());
    }
    if v.eq_ignore_ascii_case("auto") {
        *workers = std::thread::available_parallelism()
            .map(|n| n.get().clamp(1, 16))
            .unwrap_or(1);
        return Ok(());
    }
    match v.parse::<usize>() {
        Ok(0) => {
            eprintln!("vis run: `VIS_WORKERS=0` không hợp lệ (phải >= 1 hoặc auto)");
            Err(ExitCode::from(2))
        }
        Ok(n) => {
            *workers = n;
            Ok(())
        }
        Err(_) => {
            eprintln!("vis run: `VIS_WORKERS={v}` phải là số nguyên >= 1 hoặc auto");
            Err(ExitCode::from(2))
        }
    }
}
