// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1405** — `vis fmt --line-width <N>`: ngắt dòng tham lam, idempotent, lossless token.
//!
//! Chạy **sau** `render`/`normalize_use` trên văn bản đã parse sạch; chỉ chèn newline + thụt lề
//! tại các điểm ngắt an toàn ngữ pháp:
//! - sau dấu phẩy `,` khi đang trong ngoặc `(...)`/`[...]`/`{...}`/`set{...}`;
//! - trước `|>`, `.`, `?.` (dòng nối).
//!
//! Không cắt trong token (chuỗi/comment), không tách comment khỏi dòng, không đổi thứ tự/chuỗi
//! token; khoảng trắng cũ ở điểm ngắt bị thay bằng `\n` + thụt lề (4 dấu cách × (khối + ngoặc)).
//! Dòng đã có newline được giữ nguyên ⇒ văn bản đã ngắt đúng là điểm bất động.

use vis_syntax::{Kind, Mode, Token};

/// Độ rộng hiển thị xấp xỉ theo scalar Unicode (đủ cho văn bản nguồn; tab tính 1).
fn rong(s: &str) -> usize {
    s.chars().count()
}

fn diem_ngat(prev: Option<&Token>, cur: &Token, bracket_depth: usize) -> bool {
    if matches!(cur.kind, Kind::Comment | Kind::DocComment) {
        return false;
    }
    if matches!(cur.text.as_str(), ")" | "]" | "}") {
        return false;
    }
    if let Some(p) = prev {
        if p.kind == Kind::Punct && p.text == "," && bracket_depth > 0 {
            return true;
        }
    }
    matches!(cur.text.as_str(), "|>" | "." | "?.")
}

/// Ngắt các dòng vượt `width` scalar tại điểm an toàn; trả văn bản mới (đã có newline cuối).
pub(crate) fn ngat_dong(text: &str, width: usize) -> String {
    if width == 0 {
        return text.to_string();
    }
    let out = vis_syntax::parse(text, Mode::Script);
    if out.diagnostics.iter().any(|d| d.code.id != 107) {
        // Văn bản từ render luôn parse sạch; phòng thủ: không phá dữ liệu lạ.
        return text.to_string();
    }
    let src = &out.text;
    let toks = &out.cst.tokens;

    // Độ sâu khối trước mỗi token (INDENT/DEDENT là token rỗng).
    let mut depth_truoc = Vec::with_capacity(toks.len());
    let mut d = 0usize;
    for t in toks {
        depth_truoc.push(d);
        match t.kind {
            Kind::Indent => d += 1,
            Kind::Dedent => d = d.saturating_sub(1),
            _ => {}
        }
    }

    let mut dst = String::with_capacity(src.len() + 32);
    let mut last_end = 0usize;
    let mut line_len = 0usize;
    let mut bracket_depth = 0usize;
    let mut at_line_start = true;
    let mut prev_real: Option<&Token> = None;

    for (i, t) in toks.iter().enumerate() {
        match t.kind {
            Kind::Eof => break,
            Kind::Indent | Kind::Dedent => continue,
            _ => {}
        }
        let gap = if last_end <= t.span.start {
            &src[last_end..t.span.start]
        } else {
            ""
        };
        if t.kind == Kind::Newline {
            dst.push('\n');
            line_len = 0;
            at_line_start = true;
            prev_real = None;
            last_end = t.span.end;
            continue;
        }
        let co_newline_gap = gap.contains('\n');
        if co_newline_gap {
            // Giữ nguyên dòng đã ngắt (kể cả thụt lề/thụt lề nối) để idempotent.
            dst.push_str(gap);
            let sau = gap.rsplit('\n').next().unwrap_or("");
            line_len = rong(sau);
        } else {
            let la_chu_thich = matches!(t.kind, Kind::Comment | Kind::DocComment);
            let rong_gap = rong(gap);
            let rong_tok = rong(&t.text);
            let vuot = line_len + rong_gap + rong_tok > width;
            if vuot && !at_line_start && !la_chu_thich && diem_ngat(prev_real, t, bracket_depth) {
                let dong = depth_truoc[i];
                let tang = bracket_depth.max(1);
                let indent = "    ".repeat(dong + tang);
                dst.push('\n');
                dst.push_str(&indent);
                line_len = indent.len();
            } else {
                dst.push_str(gap);
                line_len += rong_gap;
            }
        }
        dst.push_str(&t.text);
        if let Some(k) = t.text.rfind('\n') {
            line_len = rong(&t.text[k + 1..]);
        } else {
            line_len += rong(&t.text);
        }
        at_line_start = false;
        if t.kind == Kind::Punct {
            match t.text.as_str() {
                "(" | "[" | "{" => bracket_depth += 1,
                ")" | "]" | "}" => bracket_depth = bracket_depth.saturating_sub(1),
                _ => {}
            }
        } else if t.kind == Kind::SetLbrace {
            bracket_depth += 1;
        }
        prev_real = Some(t);
        last_end = t.span.end;
    }
    // Bảo đảm đúng một newline cuối như render.
    while dst.ends_with('\n') {
        dst.pop();
    }
    dst.push('\n');
    dst
}
