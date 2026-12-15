// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Tuỳ chọn hạ** — tách khỏi `lower.rs` cho luật R1 (≤ 1.500 dòng/tệp) ở **ST-57**.

use vis_hir::ty::Type;
use vis_syntax::Span;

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

/// **ST-868 (VD-894)** — đích của một ràng buộc `use` / `from ... use`.
#[derive(Debug, Clone, PartialEq)]
pub enum ImportTarget {
    /// Module nguồn trong cùng đơn vị biên dịch.
    Mod(u16),
    /// Module `std.<tên>` dựng sẵn.
    Std(String),
}

impl ImportTarget {
    pub fn is_std(&self) -> bool {
        matches!(self, ImportTarget::Std(_))
    }
}

/// Một namespace được ràng buộc bởi `use ... [as alias]` (mặc định alias là đoạn cuối đường dẫn).
#[derive(Debug, Clone, PartialEq)]
pub struct NsImport {
    pub alias: String,
    pub target: ImportTarget,
    /// Nhập qua `pkg.*` — không bao giờ thấy `pub(test)`.
    pub from_pkg: bool,
    /// **ST-872b (VD-896)**: `pub use` — mở sub-namespace công khai cho consumer.
    pub is_pub: bool,
}

/// Một tên được nhập chọn lọc bởi `from <module> use <item> [as alias]`.
#[derive(Debug, Clone, PartialEq)]
pub struct FromImport {
    pub local: String,
    pub item: String,
    pub target: ImportTarget,
    pub from_pkg: bool,
    /// **ST-872b (VD-896)**: `pub from` — facade re-export mục `pub`.
    pub is_pub: bool,
    pub span: Span,
}

/// Bảng **xuất** của một module khác: kiểu + trait `pub` (đã hạ).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModExports {
    pub mod_id: u16,
    pub types: Vec<(String, Type)>,
    pub traits: Vec<TraitSig>,
    /// **ST-872**: tên các `type X(T)` newtype trong `types` (để module khác giữ constructor/pattern).
    pub newtypes: Vec<String>,
    /// **ST-872b (VD-896)**: tên item công khai (kể cả re-export `pub from`) → ký hiệu gốc.
    pub items: Vec<(String, u32)>,
    /// **ST-872b (VD-896)**: sub-namespace `pub use ./sub [as x]` → module đích.
    pub namespaces: Vec<(String, ImportTarget)>,
}

/// Tuỳ chọn hạ.
#[derive(Debug, Clone, PartialEq)]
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
    /// **ST-868**: namespace được `use` (std / ./ / ../ / pkg) — namespace-by-default.
    pub ns_imports: Vec<NsImport>,
    /// **ST-868**: tên nhập chọn lọc `from ... use`.
    pub from_imports: Vec<FromImport>,
    /// **ST-868**: bảng xuất của các module đích (kiểu + trait `pub`) để phân giải `ns.Type`/`ns.Trait`.
    pub exports: Vec<ModExports>,
    /// **ST-869**: đang hạ trong `vis test`/test fn — cho phép thấy `pub(test)` cục bộ.
    pub cho_pub_test: bool,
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
            ns_imports: Vec::new(),
            from_imports: Vec::new(),
            exports: Vec::new(),
            cho_pub_test: false,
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

    /// **ST-868 (VD-894)**: nạp ràng buộc `use std.*` / `from std.* use …` từ CST cho các
    /// harness hạ một tệp (không đi qua loader): điền `ns_imports`, `from_imports` và `std_mods`.
    pub fn nap_std_use(mut self, cst: &vis_syntax::Cst, text: &str) -> Self {
        for b in vis_syntax::use_spec::doc_use(&cst.root, &cst.tokens, text) {
            if b.path.first().map(String::as_str) != Some("std") {
                continue;
            }
            let Some(m) = b.path.get(1) else { continue };
            if !vis_hir::stdlib::module_ho_tro(m) {
                continue;
            }
            match b.mode {
                vis_syntax::use_spec::UseMode::Namespace => {
                    let alias = b.local_name();
                    if !self.ns_imports.iter().any(|n| n.alias == alias) {
                        self.ns_imports.push(NsImport {
                            alias,
                            target: ImportTarget::Std(m.clone()),
                            from_pkg: false,
                            is_pub: b.is_pub,
                        });
                    }
                    if !self.std_mods.contains(m) {
                        self.std_mods.push(m.clone());
                    }
                }
                vis_syntax::use_spec::UseMode::From => {
                    let item = b.item.unwrap_or_default();
                    let local = b.alias.unwrap_or_else(|| item.clone());
                    if !self.from_imports.iter().any(|f| f.local == local) {
                        self.from_imports.push(FromImport {
                            local,
                            item,
                            target: ImportTarget::Std(m.clone()),
                            from_pkg: false,
                            is_pub: b.is_pub,
                            span: b.span,
                        });
                    }
                }
            }
        }
        self
    }
}
