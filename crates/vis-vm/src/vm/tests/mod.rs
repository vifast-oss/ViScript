// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A3** — `vm::tests` tách theo họ; giữ `pub(super) use` cho `tests_fastops`.

mod common;
mod fastop_ds;
mod fastop_khac;
mod fastop_map;
mod fastop_so_hoc;
mod ghi_tai_cho;
mod khung;
mod vong_lap;

pub(super) use common::{f, vm_with_funcs};
