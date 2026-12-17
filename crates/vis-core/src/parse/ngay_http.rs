// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1237 (VD-929 0.9-A A2)** — parse HTTP-date (IMF-fixdate) dùng chung `cookie`/`vis-http`:
//! `Wed, 21 Oct 2015 07:28:00 GMT`. Chặt năm 4 chữ số, chữ số thuần (không `+`), kiểm
//! ngày-trong-tháng kể cả năm nhuận, giây ≤ 60, không cuộn ngày.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::so;

/// Parse HTTP-date IMF-fixdate (`Wed, 21 Oct 2015 07:28:00 GMT`) thành `SystemTime` UTC.
/// `None` nếu sai cú pháp/miền; chỉ nhận tên tháng tiếng Anh 3 ký tự (không phân biệt hoa/thường).
pub fn doc_http_date(s: &str) -> Option<SystemTime> {
    let mut p = s.split_whitespace();
    let thu = p.next()?;
    // **ST-1266**: IMF-fixdate bắt buộc thứ 3 chữ cái + dấu phẩy; không nhận thiếu dấu phẩy.
    if thu.len() != 4
        || !thu.ends_with(',')
        || !matches!(
            thu[..3].to_ascii_lowercase().as_str(),
            "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun"
        )
    {
        return None;
    }
    let ngay_s = p.next()?;
    if ngay_s.len() != 2 {
        return None;
    }
    let ngay = so::parse_u8(ngay_s)? as u32;
    let thang = thang_so(p.next()?)?;
    let nam_s = p.next()?;
    if nam_s.len() != 4 {
        return None;
    }
    let nam = so::parse_u16(nam_s)? as i32;
    // **ST-1090**: IMF-fixdate chỉ có năm 4 chữ số; chặn năm ngoài 0..=9999 để
    // `ngay_den_giay` (y - 1 / y - 399) không tràn i32 và không tạo SystemTime vô hạn.
    if !(0..=9999).contains(&nam) {
        return None;
    }
    let gio = p.next()?;
    let mut t = gio.split(':');
    let hs = t.next()?;
    let ms = t.next()?;
    let ss = t.next()?;
    if hs.len() != 2 || ms.len() != 2 || ss.len() != 2 || t.next().is_some() {
        return None;
    }
    let h = so::parse_u8(hs)? as u32;
    let m = so::parse_u8(ms)? as u32;
    let giay = so::parse_u8(ss)? as u32;
    // **ST-1266**: bắt buộc đúng múi giờ GMT (không phân biệt hoa/thường) và hết chuỗi.
    let mui = p.next()?;
    if !mui.eq_ignore_ascii_case("GMT") || p.next().is_some() {
        return None;
    }
    // **ST-1143**: kiểm ngày-trong-tháng (kể cả năm nhuận) thay vì cuộn ngày qua tháng.
    let so_ngay = match thang {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if nam % 4 == 0 && (nam % 100 != 0 || nam % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    if ngay == 0 || ngay > so_ngay || h > 23 || m > 59 || giay > 60 {
        return None;
    }
    let giay_unix = ngay_den_giay(nam, thang, ngay)? * 86_400
        + i64::from(h) * 3600
        + i64::from(m) * 60
        + i64::from(giay);
    if giay_unix < 0 {
        return None;
    }
    UNIX_EPOCH.checked_add(Duration::from_secs(giay_unix as u64))
}

fn thang_so(s: &str) -> Option<u32> {
    Some(match s.to_ascii_lowercase().as_str() {
        "jan" => 1,
        "feb" => 2,
        "mar" => 3,
        "apr" => 4,
        "may" => 5,
        "jun" => 6,
        "jul" => 7,
        "aug" => 8,
        "sep" => 9,
        "oct" => 10,
        "nov" => 11,
        "dec" => 12,
        _ => return None,
    })
}

/// Số ngày từ 1970-01-01 tới `y-m-d` (thuật toán days_from_civil, không phụ thuộc crate).
fn ngay_den_giay(y: i32, m: u32, d: u32) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let d = d as i32;
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((m + 9) % 12) as i32;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(i64::from(era) * 146_097 + i64::from(doe) - 719_468)
}

#[cfg(test)]
mod tests {
    use super::doc_http_date;

    #[test]
    fn doc_http_date_co_ban_va_bien() {
        let t = doc_http_date("Thu, 01 Jan 2100 00:00:00 GMT").unwrap();
        assert_eq!(
            t.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
            4_102_444_800
        );
        assert!(doc_http_date("Thu, 01 Jan 1970 00:00:00 GMT").is_some());
        assert!(doc_http_date("khong-phai-ngay").is_none());
        assert!(doc_http_date("Wed, 01 Jan -2147483648 00:00:00 GMT").is_none());
        assert!(doc_http_date("Wed, 01 Jan 10000 00:00:00 GMT").is_none());
        assert!(doc_http_date("Fri, 31 Dec 9999 23:59:59 GMT").is_some());
        assert!(doc_http_date("Thu, +01 Jan 2100 00:00:00 GMT").is_none());
        assert!(doc_http_date("Thu, 01 Jan +2100 00:00:00 GMT").is_none());
        assert!(doc_http_date("Thu, 01 Jan 2100 +1:00:00 GMT").is_none());
        for bad in [
            "Thu, 01 Jan 1970 00:00:00",
            "Thu, 01 Jan 1970 00:00:00 UTC",
            "Thu, 01 Jan 1970 00:00:00 GMT junk",
            "Thu, 01 Jan 1970 00:00:00 GMTX",
            "Thu 01 Jan 1970 00:00:00 GMT",
            "Xyz, 01 Jan 2026 00:00:00 GMT",
            "Thu, 01 Jan 2026 00:00:00:99 GMT",
            "Thu, 1 Jan 2026 0:0:0 GMT",
            "Thu, 01 Jan 02026 00:00:00 GMT",
        ] {
            assert!(doc_http_date(bad).is_none(), "phải từ chối: {bad:?}");
        }
    }

    #[test]
    fn doc_http_date_kiem_ngay_trong_thang_nam_nhuan() {
        for bad in [
            "Sat, 31 Feb 2026 00:00:00 GMT",
            "Sun, 29 Feb 2026 00:00:00 GMT",
            "Mon, 29 Feb 2100 00:00:00 GMT",
            "Tue, 31 Apr 2026 00:00:00 GMT",
            "Wed, 00 Jan 2026 00:00:00 GMT",
            "Wed, 01 Jan 2026 24:00:00 GMT",
            "Wed, 01 Jan 2026 00:60:00 GMT",
            "Wed, 01 Jan 2026 00:00:61 GMT",
        ] {
            assert!(doc_http_date(bad).is_none(), "{bad}");
        }
        for ok in [
            "Thu, 29 Feb 2024 00:00:00 GMT",
            "Tue, 29 Feb 2000 00:00:00 GMT",
            "Sat, 31 Jan 2026 00:00:00 GMT",
            "wed, 21 oct 2015 07:28:00 gmt",
        ] {
            assert!(doc_http_date(ok).is_some(), "{ok}");
        }
    }
}
