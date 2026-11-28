// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Tuỳ chọn hạ** — tách khỏi `lower.rs` cho luật R1 (≤ 1.500 dòng/tệp) ở **ST-57**.

use vis_hir::ty::Type;

use super::TraitSig;

/// Chính sách báo `VS0301` cho **tên giá trị** chưa khai.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NamePolicy {
    /// **Mặc định ST-11 (VD-45)**: tên tự do được phép (giữ `sym = None`). Vẫn báo `VS0301` khi
    /// **gán** cho tên chưa khai — chỗ chắc chắn sai. `Strict` là mặc định từ ST-13/14.
    #[default]
    Permissive,
    /// Báo `VS0301` cho **mọi** tên giá trị chưa phân giải (mặc định từ ST-13/14 khi có prelude).
    Strict,
}

/// Tuỳ chọn hạ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowerOptions {
    pub names: NamePolicy,
    /// Module của tệp đang hạ (ST-25); `0` = biên dịch một tệp.
    pub mod_id: u16,
    /// Module mà tệp này `use` (ST-25) — được phép thấy item `pub` của chúng.
    pub imports: Vec<u16>,
    /// Kiểu **công khai** nhập từ module khác (ST-25): tên → kiểu đã hạ.
    pub imported_types: Vec<(String, Type)>,
    /// **ST-57 (VD-98 (1))**: chữ ký `trait` `pub` nhập từ module khác — để `impl`/siêu trait kiểm được.
    pub trait_ngoai: Vec<TraitSig>,
    /// Module `std.*` đã `use` (ST-26) — bật dạng gọi `str.split(…)` trong tệp này.
    pub std_mods: Vec<String>,
    /// Cho phép **chương trình ngoài** (ST-27). `false` (vd `vis check --no-extern`) ⇒ lệnh lạ báo
    /// `VS0601` như trước.
    pub cho_ngoai: bool,
    /// **ST-114a**: chỉ số tệp trong đơn vị nạp (0 = một tệp / tệp chính). Mọi span do tệp này sinh
    /// mang `Span.file = file` (xem `lex_file`/`parse_file`).
    pub file: u16,
    /// **ST-327d (#24)**: `true` với chế độ lệnh (`.vish`) — nơi tên module như `time.now()`
    /// là builtin tự phân giải, **không** cần `use std.<module>`. Dùng để không báo oan `VS0301`
    /// khi kiểm khối `vish-session` trong tài liệu.
    pub che_do_lenh: bool,
    /// **ST-327d (#24)**: bật chẩn đoán tĩnh `VS0301` khi gọi `std.<module>.<fn>` mà tệp
    /// **không** `use std.<module>`. Chỉ đường nạp CLI (`vis check`/`vis run`) bật; gọi thư
    /// viện `lower()` trực tiếp giữ **0 chẩn đoán** với khối tài liệu (VD-44 #1).
    pub kiem_tra_use_std: bool,
}

impl Default for LowerOptions {
    fn default() -> Self {
        Self {
            names: NamePolicy::Permissive,
            mod_id: 0,
            imports: Vec::new(),
            imported_types: Vec::new(),
            trait_ngoai: Vec::new(),
            std_mods: Vec::new(),
            cho_ngoai: true,
            file: 0,
            che_do_lenh: false,
            kiem_tra_use_std: false,
        }
    }
}

impl LowerOptions {
    /// Chế độ **chặt**: mọi tên giá trị chưa khai đều `VS0301`.
    pub fn strict() -> Self {
        Self {
            names: NamePolicy::Strict,
            ..Self::default()
        }
    }
}
