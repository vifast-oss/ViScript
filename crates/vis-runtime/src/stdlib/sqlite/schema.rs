// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296c** — gom các module `stdlib` miền `sqlite_d` (giữ nguyên nội dung/đường dẫn).

//! **ST-327a** — tách 4 module con sang `schema/` (giữ nguyên đường dẫn/API).

#[path = "schema/sqliteidxexists.rs"]
pub(crate) mod sqliteidxexists;

#[path = "schema/sqlitejournal.rs"]
pub(crate) mod sqlitejournal;

#[path = "schema/sqlitepk.rs"]
pub(crate) mod sqlitepk;

#[path = "schema/sqliteschema.rs"]
pub(crate) mod sqliteschema;
