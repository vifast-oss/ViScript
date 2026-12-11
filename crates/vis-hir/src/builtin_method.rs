// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-516 (S1, nợ #226)** — bảng khai báo phương thức builtin dùng chung
//! lower/tyck/runtime. S1 chỉ có hai hàng đầu (`Span.to_str`, `Error.show`)
//! vốn trước đây là cặp cứng chép ở hai tầng; các method lõi còn lại vào
//! bảng ở các lát sau theo thiết kế AB-A. Bảng chỉ chứa **metadata tĩnh**
//! (tên kiểu nhận + tên phương thức); bản thực thi runtime giữ nguyên ở
//! `vis-runtime` nên lower/tyck không cần biết `Value`/runtime.

/// Định danh một phương thức builtin trong bảng ([`METHODS`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinMethodId {
    /// `Span.to_str()` — dựng sẵn ở runtime (`span_method`).
    SpanToStr,
    /// `Error.show()` — qua đường `show` phổ quát.
    ErrorShow,
}

/// Một hàng của bảng builtin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltinMethod {
    pub id: BuiltinMethodId,
    /// Tên kiểu nhận như lower/tyck nhìn thấy (`"Span"`, `"Error"`).
    pub recv_ten: &'static str,
    /// Tên phương thức (`"to_str"`, `"show"`).
    pub ten: &'static str,
}

/// Bảng builtin (S1: 2 hàng đầu).
pub const METHODS: &[BuiltinMethod] = &[
    BuiltinMethod {
        id: BuiltinMethodId::SpanToStr,
        recv_ten: "Span",
        ten: "to_str",
    },
    BuiltinMethod {
        id: BuiltinMethodId::ErrorShow,
        recv_ten: "Error",
        ten: "show",
    },
];

/// Tra hàng theo `(tên kiểu nhận, tên phương thức)`; `None` = không phải
/// phương thức builtin trong bảng.
pub fn tra(recv_ten: &str, ten: &str) -> Option<&'static BuiltinMethod> {
    METHODS
        .iter()
        .find(|m| m.recv_ten == recv_ten && m.ten == ten)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bang_khoa_song_anh() {
        for m in METHODS {
            assert_eq!(tra(m.recv_ten, m.ten), Some(m), "hàng tự tra phải trúng");
        }
        assert_eq!(
            tra("Span", "to_str").map(|m| m.id),
            Some(BuiltinMethodId::SpanToStr)
        );
        assert_eq!(
            tra("Error", "show").map(|m| m.id),
            Some(BuiltinMethodId::ErrorShow)
        );
        assert!(tra("Span", "show").is_none());
        assert!(tra("Error", "to_str").is_none());
        assert!(
            tra("list", "len").is_none(),
            "S1 chưa có method lõi — vào bảng ở S2"
        );
    }
}
