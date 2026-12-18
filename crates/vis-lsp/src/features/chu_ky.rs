// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-273** — `textDocument/signatureHelp` cho LSP.
//!
//! Hỗ trợ **hàm cấp tệp** trong `items`, **phương thức `impl`/trait** trong `phuong` (khớp tên
//! duy nhất hoặc nhiều chữ ký khử trùng), **hàm `std/<module>`** gọi qua module (`str.trim(`),
//! **phương thức lõi/sugar** trên biến đã biết kiểu (`s.upper(`, `p.basename(`) theo
//! `phuong_loi` (`ST-1325`/`VD-964`) và **hàm nhập từ module** (`from ./util use cong`, `u.cong(`
//! qua `ns_goi_y`; `ST-1335`/`VD-974`); builtin trần không có chữ ký như `print(` ⇒ `result:null`.
//!
//! Ngữ cảnh xác định bằng **token** (lexer), nên dấu ngoặc trong chuỗi/chú thích không đánh lừa.
//! `activeParameter` = số dấu phẩy ở độ sâu 0 giữa `(` và con trỏ.

use vis_core::value::Value;
use vis_hir::HItem;
use vis_syntax::{lex, Kind, Mode};

use super::jsonrpc::{m, phan_hoi, s};
use super::phan_tich::KetQua;

/// Tìm `(` chưa đóng gần nhất trước `byte` + tên hàm ngay trước nó + receiver sau dấu `.`
/// (nếu có: `fs.read(` ⇒ recv `fs`; `s.upper(` ⇒ recv `s`).
fn ngu_canh(text: &str, byte: usize, mode: Mode) -> Option<(String, Option<String>, usize, usize)> {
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
            let mut recv = None;
            if j >= 2 {
                let dot = &lexed.tokens[j - 1];
                if dot.kind == Kind::Punct && dot.text == "." {
                    let tr = &lexed.tokens[j - 2];
                    if tr.kind == Kind::Ident {
                        recv = Some(tr.text.clone());
                    }
                }
            }
            return Some((t.text.clone(), recv, open_tok.span.start, byte));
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

/// Chữ ký hàm gọi được (kể cả `cmd`/`async fn`; ST-1346; `extern cmd`; ST-1349).
fn la_chu_ky_goi_duoc(d: &str) -> bool {
    d.starts_with("fn ")
        || d.starts_with("async fn ")
        || d.starts_with("cmd ")
        || d.starts_with("extern cmd ")
}

/// Tách tiền tố nguồn `"util: fn ..."`/`"std/str: fn ..."` của detail module (nếu có).
fn tach_nguon(detail: &str) -> &str {
    match detail.split_once(": ") {
        Some((_nguon, sau))
            if sau.starts_with("fn ")
                || sau.starts_with("async fn ")
                || sau.starts_with("cmd ")
                || sau.starts_with("test fn ")
                || sau.starts_with("bench fn ")
                || sau.starts_with("extern cmd ") =>
        {
            sau
        }
        _ => detail,
    }
}

/// Phản hồi `textDocument/signatureHelp` (`SignatureHelp`) или `result:null`.
pub fn tra_loi_signature(kq: &KetQua, byte: usize, mode: Mode, id: &Value) -> Vec<u8> {
    let Some((ten, recv, open, _)) = ngu_canh(&kq.text, byte, mode) else {
        return phan_hoi(id, Value::none());
    };
    let mut details: Vec<String> = Vec::new();
    // Gọi trần (không receiver) mới tra item cấp tệp; `p.cong(` là phương thức, không lẫn fn trùng tên.
    if recv.is_none() {
        if let Some(detail) = kq
            .items
            .iter()
            .find(|g| g.label == ten)
            .and_then(|g| g.detail.as_deref())
        {
            let d = tach_nguon(detail);
            if la_chu_ky_goi_duoc(d) {
                details.push(d.to_string());
            }
        }
    }
    // **ST-1313 (VD-957)**: gọi phương thức `impl`/trait — khớp `ten` theo `phuong`, khử trùng
    // chữ ký; không có ngữ cảnh kiểu thì trả tất cả chữ ký khớp để client tự chọn.
    let mut tu_phuong = false;
    if details.is_empty() && recv.is_some() {
        for p in &kq.phuong {
            if p.ten == ten
                && la_chu_ky_goi_duoc(&p.chu_ky)
                && !details.iter().any(|d| d == &p.chu_ky)
            {
                details.push(p.chu_ky.clone());
                tu_phuong = true;
            }
        }
    }
    // **ST-1357 (VD-996)**: hàm dựng biến thể enum có trường (`Mau.Cap(`).
    if details.is_empty() {
        if let Some(r) = &recv {
            if let Some(v) = kq.hir.items.iter().find_map(|it| match it {
                HItem::Enum(e) if e.name == *r => e
                    .variants
                    .iter()
                    .find(|v| v.name == ten && !v.fields.is_empty()),
                _ => None,
            }) {
                let fs: Vec<String> = v
                    .fields
                    .iter()
                    .map(|f| format!("{}: {}", f.name, kq.types.show(&f.ty)))
                    .collect();
                details.push(format!("{r}.{}({})", v.name, fs.join(", ")));
            }
        }
    }
    // **ST-1325 (VD-964)**: hàm `std/<module>` gọi qua module (`str.trim(`, `fs.read(`).
    let mut tu_std_phuong = false;
    if details.is_empty() {
        if let Some(r) = &recv {
            if vis_hir::stdlib::MODULES.contains(&r.as_str()) {
                if let Some(sig) = vis_hir::stdlib::chu_ky(&format!("{r}.{ten}")) {
                    details.push(sig);
                }
            }
        }
    }
    // **ST-1325 (VD-964)**: phương thức lõi/sugar trên biến đã biết kiểu (`s.upper(`, `p.basename(`).
    if details.is_empty() {
        if let Some(r) = &recv {
            if let Some((_, kieu)) = kq.bien.iter().find(|(n, _)| n == r) {
                if let Some(sig) = super::phuong_loi::chu_ky_phuong(kieu, &ten) {
                    details.push(sig);
                    tu_std_phuong = true;
                }
            }
        }
    }
    // **ST-1335 (VD-974)**: hàm nhập từ module địa phương/std qua namespace (`from ./util use
    // cong` ⇒ `kq.items` đã bắt ở trên; `use ./util as u` ⇒ `u.cong`/`s.trim` qua `ns_goi_y`).
    if details.is_empty() {
        if let Some(r) = &recv {
            if !kq.bien.iter().any(|(n, _)| n == r) {
                let tim = kq.ns_goi_y.iter().find(|(a, _)| a == r).or_else(|| {
                    let duoi = format!(".{r}");
                    let mut ds = kq.ns_goi_y.iter().filter(|(a, _)| a.ends_with(&duoi));
                    let first = ds.next()?;
                    ds.next().is_none().then_some(first)
                });
                if let Some((_, members)) = tim {
                    if let Some(g) = members.iter().find(|g| g.label == ten) {
                        if let Some(detail) = g.detail.as_deref() {
                            let d = tach_nguon(detail);
                            if la_chu_ky_goi_duoc(d) {
                                details.push(d.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    // **ST-1340 (VD-979)**: builtin trần có chữ ký như `panic(` (không phải `print(`).
    if details.is_empty() && recv.is_none() {
        if let Some(sig) =
            vis_hir::stdlib::sig_builtin(&ten).and_then(|_| vis_hir::stdlib::chu_ky(&ten))
        {
            details.push(sig);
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
    } else if tu_std_phuong && !tham_so_dau.is_empty() {
        // Phương thức lõi/sugar có tham số đầu là người nhận (hiển thị trong `parameters`);
        // lời gọi `s.upper(arg)` không lặp receiver trong dấu `(` ⇒ bù 1.
        active += 1;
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
