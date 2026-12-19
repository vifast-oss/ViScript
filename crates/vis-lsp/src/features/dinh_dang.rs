// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-279** — `textDocument/formatting` cho LSP.
//!
//! Dùng đúng formatter của CLI (`vis_fmt::format_mode`) trên văn bản **đã chuẩn hoá** của LSP;
//! trả **một** `TextEdit` phủ toàn tệp, hoặc `[]` nếu không đổi/lỗi cú pháp (client giữ nguyên).

use vis_core::value::Value;
use vis_syntax::Mode;

use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::KetQua;
use super::vi_tri::vi_tri_utf16;

/// `TextEdit` phủ **toàn tệp** bằng bản đã format; `None` khi formatter từ chối (cú pháp/từ vựng)
/// hoặc văn bản **đã đúng** format (điểm bất động).
///
/// Dùng chung cho `textDocument/formatting` và `textDocument/codeAction` (`source.fixAll`) để hai
/// đường luôn trả **cùng** một bản sửa.
pub fn edit_toan_tep(kq: &KetQua, mode: Mode) -> Option<Value> {
    let out = vis_fmt::format_mode(&kq.text, mode).ok()?;
    if out == kq.text {
        return None;
    }
    Some(edit_voi_van_ban(&kq.text, &out))
}

/// **ST-1311 (VD-955)** — `TextEdit` toàn tệp cho `source.organizeImports`: chỉ trả khi
/// `vis_fmt::format_mode_opts(..., normalize_use: true)` khác bản format **thường**, để action
/// không trùng `source.fixAll` khi `use` đã được sắp xếp/không có `use`.
pub fn edit_toan_tep_use(kq: &KetQua, mode: Mode) -> Option<Value> {
    let base = vis_fmt::format_mode(&kq.text, mode).ok()?;
    let out = vis_fmt::format_mode_opts(
        &kq.text,
        mode,
        vis_fmt::FmtOptions {
            normalize_use: true,
            normalize_space: false,
            line_width: None,
        },
    )
    .ok()?;
    if out == base {
        return None;
    }
    Some(edit_voi_van_ban(&kq.text, &out))
}

/// Dựng `TextEdit` phủ toàn bộ văn bản `text` bằng `out` (UTF-16 0-based).
fn edit_voi_van_ban(text: &str, out: &str) -> Value {
    let pos = |line: u32, character: u32| {
        m(vec![
            ("line", Value::Int(line as i64)),
            ("character", Value::Int(character as i64)),
        ])
    };
    let (l0, c0) = vi_tri_utf16(text, 0);
    let (l1, c1) = vi_tri_utf16(text, text.len());
    m(vec![
        (
            "range",
            m(vec![("start", pos(l0, c0)), ("end", pos(l1, c1))]),
        ),
        ("newText", s(out)),
    ])
}

/// Phản hồi `textDocument/formatting` (`TextEdit[]`).
pub fn tra_loi_format(kq: &KetQua, mode: Mode, id: &Value) -> Vec<u8> {
    let edits = edit_toan_tep(kq, mode).into_iter().collect();
    phan_hoi(id, Value::list(edits))
}
