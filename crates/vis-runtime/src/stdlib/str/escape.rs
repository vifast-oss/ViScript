// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-759a (VD-793)** — `std.str.escape_html`: thoát ký tự nguy hiểm khi ghép HTML.

/// Thoát **5** ký tự có nghĩa trong HTML/XML: `&` `<` `>` `"` `'`.
///
/// Dùng cho **cả** nội dung văn bản lẫn giá trị thuộc tính: `&amp;`, `&lt;`, `&gt;`,
/// `&quot;`, `&#39;`. Không thoát `/` (không cần trong HTML5) và **không** thoát lại thực thể
/// (`"&amp;"` ⇒ `"&amp;amp;"`): chỉ gọi **một lần** trên văn bản gốc, đừng gọi trên HTML đã ghép.
///
/// Không dùng cho JSON (`json.encode`), URL (`url.encode`) hay nội dung `<script>`/`<style>`
/// (ngữ cảnh JS/CSS cần quy tắc riêng); đây **không** phải sanitizer HTML.
pub(crate) fn escape_html(s: &str) -> String {
    if !s.contains(['&', '<', '>', '"', '\'']) {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thoat_du_5_ky_tu() {
        assert_eq!(
            escape_html(r#"<a href="x">Tom & Jerry's</a>"#),
            "&lt;a href=&quot;x&quot;&gt;Tom &amp; Jerry&#39;s&lt;/a&gt;"
        );
    }

    #[test]
    fn giu_nguyen_van_ban_thuong_va_unicode() {
        assert_eq!(escape_html("Xin chào — 日本語"), "Xin chào — 日本語");
        assert_eq!(escape_html(""), "");
    }

    #[test]
    fn khong_phai_sanitizer_va_khong_idempotent() {
        // Đã là thực thể thì bị thoát thêm `&` — đúng hợp đồng "thoát văn bản gốc một lần".
        assert_eq!(escape_html("&amp;"), "&amp;amp;");
        // Thẻ vẫn còn sau khi thoát: escape không lọc markup, chỉ vô hiệu hoá cú pháp.
        assert_eq!(escape_html("<b>"), "&lt;b&gt;");
    }
}
