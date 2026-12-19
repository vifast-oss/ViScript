// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310c (VD-285)** — host plugin ViScript, tách khỏi guest ABI `vis-plugin-abi`.
//!
//! - [`convert`]: `vis_core::value::Value` ↔ `PluginValue` (guest ABI không phụ thuộc `vis-core`);
//! - [`static_reg`]: cài I/O `cap[Dir]` cho plugin tĩnh qua `vis_host_native::quyen` + sổ đăng ký;
//! - [`wasi`]: loader/runtime/sandbox cho plugin động WASI/WASM (chia `protocol`/`runner`/`sandbox`).
//!
//! Crate **0 `unsafe`**; **không** có bản sao `openat2` (ST-310c).
#![forbid(unsafe_code)]

pub mod convert;
pub mod static_reg;
pub mod wasi;

pub use vis_plugin_abi::{
    abi_duoc_ho_tro, cap_kind_hop_le, Cap, Error, FuncDef, Param, PluginCtx, PluginFn, PluginIo,
    PluginModule, PluginValue, Result, Signature, CAP_KINDS, VIS_PLUGIN_ABI_V1, VIS_PLUGIN_ABI_V2,
    VIS_PLUGIN_ABI_V3,
};
pub use wasi::{
    ChinhSach, HamPlugin, Manifest, PluginWasi, Runtime, ABI_HANDSHAKE, ABI_HANDSHAKE_V2,
    ABI_HANDSHAKE_V3, HAN_TOI_DA_MS, MAX_FUEL, MAX_MEMORY_MAX_BYTES, MAX_TIMEOUT_MS,
};
