// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1393 (0.14-1, VD-1010)** — kiểu thời gian hạng nhất thuần Rust: `Instant`, `DateTime`,
//! `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`, `PlainDateTime`.
//!
//! Độ chính xác mili-giây (cùng `std/time` hiện có), lịch proleptic Gregorian dải năm
//! `0000..=9999`, offset cố định `±23:59`. Provider IANA dùng [`crate::tzif`] (TZif v1–v4,
//! `/usr/share/zoneinfo` hoặc `VIS_TZDIR`/`TZDIR`); `UTC` và offset cố định chạy trên mọi nền.
//! Chuyển giờ địa phương ↔ UTC qua DST gap/fold có chính sách tường minh
//! (`reject`/`earlier`/`later`/`compatible`). 0 dependency, 0 `unsafe`.

use crate::rfc3339::{
    civil_from_days, days_from_civil, format_rfc3339_offset_ms, ngay_trong_thang,
    parse_rfc3339_parts, MAX_OFFSET_MINUTES, MAX_UTC_MS, MIN_UTC_MS,
};
use crate::tzif::zone_offset_minutes;

const MS_DAY: i64 = 86_400_000;
const MS_HOUR: i64 = 3_600_000;
const MS_MIN: i64 = 60_000;
const MS_SEC: i64 = 1_000;

fn trong_dai_ms(ms: i64) -> bool {
    (MIN_UTC_MS..=MAX_UTC_MS).contains(&ms)
}

fn kiem_offset(offset_min: i64) -> Result<i64, String> {
    if !(-MAX_OFFSET_MINUTES..=MAX_OFFSET_MINUTES).contains(&offset_min) {
        return Err(format!(
            "offset phút {offset_min} ngoài biên ±{}",
            fmt_offset(MAX_OFFSET_MINUTES)
        ));
    }
    Ok(offset_min)
}

fn fmt_offset(offset_min: i64) -> String {
    let dau = if offset_min < 0 { '-' } else { '+' };
    let abs = offset_min.abs();
    format!("{dau}{:02}:{:02}", abs / 60, abs % 60)
}

fn thu_tu(ngay_epoch: i64) -> i64 {
    (ngay_epoch + 3).rem_euclid(7)
}

type PhanLocal = (i64, i64, i64, i64, i64, i64, i64);

/// Chuyển epoch ms (giờ dân sự giả định UTC) thành (năm, tháng, ngày, giờ, phút, giây, ms).
fn tach_local(local_ms: i64) -> Result<PhanLocal, String> {
    if !trong_dai_ms(local_ms) {
        return Err("thời điểm ngoài dải năm 0000..=9999".to_string());
    }
    let days = local_ms.div_euclid(MS_DAY);
    let rem = local_ms.rem_euclid(MS_DAY);
    let (y, mo, d) = civil_from_days(days);
    Ok((
        y,
        mo,
        d,
        rem / MS_HOUR,
        (rem % MS_HOUR) / MS_MIN,
        (rem % MS_MIN) / MS_SEC,
        rem % MS_SEC,
    ))
}

// ---------------------------------------------------------------------------
// Instant
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant {
    pub ms: i64,
}

impl Instant {
    pub fn new(ms: i64) -> Result<Self, String> {
        if !trong_dai_ms(ms) {
            return Err("mốc Instant ngoài dải năm 0000..=9999".to_string());
        }
        Ok(Self { ms })
    }
    pub fn epoch_ms(self) -> i64 {
        self.ms
    }
    pub fn add_ms(self, delta: i64) -> Result<Self, String> {
        let kq = self
            .ms
            .checked_add(delta)
            .ok_or_else(|| "tràn i64 khi cộng mili-giây".to_string())?;
        Self::new(kq)
    }
    pub fn diff_ms(self, other: Self) -> i64 {
        self.ms.saturating_sub(other.ms)
    }
    pub fn format_utc(self) -> Result<String, String> {
        crate::rfc3339::format_rfc3339_ms(self.ms)
    }
}

// ---------------------------------------------------------------------------
// TimeZone
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TimeZone {
    Utc,
    Fixed(i16),
    Iana(String),
}

impl TimeZone {
    pub fn parse(s: &str) -> Result<Self, String> {
        let t = s.trim();
        if t.is_empty() {
            return Err("tên múi giờ rỗng".to_string());
        }
        if t.eq_ignore_ascii_case("utc") || t == "Z" || t == "z" {
            return Ok(Self::Utc);
        }
        if let Some(off) = parse_fixed_offset_str(t) {
            return Ok(Self::Fixed(off as i16));
        }
        // Tên IANA: xác thực cả tên và provider tzdb hiện có (UTC/fixed đã xử lý ở trên).
        zone_offset_minutes(0, t).map_err(|e| {
            format!(
                "timezone `{t}` không dùng được: {e} (cần tzdb IANA; đặt VIS_TZDIR/TZDIR tới thư mục zoneinfo hoặc dùng offset cố định ±HH:MM)"
            )
        })?;
        Ok(Self::Iana(t.to_string()))
    }

    pub fn utc() -> Self {
        Self::Utc
    }

    pub fn fixed(offset_min: i64) -> Result<Self, String> {
        kiem_offset(offset_min)?;
        Ok(Self::Fixed(offset_min as i16))
    }

    pub fn name(&self) -> String {
        match self {
            Self::Utc => "UTC".to_string(),
            Self::Fixed(o) => fmt_offset(i64::from(*o)),
            Self::Iana(s) => s.clone(),
        }
    }

    pub fn is_fixed(&self) -> bool {
        !matches!(self, Self::Iana(_))
    }

    pub fn offset_minutes(&self, ms: i64) -> Result<i64, String> {
        match self {
            Self::Utc => Ok(0),
            Self::Fixed(o) => Ok(i64::from(*o)),
            Self::Iana(name) => {
                if !trong_dai_ms(ms) {
                    return Err("mốc thời gian ngoài dải năm 0000..=9999".to_string());
                }
                zone_offset_minutes(ms, name)
            }
        }
    }
}

fn parse_fixed_offset_str(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 6 || !matches!(b[0], b'+' | b'-') || b[3] != b':' {
        return None;
    }
    if !b[1..3].iter().all(u8::is_ascii_digit) || !b[4..6].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let h = i64::from(b[1] - b'0') * 10 + i64::from(b[2] - b'0');
    let m = i64::from(b[4] - b'0') * 10 + i64::from(b[5] - b'0');
    if h > 23 || m > 59 {
        return None;
    }
    let total = h * 60 + m;
    Some(if b[0] == b'-' { -total } else { total })
}

// ---------------------------------------------------------------------------
// PlainDate / PlainTime / PlainDateTime
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlainDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

fn ngay_hop_le(y: i64, m: i64, d: i64) -> bool {
    (0..=9999).contains(&y) && (1..=12).contains(&m) && d >= 1 && d <= ngay_trong_thang(y, m)
}

impl PlainDate {
    pub fn new(year: i64, month: i64, day: i64) -> Result<Self, String> {
        if !ngay_hop_le(year, month, day) {
            return Err(format!(
                "ngày không hợp lệ: {year:04}-{month:02}-{day:02} (năm 0000..=9999)"
            ));
        }
        Ok(Self {
            year: year as i32,
            month: month as u8,
            day: day as u8,
        })
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        let b = s.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return Err(format!("PlainDate cần dạng YYYY-MM-DD, được `{s}`"));
        }
        if !(0..10).all(|i| i == 4 || i == 7 || b[i].is_ascii_digit()) {
            return Err(format!("PlainDate cần dạng YYYY-MM-DD, được `{s}`"));
        }
        let num = |a: usize, n: usize| -> i64 {
            let mut v = 0i64;
            for &c in &b[a..a + n] {
                v = v * 10 + i64::from(c - b'0');
            }
            v
        };
        Self::new(num(0, 4), num(5, 2), num(8, 2))
    }

    pub fn days_epoch(self) -> i64 {
        days_from_civil(
            i64::from(self.year),
            i64::from(self.month),
            i64::from(self.day),
        )
    }

    pub fn from_days_epoch(days: i128) -> Result<Self, String> {
        if !((MIN_UTC_MS as i128 / MS_DAY as i128)..=(MAX_UTC_MS as i128 / MS_DAY as i128))
            .contains(&days)
        {
            return Err("ngày ngoài dải năm 0000..=9999".to_string());
        }
        let (y, m, d) = civil_from_days(days as i64);
        Self::new(y, m, d)
    }

    pub fn weekday(self) -> i64 {
        thu_tu(self.days_epoch())
    }

    pub fn add_days(self, delta: i64) -> Result<Self, String> {
        let days = i128::from(self.days_epoch()) + i128::from(delta);
        Self::from_days_epoch(days)
    }

    pub fn diff_days(self, other: Self) -> i64 {
        self.days_epoch().saturating_sub(other.days_epoch())
    }

    pub fn format(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlainTime {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub milli: u16,
}

impl PlainTime {
    pub fn new(hour: i64, minute: i64, second: i64, milli: i64) -> Result<Self, String> {
        if !(0..=23).contains(&hour)
            || !(0..=59).contains(&minute)
            || !(0..=59).contains(&second)
            || !(0..=999).contains(&milli)
        {
            return Err(format!(
                "giờ không hợp lệ: {hour:02}:{minute:02}:{second:02}.{milli:03}"
            ));
        }
        Ok(Self {
            hour: hour as u8,
            minute: minute as u8,
            second: second as u8,
            milli: milli as u16,
        })
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        let (h, m, sec, ms) = parse_time_parts(s)?;
        Self::new(h, m, sec, ms)
    }

    pub fn ms_of_day(self) -> i64 {
        i64::from(self.hour) * MS_HOUR
            + i64::from(self.minute) * MS_MIN
            + i64::from(self.second) * MS_SEC
            + i64::from(self.milli)
    }

    pub fn from_ms_of_day(ms: i64) -> Result<Self, String> {
        if !(0..MS_DAY).contains(&ms) {
            return Err(format!("ms trong ngày {ms} ngoài 0..86400000"));
        }
        Self::new(
            ms / MS_HOUR,
            (ms % MS_HOUR) / MS_MIN,
            (ms % MS_MIN) / MS_SEC,
            ms % MS_SEC,
        )
    }

    pub fn add_ms(self, delta: i64) -> Result<Self, String> {
        let tong = i128::from(self.ms_of_day()) + i128::from(delta);
        let rem = tong.rem_euclid(i128::from(MS_DAY));
        Self::from_ms_of_day(rem as i64)
    }

    pub fn format(self) -> String {
        format!(
            "{:02}:{:02}:{:02}.{:03}",
            self.hour, self.minute, self.second, self.milli
        )
    }
}

/// Parse `HH:MM:SS[.f{1,9}]` (phần lẻ cắt lấy 3 chữ số đầu).
fn parse_time_parts(s: &str) -> Result<(i64, i64, i64, i64), String> {
    let b = s.as_bytes();
    if b.len() < 8 || b[2] != b':' || b[5] != b':' {
        return Err(format!("giờ cần dạng HH:MM:SS[.fff], được `{s}`"));
    }
    if !b[..8]
        .iter()
        .enumerate()
        .all(|(i, c)| i == 2 || i == 5 || c.is_ascii_digit())
    {
        return Err(format!("giờ cần dạng HH:MM:SS[.fff], được `{s}`"));
    }
    let n2 = |a: usize| -> i64 { i64::from(b[a] - b'0') * 10 + i64::from(b[a + 1] - b'0') };
    let (h, m, sec) = (n2(0), n2(3), n2(6));
    let mut i = 8;
    let mut ms = 0i64;
    if b.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        let n = i - start;
        if n == 0 || n > 9 {
            return Err(format!("phần lẻ giây phải 1..=9 chữ số, được `{s}`"));
        }
        for j in 0..3 {
            let digit = if j < n {
                i64::from(b[start + j] - b'0')
            } else {
                0
            };
            ms = ms * 10 + digit;
        }
    }
    if i != b.len() {
        return Err(format!("ký tự thừa trong giờ `{s}`"));
    }
    Ok((h, m, sec, ms))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlainDateTime {
    pub date: PlainDate,
    pub time: PlainTime,
}

impl PlainDateTime {
    pub fn new(date: PlainDate, time: PlainTime) -> Self {
        Self { date, time }
    }

    pub fn parts(
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        minute: i64,
        second: i64,
        milli: i64,
    ) -> Result<Self, String> {
        Ok(Self {
            date: PlainDate::new(year, month, day)?,
            time: PlainTime::new(hour, minute, second, milli)?,
        })
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        if s.len() < 19 {
            return Err(format!(
                "PlainDateTime cần dạng YYYY-MM-DDTHH:MM:SS[.fff], được `{s}`"
            ));
        }
        let (dpart, tpart) = s.split_at(10);
        let b = tpart.as_bytes();
        if b.is_empty() || !matches!(b[0], b'T' | b't') {
            return Err(format!(
                "PlainDateTime cần 'T' giữa ngày và giờ, được `{s}`"
            ));
        }
        Ok(Self {
            date: PlainDate::parse(dpart)?,
            time: PlainTime::parse(&tpart[1..])?,
        })
    }

    pub fn weekday(self) -> i64 {
        self.date.weekday()
    }

    pub fn naive_utc_ms(self) -> Result<i64, String> {
        let days = i128::from(self.date.days_epoch());
        let total = days * i128::from(MS_DAY) + i128::from(self.time.ms_of_day());
        if total < i128::from(MIN_UTC_MS) || total > i128::from(MAX_UTC_MS) {
            return Err("PlainDateTime ngoài dải năm 0000..=9999".to_string());
        }
        Ok(total as i64)
    }

    pub fn from_naive_utc_ms(ms: i64) -> Result<Self, String> {
        let (y, mo, d, h, mi, s, milli) = tach_local(ms)?;
        Ok(Self {
            date: PlainDate::new(y, mo, d)?,
            time: PlainTime::new(h, mi, s, milli)?,
        })
    }

    pub fn add_ms(self, delta: i64) -> Result<Self, String> {
        let ms = self.naive_utc_ms()?;
        let kq = ms
            .checked_add(delta)
            .ok_or_else(|| "tràn i64 khi cộng mili-giây".to_string())?;
        Self::from_naive_utc_ms(kq)
    }

    pub fn format(self) -> String {
        format!("{}T{}", self.date.format(), self.time.format())
    }
}

// ---------------------------------------------------------------------------
// DateTime (instant + offset cố định)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    pub ms: i64,
    pub offset_min: i16,
}

impl DateTime {
    pub fn new(ms: i64, offset_min: i64) -> Result<Self, String> {
        if !trong_dai_ms(ms) {
            return Err("mốc DateTime ngoài dải năm 0000..=9999".to_string());
        }
        kiem_offset(offset_min)?;
        format_rfc3339_offset_ms(ms, offset_min)?;
        Ok(Self {
            ms,
            offset_min: offset_min as i16,
        })
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        let parts = parse_rfc3339_parts(s).map_err(|e| format!("DateTime: {e}"))?;
        let ms = parts.to_utc_ms().map_err(|e| format!("DateTime: {e}"))?;
        Self::new(ms, parts.offset_minutes)
    }

    pub fn format(self) -> Result<String, String> {
        format_rfc3339_offset_ms(self.ms, i64::from(self.offset_min))
    }

    pub fn instant(self) -> Instant {
        Instant { ms: self.ms }
    }

    pub fn epoch_ms(self) -> i64 {
        self.ms
    }

    pub fn offset_minutes(self) -> i64 {
        i64::from(self.offset_min)
    }

    pub fn plain(self) -> Result<PlainDateTime, String> {
        let local = self.ms as i128 + i128::from(self.offset_min) * i128::from(MS_MIN);
        if local < i128::from(MIN_UTC_MS) || local > i128::from(MAX_UTC_MS) {
            return Err("giờ địa phương DateTime ngoài dải năm 0000..=9999".to_string());
        }
        PlainDateTime::from_naive_utc_ms(local as i64)
    }

    pub fn weekday(self) -> Result<i64, String> {
        Ok(self.plain()?.weekday())
    }

    pub fn add_ms(self, delta: i64) -> Result<Self, String> {
        let ms = self
            .ms
            .checked_add(delta)
            .ok_or_else(|| "tràn i64 khi cộng mili-giây".to_string())?;
        // Kết quả phải còn biểu diễn được cùng offset (không tràn năm cục bộ).
        Self::new(ms, i64::from(self.offset_min))
    }
}

// ---------------------------------------------------------------------------
// ZonedDateTime (instant + TimeZone + DST policy)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DstPolicy {
    Reject,
    Earlier,
    Later,
    Compatible,
}

impl DstPolicy {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "reject" => Ok(Self::Reject),
            "earlier" => Ok(Self::Earlier),
            "later" => Ok(Self::Later),
            "compatible" => Ok(Self::Compatible),
            _ => Err(format!(
                "policy DST `{s}` không hợp lệ (dùng reject|earlier|later|compatible)"
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ZonedDateTime {
    pub ms: i64,
    pub zone: TimeZone,
    pub offset_min: i16,
}

impl ZonedDateTime {
    pub fn new(ms: i64, zone: TimeZone) -> Result<Self, String> {
        if !trong_dai_ms(ms) {
            return Err("mốc ZonedDateTime ngoài dải năm 0000..=9999".to_string());
        }
        let off = zone.offset_minutes(ms)?;
        kiem_offset(off)?;
        format_rfc3339_offset_ms(ms, off)?;
        Ok(Self {
            ms,
            zone,
            offset_min: off as i16,
        })
    }

    pub fn from_plain(
        pdt: PlainDateTime,
        zone: TimeZone,
        policy: DstPolicy,
    ) -> Result<Self, String> {
        let local = pdt.naive_utc_ms()?;
        let mut offsets: Vec<i64> = Vec::new();
        for d in [-48i64, -24, -12, 0, 12, 24, 48] {
            let probe = local.saturating_add(d * MS_HOUR);
            // Chỉ dò trong dải biểu diễn được; ngoài dải bỏ qua mẫu.
            if trong_dai_ms(probe) {
                let off = zone.offset_minutes(probe)?;
                if !offsets.contains(&off) {
                    offsets.push(off);
                }
            }
        }
        if !offsets.contains(&zone.offset_minutes(local)?) {
            offsets.push(zone.offset_minutes(local)?);
        }
        let mut hop_le: Vec<i64> = Vec::new();
        for off in &offsets {
            let t = i128::from(local) - i128::from(*off) * i128::from(MS_MIN);
            if t < i128::from(MIN_UTC_MS) || t > i128::from(MAX_UTC_MS) {
                continue;
            }
            let t = t as i64;
            if zone.offset_minutes(t)? == *off && !hop_le.contains(&t) {
                hop_le.push(t);
            }
        }
        hop_le.sort_unstable();
        if hop_le.len() == 1 {
            return Self::new(hop_le[0], zone);
        }
        if hop_le.len() >= 2 {
            // Fold: cùng giờ địa phương ứng với nhiều mốc UTC.
            let chon = match policy {
                DstPolicy::Reject => {
                    return Err(format!(
                        "giờ địa phương {} lặp (DST fold) ở múi giờ {}; chọn policy earlier/later/compatible",
                        pdt.format(),
                        zone.name()
                    ))
                }
                DstPolicy::Earlier | DstPolicy::Compatible => hop_le[0],
                DstPolicy::Later => *hop_le.last().expect(">=2"),
            };
            return Self::new(chon, zone);
        }
        // Gap: giờ địa phương không tồn tại; ứng viên từ mọi offset lân cận.
        let mut ung_vien: Vec<i64> = Vec::new();
        for off in &offsets {
            let t = i128::from(local) - i128::from(*off) * i128::from(MS_MIN);
            if t >= i128::from(MIN_UTC_MS) && t <= i128::from(MAX_UTC_MS) {
                let t = t as i64;
                if !ung_vien.contains(&t) {
                    ung_vien.push(t);
                }
            }
        }
        ung_vien.sort_unstable();
        if ung_vien.is_empty() {
            return Err(format!(
                "không chuyển được giờ địa phương {} sang múi giờ {} (ngoài dải)",
                pdt.format(),
                zone.name()
            ));
        }
        let chon = match policy {
            DstPolicy::Reject => {
                return Err(format!(
                    "giờ địa phương {} không tồn tại (DST gap) ở múi giờ {}; chọn policy earlier/later/compatible",
                    pdt.format(),
                    zone.name()
                ))
            }
            DstPolicy::Earlier => ung_vien[0],
            DstPolicy::Later | DstPolicy::Compatible => *ung_vien.last().expect(">=1"),
        };
        Self::new(chon, zone)
    }

    pub fn format(&self) -> Result<String, String> {
        format_rfc3339_offset_ms(self.ms, i64::from(self.offset_min))
    }

    pub fn instant(&self) -> Instant {
        Instant { ms: self.ms }
    }

    pub fn epoch_ms(&self) -> i64 {
        self.ms
    }

    pub fn offset_minutes(&self) -> i64 {
        i64::from(self.offset_min)
    }

    pub fn to_datetime(&self) -> DateTime {
        DateTime {
            ms: self.ms,
            offset_min: self.offset_min,
        }
    }

    pub fn plain(&self) -> Result<PlainDateTime, String> {
        let local = self.ms as i128 + i128::from(self.offset_min) * i128::from(MS_MIN);
        if local < i128::from(MIN_UTC_MS) || local > i128::from(MAX_UTC_MS) {
            return Err("giờ địa phương ZonedDateTime ngoài dải năm 0000..=9999".to_string());
        }
        PlainDateTime::from_naive_utc_ms(local as i64)
    }

    pub fn with_zone(&self, zone: TimeZone) -> Result<Self, String> {
        Self::new(self.ms, zone)
    }

    pub fn add_ms(&self, delta: i64) -> Result<Self, String> {
        let ms = self
            .ms
            .checked_add(delta)
            .ok_or_else(|| "tràn i64 khi cộng mili-giây".to_string())?;
        Self::new(ms, self.zone.clone())
    }

    pub fn start_of_day(&self) -> Result<Self, String> {
        let local = self.plain()?;
        let pdt = PlainDateTime::new(
            local.date,
            PlainTime::new(0, 0, 0, 0).expect("00:00 hợp lệ"),
        );
        Self::from_plain(pdt, self.zone.clone(), DstPolicy::Compatible)
    }

    /// Các thành phần đã biết không cần đọc lại tzdb (dùng cho show/hash ổn định).
    pub fn epoch_ms_and_offset(&self) -> (i64, i16) {
        (self.ms, self.offset_min)
    }
}

// ---------------------------------------------------------------------------
// TOML local date/time (chuẩn hoá dạng chuỗi giữ nguyên độ chính xác phân số)
// ---------------------------------------------------------------------------

fn parse_date_prefix(s: &str) -> Result<String, String> {
    let d = PlainDate::parse(s)?;
    Ok(d.format())
}

fn normalize_time_str(s: &str) -> Result<String, String> {
    let b = s.as_bytes();
    if b.len() < 8 || b[2] != b':' || b[5] != b':' {
        return Err(format!("giờ cần dạng HH:MM:SS[.fff], được `{s}`"));
    }
    let (h, m, sec, _) = parse_time_parts(s)?;
    let _ = PlainTime::new(h, m, sec, 0)?;
    if b.len() == 8 {
        return Ok(s.to_string());
    }
    // Giữ nguyên phần phân số gốc (TOML cho phép nhiều chữ số hơn ms).
    let frac = &s[8..];
    if let Some(digits) = frac.strip_prefix('.') {
        if !digits.is_empty() && digits.len() <= 9 && digits.bytes().all(|c| c.is_ascii_digit()) {
            return Ok(format!("{:02}:{:02}:{:02}.{}", h, m, sec, digits));
        }
    }
    Err(format!("phần lẻ giây không hợp lệ trong `{s}`"))
}

fn normalize_pdt_str(s: &str) -> Result<String, String> {
    if s.len() < 19 {
        return Err(format!(
            "ngày giờ cục bộ cần YYYY-MM-DDTHH:MM:SS[.fff], được `{s}`"
        ));
    }
    let (dpart, tpart) = s.split_at(10);
    let b = tpart.as_bytes();
    if b.is_empty() || !matches!(b[0], b'T' | b't' | b' ') {
        return Err(format!(
            "ngày giờ cục bộ cần T (hoặc cách) giữa ngày và giờ, được `{s}`"
        ));
    }
    let d = parse_date_prefix(dpart)?;
    let t = normalize_time_str(&tpart[1..])?;
    Ok(format!("{d}T{t}"))
}

/// Chuẩn hoá scalar ngày/giờ TOML (offset date-time, local date-time, local date, local time)
/// thành chuỗi canonical. `None` nếu chuỗi không giống ngày/giờ TOML (để TOML quote như chuỗi).
/// `Some(Err)` nếu có dạng ngày/giờ nhưng cú pháp/giá trị sai.
pub fn normalize_toml_datetime(raw: &str) -> Option<Result<String, String>> {
    let looks_date = raw.len() >= 10
        && raw.as_bytes().get(4) == Some(&b'-')
        && raw.as_bytes().get(7) == Some(&b'-')
        && raw.as_bytes()[..4].iter().all(u8::is_ascii_digit);
    let looks_time = raw.len() >= 8
        && raw.as_bytes().get(2) == Some(&b':')
        && raw.as_bytes().get(5) == Some(&b':')
        && raw.as_bytes()[..2].iter().all(u8::is_ascii_digit);
    if looks_date && raw.len() >= 19 {
        let sep = raw.as_bytes()[10];
        if matches!(sep, b'T' | b't' | b' ') {
            // Có offset (Z/z/±HH:MM) ⇒ offset date-time RFC3339.
            if raw.ends_with('Z') || raw.ends_with('z') || raw[19..].contains(['+', '-']) {
                return Some(crate::rfc3339::normalize_offset_datetime(raw));
            }
            return Some(normalize_pdt_str(raw));
        }
    }
    if looks_date && raw.len() == 10 {
        return Some(parse_date_prefix(raw));
    }
    if looks_time {
        return Some(normalize_time_str(raw));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instant_datetime_va_plain_roundtrip() {
        let ms = crate::rfc3339::parse_rfc3339_ms("2026-12-19T07:54:00.123Z").unwrap();
        let i = Instant::new(ms).unwrap();
        assert_eq!(i.epoch_ms(), ms);
        let d = DateTime::new(ms, 420).unwrap();
        assert_eq!(d.format().unwrap(), "2026-12-19T14:54:00.123+07:00");
        let d2 = DateTime::parse("2026-12-19T14:54:00.123+07:00").unwrap();
        assert_eq!(d, d2);
        assert_eq!(d.epoch_ms(), ms);
        assert_eq!(d.offset_minutes(), 420);
        let p = d.plain().unwrap();
        assert_eq!(p.format(), "2026-12-19T14:54:00.123");
        assert_eq!(PlainDateTime::parse(&p.format()).unwrap(), p);
        assert_eq!(
            PlainDateTime::from_naive_utc_ms(p.naive_utc_ms().unwrap()).unwrap(),
            p
        );
        assert_eq!(p.weekday(), PlainDate::new(2026, 12, 19).unwrap().weekday());
    }

    #[test]
    fn plain_date_time_bien_va_nam_nhuan() {
        assert!(PlainDate::new(2024, 2, 29).is_ok());
        assert!(PlainDate::new(2023, 2, 29).is_err());
        assert!(PlainDate::new(9999, 12, 31).is_ok());
        assert!(PlainDate::new(10000, 1, 1).is_err());
        let d = PlainDate::new(2024, 2, 28).unwrap();
        assert_eq!(d.add_days(1).unwrap(), PlainDate::new(2024, 2, 29).unwrap());
        assert_eq!(d.add_days(2).unwrap().format(), "2024-03-01");
        assert_eq!(PlainDate::new(2024, 3, 1).unwrap().diff_days(d), 2);
        assert_eq!(d.weekday(), 2); // 2024-02-28 là thứ Tư (0=Mon => 2)
        let t = PlainTime::new(23, 59, 59, 900).unwrap();
        assert_eq!(t.add_ms(200).unwrap().format(), "00:00:00.100");
        assert_eq!(
            PlainTime::parse("12:34:56.7").unwrap().ms_of_day(),
            45_296_700
        );
        assert!(PlainTime::parse("24:00:00").is_err());
        let p = PlainDateTime::parse("2024-02-28T23:30:00").unwrap();
        assert_eq!(
            p.add_ms(3_600_000).unwrap().format(),
            "2024-02-29T00:30:00.000"
        );
    }

    #[test]
    fn fixed_offset_va_dst_policy_tzdb_neu_co() {
        // UTC/fixed luôn chạy mọi nền.
        let z = TimeZone::parse("+07:00").unwrap();
        assert_eq!(z.offset_minutes(0).unwrap(), 420);
        assert_eq!(z.name(), "+07:00");
        let ms = crate::rfc3339::parse_rfc3339_ms("2026-12-19T00:00:00Z").unwrap();
        let zdt = ZonedDateTime::new(ms, z.clone()).unwrap();
        assert_eq!(zdt.format().unwrap(), "2026-12-19T07:00:00.000+07:00");
        assert_eq!(zdt.plain().unwrap().format(), "2026-12-19T07:00:00.000");
        let pdt = PlainDateTime::parse("2026-12-19T07:00:00").unwrap();
        assert_eq!(
            ZonedDateTime::from_plain(pdt, z, DstPolicy::Reject)
                .unwrap()
                .epoch_ms(),
            ms
        );
        assert!(TimeZone::parse("Asia/Tokyo").is_ok() || TimeZone::parse("Asia/Tokyo").is_err());
        // Nếu có tzdb thật: kiểm DST gap/fold của America/New_York.
        let Ok(ny) = TimeZone::parse("America/New_York") else {
            return;
        };
        let gap = PlainDateTime::parse("2026-03-08T02:30:00").unwrap();
        assert!(ZonedDateTime::from_plain(gap, ny.clone(), DstPolicy::Reject).is_err());
        let earlier = ZonedDateTime::from_plain(gap, ny.clone(), DstPolicy::Earlier).unwrap();
        let later = ZonedDateTime::from_plain(gap, ny.clone(), DstPolicy::Later).unwrap();
        let compat = ZonedDateTime::from_plain(gap, ny.clone(), DstPolicy::Compatible).unwrap();
        assert_eq!(earlier.format().unwrap(), "2026-03-08T01:30:00.000-05:00");
        assert_eq!(later.format().unwrap(), "2026-03-08T03:30:00.000-04:00");
        assert_eq!(compat.epoch_ms(), later.epoch_ms());
        let fold = PlainDateTime::parse("2026-11-01T01:30:00").unwrap();
        assert!(ZonedDateTime::from_plain(fold, ny.clone(), DstPolicy::Reject).is_err());
        let e2 = ZonedDateTime::from_plain(fold, ny.clone(), DstPolicy::Earlier).unwrap();
        let l2 = ZonedDateTime::from_plain(fold, ny.clone(), DstPolicy::Later).unwrap();
        assert_eq!(e2.format().unwrap(), "2026-11-01T01:30:00.000-04:00");
        assert_eq!(l2.format().unwrap(), "2026-11-01T01:30:00.000-05:00");
        assert_eq!(l2.epoch_ms() - e2.epoch_ms(), 3_600_000);
        let zdt = ZonedDateTime::new(
            crate::rfc3339::parse_rfc3339_ms("2026-01-15T20:30:00Z").unwrap(),
            TimeZone::parse("Asia/Tokyo").unwrap(),
        )
        .unwrap();
        assert_eq!(zdt.format().unwrap(), "2026-01-16T05:30:00.000+09:00");
        assert_eq!(
            zdt.start_of_day().unwrap().format().unwrap(),
            "2026-01-16T00:00:00.000+09:00"
        );
    }

    #[test]
    fn toml_local_datetime_chuan_hoa() {
        let Some(Ok(v)) = normalize_toml_datetime("1979-05-27T07:32:00") else {
            panic!("local datetime");
        };
        assert_eq!(v, "1979-05-27T07:32:00");
        let Some(Ok(v)) = normalize_toml_datetime("1979-05-27 07:32:00.999") else {
            panic!("local datetime space");
        };
        assert_eq!(v, "1979-05-27T07:32:00.999");
        let Some(Ok(v)) = normalize_toml_datetime("1979-05-27") else {
            panic!("local date");
        };
        assert_eq!(v, "1979-05-27");
        let Some(Ok(v)) = normalize_toml_datetime("07:32:00") else {
            panic!("local time");
        };
        assert_eq!(v, "07:32:00");
        assert!(matches!(
            normalize_toml_datetime("1979-02-29"),
            Some(Err(_))
        ));
        assert!(normalize_toml_datetime("xin chào").is_none());
    }
}
