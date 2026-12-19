// SPDX-License-Identifier: MIT OR Apache-2.0
#![forbid(unsafe_code)]
//! `vis-bytecode` — **VBC1**, định dạng bytecode nội bộ của ViScript (ST-19, VD-52).
//!
//! Crate **thuần dữ liệu**: không phụ thuộc OS, không `unsafe`, không I/O. Ba phần:
//!
//! - [`mod@format`] — mô hình `Module`/`Func`/`Instr` + bố cục tệp + hash nguồn.
//! - [`encode()`] / [`decode()`] — ghi/đọc **little-endian**, độ dài tường minh; dữ liệu hỏng trả
//!   [`decode::DecodeError`], **không** panic.
//! - [`codegen`] — hạ **HIR** (`vis-types`) xuống [`format::Module`].
//!
//! **Chưa** có VM/verifier (ST-20/ST-21). Mọi bytecode nạp từ cache **phải** qua verifier khi nó
//! tồn tại (VD-52 #3) — đó là hàng rào bù cho hash nguồn **không phải** SHA-256 (xem [`mod@format`]).

mod cerr;
pub mod codegen;
pub mod decode;
pub mod encode;
/// **ST-276 (VD-256)**: định nghĩa sự kiện ngân sách dùng chung + bảng phụ S theo PC.
pub mod fee;
pub mod format;
pub mod util;
pub mod verify;

pub use codegen::{
    compile, compile_kiem, compile_kiem_voi_bang, compile_kiem_voi_bang_co_phi,
    compile_kiem_voi_bang_co_phi_voi_bang_ghi, compile_voi_bang, compile_with_fee,
    compile_with_fee_voi_bang, CodegenError,
};
pub use decode::{decode, DecodeError};
pub use encode::encode;
pub use fee::{encode_with_fee, load_verified_with_fee};
pub use format::{
    bytes_hash, source_hash, Const, Func, Instr, Module, Span, BI_DEFER_POP, BI_DEFER_PUSH,
    BI_MATCH_NO_ARM, BI_MAU_LIST_GE, BI_MAU_LIST_TAIL, GLOBAL_SLOT_BASE, HASH_LEN,
    INSTRUMENTED_VERSION, MAGIC, VERSION,
};
pub use verify::{load_verified, need_stack, verify, LoadError, VerifyError};
