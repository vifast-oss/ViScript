// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1385 (0.13-4a/ADR-037)** — đọc tzdb TZif (RFC 8536) thuần Rust cho `std/time`.
//!
//! - Hỗ trợ TZif v1 (khối 32-bit), v2/v3/v4 (khối 64-bit, ưu tiên khối 64-bit), ttinfo
//!   (`utoff i32`, `isdst`, `abbrind`), chuỗi viết tắt và footer POSIX TZ cơ bản.
//! - Trước transition đầu ⇒ kiểu 0 (quy ước TZif: local time type 0). Sau transition cuối
//!   (hoặc tệp không có transition) ⇒ dùng footer POSIX TZ nếu parse được; footer không hỗ trợ
//!   (DST không kèm luật, cú pháp lạ…) ⇒ fallback offset của kiểu transition cuối (hoặc kiểu 0).
//! - Provider: `/usr/share/zoneinfo` (Unix), có thể override bằng `VIS_TZDIR` rồi `TZDIR`
//!   (bắt buộc đường dẫn tuyệt đối). Chỉ cho phép tên múi giờ tương đối gồm các thành phần
//!   `[A-Za-z0-9_+-]` ngăn bởi `/`; canonicalize và từ chối mọi đường dẫn/symlink thoát khỏi gốc
//!   tzdb; chỉ đọc tệp thường ≤ 1 MiB. Cache theo luồng (tối đa 32 mục), chỉ đọc gốc tzdb.
//! - Offset TZif là giây; API trả **phút**, nên phần giây lẻ (chủ yếu LMT trước thế kỷ 20) bị
//!   cắt theo phép chia nguyên về 0 (chia hết với mọi múi giờ hiện đại).
//! - `format_rfc3339_zone` tái dùng `format_rfc3339_offset_ms` nên UTC in `+00:00` (không in `Z`).
//! - Không có tzdb (WASI/Windows/thiếu thư mục): trả `Err` dữ liệu rõ; `UTC`/`utc` luôn là 0.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Trần kích thước một tệp TZif được đọc từ host.
pub const MAX_TZIF_BYTES: usize = 1024 * 1024;
const DEFAULT_TZDIR: &str = "/usr/share/zoneinfo";
const CACHE_LIMIT: usize = 32;
const MAX_TZ_NAME_BYTES: usize = 255;
const MAX_TZ_COMPONENTS: usize = 16;
/// Biên offset hợp lệ theo RFC 3339 (`±23:59`), tính bằng giây.
const MAX_UTC_OFFSET_SECS: i32 = 23 * 3600 + 59 * 60;

#[derive(Debug, Clone)]
struct Tzif {
    /// Các mốc chuyển (giây UTC) tăng dần.
    transitions: Vec<i64>,
    /// Chỉ số kiểu cho từng transition.
    trans_types: Vec<usize>,
    /// `utoff` (giây, dương = đông UTC) của từng kiểu.
    offsets: Vec<i32>,
    /// Footer POSIX TZ nếu parse được (v2+).
    footer: Option<PosixTz>,
}

impl Tzif {
    fn offset_seconds_at(&self, ts: i64) -> i64 {
        if let Some(posix) = &self.footer {
            let after_last = match self.transitions.last() {
                None => true,
                Some(&t) => ts > t,
            };
            if after_last {
                if let Some(off) = posix.offset_at(ts) {
                    return off;
                }
            }
        }
        let n = self.transitions.partition_point(|&t| t <= ts);
        if n == 0 {
            i64::from(self.offsets[0])
        } else {
            i64::from(self.offsets[self.trans_types[n - 1]])
        }
    }
}

#[derive(Debug, Clone)]
struct PosixTz {
    /// Offset giờ chuẩn theo giây, dương = đông UTC (`local = UTC + offset`).
    std_offset: i64,
    dst: Option<PosixDst>,
}

#[derive(Debug, Clone)]
struct PosixDst {
    offset: i64,
    start: PosixRule,
    end: PosixRule,
}

#[derive(Debug, Clone)]
struct PosixRule {
    date: PosixDate,
    /// Giờ địa phương của mốc chuyển, tính bằng giây từ nửa đêm (có thể âm).
    time_secs: i64,
}

#[derive(Debug, Clone, Copy)]
enum PosixDate {
    /// `Jn`: ngày 1..=365, bỏ qua 29/02.
    Julian1(i64),
    /// `n`: ngày 0..=365, có tính 29/02.
    Julian0(i64),
    /// `Mm.w.d`: tháng 1..=12, tuần 1..=5 (5 = tuần cuối), thứ 0=CN..6=T7.
    MonthWeekDay { month: i64, week: i64, weekday: i64 },
}

impl PosixTz {
    fn offset_at(&self, ts: i64) -> Option<i64> {
        let Some(dst) = &self.dst else {
            return Some(self.std_offset);
        };
        let local_std = ts.checked_add(self.std_offset)?;
        let year = civil_year_from_days(local_std.div_euclid(86_400));
        let start = rule_transition(&dst.start, year, self.std_offset)?;
        let end = rule_transition(&dst.end, year, dst.offset)?;
        let in_dst = if start <= end {
            ts >= start && ts < end
        } else {
            ts >= start || ts < end
        };
        Some(if in_dst { dst.offset } else { self.std_offset })
    }
}

fn rule_transition(rule: &PosixRule, year: i64, local_offset: i64) -> Option<i64> {
    let day = rule_day(rule.date, year)?;
    let local_secs = day.checked_mul(86_400)?.checked_add(rule.time_secs)?;
    local_secs.checked_sub(local_offset)
}

fn is_leap(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y as i128 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i128;
    let d = d as i128;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as i64
}

fn civil_year_from_days(z: i64) -> i64 {
    let z = z as i128 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    y as i64
}

fn rule_day(date: PosixDate, year: i64) -> Option<i64> {
    match date {
        PosixDate::Julian0(n) => days_from_civil(year, 1, 1).checked_add(n),
        PosixDate::Julian1(n) => {
            let mut d = days_from_civil(year, 1, 1).checked_add(n.checked_sub(1)?)?;
            if is_leap(year) && n >= 60 {
                d = d.checked_add(1)?;
            }
            Some(d)
        }
        PosixDate::MonthWeekDay {
            month,
            week,
            weekday,
        } => {
            if !(1..=12).contains(&month) || !(1..=5).contains(&week) || !(0..=6).contains(&weekday)
            {
                return None;
            }
            let first = days_from_civil(year, month, 1);
            let first_dow = (first.checked_add(4)?).rem_euclid(7);
            let mut day = 1 + (weekday - first_dow).rem_euclid(7) + (week - 1) * 7;
            let dim = days_in_month(year, month);
            if day > dim {
                day -= 7;
            }
            if !(1..=dim).contains(&day) {
                return None;
            }
            Some(first.checked_add(day - 1)?)
        }
    }
}

fn parse_digits(b: &[u8], i: &mut usize, max_digits: usize) -> Option<i64> {
    let start = *i;
    let mut v = 0i64;
    while *i < b.len() && b[*i].is_ascii_digit() && *i - start < max_digits {
        v = v.checked_mul(10)?.checked_add(i64::from(b[*i] - b'0'))?;
        *i += 1;
    }
    if *i == start {
        None
    } else {
        Some(v)
    }
}

fn parse_posix_segment_seconds(b: &[u8], i: &mut usize, max_hours: i64) -> Option<i64> {
    let h = parse_digits(b, i, 3)?;
    if h > max_hours {
        return None;
    }
    let mut secs = h.checked_mul(3600)?;
    if b.get(*i) == Some(&b':') {
        *i += 1;
        let m = parse_digits(b, i, 2)?;
        if m > 59 {
            return None;
        }
        secs = secs.checked_add(m.checked_mul(60)?)?;
        if b.get(*i) == Some(&b':') {
            *i += 1;
            let s = parse_digits(b, i, 2)?;
            if s > 59 {
                return None;
            }
            secs = secs.checked_add(s)?;
        }
    }
    Some(secs)
}

/// Đọc offset POSIX (dấu dương = tây UTC, ngược dấu với offset đông UTC của ta).
fn parse_posix_offset(b: &[u8], i: &mut usize) -> Option<i64> {
    let neg = match b.get(*i) {
        Some(b'+') => {
            *i += 1;
            false
        }
        Some(b'-') => {
            *i += 1;
            true
        }
        _ => false,
    };
    let v = parse_posix_segment_seconds(b, i, 167)?;
    Some(if neg { -v } else { v })
}

fn parse_tz_name(b: &[u8], i: &mut usize) -> Option<()> {
    if b.get(*i) == Some(&b'<') {
        *i += 1;
        let start = *i;
        while *i < b.len() && b[*i] != b'>' {
            let c = b[*i];
            if !(c.is_ascii_alphanumeric() || matches!(c, b'+' | b'-' | b'_')) {
                return None;
            }
            if *i - start >= 64 {
                return None;
            }
            *i += 1;
        }
        if *i == start || b.get(*i) != Some(&b'>') {
            return None;
        }
        *i += 1;
    } else {
        let start = *i;
        while *i < b.len() && b[*i].is_ascii_alphabetic() {
            if *i - start >= 64 {
                return None;
            }
            *i += 1;
        }
        if *i - start < 3 {
            return None;
        }
    }
    Some(())
}

fn parse_rule(b: &[u8], i: &mut usize) -> Option<PosixRule> {
    let date = match b.get(*i)? {
        b'M' => {
            *i += 1;
            let month = parse_digits(b, i, 2)?;
            if b.get(*i) != Some(&b'.') {
                return None;
            }
            *i += 1;
            let week = parse_digits(b, i, 1)?;
            if b.get(*i) != Some(&b'.') {
                return None;
            }
            *i += 1;
            let weekday = parse_digits(b, i, 1)?;
            if !(1..=12).contains(&month) || !(1..=5).contains(&week) || weekday > 6 {
                return None;
            }
            PosixDate::MonthWeekDay {
                month,
                week,
                weekday,
            }
        }
        b'J' => {
            *i += 1;
            let n = parse_digits(b, i, 3)?;
            if !(1..=365).contains(&n) {
                return None;
            }
            PosixDate::Julian1(n)
        }
        b'0'..=b'9' => {
            let n = parse_digits(b, i, 3)?;
            if !(0..=365).contains(&n) {
                return None;
            }
            PosixDate::Julian0(n)
        }
        _ => return None,
    };
    let time_secs = if b.get(*i) == Some(&b'/') {
        *i += 1;
        let neg = match b.get(*i) {
            Some(b'+') => {
                *i += 1;
                false
            }
            Some(b'-') => {
                *i += 1;
                true
            }
            _ => false,
        };
        let v = parse_posix_segment_seconds(b, i, 167)?;
        if neg {
            -v
        } else {
            v
        }
    } else {
        7200
    };
    Some(PosixRule { date, time_secs })
}

/// Parse POSIX TZ cơ bản (`STDoffset[DST[offset][,start[/time],end[/time]]]`).
/// Trả `None` cho cú pháp không hỗ trợ (DST không kèm luật, tên lạ…) để caller fallback.
fn parse_posix_tz(s: &str) -> Option<PosixTz> {
    let b = s.as_bytes();
    let mut i = 0usize;
    parse_tz_name(b, &mut i)?;
    let std_west = parse_posix_offset(b, &mut i)?;
    let std_offset = -std_west;
    if !(-i64::from(MAX_UTC_OFFSET_SECS)..=i64::from(MAX_UTC_OFFSET_SECS)).contains(&std_offset) {
        return None;
    }
    if i == b.len() {
        return Some(PosixTz {
            std_offset,
            dst: None,
        });
    }
    parse_tz_name(b, &mut i)?;
    let dst_offset = if i < b.len() && b[i] != b',' {
        -parse_posix_offset(b, &mut i)?
    } else {
        std_offset.checked_add(3600)?
    };
    if !(-i64::from(MAX_UTC_OFFSET_SECS)..=i64::from(MAX_UTC_OFFSET_SECS)).contains(&dst_offset) {
        return None;
    }
    if i == b.len() {
        return None;
    }
    if b.get(i) != Some(&b',') {
        return None;
    }
    i += 1;
    let start = parse_rule(b, &mut i)?;
    if b.get(i) != Some(&b',') {
        return None;
    }
    i += 1;
    let end = parse_rule(b, &mut i)?;
    if i != b.len() {
        return None;
    }
    Some(PosixTz {
        std_offset,
        dst: Some(PosixDst {
            offset: dst_offset,
            start,
            end,
        }),
    })
}

struct Header {
    version: u8,
    isutcnt: usize,
    isstdcnt: usize,
    leapcnt: usize,
    timecnt: usize,
    typecnt: usize,
    charcnt: usize,
}

fn be_u32(b: &[u8], off: usize) -> Option<u32> {
    let end = off.checked_add(4)?;
    let s = b.get(off..end)?;
    Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn be_i32(b: &[u8], off: usize) -> Option<i32> {
    let end = off.checked_add(4)?;
    let s = b.get(off..end)?;
    Some(i32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn be_i64(b: &[u8], off: usize) -> Option<i64> {
    let end = off.checked_add(8)?;
    let s = b.get(off..end)?;
    Some(i64::from_be_bytes([
        s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
    ]))
}

fn parse_header(data: &[u8], off: usize) -> Result<Header, String> {
    let end = off
        .checked_add(44)
        .ok_or_else(|| "TZif: tràn vị trí header".to_string())?;
    if data.len() < end {
        return Err("TZif: header bị cắt cụt".to_string());
    }
    if &data[off..off + 4] != b"TZif" {
        return Err("TZif: magic không phải `TZif`".to_string());
    }
    let version = match data[off + 4] {
        0 => 1u8,
        b'2' => 2,
        b'3' => 3,
        b'4' => 4,
        v => return Err(format!("TZif: phiên bản không hỗ trợ 0x{v:02x}")),
    };
    let field = |k: usize| -> Result<usize, String> {
        let v = be_u32(data, off + 20 + k * 4)
            .ok_or_else(|| "TZif: thiếu trường đếm trong header".to_string())?;
        usize::try_from(v).map_err(|_| "TZif: bộ đếm vượt usize".to_string())
    };
    let isutcnt = field(0)?;
    let isstdcnt = field(1)?;
    let leapcnt = field(2)?;
    let timecnt = field(3)?;
    let typecnt = field(4)?;
    let charcnt = field(5)?;
    if typecnt == 0 {
        return Err("TZif: typecnt phải >= 1".to_string());
    }
    if charcnt == 0 {
        return Err("TZif: charcnt phải >= 1".to_string());
    }
    if (isutcnt != 0 && isutcnt != typecnt) || (isstdcnt != 0 && isstdcnt != typecnt) {
        return Err("TZif: isutcnt/isstdcnt phải 0 hoặc bằng typecnt".to_string());
    }
    Ok(Header {
        version,
        isutcnt,
        isstdcnt,
        leapcnt,
        timecnt,
        typecnt,
        charcnt,
    })
}

fn block_size(h: &Header, tsize: usize) -> Result<usize, String> {
    let ov = || "TZif: tràn kích thước khối dữ liệu".to_string();
    let mut total = h
        .timecnt
        .checked_mul(tsize.checked_add(1).ok_or_else(ov)?)
        .ok_or_else(ov)?;
    total = total
        .checked_add(h.typecnt.checked_mul(6).ok_or_else(ov)?)
        .ok_or_else(ov)?;
    total = total.checked_add(h.charcnt).ok_or_else(ov)?;
    total = total
        .checked_add(
            h.leapcnt
                .checked_mul(tsize.checked_add(4).ok_or_else(ov)?)
                .ok_or_else(ov)?,
        )
        .ok_or_else(ov)?;
    total = total.checked_add(h.isstdcnt).ok_or_else(ov)?;
    total = total.checked_add(h.isutcnt).ok_or_else(ov)?;
    Ok(total)
}

struct ParsedBlock {
    transitions: Vec<i64>,
    trans_types: Vec<usize>,
    offsets: Vec<i32>,
    end: usize,
}

fn parse_block(data: &[u8], start: usize, h: &Header, tsize: usize) -> Result<ParsedBlock, String> {
    let size = block_size(h, tsize)?;
    let end = start
        .checked_add(size)
        .ok_or_else(|| "TZif: tràn vị trí khối".to_string())?;
    if end > data.len() {
        return Err("TZif: khối dữ liệu bị cắt cụt".to_string());
    }
    let mut pos = start;
    let mut transitions = Vec::with_capacity(h.timecnt);
    for _ in 0..h.timecnt {
        let t = if tsize == 4 {
            i64::from(be_i32(data, pos).ok_or_else(|| "TZif: thiếu transition 32-bit".to_string())?)
        } else {
            be_i64(data, pos).ok_or_else(|| "TZif: thiếu transition 64-bit".to_string())?
        };
        if let Some(&prev) = transitions.last() {
            if t <= prev {
                return Err("TZif: transition không tăng dần".to_string());
            }
        }
        transitions.push(t);
        pos += tsize;
    }
    let mut trans_types = Vec::with_capacity(h.timecnt);
    for _ in 0..h.timecnt {
        let idx = *data
            .get(pos)
            .ok_or_else(|| "TZif: thiếu chỉ số type".to_string())? as usize;
        if idx >= h.typecnt {
            return Err("TZif: chỉ số type ngoài biên".to_string());
        }
        trans_types.push(idx);
        pos += 1;
    }
    let mut offsets = Vec::with_capacity(h.typecnt);
    let mut abbrinds = Vec::with_capacity(h.typecnt);
    for _ in 0..h.typecnt {
        let off = be_i32(data, pos).ok_or_else(|| "TZif: thiếu ttinfo".to_string())?;
        let isdst = *data
            .get(pos + 4)
            .ok_or_else(|| "TZif: thiếu isdst".to_string())?;
        let abbr = *data
            .get(pos + 5)
            .ok_or_else(|| "TZif: thiếu abbrind".to_string())?;
        if isdst > 1 {
            return Err("TZif: isdst phải 0 hoặc 1".to_string());
        }
        if !(-MAX_UTC_OFFSET_SECS..=MAX_UTC_OFFSET_SECS).contains(&off) {
            return Err("TZif: utoff ngoài biên ±23:59".to_string());
        }
        if abbr as usize >= h.charcnt {
            return Err("TZif: abbrind ngoài charcnt".to_string());
        }
        offsets.push(off);
        abbrinds.push(abbr as usize);
        pos += 6;
    }
    let chars_end = pos
        .checked_add(h.charcnt)
        .ok_or_else(|| "TZif: tràn vị trí bảng chữ".to_string())?;
    let chars = data
        .get(pos..chars_end)
        .ok_or_else(|| "TZif: bảng chữ viết tắt bị cắt cụt".to_string())?;
    for &a in &abbrinds {
        let tail = chars
            .get(a..)
            .ok_or_else(|| "TZif: abbrind ngoài bảng chữ".to_string())?;
        if !tail.contains(&0) {
            return Err("TZif: chuỗi viết tắt không có NUL kết thúc".to_string());
        }
    }
    Ok(ParsedBlock {
        transitions,
        trans_types,
        offsets,
        end,
    })
}

fn parse_tzif(data: &[u8]) -> Result<Tzif, String> {
    if data.len() > MAX_TZIF_BYTES {
        return Err(format!("TZif: tệp vượt trần {MAX_TZIF_BYTES} byte"));
    }
    let h1 = parse_header(data, 0)?;
    let b1 = parse_block(data, 44, &h1, 4)?;
    if h1.version == 1 {
        return Ok(Tzif {
            transitions: b1.transitions,
            trans_types: b1.trans_types,
            offsets: b1.offsets,
            footer: None,
        });
    }
    let h2 = parse_header(data, b1.end)?;
    if h2.version < 2 || h2.version != h1.version {
        return Err("TZif: header thứ hai không khớp phiên bản v2+".to_string());
    }
    let block2_start = b1
        .end
        .checked_add(44)
        .ok_or_else(|| "TZif: tràn vị trí header thứ hai".to_string())?;
    let b2 = parse_block(data, block2_start, &h2, 8)?;
    if data.get(b2.end) != Some(&b'\n') {
        return Err("TZif: thiếu newline mở footer".to_string());
    }
    let rest_start = b2
        .end
        .checked_add(1)
        .ok_or_else(|| "TZif: tràn vị trí footer".to_string())?;
    let rest = data
        .get(rest_start..)
        .ok_or_else(|| "TZif: footer bị cắt cụt".to_string())?;
    let close = rest
        .iter()
        .position(|&b| b == b'\n')
        .ok_or_else(|| "TZif: footer thiếu newline đóng".to_string())?;
    if rest_start + close + 1 != data.len() {
        return Err("TZif: dữ liệu thừa sau footer".to_string());
    }
    let footer_bytes = &rest[..close];
    let footer_str = std::str::from_utf8(footer_bytes)
        .map_err(|_| "TZif: footer không phải ASCII/UTF-8 hợp lệ".to_string())?;
    Ok(Tzif {
        transitions: b2.transitions,
        trans_types: b2.trans_types,
        offsets: b2.offsets,
        footer: parse_posix_tz(footer_str),
    })
}

/// Cắt offset giây về phút (phép chia nguyên về 0; chỉ lệch với LMT có giây lẻ trước thế kỷ 20).
fn seconds_to_minutes(secs: i64) -> i64 {
    secs / 60
}

/// Kiểm tên IANA tương đối: rỗng/NUL/khoảng trắng/`..`/đường dẫn tuyệt đối/ký tự lạ ⇒ `Err`.
fn validate_tz_name(tz: &str) -> Result<(), String> {
    if tz.is_empty() {
        return Err("tên múi giờ rỗng".to_string());
    }
    if tz.len() > MAX_TZ_NAME_BYTES {
        return Err(format!("tên múi giờ vượt trần {MAX_TZ_NAME_BYTES} byte"));
    }
    if tz.contains('\0') {
        return Err("tên múi giờ chứa NUL".to_string());
    }
    if tz.starts_with('/') {
        return Err("tên múi giờ không được là đường dẫn tuyệt đối".to_string());
    }
    if tz.contains('\\') {
        return Err("tên múi giờ không được chứa `\\`".to_string());
    }
    let mut n = 0usize;
    for comp in tz.split('/') {
        n += 1;
        if n > MAX_TZ_COMPONENTS {
            return Err(format!(
                "tên múi giờ quá sâu (tối đa {MAX_TZ_COMPONENTS} thành phần)"
            ));
        }
        if comp.is_empty() {
            return Err("tên múi giờ có thành phần rỗng".to_string());
        }
        if comp == "." || comp == ".." {
            return Err("tên múi giờ không được chứa `.`/`..`".to_string());
        }
        if !comp
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'-'))
        {
            return Err(format!(
                "thành phần múi giờ `{comp}` chứa ký tự không hợp lệ"
            ));
        }
    }
    Ok(())
}

fn tz_root() -> Result<PathBuf, String> {
    for var in ["VIS_TZDIR", "TZDIR"] {
        if let Some(v) = std::env::var_os(var) {
            let p = PathBuf::from(v);
            if p.as_os_str().is_empty() || !p.is_absolute() {
                return Err(format!(
                    "không đọc được tzdb: biến `{var}` phải là đường dẫn tuyệt đối"
                ));
            }
            return Ok(p);
        }
    }
    Ok(PathBuf::from(DEFAULT_TZDIR))
}

thread_local! {
    static ZONE_CACHE: RefCell<HashMap<String, Rc<Tzif>>> = RefCell::new(HashMap::new());
}

fn cache_get(key: &str) -> Option<Rc<Tzif>> {
    ZONE_CACHE.with(|c| c.borrow().get(key).cloned())
}

fn cache_put(key: String, z: Rc<Tzif>) {
    ZONE_CACHE.with(|c| {
        let mut m = c.borrow_mut();
        if m.len() >= CACHE_LIMIT {
            m.clear();
        }
        m.insert(key, z);
    });
}

fn load_zone(root: &Path, tz: &str) -> Result<Rc<Tzif>, String> {
    let root_c = root
        .canonicalize()
        .map_err(|e| format!("không đọc được tzdb `{}`: {e}", root.display()))?;
    let root_meta = std::fs::metadata(&root_c)
        .map_err(|e| format!("không đọc được tzdb `{}`: {e}", root.display()))?;
    if !root_meta.is_dir() {
        return Err(format!(
            "không đọc được tzdb `{}`: không phải thư mục",
            root.display()
        ));
    }
    let mut cand = root_c.clone();
    for comp in tz.split('/') {
        cand.push(comp);
    }
    let target = cand.canonicalize().map_err(|_| {
        format!(
            "không đọc được tz `{tz}`: không tìm thấy trong tzdb `{}`",
            root.display()
        )
    })?;
    if !target.starts_with(&root_c) {
        return Err(format!(
            "từ chối múi giờ `{tz}`: đường dẫn thoát khỏi thư mục tzdb"
        ));
    }
    let meta = std::fs::metadata(&target).map_err(|e| format!("không đọc được tz `{tz}`: {e}"))?;
    if !meta.is_file() {
        return Err(format!("không đọc được tz `{tz}`: không phải tệp thường"));
    }
    if meta.len() > MAX_TZIF_BYTES as u64 {
        return Err(format!(
            "không đọc được tz `{tz}`: tệp vượt trần {MAX_TZIF_BYTES} byte"
        ));
    }
    let key = format!("{}\0{tz}", root_c.display());
    if let Some(z) = cache_get(&key) {
        return Ok(z);
    }
    let file = File::open(&target).map_err(|e| format!("không đọc được tz `{tz}`: {e}"))?;
    let mut buf = Vec::new();
    let mut limited = file.take((MAX_TZIF_BYTES + 1) as u64);
    limited
        .read_to_end(&mut buf)
        .map_err(|e| format!("không đọc được tz `{tz}`: {e}"))?;
    if buf.len() > MAX_TZIF_BYTES {
        return Err(format!(
            "không đọc được tz `{tz}`: tệp vượt trần {MAX_TZIF_BYTES} byte"
        ));
    }
    let zone = Rc::new(parse_tzif(&buf).map_err(|e| format!("không đọc được tz `{tz}`: {e}"))?);
    cache_put(key, zone.clone());
    Ok(zone)
}

fn offset_in_root(root: &Path, ms: i64, tz: &str) -> Result<i64, String> {
    let zone = load_zone(root, tz)?;
    Ok(seconds_to_minutes(
        zone.offset_seconds_at(ms.div_euclid(1_000)),
    ))
}

/// Offset (phút, dương = đông UTC) tại mốc UTC epoch `ms` theo múi giờ IANA `tz`.
///
/// `tz = "UTC"`/`"utc"` ⇒ 0 trên mọi nền. Mọi `ms: i64` được chia Euclid cho 1000 an toàn;
/// mốc ngoài bảng transition dùng footer POSIX nếu có, nếu không fallback kiểu cuối.
pub fn zone_offset_minutes(ms: i64, tz: &str) -> Result<i64, String> {
    if matches!(tz, "UTC" | "utc") {
        return Ok(0);
    }
    validate_tz_name(tz)?;
    let kq = match tz_root() {
        Ok(root) => offset_in_root(&root, ms, tz),
        Err(e) => Err(e),
    };
    match kq {
        Ok(v) => Ok(v),
        Err(e_sys) => {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(buf) = crate::tzdata_nhung::tim(tz) {
                let key = format!("embedded\0{tz}");
                let zone = match cache_get(&key) {
                    Some(z) => z,
                    None => {
                        let z = Rc::new(
                            parse_tzif(&buf)
                                .map_err(|e| format!("không đọc được tz nhúng `{tz}`: {e}"))?,
                        );
                        cache_put(key, z.clone());
                        z
                    }
                };
                return Ok(seconds_to_minutes(
                    zone.offset_seconds_at(ms.div_euclid(1_000)),
                ));
            }
            Err(e_sys)
        }
    }
}

#[cfg(test)]
mod tests;
