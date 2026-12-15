// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-403a (ADR-011, VD-465)** — lõi trình quản lý đa phiên bản `visup`.
//!
//! Crate này nằm ở **Tầng 4** DAG workspace. Nó dùng `std` + `sha2` + `flate2`
//! (và `ring`/`rustls`/`webpki-roots` dưới feature `net-sig`), không `unsafe`,
//! không kéo compiler/VM/LSP/SQLite.

#![forbid(unsafe_code)]

pub mod archive;
pub mod cli;
pub mod components;
pub mod home;
pub mod manifest;
pub mod net;
pub mod proxy;
pub mod resolve;
pub mod self_cmd;
pub mod settings;
pub mod sha;
pub mod sig;
pub mod store;
