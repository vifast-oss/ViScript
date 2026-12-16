// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1243** — `option_env!("VISUP_EMBEDDED_PUBKEY")` trong `sig.rs` không được Cargo
//! theo dõi fingerprint: đổi env mà không đổi mã sẽ âm thầm giữ embed cũ/rỗng.
fn main() {
    println!("cargo:rerun-if-env-changed=VISUP_EMBEDDED_PUBKEY");
}
