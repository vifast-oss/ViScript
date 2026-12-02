// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-403b** — phân giải toolchain theo 5 bậc ưu tiên (ADR-011 §2.2).

use std::path::PathBuf;

/// Nguồn quyết định toolchain đang hoạt động.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NguonChon {
    /// Tham số `+<spec>` trên dòng lệnh.
    PlusArg,
    /// Biến môi trường `VIS_TOOLCHAIN`.
    Env,
    /// Ghi đè theo thư mục trong `settings.toml`.
    Override(PathBuf),
    /// Tệp `vis-toolchain.toml` trong dự án.
    ToolchainFile(PathBuf),
    /// Tệp `.vis-version` trong dự án.
    VersionFile(PathBuf),
    /// `default_toolchain` trong `settings.toml`.
    Default,
}

/// Kết quả phân giải toolchain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KetQuaChon {
    /// Đặc tả phiên bản/kênh đã phân giải.
    pub spec: String,
    /// Nguồn quyết định.
    pub nguon: NguonChon,
    /// Thư mục toolchain.
    pub thu_muc: PathBuf,
    /// Đường dẫn binary `vis` đích.
    pub vis_bin: PathBuf,
}
