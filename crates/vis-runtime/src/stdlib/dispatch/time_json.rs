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

/// **ST-731a (VD-765)** — dải UTC dùng chung cho `weekday/add_days/parts`.
fn trong_dai_utc(ms: i64) -> bool {
    (MIN_UTC_MS..=MAX_UTC_MS).contains(&ms)
}

fn parts_utc(ms: i64) -> (i64, i64, i64, i64, i64, i64, i64, i64) {
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let (y, mo, d) = civil_from_days(days);
    let h = rem / 3_600_000;
    let mi = (rem / 60_000) % 60;
    let s = (rem / 1_000) % 60;
    let milli = rem % 1_000;
    let thu = (days + 3).rem_euclid(7);
    (y, mo, d, h, mi, s, milli, thu)
}

/// Lấy `code` `time.<fn>` từ tiền tố thông điệp; thông điệp không nêu tên ⇒ `time`.
fn err_res(msg: String) -> R<Value> {
    let ten = match msg.strip_prefix('`') {
        Some(rest) => rest.split('`').next().filter(|s| s.starts_with("time.")),
        None if msg.starts_with("time.") => msg.split([':', ' ']).next(),
        None => None,
    }
    .unwrap_or("time")
    .to_string();
    Ok(Value::err(Value::ban_ghi_error_kem(msg, "time", ten, None)))
}

fn format(ms: i64, fmt: &str) -> R<Value> {
    if !(MIN_UTC_MS..=MAX_UTC_MS).contains(&ms) {
        return err_res("time.format: ms ngoài dải 0000..=9999".to_string());
    }
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let (y, mo, d) = civil_from_days(days);
    let h = rem / 3_600_000;
    let mi = (rem % 3_600_000) / 60_000;
    let s = (rem % 60_000) / 1_000;
    let ms_p = rem % 1_000;
    let mut out = String::with_capacity(fmt.len() + 16);
    let mut it = fmt.chars();
    while let Some(c) = it.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let Some(k) = it.next() else {
            return err_res("time.format: `%` ở cuối định dạng".to_string());
        };
        match k {
            'Y' => out.push_str(&format!("{y:04}")),
            'm' => out.push_str(&format!("{mo:02}")),
            'd' => out.push_str(&format!("{d:02}")),
            'H' => out.push_str(&format!("{h:02}")),
            'M' => out.push_str(&format!("{mi:02}")),
            'S' => out.push_str(&format!("{s:02}")),
            'f' => out.push_str(&format!("{ms_p:03}")),
            '%' => out.push('%'),
            khac => {
                return err_res(format!(
                    "time.format: `%{khac}` không hỗ trợ (dùng %Y %m %d %H %M %S %f %%)"
                ))
            }
        }
    }
    Ok(Value::ok(Value::Str(out)))
}

/// **ST-734a (VD-768)** — nghịch đảo `time.format`: đọc mốc UTC theo đúng bộ
/// `%Y %m %d %H %M %S %f %%` (mỗi specifier đúng số chữ số như `format` in ra). Ký tự khác
/// trong `fmt` phải khớp **từng ký tự**; thiếu/thừa/ngoài biên ⇒ `Err` dữ liệu.
fn parse_with(s: &str, fmt: &str) -> R<Value> {
    let mut it = s.chars();
    let (mut y, mut mo, mut d) = (1970i64, 1i64, 1i64);
    let (mut h, mut mi, mut se, mut ms) = (0i64, 0i64, 0i64, 0i64);
    let mut fi = fmt.chars();
    while let Some(c) = fi.next() {
        if c != '%' {
            match it.next() {
                Some(x) if x == c => {}
                Some(x) => return err_res(format!("time.parse_with: cần `{c}`, được `{x}`")),
                None => {
                    return err_res("time.parse_with: chuỗi ngắn hơn định dạng".to_string());
                }
            }
            continue;
        }
        let Some(k) = fi.next() else {
            return err_res("time.parse_with: `%` ở cuối định dạng".to_string());
        };
        if k == '%' {
            match it.next() {
                Some('%') => continue,
                _ => return err_res("time.parse_with: cần `%`".to_string()),
            }
        }
        let so = match k {
            'Y' => 4,
            'm' | 'd' | 'H' | 'M' | 'S' => 2,
            'f' => 3,
            _ => {
                return err_res(format!(
                    "time.parse_with: `%{k}` không hỗ trợ (dùng %Y %m %d %H %M %S %f %%)"
                ))
            }
        };
        let mut v = 0i64;
        for _ in 0..so {
            match it.next().and_then(|c| c.to_digit(10)) {
                Some(x) => v = v * 10 + x as i64,
                None => return err_res(format!("time.parse_with: cần {so} chữ số cho `%{k}`")),
            }
        }
        match k {
            'Y' => y = v,
            'm' => mo = v,
            'd' => d = v,
            'H' => h = v,
            'M' => mi = v,
            'S' => se = v,
            _ => ms = v,
        }
    }
    if let Some(x) = it.next() {
        return err_res(format!("time.parse_with: còn ký tự thừa `{x}`"));
    }
    if !(0..=9999).contains(&y)
        || !(1..=12).contains(&mo)
        || !(1..=ngay_trong_thang(y, mo)).contains(&d)
        || !(0..=23).contains(&h)
        || !(0..=59).contains(&mi)
        || !(0..=59).contains(&se)
        || !(0..=999).contains(&ms)
    {
        return err_res("time.parse_with: thành phần ngoài biên".to_string());
    }
    let days = days_from_civil(y, mo, d);
    let total = (days as i128) * 86_400_000i128
        + (h as i128) * 3_600_000i128
        + (mi as i128) * 60_000i128
        + (se as i128) * 1_000i128
        + ms as i128;
    Ok(Value::ok(Value::Int(total as i64)))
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
                i64::from(bytes[start + j] - b'0')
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

/// **Sóng 127 (VD-524)** — parse `"1h30m"`/`"500ms"` thành mili-giây. Chỉ số nguyên
/// không âm, đơn vị `d/h/m/s/ms` (lowercase), cho phép khoảng trắng giữa số và đơn vị.
fn parse_duration(s: &str) -> Result<i64, String> {
    let mut it = s.chars().peekable();
    let mut total: i128 = 0;
    let mut co = false;
    loop {
        while it.peek().is_some_and(|c| c.is_whitespace()) {
            it.next();
        }
        let Some(&c) = it.peek() else { break };
        if !c.is_ascii_digit() {
            return Err(format!("cần chữ số tại `{c}` (chỉ số nguyên không âm)"));
        }
        let mut so = String::new();
        while let Some(&d) = it.peek() {
            if !d.is_ascii_digit() {
                break;
            }
            so.push(d);
            it.next();
        }
        let n: i128 = so.parse().map_err(|_| format!("số `{so}` quá lớn"))?;
        while it.peek().is_some_and(|c| c.is_whitespace()) {
            it.next();
        }
        let don_vi = match it.next() {
            Some('m') => {
                if it.peek() == Some(&'s') {
                    it.next();
                    "ms"
                } else {
                    "m"
                }
            }
            Some('s') => "s",
            Some('h') => "h",
            Some('d') => "d",
            Some(x) => return Err(format!("đơn vị `{x}` không hợp lệ (dùng d/h/m/s/ms)")),
            None => return Err("thiếu đơn vị sau số".to_string()),
        };
        let he_so: i128 = match don_vi {
            "ms" => 1,
            "s" => 1_000,
            "m" => 60_000,
            "h" => 3_600_000,
            "d" => 86_400_000,
            _ => unreachable!(),
        };
        let thanh_phan = n
            .checked_mul(he_so)
            .ok_or_else(|| "tổng thời lượng tràn".to_string())?;
        total = total
            .checked_add(thanh_phan)
            .ok_or_else(|| "tổng thời lượng tràn".to_string())?;
        co = true;
    }
    if !co {
        return Err("chuỗi rỗng".to_string());
    }
    if total > i64::MAX as i128 {
        return Err(format!("{total} ms vượt i64"));
    }
    Ok(total as i64)
}

/// Dạng gọn, tất định: `0ms`, `1s500ms`, `1h1m1s1ms`; bỏ đơn vị 0 ở giữa.
fn format_duration(ms: i64) -> Result<String, String> {
    if ms < 0 {
        return Err(format!("thời lượng âm ({ms})"));
    }
    let mut x = ms as i128;
    let mut out = String::new();
    for (ten, he_so) in [
        ("d", 86_400_000i128),
        ("h", 3_600_000),
        ("m", 60_000),
        ("s", 1_000),
        ("ms", 1),
    ] {
        if x >= he_so {
            let n = x / he_so;
            x %= he_so;
            out.push_str(&format!("{n}{ten}"));
        }
    }
    if out.is_empty() {
        out.push_str("0ms");
    }
    Ok(out)
}

/// Mốc đơn điệu dùng chung cho `time.monotonic_ms` và `time.monotonic_ns` (ST-878).
fn moc_don_dieu() -> &'static Instant {
    static GOC: OnceLock<Instant> = OnceLock::new();
    GOC.get_or_init(Instant::now)
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        // ----- std.time (đọc đồng hồ trong Rust; **không** qua Host) -----
        StdId::TimeParseDuration => {
            let s = chuoi(name, &args[0], 0, span)?;
            match parse_duration(s) {
                Ok(ms) => Ok(Value::ok(Value::Int(ms))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        StdId::TimeFormatDuration => {
            let ms = so(name, &args[0], 0, span)?;
            match format_duration(ms) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
            }
        }
        StdId::TimeNowMs => {
            let ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            Ok(Value::Int(ms))
        }
        StdId::TimeMonotonicMs => Ok(Value::Int(moc_don_dieu().elapsed().as_millis() as i64)),
        // **ST-878 (VD-904)**: `time.monotonic_ns()` — cùng mốc đơn điệu với `monotonic_ms`
        // (dùng chung `Instant` gốc), đơn vị nano-giây.
        StdId::TimeMonotonicNs => Ok(Value::Int(moc_don_dieu().elapsed().as_nanos() as i64)),
        StdId::TimeFormatUtc => {
            let ms = so(name, &args[0], 0, span)?;
            format_utc(ms)
        }
        // **ST-565 (VD-643)**: `time.format(ms, "%Y-%m-%d %H:%M")` — UTC tuỳ biến,
        // cùng dải `0000..=9999` như `format_utc`; `%` hỏng/không hỗ trợ ⇒ `Err` dữ liệu.
        StdId::TimeFormat => {
            let ms = so(name, &args[0], 0, span)?;
            let fmt = chuoi(name, &args[1], 1, span)?;
            format(ms, fmt)
        }
        StdId::TimeParseWith => {
            let s = chuoi(name, &args[0], 0, span)?;
            let fmt = chuoi(name, &args[1], 1, span)?;
            parse_with(s, fmt)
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
            // **ST-420a (VD-503)**: `decode_strict_boc` gộp kiểm `zero_dau` + parse + bọc `Json`
            // vào một cửa, chuỗi chỉ bị quét nhiều nhất hai lượt (vẫn giữ byte-exact thông điệp).
            match vis_core::json::decode_strict_boc(s) {
                // **VD-222 (điểm 4)**: trả `Result[Json, Error]` — bọc cây JSON vào enum `Json`.
                Ok(v) => Ok(Value::ok(v)),
                Err(e) => Ok(crate::stdlib::helper::chung::err_std(name, e)),
            }
        }
        // **VD-612 (ST-519a)** — NDJSON: mỗi dòng một JSON strict; bỏ dòng toàn whitespace;
        // lỗi nêu **dòng vật lý** (1-based), all-or-nothing; BOM bị từ chối như `json.decode`.
        StdId::JsonDecodeLines => {
            let s = chuoi(name, &args[0], 0, span)?;
            let mut xs: Vec<Value> = Vec::new();
            for (i, dong) in s.lines().enumerate() {
                let dong = dong.trim();
                if dong.is_empty() {
                    continue;
                }
                match vis_core::json::decode_strict_boc(dong) {
                    Ok(v) => xs.push(v),
                    Err(e) => {
                        return Ok(crate::stdlib::helper::chung::err_std(
                            name,
                            format!("`{name}`: dòng {}: {e}", i + 1),
                        ));
                    }
                }
            }
            Ok(Value::ok(Value::list(xs)))
        }
        // **ST-528 (VD-622)**: chiều ghi NDJSON — mỗi phần tử compact, nối `\n`,
        // không newline cuối; lỗi một phần tử ⇒ `Err` toàn bộ nêu chỉ số.
        StdId::JsonEncodeLines => {
            let Value::List(xs) = &args[0] else {
                return Err(loi(format!("`{name}`: đối số 1 phải là list[Json]"), span));
            };
            let mut out = String::new();
            for (i, v) in xs.iter().enumerate() {
                match vis_core::json::json_strict(v, false) {
                    Ok(s) => {
                        if i > 0 {
                            out.push('\n');
                        }
                        out.push_str(&s);
                    }
                    Err(msg) => {
                        return Ok(crate::stdlib::helper::chung::err_std(
                            name,
                            format!("`{name}`: phần tử chỉ số {i}: {msg}"),
                        ));
                    }
                }
            }
            Ok(Value::ok(Value::Str(out)))
        }
        StdId::JsonEncode | StdId::JsonEncodePretty => {
            // **ST-238 / VD-242 (nợ #169, Q4b, §3.5)**: NaN/vô cực (kể cả `Percent`) ⇒ **lỗi**,
            // không xuất token `inf`/`NaN` và không tự đổi `null`.
            // **ST-420a (VD-503)**: một lượt ghi vừa phát hiện NaN/Inf vừa mã hoá — bỏ lượt
            // quét đệ quy `co_so_phi_huu_han` trước đó (thông điệp lỗi giữ nguyên văn).
            // **Sóng 185 (VD-582)**: lỗi thành `Result.Err` của `Result[str, Error]`
            // (trước đây trap `VS0501`); đường sugar `to json` vẫn trap qua `$json:encode`.
            match vis_core::json::json_strict(&args[0], name.ends_with("_pretty")) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(msg) => Ok(crate::stdlib::helper::chung::err_std(name, msg)),
            }
        }
        StdId::TimeWeekday => {
            let ms = so(name, &args[0], 0, span)?;
            let days = ms.div_euclid(86_400_000);
            Ok(Value::Int((days + 3).rem_euclid(7)))
        }
        StdId::TimeAddDays => {
            let ms = so(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            let them = match n.checked_mul(86_400_000) {
                Some(v) => v,
                None => return err_res(format!("`{name}`: tràn khi nhân {n} × 86_400_000")),
            };
            let kq = match ms.checked_add(them) {
                Some(v) => v,
                None => return err_res(format!("`{name}`: tràn khi cộng {ms} + {them}")),
            };
            if !trong_dai_utc(kq) {
                return err_res(format!("`{name}`: kết quả ngoài dải 0000..=9999"));
            }
            Ok(Value::ok(Value::Int(kq)))
        }
        StdId::TimeParts => {
            let ms = so(name, &args[0], 0, span)?;
            if !trong_dai_utc(ms) {
                return err_res(format!("`{name}`: ms ngoài dải 0000..=9999"));
            }
            let (y, mo, d, h, mi, s, milli, thu) = parts_utc(ms);
            Ok(Value::ok(Value::map(vec![
                (Value::Str("year".into()), Value::Int(y)),
                (Value::Str("month".into()), Value::Int(mo)),
                (Value::Str("day".into()), Value::Int(d)),
                (Value::Str("hour".into()), Value::Int(h)),
                (Value::Str("minute".into()), Value::Int(mi)),
                (Value::Str("second".into()), Value::Int(s)),
                (Value::Str("millisecond".into()), Value::Int(milli)),
                (Value::Str("weekday".into()), Value::Int(thu)),
            ])))
        }
        // ----- ST-1375 (0.13-4): RFC 3339 + số học mili-giây -----
        StdId::TimeParseRfc3339 => {
            let s = chuoi(name, &args[0], 0, span)?;
            match vis_core::rfc3339::parse_rfc3339_ms(s) {
                Ok(ms) => Ok(Value::ok(Value::Int(ms))),
                Err(e) => err_res(format!("`{name}`: {e}")),
            }
        }
        StdId::TimeFormatRfc3339 => {
            let ms = so(name, &args[0], 0, span)?;
            match vis_core::rfc3339::format_rfc3339_ms(ms) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(e) => err_res(format!("`{name}`: {e}")),
            }
        }
        StdId::TimeFormatRfc3339Offset => {
            let ms = so(name, &args[0], 0, span)?;
            let offset = so(name, &args[1], 1, span)?;
            match vis_core::rfc3339::format_rfc3339_offset_ms(ms, offset) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(e) => err_res(format!("`{name}`: {e}")),
            }
        }
        StdId::TimeAddMs => {
            let ms = so(name, &args[0], 0, span)?;
            let delta = so(name, &args[1], 1, span)?;
            match vis_core::rfc3339::add_ms(ms, delta) {
                Ok(v) => Ok(Value::ok(Value::Int(v))),
                Err(e) => err_res(format!("`{name}`: {e}")),
            }
        }
        StdId::TimeStartOfDay => {
            let ms = so(name, &args[0], 0, span)?;
            match vis_core::rfc3339::start_of_day_ms(ms) {
                Ok(v) => Ok(Value::ok(Value::Int(v))),
                Err(e) => err_res(format!("`{name}`: {e}")),
            }
        }
        StdId::TimeNowRfc3339 => {
            let ms = match SystemTime::now().duration_since(UNIX_EPOCH) {
                Ok(d) => match i64::try_from(d.as_millis()) {
                    Ok(v) => v,
                    Err(_) => return err_res(format!("`{name}`: đồng hồ vượt i64 ms")),
                },
                Err(_) => return err_res(format!("`{name}`: đồng hồ hệ thống trước epoch")),
            };
            match vis_core::rfc3339::format_rfc3339_ms(ms) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(e) => err_res(format!("`{name}`: {e}")),
            }
        }
        // ----- ST-1385 (0.13-4a/ADR-037): IANA tzdb TZif + DST -----
        // `format_rfc3339_zone` tái dùng `format_rfc3339_offset_ms` ⇒ UTC in `+00:00`.
        StdId::TimeZoneOffset => {
            let ms = so(name, &args[0], 0, span)?;
            let tz = chuoi(name, &args[1], 1, span)?;
            match vis_core::tzif::zone_offset_minutes(ms, tz) {
                Ok(off) => Ok(Value::ok(Value::Int(off))),
                Err(e) => err_res(format!("`{name}`: {e}")),
            }
        }
        StdId::TimeFormatRfc3339Zone => {
            let ms = so(name, &args[0], 0, span)?;
            let tz = chuoi(name, &args[1], 1, span)?;
            match vis_core::tzif::zone_offset_minutes(ms, tz) {
                Ok(off) => match vis_core::rfc3339::format_rfc3339_offset_ms(ms, off) {
                    Ok(s) => Ok(Value::ok(Value::Str(s))),
                    Err(e) => err_res(format!("`{name}`: {e}")),
                },
                Err(e) => err_res(format!("`{name}`: {e}")),
            }
        }
        _ => unreachable!("dispatch::time_json::goi chỉ nhận StdId::Time*/Json*"),
    }
}

#[cfg(test)]
mod tests_duration {
    // ST-1385: ca tzdb thật tách sang `time_json/tests_st1385.rs` để giữ R1 ≤ 1000 dòng.

    use super::*;

    #[test]
    fn parse_va_format_duration() {
        for (s, ms) in [("0ms", 0), ("500ms", 500), ("1s", 1_000)] {
            assert_eq!(parse_duration(s), Ok(ms), "{s}");
        }
        assert!(
            parse_duration("1.5s").is_err(),
            "số thập phân phải bị từ chối"
        );
        for (s, ms) in [
            ("1m30s", 90_000),
            ("1 h 30 m", 5_400_000),
            ("1d", 86_400_000),
            ("1h1m1s1ms", 3_661_001),
        ] {
            assert_eq!(parse_duration(s), Ok(ms), "{s}");
        }
        assert!(parse_duration("").is_err());
        assert!(parse_duration("-1s").is_err());
        assert!(parse_duration("1x").is_err());
        assert!(parse_duration("1").is_err());
        assert!(
            parse_duration("170141183460469231731687303715884105727d").is_err(),
            "nhân tràn i128 phải là Err dữ liệu, không panic/wrap"
        );
        assert_eq!(format_duration(0).unwrap(), "0ms");
        assert_eq!(format_duration(1_500).unwrap(), "1s500ms");
        assert_eq!(format_duration(90_000).unwrap(), "1m30s");
        assert_eq!(format_duration(3_661_001).unwrap(), "1h1m1s1ms");
        assert!(format_duration(-1).is_err());
    }

    fn lay_ok(v: Value) -> Value {
        match v {
            Value::Enum(e) if e.variant == "Ok" => {
                e.args.as_slice().first().expect("Ok có giá trị").clone()
            }
            other => panic!("phải trả Ok: {}", other.show()),
        }
    }

    fn lay_err(v: Value) -> String {
        match v {
            Value::Enum(e) if e.variant == "Err" => e.args[0].show(),
            other => panic!("phải trả Err: {}", other.show()),
        }
    }

    #[test]
    fn st1375_dispatch_rfc3339_va_so_hoc() {
        let sp = Span::new(0, 0);
        let ms = lay_ok(
            goi(
                StdId::TimeParseRfc3339,
                &[Value::Str("2026-12-01T07:00:00+07:00".into())],
                sp,
            )
            .unwrap(),
        );
        let Value::Int(ms_i) = ms else {
            panic!("parse_rfc3339 phải trả int");
        };
        assert_eq!(ms_i, 1_796_083_200_000);
        let s = lay_ok(goi(StdId::TimeFormatRfc3339, &[Value::Int(ms_i)], sp).unwrap());
        assert!(
            matches!(s, Value::Str(ref x) if x == "2026-12-01T00:00:00.000Z"),
            "{}",
            s.show()
        );
        let off = lay_ok(
            goi(
                StdId::TimeFormatRfc3339Offset,
                &[Value::Int(ms_i), Value::Int(-330)],
                sp,
            )
            .unwrap(),
        );
        assert!(
            matches!(off, Value::Str(ref x) if x == "2026-11-30T18:30:00.000-05:30"),
            "{}",
            off.show()
        );
        assert!(lay_err(
            goi(
                StdId::TimeParseRfc3339,
                &[Value::Str("2026-12-01T00:00:00".into())],
                sp,
            )
            .unwrap()
        )
        .contains("time.parse_rfc3339"));
        assert!(lay_err(
            goi(
                StdId::TimeFormatRfc3339Offset,
                &[Value::Int(ms_i), Value::Int(1440)],
                sp,
            )
            .unwrap()
        )
        .contains("offset"));
        let cong = lay_ok(
            goi(
                StdId::TimeAddMs,
                &[Value::Int(ms_i), Value::Int(3_600_000)],
                sp,
            )
            .unwrap(),
        );
        assert!(
            matches!(cong, Value::Int(1_796_086_800_000)),
            "{}",
            cong.show()
        );
        assert!(lay_err(
            goi(
                StdId::TimeAddMs,
                &[Value::Int(253_402_300_799_999), Value::Int(1)],
                sp,
            )
            .unwrap()
        )
        .contains("time.add_ms"));
        let dau = lay_ok(goi(StdId::TimeStartOfDay, &[Value::Int(3_600_000)], sp).unwrap());
        assert!(matches!(dau, Value::Int(0)), "{}", dau.show());
        let now = lay_ok(goi(StdId::TimeNowRfc3339, &[], sp).unwrap());
        let Value::Str(now_s) = now else {
            panic!("now_rfc3339 phải trả str");
        };
        assert!(now_s.ends_with('Z'), "{now_s}");
        let parsed = lay_ok(goi(StdId::TimeParseRfc3339, &[Value::Str(now_s)], sp).unwrap());
        assert!(matches!(parsed, Value::Int(_)));
    }

    fn st1385_ms(s: &str) -> i64 {
        vis_core::rfc3339::parse_rfc3339_ms(s).expect("mốc hợp lệ")
    }

    #[test]
    fn st1385_zone_offset_va_format_zone_utc_va_loi() {
        let sp = Span::new(0, 0);
        for ms in [0, i64::MAX, i64::MIN] {
            let v = lay_ok(
                goi(
                    StdId::TimeZoneOffset,
                    &[Value::Int(ms), Value::Str("UTC".into())],
                    sp,
                )
                .unwrap(),
            );
            assert!(matches!(v, Value::Int(0)), "{}", v.show());
        }
        let ms = st1385_ms("2026-01-15T12:00:00Z");
        let off = lay_ok(
            goi(
                StdId::TimeZoneOffset,
                &[Value::Int(ms), Value::Str("utc".into())],
                sp,
            )
            .unwrap(),
        );
        assert!(matches!(off, Value::Int(0)), "{}", off.show());
        let s = lay_ok(
            goi(
                StdId::TimeFormatRfc3339Zone,
                &[Value::Int(ms), Value::Str("UTC".into())],
                sp,
            )
            .unwrap(),
        );
        assert!(
            matches!(s, Value::Str(ref x) if x == "2026-01-15T12:00:00.000+00:00"),
            "{}",
            s.show()
        );
        for bad in ["", "../etc/passwd", "/etc/passwd", "Asia/Tokyo\0"] {
            assert!(lay_err(
                goi(
                    StdId::TimeZoneOffset,
                    &[Value::Int(ms), Value::Str(bad.into())],
                    sp,
                )
                .unwrap()
            )
            .contains("time.zone_offset"));
            assert!(lay_err(
                goi(
                    StdId::TimeFormatRfc3339Zone,
                    &[Value::Int(ms), Value::Str(bad.into())],
                    sp,
                )
                .unwrap()
            )
            .contains("time.format_rfc3339_zone"));
        }
        let e = lay_err(
            goi(
                StdId::TimeZoneOffset,
                &[Value::Int(ms), Value::Str("Khong/CoZoneNay".into())],
                sp,
            )
            .unwrap(),
        );
        assert!(e.contains("không đọc được tz"), "{e}");
        let e = lay_err(
            goi(
                StdId::TimeFormatRfc3339Zone,
                &[
                    Value::Int(253_402_300_799_999),
                    Value::Str("Asia/Tokyo".into()),
                ],
                sp,
            )
            .unwrap(),
        );
        assert!(!e.is_empty());
    }

    #[test]
    fn encode_lines_noi_bang_newline_va_all_or_nothing() {
        let ok = Value::list(vec![Value::Int(1), Value::Bool(true)]);
        match goi(StdId::JsonEncodeLines, &[ok], Span::new(0, 0)).unwrap() {
            Value::Enum(e) => {
                assert_eq!(e.variant, "Ok");
                assert_eq!(e.args[0].show(), "1\ntrue");
            }
            other => panic!("phải trả Ok: {}", other.show()),
        }
        let bad = Value::list(vec![Value::Int(1), Value::Float(f64::NAN)]);
        match goi(StdId::JsonEncodeLines, &[bad], Span::new(0, 0)).unwrap() {
            Value::Enum(e) => {
                assert_eq!(e.variant, "Err");
                assert!(
                    e.args[0].show().contains("chỉ số 1"),
                    "{}",
                    e.args[0].show()
                );
            }
            other => panic!("phải trả Err: {}", other.show()),
        }
    }
}

#[cfg(test)]
mod tests_st1385;
