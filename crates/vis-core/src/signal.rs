// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1436 (0.15-2C/VD-1032)** — cờ tín hiệu dùng chung `vis-core` (không phụ thuộc OS):
//! CLI cài hook `SIGINT`/`SIGTERM` (native) rồi đặt cờ; `http_server` thấy cờ thì drain sạch
//! qua cơ chế `X-Vis-Shutdown` (`ST-1434`); chương trình không có HTTP đang chạy thoát theo mã
//! tín hiệu quen thuộc (130/143).

use std::sync::atomic::{AtomicBool, Ordering};

static DA_YEU_CAU_DUNG: AtomicBool = AtomicBool::new(false);
static HTTP_DANG_CHAY: AtomicBool = AtomicBool::new(false);

/// Đánh dấu có yêu cầu dừng mềm (từ hook tín hiệu).
pub fn yeu_cau_dung() {
    DA_YEU_CAU_DUNG.store(true, Ordering::SeqCst);
}

/// Đã có yêu cầu dừng mềm chưa?
pub fn da_yeu_cau_dung() -> bool {
    DA_YEU_CAU_DUNG.load(Ordering::SeqCst)
}

/// `http_server` đặt `true` trong lúc `http.serve`/`serve_once` đang chạy.
pub fn dat_http_dang_chay(b: bool) {
    HTTP_DANG_CHAY.store(b, Ordering::SeqCst);
}

/// Có `http.serve`/`serve_once` đang chạy trong tiến trình không?
pub fn http_dang_chay() -> bool {
    HTTP_DANG_CHAY.load(Ordering::SeqCst)
}

/// Xoá cả hai cờ (sau khi `http.serve` trả về hoặc test tái dùng tiến trình).
pub fn dat_lai() {
    DA_YEU_CAU_DUNG.store(false, Ordering::SeqCst);
    HTTP_DANG_CHAY.store(false, Ordering::SeqCst);
}
