// SPDX-License-Identifier: MIT OR Apache-2.0
//! Kiểu **công khai** của kết quả nạp: [`FileUnit`], [`Loaded`], [`LoadError`].

use std::path::PathBuf;

use vis_hir::{Hir, Symbols, TypeTable};
use vis_syntax::Diagnostic;

/// Một tệp đã nạp.
#[derive(Debug, Clone)]
pub struct FileUnit {
    /// Đường dẫn tuyệt đối (đã `canonicalize`) — dùng cho `--dump-deps`/test.
    #[allow(dead_code)]
    pub path: PathBuf,
    /// Đường dẫn tương đối so với **tệp chính** (ổn định khi đổi `cwd`).
    pub rel: String,
    pub text: String,
    /// **ST-880d (ADR-033)**: khoá chủ sở hữu gói (`ChuSoHuu`) — LSP dùng để lọc `pub(pkg)`.
    pub owner: String,
}

/// Kết quả nạp một đơn vị biên dịch.
pub struct Loaded {
    /// Đường dẫn tuyệt đối của tệp chính.
    #[allow(dead_code)]
    pub main: PathBuf,
    /// **ST-711 (VD-762)** — gốc khoá (`tim_goc_khoa`: nơi có `vis.lock`, có thể là **cha** của
    /// thư mục chứa tệp chính). `vis bundle` dùng để tính `rel` của **mọi** tệp đã nạp (kể cả tệp
    /// gói `.vis/pkg/<tên>/<ver>/…`) bằng `path.strip_prefix(goc_khoa)` — một quy ước duy nhất,
    /// không trùng lẫn giữa tệp dự án và tệp gói.
    pub goc_khoa: PathBuf,
    /// Tệp theo **hậu duyệt** (phụ thuộc trước, tệp chính cuối).
    pub files: Vec<FileUnit>,
    pub hir: Hir,
    pub symbols: Symbols,
    pub types: TypeTable,
    /// Chẩn đoán **tĩnh** kèm tên tệp: `(rel, diag)`.
    pub diags: Vec<(String, Diagnostic)>,
    /// **ST-240 (#177)**: `file_id → rel` theo thứ tự cấp (`Nap::file_rel`, chính = 0) — để CLI
    /// ánh xạ `span.file` của trap runtime về đúng tệp/module.
    pub file_rel: Vec<String>,
    /// Cây phụ thuộc cho `--dump-deps`: `rel → [rel phụ thuộc trực tiếp]`.
    pub deps: Vec<(String, Vec<String>)>,
    /// **ST-84**: `rel` của từng item trong `hir.items` (cùng thứ tự) — để LSP biết item thuộc tệp nào.
    pub item_rel: Vec<String>,
    /// **B′**: bảng ghi ngược literal ẩn danh → id bản ghi đích từ tyck, khóa `(file, start, end)`.
    pub rec_ghi: std::collections::HashMap<(u16, usize, usize), vis_hir::ty::RecId>,
}

impl Loaded {
    /// Tệp chính (phần tử cuối của `files`, thứ tự hậu duyệt) — `vis-host-wasm` dùng.
    #[allow(dead_code)] // native không gọi; giữ cho host wasm.
    pub fn tep_chinh(&self) -> Option<&FileUnit> {
        self.files.last()
    }
}

/// Lỗi **cấp API** khi nạp (không phải chẩn đoán ngôn ngữ).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// Không phải tệp.
    NotFile(String),
}

impl core::fmt::Display for LoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            LoadError::NotFile(p) => write!(f, "không phải tệp: `{p}`"),
        }
    }
}

/// **ST-1242** — lỗi nạp kèm mẫu catalog 5 ngữ (hoặc `tho` cho chẩn đoán từ parser/TOML bên dưới).
#[derive(Debug, Clone)]
pub(crate) struct LoiMau {
    pub msg: String,
    pub msg_id: Option<vis_diag::MsgId>,
    pub args: Vec<String>,
}

impl LoiMau {
    /// Lỗi có mẫu catalog (dựng `message` tiếng Việt từ mẫu + args).
    pub(crate) fn moi(key: &'static str, args: &[String]) -> Self {
        // **ST-1260**: không để thông điệp rỗng nếu khoá/args lệch; mẫu gốc rồi tới chính khoá.
        let msg = vis_diag::msg_catalog_vi(key, args)
            .or_else(|| vis_diag::catalog_vi(key).map(str::to_string))
            .unwrap_or_else(|| key.to_string());
        Self {
            msg,
            msg_id: vis_diag::catalog_id(key).map(vis_diag::MsgId::Catalog),
            args: args.to_vec(),
        }
    }

    /// Chép metadata dịch từ một `Diagnostic` đã có `MsgId`/args.
    pub(crate) fn tu_diag(d: &Diagnostic) -> Self {
        Self {
            msg: d.message.clone(),
            msg_id: d.msg_id,
            args: d.args.clone(),
        }
    }

    /// Lỗi chi tiết từ tầng ngoài (parser/TOML/I-O) — non-vi dùng câu ngắn của mã.
    pub(crate) fn tho(msg: impl Into<String>) -> Self {
        Self {
            msg: msg.into(),
            msg_id: None,
            args: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LoiMau;

    /// **ST-1260** — `LoiMau::moi` không bao giờ trả thông điệp rỗng khi khoá/args lệch.
    #[test]
    fn st1260_loi_mau_khong_rong() {
        assert_eq!(
            LoiMau::moi("t0453", &["x".to_string()]).msg,
            "`std/x` chưa hỗ trợ (VS1b)"
        );
        assert!(!LoiMau::moi("t0453", &[]).msg.is_empty());
        assert_eq!(
            LoiMau::moi("khong_co_khoa_nay", &[]).msg,
            "khong_co_khoa_nay"
        );
    }
}
