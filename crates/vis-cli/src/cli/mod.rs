// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-116b**: tách lệnh con khỏi `main.rs` để `main.rs` ≤1.000 dòng (R1); chỉ di chuyển mã.

pub(crate) mod bundle;
pub(crate) mod bundle_goi;
pub(crate) mod check;
pub(crate) mod completion;
pub(crate) mod doc;
pub(crate) mod doctor;
pub(crate) mod du_an;
pub(crate) mod fix;
pub(crate) mod fmt;
pub(crate) mod init;
pub(crate) mod lint;
pub(crate) mod new;
pub(crate) mod plugin;
pub(crate) mod run;
pub(crate) mod run_cmd;
pub(crate) mod version;
pub(crate) mod watch;
