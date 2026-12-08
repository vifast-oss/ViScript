// SPDX-License-Identifier: MIT OR Apache-2.0
// Aggregator cấp 1 (R8/ST-416a): gom plugin-host integration tests.
#[path = "plugin_it/common/mod.rs"]
pub mod common;

#[path = "plugin_it/parity.rs"]
mod parity;
#[path = "plugin_it/vs3_plugin.rs"]
mod vs3_plugin;
#[path = "plugin_it/vs3_plugin_cli.rs"]
mod vs3_plugin_cli;
