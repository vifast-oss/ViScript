// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-516 (S1+S2, nợ #226)** — bảng khai báo phương thức builtin dùng chung
//! lower/tyck/runtime. S1 đặt 2 hàng đầu; S2 điền đủ 51 method lõi
//! (list/str/map/set/stream/chan) — bảng là **data-only** ở lát này: tyck/
//! runtime/LSP chuyển sang tra bảng ở các lát sau, handler thực thi giữ
//! nguyên. Chỉ chứa metadata tĩnh; bản thực thi runtime giữ ở `vis-runtime`
//! nên lower/tyck không cần biết `Value`/runtime.

mod tra;
pub use tra::*;

/// Bảng builtin — 2 hàng S1 + method lõi (list/str/map/set/stream/chan) + Option/Result.
mod nhom1;
mod nhom2;
mod nhom3;
pub static METHODS: std::sync::LazyLock<Vec<BuiltinMethod>> = std::sync::LazyLock::new(|| {
    let mut all = Vec::with_capacity(98);
    all.extend_from_slice(nhom1::NHOM);
    all.extend_from_slice(nhom2::NHOM);
    all.extend_from_slice(nhom3::NHOM);
    all
});

#[cfg(test)]
#[path = "builtin_method_tests.rs"]
mod tests;
