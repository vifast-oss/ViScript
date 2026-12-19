// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1374 (ADR-040)** — auto-import `use std/<module>` cho completion/codeAction.
//!
//! Quy ước ViScript: dùng `use std/<module>` rồi gọi `<module>.<fn>`. Helper dùng chung
//! cho `additionalTextEdits` của completion và quick-fix `textDocument/codeAction`;
//! vị trí chèn nằm sau pragma/comment `#` đầu tệp.

use vis_core::value::Value;
use vis_hir::hir::{HItem, UseMode};

use crate::jsonrpc::{m, s};
use crate::phan_tich::KetQua;

/// Đã có namespace `std/<module>` chưa (kể cả `use std: a, b`, `use std/a, std/b`,
/// `as` hay khối thụt lề) — đọc từ `HItem::Use` thay vì quét dòng.
pub(crate) fn da_co_use(kq: &KetQua, module: &str) -> bool {
    kq.hir.items.iter().any(|it| {
        matches!(
            it,
            HItem::Use(u)
                if u.mode == UseMode::Namespace
                    && u.path.first().map(String::as_str) == Some("std")
                    && u.path.get(1).map(String::as_str) == Some(module)
        )
    })
}

/// Vị trí chèn `use std/<mod>`: ngay sau các dòng `#` đầu tệp (shebang/pragma/SPDX/comment).
/// Trả `(line, character, new_text_prefix_newline)`.
pub(crate) fn vi_tri_chen_use(text: &str) -> (u32, u32, bool) {
    let mut dong: u32 = 0;
    let mut chi_comment = true;
    let mut thay_comment = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start_matches([' ', '\t']);
        if trimmed.starts_with('#') {
            thay_comment = true;
            dong += 1;
        } else {
            chi_comment = false;
            break;
        }
    }
    if thay_comment && chi_comment && !text.is_empty() {
        // Toàn tệp là comment; nếu dòng cuối không có \n, chèn "\nuse ..." tại EOF.
        if !text.ends_with('\n') {
            let (l, c) = crate::vi_tri::vi_tri_utf16(text, text.len());
            return (l, c, true);
        }
    }
    (dong, 0, false)
}

/// `TextEdit` chèn `use std/<module>` tại vị trí hợp lệ; `None` nếu module lạ hoặc đã có import.
pub(crate) fn edit_use_std(kq: &KetQua, module: &str) -> Option<Value> {
    if !vis_hir::stdlib::MODULES.contains(&module) || da_co_use(kq, module) {
        return None;
    }
    let (line, character, prefix_nl) = vi_tri_chen_use(&kq.text);
    let nl = kq.eol;
    let new_text = if prefix_nl {
        format!("{nl}use std/{module}{nl}")
    } else {
        format!("use std/{module}{nl}")
    };
    let diem = |line: u32, character: u32| {
        m(vec![
            ("line", Value::Int(line as i64)),
            ("character", Value::Int(character as i64)),
        ])
    };
    Some(m(vec![
        (
            "range",
            m(vec![
                ("start", diem(line, character)),
                ("end", diem(line, character)),
            ]),
        ),
        ("newText", s(&new_text)),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vis_syntax::Mode;

    fn kq(text: &str) -> KetQua {
        crate::phan_tich::phan_tich(text, Mode::Script)
    }

    #[test]
    fn chen_sau_comment_dau_tep_khong_trung() {
        let text = "# SPDX-License-Identifier: MIT OR Apache-2.0\nfn main():\n    fs.read(\"x\")\n";
        let k = kq(text);
        let edit = edit_use_std(&k, "fs").expect("phải sinh edit");
        let s_edit = crate::jsonrpc::so_json(&edit);
        assert!(s_edit.contains(r#""newText":"use std/fs\n""#), "{s_edit}");
        assert!(
            s_edit.contains(r#""start":{"line":1,"character":0}"#),
            "{s_edit}"
        );
        // Đã có `use std/fs` ⇒ không thêm trùng.
        let k2 = kq("use std/fs\nfn main():\n    fs.read(\"x\")\n");
        assert!(edit_use_std(&k2, "fs").is_none());
        // Module lạ ⇒ không gợi ý.
        assert!(edit_use_std(&k, "khong_co").is_none());
        // Toàn tệp comment không xuống dòng cuối ⇒ chèn newline trước use.
        let k3 = kq("# chi chu thich");
        let e3 = crate::jsonrpc::so_json(&edit_use_std(&k3, "json").unwrap());
        assert!(e3.contains(r#""newText":"\nuse std/json\n""#), "{e3}");
    }
}
