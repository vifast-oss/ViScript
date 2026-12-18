// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-273** — `textDocument/signatureHelp` cho LSP.
//!
//! Hỗ trợ **hàm cấp tệp** trong `items` và **phương thức `impl`/trait** trong `phuong` (khớp tên
//! duy nhất hoặc nhiều chữ ký khử trùng); builtin/method std không có trong HIR tệp ⇒ `result:null`.
//!
//! Ngữ cảnh xác định bằng **token** (lexer), nên dấu ngoặc trong chuỗi/chú thích không đánh lừa.
//! `activeParameter` = số dấu phẩy ở độ sâu 0 giữa `(` và con trỏ.

use vis_core::value::Value;
use vis_syntax::{lex, Kind, Mode};

use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::KetQua;

/// Tìm `(` chưa đóng gần nhất trước `byte` + tên hàm ngay trước nó.
fn ngu_canh(text: &str, byte: usize, mode: Mode) -> Option<(String, usize, usize)> {
    let lexed = lex(text, mode);
    let mut stack: Vec<usize> = Vec::new();
    let mut open = None;
    let mut open_idx = 0usize;
    for (i, t) in lexed.tokens.iter().enumerate() {
        if t.span.start >= byte {
            break;
        }
        if t.kind == Kind::Punct && t.text == "(" {
            stack.push(i);
        } else if t.kind == Kind::Punct && t.text == ")" {
            stack.pop();
        }
        if let Some(&idx) = stack.last() {
            open = Some(idx);
            open_idx = i;
        }
    }
    let idx = open?;
    let _ = open_idx;
    let open_tok = &lexed.tokens[idx];
    // Tên hàm: token Ident ngay trước `(`, bỏ qua khoảng trắng (token DEDENT/EOF không có).
    let mut j = idx;
    while j > 0 {
        j -= 1;
        let t = &lexed.tokens[j];
        if t.kind == Kind::Ident {
            return Some((t.text.clone(), open_tok.span.start, byte));
        }
        if t.kind == Kind::Newline || t.kind == Kind::Indent || t.kind == Kind::Dedent {
            return None;
        }
    }
    None
}

/// Đếm dấu phẩy độ sâu 0 giữa `(` và con trỏ (dùng token).
fn chi_so_tham_so(text: &str, open: usize, byte: usize, mode: Mode) -> usize {
    let lexed = lex(text, mode);
    let mut depth = 0i32;
    let mut n = 0usize;
    for t in &lexed.tokens {
        if t.span.start <= open {
            continue;
        }
        if t.span.start >= byte {
            break;
        }
        if t.kind == Kind::Punct {
            match t.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                "," if depth == 0 => n += 1,
                _ => {}
            }
        }
    }
    n
}

/// Tách danh sách tham số trong detail `fn name(a: T, b: U) -> R` (độ sâu ngoặc 0).
fn tach_tham_so(detail: &str, ten: &str) -> Vec<String> {
    let Some(p) = detail.find('(') else {
        return Vec::new();
    };
    let mut depth = 0i32;
    let mut end = None;
    for (i, c) in detail[p..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(p + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(end) = end else {
        return Vec::new();
    };
    let body = &detail[p + 1..end];
    if body.trim().is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, c) in body.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(body[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(body[start..].trim().to_string());
    let _ = ten;
    out
}

/// Phản hồi `textDocument/signatureHelp` (`SignatureHelp`) hoặc `result:null`.
pub fn tra_loi_signature(kq: &KetQua, byte: usize, mode: Mode, id: &Value) -> Vec<u8> {
    let Some((ten, open, _)) = ngu_canh(&kq.text, byte, mode) else {
        return phan_hoi(id, Value::none());
    };
    let mut details: Vec<String> = Vec::new();
    if let Some(detail) = kq
        .items
        .iter()
        .find(|g| g.label == ten)
        .and_then(|g| g.detail.as_deref())
    {
        if detail.starts_with("fn ") {
            details.push(detail.to_string());
        }
    }
    // **ST-1313 (VD-957)**: gọi phương thức `impl`/trait — khớp `ten` theo `phuong`, khử trùng
    // chữ ký; không có ngữ cảnh kiểu thì trả tất cả chữ ký khớp để client tự chọn.
    let mut tu_phuong = false;
    if details.is_empty() {
        for p in &kq.phuong {
            if p.ten == ten
                && p.chu_ky.starts_with("fn ")
                && !details.iter().any(|d| d == &p.chu_ky)
            {
                details.push(p.chu_ky.clone());
                tu_phuong = true;
            }
        }
    }
    if details.is_empty() {
        return phan_hoi(id, Value::none());
    }
    let signatures: Vec<Value> = details
        .iter()
        .map(|detail| {
            let tham_so = tach_tham_so(detail, &ten);
            let params: Vec<Value> = tham_so.iter().map(|p| m(vec![("label", s(p))])).collect();
            m(vec![
                ("label", s(detail)),
                ("parameters", Value::list(params)),
            ])
        })
        .collect();
    let tham_so_dau = tach_tham_so(&details[0], &ten);
    let mut active = chi_so_tham_so(&kq.text, open, byte, mode);
    if tu_phuong {
        // Ở gọi `p.cong(arg)` receiver không nằm trong dấu `(`; `self` vẫn có trong `parameters`
        // nên bù số tham số `self` đứng đầu để `activeParameter` trỏ đúng tham số hiển thị.
        let so_self = tham_so_dau
            .iter()
            .take_while(|p| p.as_str() == "self" || p.starts_with("self:"))
            .count();
        active += so_self;
    }
    phan_hoi(
        id,
        m(vec![
            ("signatures", Value::list(signatures)),
            ("activeSignature", Value::Int(0)),
            (
                "activeParameter",
                Value::Int(active.min(tham_so_dau.len().saturating_sub(1)) as i64),
            ),
        ]),
    )
}
