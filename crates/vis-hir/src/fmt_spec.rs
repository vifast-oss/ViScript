// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-819** — cú pháp `${expr:spec}` mở rộng: parse **một** nguồn cho tyck (kiểm tĩnh) và
//! runtime (định dạng), giữ `.N` cũ tương thích 100%.
//!
//! Ngữ pháp: `[fill][<|>|^][0][width][,][.prec][x|X|b|o]`
//! - `fill` là **một** ký tự (mặc định dấu cách), phải đi kèm dấu căn (`<`/`>`/`^`).
//! - `0` là đệm số 0 vào **sau dấu** (`{-5:04}` ⇒ `-005`) — chỉ có nghĩa với số.
//! - `width` trần = căn trái (mặc định của chuỗi); số không căn thì đệm trái.
//! - `,` phân tách nghìn (chỉ số nguyên, không đi với `x/X/b/o`).
//! - `.prec` số chữ số thập phân `0..=17` (float; `int` in như float như `.N` cũ).
//! - `x/X/b/o` cơ số 16/16 hoa/2/8 (chỉ `int`).
//!
//! Không phụ thuộc `Value` ⇒ đặt ở `vis-hir` (cả `vis-types` và `vis-runtime` đều đã phụ thuộc),
//! tránh thêm cạnh DAG mới `vis-types → vis-core`.

/// Căn lề trong ô rộng `width`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
    Center,
}

/// Cơ số in số nguyên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Radix {
    LowerHex,
    UpperHex,
    Bin,
    Oct,
}

/// Một format spec đã parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    pub fill: char,
    pub align: Option<Align>,
    pub zero: bool,
    pub width: Option<usize>,
    pub comma: bool,
    pub prec: Option<usize>,
    pub radix: Option<Radix>,
}

/// Trần `width` chống cấp phát OOM từ spec người dùng (4.096 ký tự).
pub const WIDTH_TOI_DA: usize = 4096;
/// Trần `prec` (khớp `.N` cũ).
pub const PREC_TOI_DA: usize = 17;

impl Default for Spec {
    fn default() -> Self {
        Self {
            fill: ' ',
            align: None,
            zero: false,
            width: None,
            comma: false,
            prec: None,
            radix: None,
        }
    }
}

/// Parse spec; lỗi trả câu tiếng Việt ngắn (tyck/runtime dùng chung).
pub fn parse(spec: &str) -> Result<Spec, String> {
    if spec.is_empty() {
        return Err("spec rỗng".to_string());
    }
    let cs: Vec<char> = spec.chars().collect();
    let mut i = 0usize;
    let mut s = Spec::default();
    // `[fill][align]` — fill chỉ có nghĩa khi theo sau là dấu căn.
    if cs.len() >= 2 && matches!(cs[1], '<' | '>' | '^') {
        s.fill = cs[0];
        s.align = Some(match cs[1] {
            '<' => Align::Left,
            '>' => Align::Right,
            _ => Align::Center,
        });
        i = 2;
    } else if let Some(a) = cs.first().and_then(|c| match c {
        '<' => Some(Align::Left),
        '>' => Some(Align::Right),
        '^' => Some(Align::Center),
        _ => None,
    }) {
        s.align = Some(a);
        i = 1;
    }
    // `0` trước width.
    if cs.get(i) == Some(&'0') && cs.get(i + 1).is_some_and(char::is_ascii_digit) {
        s.zero = true;
        i += 1;
    }
    // width.
    let bat_dau = i;
    while cs.get(i).is_some_and(char::is_ascii_digit) {
        i += 1;
    }
    if i > bat_dau {
        let w: usize = cs[bat_dau..i]
            .iter()
            .collect::<String>()
            .parse()
            .map_err(|_| "width quá lớn".to_string())?;
        if w > WIDTH_TOI_DA {
            return Err(format!("width {w} vượt trần {WIDTH_TOI_DA}"));
        }
        s.width = Some(w);
    }
    if cs.get(i) == Some(&',') {
        s.comma = true;
        i += 1;
    }
    if cs.get(i) == Some(&'.') {
        i += 1;
        let bat_dau = i;
        while cs.get(i).is_some_and(char::is_ascii_digit) {
            i += 1;
        }
        if i == bat_dau {
            return Err("`.` phải theo sau là số chữ số thập phân".to_string());
        }
        let p: usize = cs[bat_dau..i]
            .iter()
            .collect::<String>()
            .parse()
            .map_err(|_| "prec quá lớn".to_string())?;
        if p > PREC_TOI_DA {
            return Err(format!("`.{p}` vượt trần {PREC_TOI_DA}"));
        }
        s.prec = Some(p);
    }
    if let Some(c) = cs.get(i) {
        s.radix = Some(match c {
            'x' => Radix::LowerHex,
            'X' => Radix::UpperHex,
            'b' => Radix::Bin,
            'o' => Radix::Oct,
            _ => return Err(format!("ký tự `{c}` không thuộc spec")),
        });
        i += 1;
    }
    if i != cs.len() {
        return Err(format!(
            "spec còn ký tự thừa `{}`",
            cs[i..].iter().collect::<String>()
        ));
    }
    if s.radix.is_some() && (s.comma || s.prec.is_some()) {
        return Err("`x/X/b/o` không đi với `,`/`.prec`".to_string());
    }
    if s.zero && (s.radix.is_some() || s.prec.is_some()) && s.align.is_some() {
        // zero-pad đã bao hàm căn phải cho số; căn tường minh khác vẫn cho phép (zero thắng).
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cu_va_moi() {
        assert!(parse(".2").unwrap().prec == Some(2));
        for spec in [
            "04", ">10", "^8", "x", "X", "b", "o", ",", ">8.2", "*^9", "0>6",
        ] {
            assert!(parse(spec).is_ok(), "spec `{spec}` phải hợp lệ");
        }
        for spec in ["", ".", ".99", "abc", "x,", "z", "99999"] {
            assert!(parse(spec).is_err(), "spec `{spec}` phải bị chối");
        }
    }

    #[test]
    fn parse_thuoc_tinh() {
        let s = parse("0>8,.2").unwrap();
        assert_eq!(s.fill, '0');
        assert_eq!(s.align, Some(Align::Right));
        assert_eq!(s.width, Some(8));
        assert!(s.comma);
        assert_eq!(s.prec, Some(2));
        let s = parse("04").unwrap();
        assert!(s.zero);
        assert_eq!(s.width, Some(4));
        assert_eq!(s.align, None);
    }
}
