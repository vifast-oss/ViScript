// SPDX-License-Identifier: MIT OR Apache-2.0
use super::super::*;

const MIN_UTC_MS: i64 = -62_167_219_200_000; // 0000-01-01T00:00:00.000Z
const MAX_UTC_MS: i64 = 253_402_300_799_999; // 9999-12-31T23:59:59.999Z

fn la_nam_nhuan(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

fn ngay_trong_thang(y: i64, m: i64) -> i64 {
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

// Howard Hinnant civil_from_days / days_from_civil (i128 nội bộ)
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z as i128;
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = mp + if mp < 10 { 3 } else { -9 }; // [1, 12]
    let y = y + if m <= 2 { 1 } else { 0 };
    (y as i64, m as i64, d as i64)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y as i128 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i128;
    let d = d as i128;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146097 + doe - 719468) as i64
}

fn err_res(msg: String) -> R<Value> {
    Ok(Value::err(Value::ban_ghi_error(msg, None)))
}

fn format_utc(ms: i64) -> R<Value> {
    if !(MIN_UTC_MS..=MAX_UTC_MS).contains(&ms) {
        return err_res("time.format_utc: ms ngoài dải 0000..=9999".to_string());
    }
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let (y, mo, d) = civil_from_days(days);
    let h = rem / 3_600_000;
    let mi = (rem % 3_600_000) / 60_000;
    let s = (rem % 60_000) / 1_000;
    let ms_p = rem % 1_000;
    Ok(Value::ok(Value::Str(format!(
        "{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{ms_p:03}Z"
    ))))
}

fn from_utc(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64, ms: i64) -> R<Value> {
    if !(0..=9999).contains(&y)
        || !(1..=12).contains(&mo)
        || !(1..=ngay_trong_thang(y, mo)).contains(&d)
        || !(0..=23).contains(&h)
        || !(0..=59).contains(&mi)
        || !(0..=59).contains(&s)
        || !(0..=999).contains(&ms)
    {
        return err_res("time.from_utc: thành phần ngoài biên".to_string());
    }
    let days = days_from_civil(y, mo, d);
    let total = (days as i128) * 86_400_000i128
        + (h as i128) * 3_600_000i128
        + (mi as i128) * 60_000i128
        + (s as i128) * 1_000i128
        + (ms as i128);
    if total < (MIN_UTC_MS as i128) || total > (MAX_UTC_MS as i128) {
        return err_res("time.from_utc: ms ngoài dải 0000..=9999".to_string());
    }
    Ok(Value::ok(Value::Int(total as i64)))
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

fn parse_utc(s: &str) -> R<Value> {
    let bytes = s.as_bytes();
    // YYYY-MM-DDTHH:MM:SS = 19 chars min
    if bytes.len() < 19 {
        return err_res("time.parse_utc: chuỗi không hợp lệ".to_string());
    }
    let Some(y) = parse_4(bytes, 0) else {
        return err_res("time.parse_utc: năm không hợp lệ".to_string());
    };
    if bytes.get(4) != Some(&b'-') {
        return err_res("time.parse_utc: thiếu '-'".to_string());
    }
    let Some(mo) = parse_2(bytes, 5) else {
        return err_res("time.parse_utc: tháng không hợp lệ".to_string());
    };
    if bytes.get(7) != Some(&b'-') {
        return err_res("time.parse_utc: thiếu '-'".to_string());
    }
    let Some(d) = parse_2(bytes, 8) else {
        return err_res("time.parse_utc: ngày không hợp lệ".to_string());
    };
    let sep = bytes.get(10).copied();
    if sep != Some(b'T') && sep != Some(b't') {
        return err_res("time.parse_utc: thiếu 'T'".to_string());
    }
    let Some(h) = parse_2(bytes, 11) else {
        return err_res("time.parse_utc: giờ không hợp lệ".to_string());
    };
    if bytes.get(13) != Some(&b':') {
        return err_res("time.parse_utc: thiếu ':'".to_string());
    }
    let Some(mi) = parse_2(bytes, 14) else {
        return err_res("time.parse_utc: phút không hợp lệ".to_string());
    };
    if bytes.get(16) != Some(&b':') {
        return err_res("time.parse_utc: thiếu ':'".to_string());
    }
    let Some(se) = parse_2(bytes, 17) else {
        return err_res("time.parse_utc: giây không hợp lệ".to_string());
    };

    if !(0..=9999).contains(&y)
        || !(1..=12).contains(&mo)
        || !(1..=ngay_trong_thang(y, mo)).contains(&d)
        || !(0..=23).contains(&h)
        || !(0..=59).contains(&mi)
        || !(0..=59).contains(&se)
    {
        return err_res("time.parse_utc: thành phần ngoài biên".to_string());
    }

    let mut i = 19usize;
    let mut ms_part: i64 = 0;
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let n = i - start;
        if n == 0 || n > 9 {
            return err_res("time.parse_utc: phần thập phân không hợp lệ".to_string());
        }
        let mut val = 0i64;
        for j in 0..3 {
            let digit = if j < n {
                chu_so(bytes[start + j]).unwrap()
            } else {
                0
            };
            val = val * 10 + digit;
        }
        ms_part = val;
    }

    if i >= bytes.len() {
        return err_res("time.parse_utc: thiếu múi giờ".to_string());
    }
    let mut offset_min: i64 = 0;
    match bytes[i] {
        b'Z' | b'z' => {
            i += 1;
        }
        b'+' | b'-' => {
            let sign = if bytes[i] == b'+' { 1i64 } else { -1i64 };
            i += 1;
            let Some(oh) = parse_2(bytes, i) else {
                return err_res("time.parse_utc: offset giờ không hợp lệ".to_string());
            };
            i += 2;
            if bytes.get(i) != Some(&b':') {
                return err_res("time.parse_utc: offset thiếu ':'".to_string());
            }
            i += 1;
            let Some(om) = parse_2(bytes, i) else {
                return err_res("time.parse_utc: offset phút không hợp lệ".to_string());
            };
            i += 2;
            if !(0..=23).contains(&oh) || !(0..=59).contains(&om) {
                return err_res("time.parse_utc: offset ngoài biên".to_string());
            }
            offset_min = sign * (oh * 60 + om);
        }
        _ => return err_res("time.parse_utc: múi giờ không hợp lệ".to_string()),
    }
    if i != bytes.len() {
        return err_res("time.parse_utc: ký tự thừa".to_string());
    }

    let days = days_from_civil(y, mo, d);
    let mut total = (days as i128) * 86_400_000i128
        + (h as i128) * 3_600_000i128
        + (mi as i128) * 60_000i128
        + (se as i128) * 1_000i128
        + (ms_part as i128);
    total -= (offset_min as i128) * 60_000i128;
    if total < (MIN_UTC_MS as i128) || total > (MAX_UTC_MS as i128) {
        return err_res("time.parse_utc: ms ngoài dải 0000..=9999".to_string());
    }
    Ok(Value::ok(Value::Int(total as i64)))
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        // ----- std.time (đọc đồng hồ trong Rust; **không** qua Host) -----
        StdId::TimeNowMs => {
            let ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            Ok(Value::Int(ms))
        }
        StdId::TimeMonotonicMs => {
            static GOC: OnceLock<Instant> = OnceLock::new();
            let goc = GOC.get_or_init(Instant::now);
            Ok(Value::Int(goc.elapsed().as_millis() as i64))
        }
        StdId::TimeFormatUtc => {
            let ms = so(name, &args[0], 0, span)?;
            format_utc(ms)
        }
        StdId::TimeParseUtc => {
            let s = chuoi(name, &args[0], 0, span)?;
            parse_utc(s)
        }
        StdId::TimeFromUtc => {
            let y = so(name, &args[0], 0, span)?;
            let mo = so(name, &args[1], 1, span)?;
            let d = so(name, &args[2], 2, span)?;
            let h = so(name, &args[3], 3, span)?;
            let mi = so(name, &args[4], 4, span)?;
            let se = so(name, &args[5], 5, span)?;
            let ms = so(name, &args[6], 6, span)?;
            from_utc(y, mo, d, h, mi, se, ms)
        }
        // ----- std.json (encode + decode — ST-33) -----
        StdId::JsonDecode => {
            let s = chuoi(name, &args[0], 0, span)?;
            // **ST-240 / VD-242 §3.5 (nợ #175)**: `01` phải bị từ chối. Lỗi là **dữ liệu**
            // (`Result.Err` của chương trình), không phải trap — cùng mẫu với lỗi cú pháp JSON
            // của `vis_core::json::decode`.
            if let Some(off) = vis_core::json::zero_dau(s) {
                let e = format!("JSON không hợp lệ ở byte {off}: số có số 0 đầu");
                return Ok(Value::err(Value::ban_ghi_error(e, None)));
            }
            match vis_core::json::decode(s) {
                // **VD-222 (điểm 4)**: trả `Result[Json, Error]` — bọc cây JSON vào enum `Json`.
                Ok(v) => Ok(Value::ok(vis_core::json::boc(v))),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(e, None))),
            }
        }
        StdId::JsonEncode | StdId::JsonEncodePretty => {
            // **ST-238 / VD-242 (nợ #169, Q4b, §3.5)**: NaN/vô cực (kể cả `Percent`) ⇒ **lỗi**,
            // không xuất token `inf`/`NaN` và không tự đổi `null`. Kiểm đệ thuỳ trước khi mã hoá.
            if vis_core::json::co_so_phi_huu_han(&args[0]) {
                return Err(loi(
                    "json.encode: giá trị số không hữu hạn (NaN/inf) không được mã hoá",
                    span,
                ));
            }
            let mut s = String::new();
            json(&args[0], name.ends_with("_pretty"), &mut s);
            Ok(Value::Str(s))
        }
        _ => unreachable!("dispatch::time_json::goi chỉ nhận StdId::Time*/Json*"),
    }
}
