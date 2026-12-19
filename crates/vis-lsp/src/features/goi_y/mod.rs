// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-69 (VD-102 (5))** — `textDocument/completion` + `textDocument/hover`.
//!
//! Nguồn gợi ý (khử trùng theo `label`, ưu tiên **item > biến > module chuẩn > builtin > từ khoá**,
//! sắp theo **byte** của label, lọc theo **tiền tố** tại con trỏ, cap **200**):
//! item cấp tệp (`fn` 3 / record 22 / enum 13 / alias 25 / const 21 / trait 11), biến-tham số (6),
//! module chuẩn trần trong `vis_hir::stdlib::MODULES` (9, detail `std/<module>`),
//! `vis_types::BUILTIN_VALUE_NAMES` (3), `vis_syntax::KEYWORDS` (14).
//!
//! **ST-1374 (ADR-040)** — auto-import `use std/<module>`: completion sau `<module>.` (vd `fs.`,
//! `json.`) hoặc gợi ý module chuẩn trần mang `additionalTextEdits` chèn `use std/<module>` sau
//! pragma/comment đầu tệp nếu chưa có; đã có import thì không thêm trùng.
//!
//! Hover: tra item → biến → trường → ký hiệu → builtin → từ khoá → phương thức (`impl`/`trait`)
//! → phương thức lõi (`list`/`map`/`str`); không có ⇒ `result:null`. `range` là **đúng từ** tại
//! con trỏ (0-based **UTF-16**, tab = 1 — dùng lại `phan_tich::khoang`).

use std::collections::HashSet;

use vis_core::value::Value;
use vis_diag::Lang;
use vis_syntax::KEYWORDS;
use vis_types::BUILTIN_VALUE_NAMES;

use crate::jsonrpc::{m, phan_hoi, s};
use crate::phan_tich::{GoiY, KetQua};
use crate::vi_tri::khoang;

mod auto_import;
mod hover;
mod thanh_vien;
mod use_path;

pub(crate) use auto_import::{da_co_use, edit_use_std};
pub(crate) use hover::chu_tinh;

/// Ngữ cảnh gợi ý — quyết định có gắn `additionalTextEdits` auto-import hay không.
enum LoaiGoiY {
    /// Gợi ý thường (item/biến/builtin/từ khoá/module chuẩn trần).
    Thuong,
    /// Trong lệnh `use`/`from` (đường dẫn module hoặc tên mục) — không auto-import.
    Use,
    /// Sau `<module>.` của module `std/<module>` (danh sách hàm từ `FUNCS`).
    ModuleStd(String),
}

/// **ST-1261** — chọn nhãn giao diện 5 ngữ cho hover/codeLens; `Vi` giữ nguyên văn cũ.
pub(super) fn nhan(
    lang: Lang,
    vi: &'static str,
    en: &'static str,
    ja: &'static str,
    zh: &'static str,
    ko: &'static str,
) -> &'static str {
    match lang {
        Lang::Vi => vi,
        Lang::En => en,
        Lang::Ja => ja,
        Lang::Zh => zh,
        Lang::Ko => ko,
    }
}

pub(super) fn la_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Vị trí bắt đầu từ + **tiền tố** kết thúc tại `byte` (dùng cho completion).
pub fn tien_to(text: &str, byte: usize) -> (usize, String) {
    let b = byte.min(text.len());
    let mut start = b;
    for (i, c) in text[..b].char_indices().rev() {
        if la_ident(c) {
            start = i;
        } else {
            break;
        }
    }
    (start, text[start..b].to_string())
}

/// Biên **byte** của từ tại `byte` (rỗng nếu con trỏ không nằm trong/trên từ).
pub(crate) fn tu_tai(text: &str, byte: usize) -> (usize, usize) {
    let b = byte.min(text.len());
    let mut start = b;
    for (i, c) in text[..b].char_indices().rev() {
        if la_ident(c) {
            start = i;
        } else {
            break;
        }
    }
    let mut end = b;
    for (i, c) in text[b..].char_indices() {
        if la_ident(c) {
            end = b + i + c.len_utf8();
        } else {
            break;
        }
    }
    (start, end)
}

/// Danh sách gợi ý kèm ngữ cảnh nội bộ — dùng chung cho `ds_goi_y` và
/// `tra_loi_completion` (để gắn auto-import đúng chỗ).
fn ds_goi_y_ngu_canh(kq: &KetQua, byte: usize) -> (Vec<GoiY>, LoaiGoiY) {
    let (bat_dau, tien_to) = tien_to(&kq.text, byte);
    let sau_cham = kq.text[..bat_dau].trim_end().ends_with('.');
    if let Some(ds) = use_path::goi_y_use_path(kq, byte) {
        return (ds, LoaiGoiY::Use);
    }
    if let Some(ds) = crate::nhap_goi_y::goi_y_use_item(kq, byte) {
        return (ds, LoaiGoiY::Use);
    }
    // **ST-1354 (VD-993)**: trường bản ghi trong literal `Ten { ...`.
    if let Some(ds) = crate::nhap_goi_y::goi_y_truong_lit(kq, byte, &tien_to) {
        return (ds, LoaiGoiY::Thuong);
    }
    if let Some(ds) = thanh_vien::goi_y_thanh_vien(kq, byte, &tien_to) {
        return (ds, LoaiGoiY::Thuong);
    }
    if let Some((ds, module)) = thanh_vien::goi_y_module(kq, byte, &tien_to) {
        let loai = match module {
            Some(m) => LoaiGoiY::ModuleStd(m),
            None => LoaiGoiY::Thuong,
        };
        return (ds, loai);
    }
    let mut ds: Vec<GoiY> = Vec::new();
    let mut da_co: HashSet<String> = HashSet::new();
    for it in &kq.items {
        if da_co.insert(it.label.clone()) {
            ds.push(GoiY {
                label: it.label.clone(),
                kind: it.kind,
                detail: it.detail.clone(),
            });
        }
    }
    for (ten, _ty) in &kq.bien {
        if da_co.insert(ten.clone()) {
            ds.push(GoiY {
                label: ten.clone(),
                kind: 6,
                detail: None,
            });
        }
    }
    // **ST-1374 (ADR-040)**: định danh module chuẩn trần (`f` ⇒ `fs`, detail `std/fs`).
    // Chỉ module trong `MODULES`; tên lạ không bao giờ xuất hiện; không thêm sau dấu `.` lạ.
    if !sau_cham {
        for module in vis_hir::stdlib::MODULES {
            if da_co.insert(module.to_string()) {
                ds.push(GoiY {
                    label: module.to_string(),
                    kind: 9, // CompletionItemKind::Module
                    detail: Some(format!("std/{module}")),
                });
            }
        }
    }
    for ten in BUILTIN_VALUE_NAMES {
        if da_co.insert(ten.to_string()) {
            ds.push(GoiY {
                label: ten.to_string(),
                kind: 3,
                detail: None,
            });
        }
    }
    for ten in KEYWORDS {
        if da_co.insert(ten.to_string()) {
            ds.push(GoiY {
                label: ten.to_string(),
                kind: 14,
                detail: None,
            });
        }
    }
    ds.retain(|g| g.label.starts_with(&tien_to));
    ds.sort_by(|a, b| a.label.as_bytes().cmp(b.label.as_bytes()));
    ds.truncate(200);
    (ds, LoaiGoiY::Thuong)
}

/// Gợi ý tại `byte` — đã khử trùng, lọc tiền tố, sắp theo byte, cap 200.
/// Giữ API cũ cho caller nội bộ/test; response LSP dùng `ds_goi_y_ngu_canh` để gắn auto-import.
#[allow(dead_code)]
pub fn ds_goi_y(kq: &KetQua, byte: usize) -> Vec<GoiY> {
    ds_goi_y_ngu_canh(kq, byte).0
}

/// Module cần auto-import cho một item completion (nếu có).
fn module_auto_import(loai: &LoaiGoiY, g: &GoiY) -> Option<String> {
    match loai {
        LoaiGoiY::Use => None,
        LoaiGoiY::ModuleStd(m) => Some(m.clone()),
        LoaiGoiY::Thuong => {
            if g.kind != 9 {
                return None;
            }
            let m = g.detail.as_deref()?.strip_prefix("std/")?;
            vis_hir::stdlib::MODULES.contains(&m).then(|| m.to_string())
        }
    }
}

/// Phản hồi `textDocument/completion` (result = mảng `CompletionItem`).
pub fn tra_loi_completion(kq: &KetQua, byte: usize, id: &Value) -> Vec<u8> {
    let (ds, loai) = ds_goi_y_ngu_canh(kq, byte);
    let edit_chung = match &loai {
        LoaiGoiY::ModuleStd(m) => edit_use_std(kq, m),
        _ => None,
    };
    let items: Vec<Value> = ds
        .iter()
        .map(|g| {
            let mut kv = vec![("label", s(&g.label)), ("kind", Value::Int(g.kind as i64))];
            if let Some(d) = &g.detail {
                kv.push(("detail", s(d)));
            }
            let edit = edit_chung
                .clone()
                .or_else(|| module_auto_import(&loai, g).and_then(|m| edit_use_std(kq, &m)));
            if let Some(edit) = edit {
                kv.push(("additionalTextEdits", Value::list(vec![edit])));
            }
            m(kv)
        })
        .collect();
    phan_hoi(id, Value::list(items))
}

/// Phản hồi `textDocument/hover` (`contents` markdown + `range`), hoặc `result:null`.
pub fn tra_loi_hover(kq: &KetQua, byte: usize, lang: Lang, id: &Value) -> Vec<u8> {
    let Some((span, value)) = hover::gia_tri_hover(kq, byte, lang) else {
        return phan_hoi(id, Value::none());
    };
    let ((l0, c0), (l1, c1)) = khoang(&kq.text, span);
    let pos = |line: u32, character: u32| {
        m(vec![
            ("line", Value::Int(line as i64)),
            ("character", Value::Int(character as i64)),
        ])
    };
    phan_hoi(
        id,
        m(vec![
            (
                "contents",
                m(vec![("kind", s("markdown")), ("value", s(&value))]),
            ),
            (
                "range",
                m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
            ),
        ]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use vis_syntax::Mode;

    /// **ST-1374**: mọi module trong `vis_hir::stdlib::MODULES` đều được gợi ý auto-import
    /// `use std/<module>` khi gọi `<module>.` hoặc nhập định danh `<module>` mà chưa `use`.
    #[test]
    fn auto_import_moi_module_trong_modules() {
        for module in vis_hir::stdlib::MODULES {
            let text = format!("fn main():\n    {module}.\n");
            let kq = crate::phan_tich::phan_tich(&text, Mode::Script);
            let byte = text.find(".\n").expect("có dấu chấm") + 1;
            let body =
                String::from_utf8(tra_loi_completion(&kq, byte, &Value::Int(1))).expect("utf8");
            assert!(
                body.contains(&format!(r#""newText":"use std/{module}\n""#)),
                "module `{module}` (member) thiếu auto-import: {body}"
            );

            let text = format!("fn main():\n    {module}\n");
            let kq = crate::phan_tich::phan_tich(&text, Mode::Script);
            let byte = text.rfind(module).expect("có tên module") + module.len();
            let body =
                String::from_utf8(tra_loi_completion(&kq, byte, &Value::Int(2))).expect("utf8");
            assert!(
                body.contains(&format!(
                    r#""label":"{module}","kind":9,"detail":"std/{module}""#
                )) && body.contains(&format!(r#""newText":"use std/{module}\n""#)),
                "module `{module}` (trần) thiếu gợi ý + auto-import: {body}"
            );
        }
    }
}
