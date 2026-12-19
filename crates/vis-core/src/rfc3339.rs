// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1375 (0.13-4)** — RFC 3339 offset date-time thuần Rust, 0 dependency.
//!
//! Một nguồn dùng chung cho `std/time` (`parse_rfc3339`/`format_rfc3339`/
//! `format_rfc3339_offset`/`add_ms`/`start_of_day`) và `std/toml` (decode/encode
//! offset date-time). Dải năm `0000..=9999` theo lịch proleptic Gregorian; offset
//! RFC 3339 chấp nhận `±00:00..±23:59` (không có múi giờ IANA/DST).

pub const MIN_UTC_MS: i64 = -62_167_219_200_000; // 0000-01-01T00:00:00.000Z
pub const MAX_UTC_MS: i64 = 253_402_300_799_999; // 9999-12-31T23:59:59.999Z
/// RFC 3339 `time-hour`/`time-minute` cho phép tới `23:59`.
pub const MAX_OFFSET_MINUTES: i64 = 23 * 60 + 59;

pub(crate) fn la_nam_nhuan(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

pub(crate) fn ngay_trong_thang(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if la_nam_nhuan(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

// Howard Hinnant civil_from_days / days_from_civil (i128 nội bộ).
pub(crate) fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z as i128 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y as i64, m as i64, d as i64)
}

pub(crate) fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y as i128 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i128;
    let d = d as i128;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as i64
}

fn chu_so(b: u8) -> Option<i64> {
    if b.is_ascii_digit() {
        Some((b - b'0') as i64)
    } else {
        None
    }
}

fn parse_2(bytes: &[u8], i: usize) -> Option<i64> {
    Some(chu_so(*bytes.get(i)?)? * 10 + chu_so(*bytes.get(i + 1)?)?)
}

fn parse_4(bytes: &[u8], i: usize) -> Option<i64> {
    Some(
        chu_so(*bytes.get(i)?)? * 1000
            + chu_so(*bytes.get(i + 1)?)? * 100
            + chu_so(*bytes.get(i + 2)?)? * 10
            + chu_so(*bytes.get(i + 3)?)?,
    )
}

/// Thành phần một chuỗi RFC 3339 đã parse (giữ phần thập phân gốc để chuẩn hoá TOML).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rfc3339Parts {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    /// Chữ số phần thập phân gốc (rỗng nếu không có; 1..=9 chữ số).
    pub fraction: String,
    /// Mili-giây lấy từ 3 chữ số đầu của phần thập phân (cắt, không làm tròn).
    pub millisecond: i64,
    /// Offset theo phút: `local = UTC + offset_minutes`.
    pub offset_minutes: i64,
    /// Hậu tố offset chuẩn hoá: `Z`, `+07:00`, `-05:30` (giữ dấu `-00:00`).
    pub offset_suffix: String,
}

impl Rfc3339Parts {
    /// Đổi thành phần local + offset về epoch ms UTC, kiểm dải `0000..=9999`.
    pub fn to_utc_ms(&self) -> Result<i64, String> {
        let days = days_from_civil(self.year, self.month, self.day);
        let total = (days as i128) * 86_400_000
            + (self.hour as i128) * 3_600_000
            + (self.minute as i128) * 60_000
            + (self.second as i128) * 1_000
            + (self.millisecond as i128)
            - (self.offset_minutes as i128) * 60_000;
        if total < MIN_UTC_MS as i128 || total > MAX_UTC_MS as i128 {
            return Err("mốc UTC ngoài dải năm 0000..=9999".to_string());
        }
        Ok(total as i64)
    }

    /// Biểu diễn chuẩn hoá `YYYY-MM-DDTHH:MM:SS[.frac](Z|±HH:MM)`.
    pub fn canonical(&self) -> String {
        let frac = if self.fraction.is_empty() {
            String::new()
        } else {
            format!(".{}", self.fraction)
        };
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{}{}",
            self.year,
            self.month,
            self.day,
            self.hour,
            self.minute,
            self.second,
            frac,
            self.offset_suffix
        )
    }
}

/// Parse RFC 3339/ISO-8601 có offset bắt buộc (`Z`/`z` hoặc `±HH:MM`).
///
/// - Bắt buộc `T`/`t` giữa ngày và giờ; phân số giây tuỳ chọn 1..=9 chữ số.
/// - Thành phần lịch phải hợp lệ (năm nhuận, số ngày trong tháng, giờ `00..=23`,
///   phút/giây `00..=59`; giây nhuận `60` bị từ chối).
/// - Offset `±HH:MM` trong `00:00..=23:59`; thiếu offset hoặc ký tự thừa ⇒ lỗi.
pub fn parse_rfc3339_parts(s: &str) -> Result<Rfc3339Parts, String> {
    let b = s.as_bytes();
    if b.len() < 19 {
        return Err("RFC 3339: chuỗi quá ngắn (cần YYYY-MM-DDTHH:MM:SSZ)".to_string());
    }
    let year = parse_4(b, 0).ok_or_else(|| "RFC 3339: năm không hợp lệ".to_string())?;
    if b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') {
        return Err("RFC 3339: thiếu '-' trong ngày".to_string());
    }
    let month = parse_2(b, 5).ok_or_else(|| "RFC 3339: tháng không hợp lệ".to_string())?;
    let day = parse_2(b, 8).ok_or_else(|| "RFC 3339: ngày không hợp lệ".to_string())?;
    if !matches!(b.get(10), Some(&b'T') | Some(&b't')) {
        return Err("RFC 3339: cần 'T' giữa ngày và giờ".to_string());
    }
    let hour = parse_2(b, 11).ok_or_else(|| "RFC 3339: giờ không hợp lệ".to_string())?;
    if b.get(13) != Some(&b':') || b.get(16) != Some(&b':') {
        return Err("RFC 3339: thiếu ':' trong giờ:phút:giây".to_string());
    }
    let minute = parse_2(b, 14).ok_or_else(|| "RFC 3339: phút không hợp lệ".to_string())?;
    let second = parse_2(b, 17).ok_or_else(|| "RFC 3339: giây không hợp lệ".to_string())?;
    if !(1..=12).contains(&month)
        || day < 1
        || day > ngay_trong_thang(year, month)
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=59).contains(&second)
    {
        return Err("RFC 3339: ngày hoặc giờ ngoài biên".to_string());
    }

    let mut i = 19usize;
    let mut fraction = String::new();
    let mut millisecond = 0i64;
    if b.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        let n = i - start;
        if n == 0 || n > 9 {
            return Err("RFC 3339: phần thập phân phải có 1..=9 chữ số".to_string());
        }
        fraction.push_str(
            s.get(start..i)
                .ok_or("RFC 3339: phần thập phân không hợp lệ")?,
        );
        for j in 0..3 {
            let digit = if j < n {
                i64::from(b[start + j] - b'0')
            } else {
                0
            };
            millisecond = millisecond * 10 + digit;
        }
    }

    if i >= b.len() {
        return Err("RFC 3339: thiếu múi giờ (cần Z hoặc ±HH:MM)".to_string());
    }
    let (offset_minutes, offset_suffix) = match b[i] {
        b'Z' | b'z' => {
            i += 1;
            (0i64, "Z".to_string())
        }
        b'+' | b'-' => {
            let am = b[i] == b'-';
            i += 1;
            let oh =
                parse_2(b, i).ok_or_else(|| "RFC 3339: giờ offset không hợp lệ".to_string())?;
            i += 2;
            if b.get(i) != Some(&b':') {
                return Err("RFC 3339: offset phải dạng ±HH:MM".to_string());
            }
            i += 1;
            let om =
                parse_2(b, i).ok_or_else(|| "RFC 3339: phút offset không hợp lệ".to_string())?;
            i += 2;
            if !(0..=23).contains(&oh) || !(0..=59).contains(&om) {
                return Err("RFC 3339: offset ngoài biên ±23:59".to_string());
            }
            let total = oh * 60 + om;
            let signed = if am { -total } else { total };
            let suffix = format!("{}{:02}:{:02}", if am { '-' } else { '+' }, oh, om);
            (signed, suffix)
        }
        _ => return Err("RFC 3339: múi giờ không hợp lệ".to_string()),
    };
    if i != b.len() {
        return Err("RFC 3339: ký tự thừa sau múi giờ".to_string());
    }
    Ok(Rfc3339Parts {
        year,
        month,
        day,
        hour,
        minute,
        second,
        fraction,
        millisecond,
        offset_minutes,
        offset_suffix,
    })
}

/// Parse RFC 3339 thành epoch mili-giây UTC.
pub fn parse_rfc3339_ms(s: &str) -> Result<i64, String> {
    parse_rfc3339_parts(s)?.to_utc_ms()
}

/// Format epoch ms UTC dạng `YYYY-MM-DDTHH:MM:SS.mmmZ` (dải `0000..=9999`).
pub fn format_rfc3339_ms(ms: i64) -> Result<String, String> {
    if !(MIN_UTC_MS..=MAX_UTC_MS).contains(&ms) {
        return Err("mốc ms ngoài dải năm 0000..=9999".to_string());
    }
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let (y, mo, d) = civil_from_days(days);
    let h = rem / 3_600_000;
    let mi = (rem % 3_600_000) / 60_000;
    let s = (rem % 60_000) / 1_000;
    let milli = rem % 1_000;
    Ok(format!(
        "{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{milli:03}Z"
    ))
}

/// Format epoch ms UTC theo offset cố định `±HH:MM` (biên hợp lệ `±23:59`).
///
/// `offset_minutes` dương nghĩa là giờ địa phương đi trước UTC; offset `0` in
/// `+00:00` (khác `format_rfc3339` in `Z`). Giờ địa phương sau khi cộng offset phải
/// còn trong dải năm `0000..=9999`, nếu không trả `Err`.
pub fn format_rfc3339_offset_ms(ms: i64, offset_minutes: i64) -> Result<String, String> {
    if !(MIN_UTC_MS..=MAX_UTC_MS).contains(&ms) {
        return Err("mốc ms ngoài dải năm 0000..=9999".to_string());
    }
    if !(-MAX_OFFSET_MINUTES..=MAX_OFFSET_MINUTES).contains(&offset_minutes) {
        return Err("offset ngoài biên ±23:59".to_string());
    }
    let local = ms as i128 + (offset_minutes as i128) * 60_000;
    if local < MIN_UTC_MS as i128 || local > MAX_UTC_MS as i128 {
        return Err("giờ địa phương ngoài dải năm 0000..=9999".to_string());
    }
    let local_ms = local as i64;
    let days = local_ms.div_euclid(86_400_000);
    let rem = local_ms.rem_euclid(86_400_000);
    let (y, mo, d) = civil_from_days(days);
    let h = rem / 3_600_000;
    let mi = (rem % 3_600_000) / 60_000;
    let s = (rem % 60_000) / 1_000;
    let milli = rem % 1_000;
    let dau = if offset_minutes < 0 { '-' } else { '+' };
    let tuyet_doi = offset_minutes.abs();
    Ok(format!(
        "{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{milli:03}{dau}{:02}:{:02}",
        tuyet_doi / 60,
        tuyet_doi % 60
    ))
}

/// Cộng/trừ mili-giây có kiểm tràn `i64` và dải `0000..=9999` (cả đầu vào lẫn kết quả).
pub fn add_ms(ms: i64, delta_ms: i64) -> Result<i64, String> {
    if !(MIN_UTC_MS..=MAX_UTC_MS).contains(&ms) {
        return Err("mốc ms đầu vào ngoài dải năm 0000..=9999".to_string());
    }
    let kq = ms
        .checked_add(delta_ms)
        .ok_or_else(|| "tràn i64 khi cộng mili-giây".to_string())?;
    if !(MIN_UTC_MS..=MAX_UTC_MS).contains(&kq) {
        return Err("kết quả ngoài dải năm 0000..=9999".to_string());
    }
    Ok(kq)
}

/// Đầu ngày UTC (00:00:00.000) chứa mốc `ms`; mốc âm dùng phép chia Euclid.
pub fn start_of_day_ms(ms: i64) -> Result<i64, String> {
    if !(MIN_UTC_MS..=MAX_UTC_MS).contains(&ms) {
        return Err("mốc ms ngoài dải năm 0000..=9999".to_string());
    }
    let days = ms.div_euclid(86_400_000);
    let kq = days
        .checked_mul(86_400_000)
        .ok_or_else(|| "tràn i64 khi tính đầu ngày".to_string())?;
    if !(MIN_UTC_MS..=MAX_UTC_MS).contains(&kq) {
        return Err("đầu ngày ngoài dải năm 0000..=9999".to_string());
    }
    Ok(kq)
}

/// Chuẩn hoá offset date-time TOML (cú pháp RFC 3339) về `YYYY-MM-DDTHH:MM:SS[.frac](Z|±HH:MM)`.
/// Local date/time không có offset không thuộc hàm này (vẫn chưa hỗ trợ ở `std/toml`).
pub fn normalize_offset_datetime(s: &str) -> Result<String, String> {
    Ok(parse_rfc3339_parts(s)?.canonical())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_va_format_roundtrip() {
        assert_eq!(parse_rfc3339_ms("1970-01-01T00:00:00Z"), Ok(0));
        let ms = parse_rfc3339_ms("2026-12-01T00:00:00.000Z").unwrap();
        assert_eq!(format_rfc3339_ms(ms).unwrap(), "2026-12-01T00:00:00.000Z");
        assert_eq!(format_rfc3339_ms(-1).unwrap(), "1969-12-31T23:59:59.999Z");
        assert_eq!(parse_rfc3339_ms("1969-12-31T23:59:59.999Z"), Ok(-1));

        // Offset ±HH:MM quy về cùng UTC.
        assert_eq!(parse_rfc3339_ms("2026-12-01T07:00:00+07:00"), Ok(ms));
        assert_eq!(parse_rfc3339_ms("2026-11-30T18:30:00-05:30"), Ok(ms));
        assert_eq!(parse_rfc3339_ms("2026-12-01t00:00:00z"), Ok(ms));

        // Phân số giây 1..9 chữ số, lấy 3 chữ số đầu (cắt, không làm tròn).
        let goc = parse_rfc3339_ms("2026-12-01T00:00:00Z").unwrap();
        for (frac, add) in [
            ("1", 100),
            ("12", 120),
            ("123", 123),
            ("123456", 123),
            ("123456789", 123),
            ("0009", 0),
        ] {
            let s = format!("2026-12-01T00:00:00.{frac}Z");
            assert_eq!(parse_rfc3339_ms(&s), Ok(goc + add), "{s}");
        }
        assert_eq!(
            format_rfc3339_ms(goc + 120).unwrap(),
            "2026-12-01T00:00:00.120Z"
        );
    }

    #[test]
    fn nam_nhuan_va_bien_nam() {
        assert!(parse_rfc3339_ms("2024-02-29T00:00:00Z").is_ok());
        assert!(parse_rfc3339_ms("2000-02-29T00:00:00Z").is_ok());
        for bad in [
            "1900-02-29T00:00:00Z",
            "2023-02-29T00:00:00Z",
            "2026-02-30T00:00:00Z",
            "2024-04-31T00:00:00Z",
            "2024-13-01T00:00:00Z",
            "2024-00-01T00:00:00Z",
            "2024-01-00T00:00:00Z",
            "2024-01-01T24:00:00Z",
            "2024-01-01T00:60:00Z",
            "2024-01-01T00:00:60Z",
        ] {
            assert!(parse_rfc3339_ms(bad).is_err(), "phải từ chối {bad}");
        }
        // Biên 0000..9999.
        assert_eq!(parse_rfc3339_ms("0000-01-01T00:00:00.000Z"), Ok(MIN_UTC_MS));
        assert_eq!(parse_rfc3339_ms("9999-12-31T23:59:59.999Z"), Ok(MAX_UTC_MS));
        assert_eq!(
            format_rfc3339_ms(MIN_UTC_MS).unwrap(),
            "0000-01-01T00:00:00.000Z"
        );
        assert_eq!(
            format_rfc3339_ms(MAX_UTC_MS).unwrap(),
            "9999-12-31T23:59:59.999Z"
        );
        // Offset đẩy ra khỏi dải ⇒ Err.
        assert!(parse_rfc3339_ms("0000-01-01T00:00:00+01:00").is_err());
        assert!(parse_rfc3339_ms("9999-12-31T23:59:59-01:00").is_err());
        assert!(format_rfc3339_ms(MIN_UTC_MS - 1).is_err());
        assert!(format_rfc3339_ms(MAX_UTC_MS + 1).is_err());
    }

    #[test]
    fn thieu_offset_va_chuoi_hong() {
        for bad in [
            "",
            "2026-12-01",
            "2026-12-01T00:00:00",
            "2026-12-01 00:00:00Z",
            "2026-12-01T00:00:00.Z",
            "2026-12-01T00:00:00.1234567890Z",
            "2026-12-01T00:00:00Zx",
            "2026-12-01T00:00:00+24:00",
            "2026-12-01T00:00:00+07:60",
            "2026-12-01T00:00:00+0700",
            "2026-12-01T00:00:00+7:00",
            "2026-12-01T00:00:00-00:60",
            "2026/12/01T00:00:00Z",
            "2026-12-01T00:00:00Z ",
            "2026-12-01T00:00:00+07:00 ",
            "2026-12-01T00:00:00\0Z",
        ] {
            assert!(parse_rfc3339_ms(bad).is_err(), "phải từ chối {bad:?}");
        }
        // Offset biên ±23:59 hợp lệ; offset 0 có dạng +00:00/-00:00.
        assert!(parse_rfc3339_ms("2026-12-01T00:00:00+23:59").is_ok());
        assert!(parse_rfc3339_ms("2026-12-01T00:00:00-23:59").is_ok());
        assert_eq!(
            parse_rfc3339_parts("2026-12-01T00:00:00-00:00")
                .unwrap()
                .canonical(),
            "2026-12-01T00:00:00-00:00"
        );
    }

    #[test]
    fn format_offset_doi_ngay_va_bien() {
        assert_eq!(
            format_rfc3339_offset_ms(0, 420).unwrap(),
            "1970-01-01T07:00:00.000+07:00"
        );
        assert_eq!(
            format_rfc3339_offset_ms(0, -330).unwrap(),
            "1969-12-31T18:30:00.000-05:30"
        );
        assert_eq!(
            format_rfc3339_offset_ms(0, 0).unwrap(),
            "1970-01-01T00:00:00.000+00:00"
        );
        // Qua ngày nhuận / ngày thường / năm.
        let truoc_nhuan = parse_rfc3339_ms("2024-02-28T23:30:00.000Z").unwrap();
        assert_eq!(
            format_rfc3339_offset_ms(truoc_nhuan, 60).unwrap(),
            "2024-02-29T00:30:00.000+01:00"
        );
        let truoc_thuong = parse_rfc3339_ms("2023-02-28T23:30:00.000Z").unwrap();
        assert_eq!(
            format_rfc3339_offset_ms(truoc_thuong, 60).unwrap(),
            "2023-03-01T00:30:00.000+01:00"
        );
        let truoc_nam = parse_rfc3339_ms("2024-12-31T23:30:00.000Z").unwrap();
        assert_eq!(
            format_rfc3339_offset_ms(truoc_nam, 60).unwrap(),
            "2025-01-01T00:30:00.000+01:00"
        );
        // Biên offset ±23:59.
        assert_eq!(
            format_rfc3339_offset_ms(0, MAX_OFFSET_MINUTES).unwrap(),
            "1970-01-01T23:59:00.000+23:59"
        );
        assert_eq!(
            format_rfc3339_offset_ms(0, -MAX_OFFSET_MINUTES).unwrap(),
            "1969-12-31T00:01:00.000-23:59"
        );
        assert!(format_rfc3339_offset_ms(0, MAX_OFFSET_MINUTES + 1).is_err());
        assert!(format_rfc3339_offset_ms(0, -MAX_OFFSET_MINUTES - 1).is_err());
        // Giờ địa phương vượt dải năm ⇒ Err.
        assert!(format_rfc3339_offset_ms(MAX_UTC_MS, 60).is_err());
        assert!(format_rfc3339_offset_ms(MIN_UTC_MS, -1).is_err());
        // Round-trip parse(format_offset) == ms.
        for (ms, off) in [
            (0, 420),
            (0, -330),
            (truoc_nhuan, 60),
            (truoc_nam, 60),
            (MAX_UTC_MS, 0),
            (MIN_UTC_MS, 0),
        ] {
            let s = format_rfc3339_offset_ms(ms, off).unwrap();
            assert_eq!(parse_rfc3339_ms(&s), Ok(ms), "{s}");
        }
    }

    #[test]
    fn add_ms_va_dau_ngay() {
        assert_eq!(add_ms(0, 1_500), Ok(1_500));
        assert_eq!(add_ms(0, -1), Ok(-1));
        assert_eq!(add_ms(MIN_UTC_MS, 0), Ok(MIN_UTC_MS));
        assert_eq!(add_ms(MAX_UTC_MS, 0), Ok(MAX_UTC_MS));
        assert!(add_ms(MIN_UTC_MS, -1).is_err());
        assert!(add_ms(MAX_UTC_MS, 1).is_err());
        assert!(add_ms(0, i64::MAX).is_err());
        assert!(add_ms(MAX_UTC_MS, i64::MAX).is_err());
        assert!(add_ms(i64::MIN, i64::MIN).is_err());
        assert!(add_ms(MIN_UTC_MS - 1, 0).is_err());

        assert_eq!(start_of_day_ms(0), Ok(0));
        assert_eq!(start_of_day_ms(86_399_999), Ok(0));
        assert_eq!(start_of_day_ms(86_400_000), Ok(86_400_000));
        assert_eq!(start_of_day_ms(-1), Ok(-86_400_000));
        assert_eq!(
            start_of_day_ms(86_400_000 + 12 * 3_600_000 + 34_567),
            Ok(86_400_000)
        );
        assert_eq!(start_of_day_ms(MIN_UTC_MS), Ok(MIN_UTC_MS));
        assert_eq!(
            format_rfc3339_ms(start_of_day_ms(MAX_UTC_MS).unwrap()).unwrap(),
            "9999-12-31T00:00:00.000Z"
        );
        assert!(start_of_day_ms(MAX_UTC_MS + 1).is_err());
    }

    #[test]
    fn chuan_hoa_offset_datetime_cho_toml() {
        assert_eq!(
            normalize_offset_datetime("1979-05-27T07:32:00Z").unwrap(),
            "1979-05-27T07:32:00Z"
        );
        assert_eq!(
            normalize_offset_datetime("1979-05-27t07:32:00.123456789z").unwrap(),
            "1979-05-27T07:32:00.123456789Z"
        );
        assert_eq!(
            normalize_offset_datetime("1979-05-27T00:32:00-07:00").unwrap(),
            "1979-05-27T00:32:00-07:00"
        );
        for bad in [
            "1979-05-27",
            "07:32:00",
            "1979-05-27T07:32:00",
            "1979-02-30T07:32:00Z",
            "1979-05-27T07:32:00+0700",
        ] {
            assert!(normalize_offset_datetime(bad).is_err(), "{bad}");
        }
    }
}
