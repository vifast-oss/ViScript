// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-403c (ADR-011, VD-465)** — E2E `visup` (Pha 1).
//! Aggregator cấp 1 duy nhất để giữ R8 = 40/40.

#[path = "visup_it/store_cli.rs"]
mod store_cli;

#[path = "visup_it/proxy_resolve.rs"]
mod proxy_resolve;
