// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1373 (VD-1007/ADR-039)** — `std/text`: tiện ích Unicode thực dụng cho tiếng Việt/emoji.
//!
//! - `text.normalize(s, form)`: chuẩn hoá đầy đủ theo `unicode-normalization` (NFC/NFD/NFKC/NFKD);
//!   `form` khác 4 giá trị đó ⇒ `Err(Error)` dữ liệu.
//! - `text.casefold(s)`: **xấp xỉ** full casefold — dùng lowercase Unicode của Rust
//!   (`char::to_lowercase`, xử lý đúng chữ hoa tiếng Việt/đa số chữ Latin-Cyrillic-Hy Lạp) cộng
//!   hai mở rộng thực dụng `ß`/`ẞ` → `ss` và `ς` → `σ`. **Không** phải full Unicode CaseFolding
//!   (chưa gộp ligature `ﬁ`/`ﬀ`, một số ký hiệu tương thích và lớp tương đương hiếm); đủ cho
//!   so khớp không phân biệt hoa thường tiếng Việt/tiếng Anh/tiếng Đức cơ bản.
//! - `text.graphemes(s)`: tách cụm grapheme **xấp xỉ** UAX #29 cho nhu cầu thực dụng: base +
//!   combining mark (`General_Category=Mark`), variation selector, emoji modifier (skin tone),
//!   tag sequence, ZWJ (chuỗi emoji gia đình/profession), cặp regional indicator (cờ), CRLF.
//!   **Giới hạn đã biết**: không triển khai đầy đủ Hangul jamo, indic conjunct viết lại, keycap
//!   tổ hợp lạ hay quy tắc GB9c; chuỗi đó có thể bị tách nhiều cụm hơn UAX #29 chuẩn.
//! - `text.word_count(s)`: đếm từ theo khoảng trắng Unicode (`split_whitespace`), không dùng
//!   từ điển hình thái học/word-break — đúng cho tiếng Việt (từ cách bằng khoảng trắng).

use super::super::*;
use unicode_normalization::char::{canonical_combining_class, is_combining_mark};
use unicode_normalization::UnicodeNormalization;

/// Chuẩn hoá theo `form`; `form` lạ ⇒ `Err(message)` dữ liệu.
fn chuan_hoa(s: &str, form: &str) -> Result<String, String> {
    match form {
        "NFC" => Ok(s.nfc().collect()),
        "NFD" => Ok(s.nfd().collect()),
        "NFKC" => Ok(s.nfkc().collect()),
        "NFKD" => Ok(s.nfkd().collect()),
        other => Err(format!(
            "`text.normalize`: form phải là NFC, NFD, NFKC hoặc NFKD, được `{other}`"
        )),
    }
}

/// Casefold xấp xỉ (xem mô tả module về giới hạn so với full Unicode CaseFolding).
fn casefold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'ß' | 'ẞ' => out.push_str("ss"),
            'ς' => out.push('σ'),
            _ => out.extend(c.to_lowercase()),
        }
    }
    out
}

fn la_variation_selector(c: char) -> bool {
    matches!(c, '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}')
}

fn la_emoji_modifier(c: char) -> bool {
    matches!(c, '\u{1F3FB}'..='\u{1F3FF}')
}

fn la_tag(c: char) -> bool {
    matches!(c, '\u{E0020}'..='\u{E007F}')
}

fn la_regional_indicator(c: char) -> bool {
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
}

/// Ký tự "mở rộng" bám vào cụm trước (combining mark/variation selector/emoji modifier/tag/ZWJ).
fn la_extend(c: char) -> bool {
    is_combining_mark(c)
        || canonical_combining_class(c) != 0
        || la_variation_selector(c)
        || la_emoji_modifier(c)
        || la_tag(c)
        || c == '\u{200D}'
}

/// Tách grapheme xấp xỉ UAX #29 (xem mô tả module về phạm vi/giới hạn).
fn graphemes(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut prev: Option<char> = None;
    let mut prev_zwj = false;
    let mut cur_single_ri = false;

    for c in s.chars() {
        // GB12/13 xấp xỉ: cặp regional indicator liền nhau thành một cụm cờ.
        let join = !cur.is_empty()
            && (prev_zwj
                || la_extend(c)
                || (prev == Some('\r') && c == '\n')
                || (la_regional_indicator(c) && cur_single_ri));
        if !join {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            cur_single_ri = la_regional_indicator(c);
        } else {
            cur_single_ri = false;
        }
        cur.push(c);
        prev_zwj = c == '\u{200D}';
        prev = Some(c);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub(crate) fn goi(id: StdId, args: &[Value], _span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::TextNormalize => {
            let Value::Str(s) = &args[0] else {
                unreachable!("`{name}`: đối số 1 đã được kiểm là str")
            };
            let Value::Str(form) = &args[1] else {
                unreachable!("`{name}`: đối số 2 đã được kiểm là str")
            };
            match chuan_hoa(s, form) {
                Ok(v) => Ok(Value::ok(Value::Str(v))),
                Err(m) => Ok(Value::err(Value::ban_ghi_error(m, None))),
            }
        }
        StdId::TextCasefold => {
            let Value::Str(s) = &args[0] else {
                unreachable!("`{name}`: đối số 1 đã được kiểm là str")
            };
            Ok(Value::Str(casefold(s)))
        }
        StdId::TextGraphemes => {
            let Value::Str(s) = &args[0] else {
                unreachable!("`{name}`: đối số 1 đã được kiểm là str")
            };
            Ok(Value::list(
                graphemes(s).into_iter().map(Value::Str).collect(),
            ))
        }
        StdId::TextWordCount => {
            let Value::Str(s) = &args[0] else {
                unreachable!("`{name}`: đối số 1 đã được kiểm là str")
            };
            Ok(Value::Int(s.split_whitespace().count() as i64))
        }
        _ => unreachable!("dispatch::text::goi nhận nhầm `{name}`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lay_ok_str(v: Value) -> String {
        match v {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::Str(s) => s.clone(),
                other => panic!("Ok phải chứa str, được {other:?}"),
            },
            other => panic!("phải Ok(str), được {other:?}"),
        }
    }

    #[test]
    fn normalize_tieng_viet_nfc_nfd() {
        let nfc = "Tiếng Việt";
        let nfd = chuan_hoa(nfc, "NFD").expect("NFD");
        assert_ne!(nfd, nfc, "tiếng Việt có dấu phải khác giữa NFC và NFD");
        assert_eq!(chuan_hoa(&nfd, "NFC").expect("NFC"), nfc);
        assert_eq!(chuan_hoa(nfd.as_str(), "NFD").expect("NFD"), nfd);
        // NFKC/NFKD: ligature ﬀ → ff.
        assert_eq!(chuan_hoa("\u{FB00}", "NFKC").expect("NFKC"), "ff");
        assert_eq!(chuan_hoa("\u{FB00}", "NFKD").expect("NFKD"), "ff");
        // Dấu tổ hợp: e + nặng + mũ chuẩn hoá về ệ (NFC) và ngược lại (NFD).
        assert_eq!(chuan_hoa("e\u{0323}\u{0302}", "NFC").expect("NFC"), "ệ");
        assert_eq!(chuan_hoa("ệ", "NFD").expect("NFD"), "e\u{0323}\u{0302}");
    }

    #[test]
    fn normalize_form_sai_tra_err_khong_trap() {
        let out = goi(
            StdId::TextNormalize,
            &[Value::Str("a".into()), Value::Str("nfx".into())],
            Span::new(0, 0),
        )
        .expect("không trap");
        match out {
            Value::Enum(e) => {
                assert_eq!(e.variant, "Err");
                match &e.args[0] {
                    Value::Record(r) => assert!(
                        r.fields[0].1.show().contains("NFC"),
                        "thông điệp phải nêu form hợp lệ: {:?}",
                        r.fields
                    ),
                    other => panic!("Err phải chứa Error, được {other:?}"),
                }
            }
            other => panic!("phải Result, được {other:?}"),
        }
        let ok = lay_ok_str(
            goi(
                StdId::TextNormalize,
                &[Value::Str("Tiếng Việt".into()), Value::Str("NFC".into())],
                Span::new(0, 0),
            )
            .unwrap(),
        );
        assert_eq!(ok, "Tiếng Việt");
    }

    #[test]
    fn casefold_tieng_viet_va_mo_rong_thuc_dung() {
        assert_eq!(casefold("ĐẠI HỌC BÁCH KHOA"), "đại học bách khoa");
        assert_eq!(casefold("Tiếng Việt"), "tiếng việt");
        assert_eq!(casefold("Straße"), "strasse");
        assert_eq!(casefold("STRASSE"), "strasse");
        assert_eq!(casefold("ΟΣ"), "οσ");
        assert_eq!(casefold("ς"), "σ");
        assert_eq!(casefold("ẞ"), "ss");
        let out = goi(
            StdId::TextCasefold,
            &[Value::Str("Đà Nẵng".into())],
            Span::new(0, 0),
        )
        .unwrap();
        assert!(matches!(out, Value::Str(s) if s == "đà nẵng"));
    }

    #[test]
    fn graphemes_tieng_viet_emoji_va_crlf() {
        // Tiếng Việt: NFC mỗi ký tự dựng sẵn là một grapheme.
        assert_eq!(
            graphemes("Việt"),
            vec![
                "V".to_string(),
                "i".to_string(),
                "ệ".to_string(),
                "t".to_string()
            ]
        );
        // NFD: base + dấu bám cùng cụm.
        assert_eq!(graphemes("e\u{0323}\u{0301}"), vec!["e\u{0323}\u{0301}"]);
        // Emoji gia đình (ZWJ), skin tone (modifier), cờ (regional indicator pair).
        assert_eq!(graphemes("👨‍👩‍👧‍👦"), vec!["👨‍👩‍👧‍👦"]);
        assert_eq!(graphemes("👍🏽"), vec!["👍🏽"]);
        assert_eq!(graphemes("🇻🇳"), vec!["🇻🇳"]);
        assert_eq!(graphemes("🇻🇳🇺🇸"), vec!["🇻🇳", "🇺🇸"]);
        assert_eq!(
            graphemes("a\r\nb"),
            vec!["a".to_string(), "\r\n".to_string(), "b".to_string()]
        );
        assert!(graphemes("").is_empty());
        // Kiểm qua dispatch: list[str].
        let out = goi(
            StdId::TextGraphemes,
            &[Value::Str("Tiếng Việt 🇻🇳".into())],
            Span::new(0, 0),
        )
        .unwrap();
        let Value::List(xs) = out else {
            panic!("graphemes phải trả list")
        };
        assert_eq!(xs.len(), 12, "10 ký tự + khoảng trắng + cờ: {xs:?}");
    }

    #[test]
    fn word_count_theo_khoang_trang_unicode() {
        let out = goi(
            StdId::TextWordCount,
            &[Value::Str("  Tiếng Việt\tcó\n3 từ  ".into())],
            Span::new(0, 0),
        )
        .unwrap();
        assert!(matches!(out, Value::Int(5)), "được {out:?}");
        let rong = goi(
            StdId::TextWordCount,
            &[Value::Str(" \t\n".into())],
            Span::new(0, 0),
        )
        .unwrap();
        assert!(matches!(rong, Value::Int(0)), "được {rong:?}");
    }
}
