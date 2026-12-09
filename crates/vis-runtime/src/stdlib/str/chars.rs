// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 151 (VD-549)** — `std.str.chars` / `std.str.from_chars`.
//!
//! Đơn vị là **scalar Unicode** (cùng đơn vị `char_count`/`char_at`), **không** phải grapheme:
//! `"đ😀x"` ⇒ `["đ", "😀", "x"]` (3 phần tử); `from_chars` chỉ nhận phần tử đúng **một** scalar,
//! sai ⇒ `Err` dữ liệu nêu vị trí.

pub(crate) mod chars {
    use vis_core::value::Value;

    /// Tách `s` thành các chuỗi con **một scalar** theo thứ tự; rỗng ⇒ `[]`.
    pub(crate) fn chars(s: &str) -> Vec<String> {
        s.chars().map(|c| c.to_string()).collect()
    }

    pub(crate) fn goi(s: &str) -> Value {
        Value::list(chars(s).into_iter().map(Value::Str).collect())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn tach_scalar_ke_ca_emoji() {
            assert_eq!(chars(""), Vec::<String>::new());
            assert_eq!(chars("abc"), ["a", "b", "c"]);
            assert_eq!(chars("đ😀x"), ["đ", "😀", "x"]);
            // Dấu kết hợp là scalar riêng: "e\u{301}" ⇒ 2 phần tử.
            assert_eq!(chars("e\u{301}"), ["e", "\u{301}"]);
        }

        #[test]
        fn ket_qua_la_list_value() {
            let Value::List(xs) = goi("ab") else {
                panic!("cần list")
            };
            assert_eq!(xs.len(), 2);
            assert!(matches!(&xs[0], Value::Str(s) if s == "a"));
        }
    }
}

pub(crate) mod fromchars {
    /// Ghép các chuỗi **một scalar**; phần tử rỗng/nhiều scalar ⇒ `Err` nêu chỉ số.
    pub(crate) fn from_chars(xs: &[String]) -> Result<String, String> {
        let mut out = String::new();
        for (i, s) in xs.iter().enumerate() {
            let mut it = s.chars();
            match (it.next(), it.next()) {
                (Some(c), None) => out.push(c),
                _ => {
                    return Err(format!(
                        "`str.from_chars`: phần tử {i} phải đúng 1 scalar, được {s:?}"
                    ))
                }
            }
        }
        Ok(out)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn v(xs: &[&str]) -> Vec<String> {
            xs.iter().map(|s| s.to_string()).collect()
        }

        #[test]
        fn ghep_hop_le() {
            assert_eq!(from_chars(&v(&[])), Ok(String::new()));
            assert_eq!(from_chars(&v(&["a", "b", "c"])), Ok("abc".to_string()));
            assert_eq!(from_chars(&v(&["đ", "😀", "x"])), Ok("đ😀x".to_string()));
            assert_eq!(from_chars(&v(&["\u{301}"])), Ok("\u{301}".to_string()));
        }

        #[test]
        fn phan_tu_sai_tra_err() {
            for xs in [v(&[""]), v(&["ab"]), v(&["a", "bc"]), v(&["😀x"])] {
                let e = from_chars(&xs).unwrap_err();
                assert!(e.contains("1 scalar"), "{e}");
            }
        }
    }
}
