// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-403a (ADR-011, VD-465)** — lõi trình quản lý đa phiên bản `visup`.
//!
//! Crate này nằm ở **Tầng 4** DAG workspace. Nó chỉ dùng `std` + `sha2`
//! (workspace), không `unsafe`, không kéo compiler/VM/LSP/SQLite.

#![forbid(unsafe_code)]

pub mod cli;
pub mod home;
pub mod proxy;
pub mod resolve;
pub mod settings;
pub mod sha;
pub mod store;
