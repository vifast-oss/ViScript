// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1393 (0.14-1, VD-1010)** — dispatch `std/time` cho bảy kiểu thời gian hạng nhất:
//! `Instant`, `DateTime`, `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`,
//! `PlainDateTime`. Logic thuần nằm ở `vis_core::timeval`; module này chỉ giải nén/đóng gói
//! `Value` và trả `Result[..., Error]` cho lỗi dữ liệu (không panic).

#![allow(unused_braces)]

use super::super::*;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};
use vis_core::timeval::{
    DateTime, DstPolicy, Instant as TInstant, PlainDate, PlainDateTime, PlainTime, TimeZone,
    ZonedDateTime,
};
use vis_core::value::TimeValue;

fn err_res(name: &str, msg: String) -> R<Value> {
    Ok(Value::err(Value::ban_ghi_error(
        format!("`{name}`: {msg}"),
        None,
    )))
}

fn ok_t(t: TimeValue) -> Value {
    Value::Time(Rc::new(t))
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn lay_time(v: &Value) -> Result<&TimeValue, String> {
    match v {
        Value::Time(t) => Ok(t),
        other => Err(format!("cần giá trị thời gian, được `{}`", other.show())),
    }
}

fn get_instant(v: &Value) -> Result<TInstant, String> {
    match lay_time(v)? {
        TimeValue::Instant(x) => Ok(*x),
        _ => Err("cần `Instant`".to_string()),
    }
}

fn get_datetime(v: &Value) -> Result<DateTime, String> {
    match lay_time(v)? {
        TimeValue::DateTime(x) => Ok(*x),
        _ => Err("cần `DateTime`".to_string()),
    }
}

fn get_timezone(v: &Value) -> Result<TimeZone, String> {
    match lay_time(v)? {
        TimeValue::TimeZone(x) => Ok(x.clone()),
        _ => Err("cần `TimeZone`".to_string()),
    }
}

fn get_zoned(v: &Value) -> Result<ZonedDateTime, String> {
    match lay_time(v)? {
        TimeValue::ZonedDateTime(x) => Ok(x.clone()),
        _ => Err("cần `ZonedDateTime`".to_string()),
    }
}

fn get_date(v: &Value) -> Result<PlainDate, String> {
    match lay_time(v)? {
        TimeValue::PlainDate(x) => Ok(*x),
        _ => Err("cần `PlainDate`".to_string()),
    }
}

fn get_ptime(v: &Value) -> Result<PlainTime, String> {
    match lay_time(v)? {
        TimeValue::PlainTime(x) => Ok(*x),
        _ => Err("cần `PlainTime`".to_string()),
    }
}

fn get_pdt(v: &Value) -> Result<PlainDateTime, String> {
    match lay_time(v)? {
        TimeValue::PlainDateTime(x) => Ok(*x),
        _ => Err("cần `PlainDateTime`".to_string()),
    }
}

macro_rules! thoi {
    ($name:expr, $body:expr) => {{
        let name = $name;
        match (|| -> Result<Value, String> { $body })() {
            Ok(v) => Ok(Value::ok(v)),
            Err(e) => err_res(name, e),
        }
    }};
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::TimeInstantNow => {
            let i = TInstant { ms: now_ms() };
            Ok(Value::Time(Rc::new(TimeValue::Instant(i))))
        }
        StdId::TimeInstantFromMs => {
            let ms = so(name, &args[0], 0, span)?;
            thoi!(name, { Ok(ok_t(TimeValue::Instant(TInstant::new(ms)?))) })
        }
        StdId::TimeInstantMs => {
            let i = get_instant(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Int(i.epoch_ms()))
        }
        StdId::TimeInstantAddMs => {
            let i = get_instant(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let d = so(name, &args[1], 1, span)?;
            thoi!(name, { Ok(ok_t(TimeValue::Instant(i.add_ms(d)?))) })
        }
        StdId::TimeInstantDiffMs => {
            let a = get_instant(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let b = get_instant(&args[1]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Int(a.diff_ms(b)))
        }
        StdId::TimeInstantFormatUtc => {
            let i = get_instant(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, { Ok(Value::Str(i.format_utc()?)) })
        }
        StdId::TimeDateTimeNow => {
            let d = DateTime::new(now_ms(), 0).unwrap_or(DateTime {
                ms: 0,
                offset_min: 0,
            });
            Ok(Value::Time(Rc::new(TimeValue::DateTime(d))))
        }
        StdId::TimeDateTimeFromMs => {
            let ms = so(name, &args[0], 0, span)?;
            let off = so(name, &args[1], 1, span)?;
            thoi!(name, {
                Ok(ok_t(TimeValue::DateTime(DateTime::new(ms, off)?)))
            })
        }
        StdId::TimeDateTimeParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            thoi!(name, { Ok(ok_t(TimeValue::DateTime(DateTime::parse(s)?))) })
        }
        StdId::TimeDateTimeFormat => {
            let d = get_datetime(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, { Ok(Value::Str(d.format()?)) })
        }
        StdId::TimeDateTimeInstant => {
            let d = get_datetime(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Time(Rc::new(TimeValue::Instant(d.instant()))))
        }
        StdId::TimeDateTimeMs => {
            let d = get_datetime(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Int(d.epoch_ms()))
        }
        StdId::TimeDateTimeOffset => {
            let d = get_datetime(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Int(d.offset_minutes()))
        }
        StdId::TimeDateTimePlain => {
            let d = get_datetime(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, { Ok(ok_t(TimeValue::PlainDateTime(d.plain()?))) })
        }
        StdId::TimeDateTimeAddMs => {
            let d = get_datetime(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let delta = so(name, &args[1], 1, span)?;
            thoi!(name, { Ok(ok_t(TimeValue::DateTime(d.add_ms(delta)?))) })
        }
        StdId::TimeDateTimeWeekday => {
            let d = get_datetime(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, { Ok(Value::Int(d.weekday()?)) })
        }
        StdId::TimeZoneParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            thoi!(name, { Ok(ok_t(TimeValue::TimeZone(TimeZone::parse(s)?))) })
        }
        StdId::TimeZoneUtc => Ok(Value::Time(Rc::new(TimeValue::TimeZone(TimeZone::Utc)))),
        StdId::TimeZoneFixed => {
            let off = so(name, &args[0], 0, span)?;
            thoi!(name, {
                Ok(ok_t(TimeValue::TimeZone(TimeZone::fixed(off)?)))
            })
        }
        StdId::TimeZoneName => {
            let z = get_timezone(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Str(z.name()))
        }
        StdId::TimeZoneIsFixed => {
            let z = get_timezone(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Bool(z.is_fixed()))
        }
        StdId::TimeZoneOffsetAt => {
            let z = get_timezone(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let i = get_instant(&args[1]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, { Ok(Value::Int(z.offset_minutes(i.ms)?)) })
        }
        StdId::TimeInZone => {
            let i = get_instant(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let z = get_timezone(&args[1]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, {
                Ok(ok_t(TimeValue::ZonedDateTime(ZonedDateTime::new(i.ms, z)?)))
            })
        }
        StdId::TimeZonedFromMs => {
            let ms = so(name, &args[0], 0, span)?;
            let z = get_timezone(&args[1]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, {
                Ok(ok_t(TimeValue::ZonedDateTime(ZonedDateTime::new(ms, z)?)))
            })
        }
        StdId::TimeZonedFromPlain => {
            let pdt = get_pdt(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let z = get_timezone(&args[1]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let policy_s = chuoi(name, &args[2], 2, span)?;
            let policy =
                DstPolicy::parse(policy_s).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, {
                Ok(ok_t(TimeValue::ZonedDateTime(ZonedDateTime::from_plain(
                    pdt, z, policy,
                )?)))
            })
        }
        StdId::TimeZonedInstant => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Time(Rc::new(TimeValue::Instant(z.instant()))))
        }
        StdId::TimeZonedMs => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Int(z.epoch_ms()))
        }
        StdId::TimeZonedZone => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Time(Rc::new(TimeValue::TimeZone(z.zone))))
        }
        StdId::TimeZonedOffset => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Int(z.offset_minutes()))
        }
        StdId::TimeZonedFormat => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, { Ok(Value::Str(z.format()?)) })
        }
        StdId::TimeZonedPlain => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, { Ok(ok_t(TimeValue::PlainDateTime(z.plain()?))) })
        }
        StdId::TimeZonedDateTime => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Time(Rc::new(TimeValue::DateTime(z.to_datetime()))))
        }
        StdId::TimeZonedWithZone => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let tz = get_timezone(&args[1]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, {
                Ok(ok_t(TimeValue::ZonedDateTime(z.with_zone(tz)?)))
            })
        }
        StdId::TimeZonedAddMs => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let d = so(name, &args[1], 1, span)?;
            thoi!(name, { Ok(ok_t(TimeValue::ZonedDateTime(z.add_ms(d)?))) })
        }
        StdId::TimeZonedStartOfDay => {
            let z = get_zoned(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, {
                Ok(ok_t(TimeValue::ZonedDateTime(z.start_of_day()?)))
            })
        }
        StdId::TimeDate => {
            let y = so(name, &args[0], 0, span)?;
            let m = so(name, &args[1], 1, span)?;
            let d = so(name, &args[2], 2, span)?;
            thoi!(name, {
                Ok(ok_t(TimeValue::PlainDate(PlainDate::new(y, m, d)?)))
            })
        }
        StdId::TimeDateParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            thoi!(name, {
                Ok(ok_t(TimeValue::PlainDate(PlainDate::parse(s)?)))
            })
        }
        StdId::TimeDateYear => Ok(Value::Int(i64::from(
            get_date(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .year,
        ))),
        StdId::TimeDateMonth => Ok(Value::Int(i64::from(
            get_date(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .month,
        ))),
        StdId::TimeDateDay => Ok(Value::Int(i64::from(
            get_date(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .day,
        ))),
        StdId::TimeDateWeekday => Ok(Value::Int(
            get_date(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .weekday(),
        )),
        StdId::TimeDateFormat => Ok(Value::Str(
            get_date(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .format(),
        )),
        StdId::TimeDateAddDays => {
            let d = get_date(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let n = so(name, &args[1], 1, span)?;
            thoi!(name, { Ok(ok_t(TimeValue::PlainDate(d.add_days(n)?))) })
        }
        StdId::TimeDateDiffDays => {
            let a = get_date(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let b = get_date(&args[1]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            Ok(Value::Int(a.diff_days(b)))
        }
        StdId::TimePlainTime => {
            let h = so(name, &args[0], 0, span)?;
            let mi = so(name, &args[1], 1, span)?;
            let s = so(name, &args[2], 2, span)?;
            let ms = so(name, &args[3], 3, span)?;
            thoi!(name, {
                Ok(ok_t(TimeValue::PlainTime(PlainTime::new(h, mi, s, ms)?)))
            })
        }
        StdId::TimePlainTimeParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            thoi!(name, {
                Ok(ok_t(TimeValue::PlainTime(PlainTime::parse(s)?)))
            })
        }
        StdId::TimePlainTimeHour => Ok(Value::Int(i64::from(
            get_ptime(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .hour,
        ))),
        StdId::TimePlainTimeMinute => Ok(Value::Int(i64::from(
            get_ptime(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .minute,
        ))),
        StdId::TimePlainTimeSecond => Ok(Value::Int(i64::from(
            get_ptime(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .second,
        ))),
        StdId::TimePlainTimeMs => Ok(Value::Int(i64::from(
            get_ptime(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .milli,
        ))),
        StdId::TimePlainTimeFormat => Ok(Value::Str(
            get_ptime(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .format(),
        )),
        StdId::TimePlainTimeAddMs => {
            let t = get_ptime(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let d = so(name, &args[1], 1, span)?;
            thoi!(name, { Ok(ok_t(TimeValue::PlainTime(t.add_ms(d)?))) })
        }
        StdId::TimePlainDateTime => Ok(Value::Time(Rc::new(TimeValue::PlainDateTime(
            PlainDateTime::new(
                get_date(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?,
                get_ptime(&args[1]).map_err(|e| loi(format!("`{name}`: {e}"), span))?,
            ),
        )))),
        StdId::TimePlainDateTimeParts => {
            let y = so(name, &args[0], 0, span)?;
            let mo = so(name, &args[1], 1, span)?;
            let d = so(name, &args[2], 2, span)?;
            let h = so(name, &args[3], 3, span)?;
            let mi = so(name, &args[4], 4, span)?;
            let s = so(name, &args[5], 5, span)?;
            let ms = so(name, &args[6], 6, span)?;
            thoi!(name, {
                Ok(ok_t(TimeValue::PlainDateTime(PlainDateTime::parts(
                    y, mo, d, h, mi, s, ms,
                )?)))
            })
        }
        StdId::TimePlainDateTimeParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            thoi!(name, {
                Ok(ok_t(TimeValue::PlainDateTime(PlainDateTime::parse(s)?)))
            })
        }
        StdId::TimePlainDateTimeDate => Ok(Value::Time(Rc::new(TimeValue::PlainDate(
            get_pdt(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .date,
        )))),
        StdId::TimePlainDateTimeTime => Ok(Value::Time(Rc::new(TimeValue::PlainTime(
            get_pdt(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .time,
        )))),
        StdId::TimePlainDateTimeWeekday => Ok(Value::Int(
            get_pdt(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .weekday(),
        )),
        StdId::TimePlainDateTimeFormat => Ok(Value::Str(
            get_pdt(&args[0])
                .map_err(|e| loi(format!("`{name}`: {e}"), span))?
                .format(),
        )),
        StdId::TimePlainDateTimeAddMs => {
            let p = get_pdt(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let d = so(name, &args[1], 1, span)?;
            thoi!(name, { Ok(ok_t(TimeValue::PlainDateTime(p.add_ms(d)?))) })
        }
        StdId::TimePlainDateTimeAtOffset => {
            let p = get_pdt(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            let off = so(name, &args[1], 1, span)?;
            thoi!(name, {
                let local = i128::from(p.naive_utc_ms()?);
                let utc = local - i128::from(off) * 60_000;
                if utc < i128::from(vis_core::rfc3339::MIN_UTC_MS)
                    || utc > i128::from(vis_core::rfc3339::MAX_UTC_MS)
                {
                    return Err("mốc UTC ngoài dải năm 0000..=9999".to_string());
                }
                Ok(ok_t(TimeValue::DateTime(DateTime::new(utc as i64, off)?)))
            })
        }
        StdId::TimePlainDateTimeMs => {
            let p = get_pdt(&args[0]).map_err(|e| loi(format!("`{name}`: {e}"), span))?;
            thoi!(name, { Ok(Value::Int(p.naive_utc_ms()?)) })
        }
        StdId::TimePlainDateTimeFromMs => {
            let ms = so(name, &args[0], 0, span)?;
            thoi!(name, {
                Ok(ok_t(TimeValue::PlainDateTime(
                    PlainDateTime::from_naive_utc_ms(ms)?,
                )))
            })
        }
        _ => unreachable!("dispatch::time_types::goi nhận nhầm `{name}`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! val_eq {
        ($a:expr, $b:expr $(,)?) => {{
            let a = $a;
            let b = $b;
            assert!(a.eq_value(&b), "trái: {} | phải: {}", a.show(), b.show());
        }};
    }

    fn ok_inner(v: Value) -> Value {
        match v {
            Value::Enum(e) if e.variant == "Ok" => e.args.as_slice()[0].clone(),
            other => panic!("cần Ok, được {}", other.show()),
        }
    }

    fn err_msg(v: Value) -> String {
        match v {
            Value::Enum(e) if e.variant == "Err" => e.args[0].show(),
            other => panic!("cần Err, được {}", other.show()),
        }
    }

    #[test]
    fn st1393_datetime_va_plain_roundtrip() {
        let sp = Span::new(0, 0);
        let d = ok_inner(
            goi(
                StdId::TimeDateTimeParse,
                &[Value::Str("2026-12-19T14:54:00.123+07:00".into())],
                sp,
            )
            .unwrap(),
        );
        val_eq!(
            ok_inner(goi(StdId::TimeDateTimeFormat, std::slice::from_ref(&d), sp).unwrap()),
            Value::Str("2026-12-19T14:54:00.123+07:00".into())
        );
        let ms = goi(StdId::TimeDateTimeMs, std::slice::from_ref(&d), sp).unwrap();
        val_eq!(ms, Value::Int(1_797_666_840_123));
        let p = ok_inner(goi(StdId::TimeDateTimePlain, std::slice::from_ref(&d), sp).unwrap());
        val_eq!(
            goi(StdId::TimePlainDateTimeFormat, std::slice::from_ref(&p), sp).unwrap(),
            Value::Str("2026-12-19T14:54:00.123".into())
        );
        val_eq!(
            goi(StdId::TimeDateTimeOffset, std::slice::from_ref(&d), sp).unwrap(),
            Value::Int(420)
        );
        val_eq!(
            ok_inner(goi(StdId::TimeDateTimeWeekday, &[d], sp).unwrap()),
            Value::Int(5) // 2026-12-19 là thứ Bảy (0=Mon)
        );
        assert_eq!(
            ok_inner(goi(StdId::TimeDateParse, &[Value::Str("2024-02-29".into())], sp).unwrap())
                .show(),
            "2024-02-29"
        );
        assert!(err_msg(
            goi(
                StdId::TimeDate,
                &[Value::Int(2023), Value::Int(2), Value::Int(29)],
                sp
            )
            .unwrap()
        )
        .contains("time.date"));
        let t = ok_inner(
            goi(
                StdId::TimePlainTime,
                &[
                    Value::Int(23),
                    Value::Int(59),
                    Value::Int(59),
                    Value::Int(900),
                ],
                sp,
            )
            .unwrap(),
        );
        assert_eq!(
            ok_inner(goi(StdId::TimePlainTimeAddMs, &[t, Value::Int(200)], sp).unwrap()).show(),
            "00:00:00.100"
        );
    }

    #[test]
    fn st1393_zone_va_zoned_dst() {
        let sp = Span::new(0, 0);
        let z = ok_inner(goi(StdId::TimeZoneParse, &[Value::Str("+07:00".into())], sp).unwrap());
        val_eq!(
            goi(StdId::TimeZoneName, std::slice::from_ref(&z), sp).unwrap(),
            Value::Str("+07:00".into())
        );
        let inst = ok_inner(
            goi(
                StdId::TimeInstantFromMs,
                &[Value::Int(1_797_666_840_000)],
                sp,
            )
            .unwrap(),
        );
        let zdt = ok_inner(goi(StdId::TimeInZone, &[inst, z.clone()], sp).unwrap());
        val_eq!(
            ok_inner(goi(StdId::TimeZonedFormat, std::slice::from_ref(&zdt), sp).unwrap()),
            Value::Str("2026-12-19T14:54:00.000+07:00".into())
        );
        assert_eq!(
            goi(StdId::TimeZonedZone, &[zdt], sp).unwrap().show(),
            "+07:00"
        );
        let pdt = ok_inner(
            goi(
                StdId::TimePlainDateTimeParse,
                &[Value::Str("2026-12-19T14:54:00".into())],
                sp,
            )
            .unwrap(),
        );
        let zdt2 = ok_inner(
            goi(
                StdId::TimeZonedFromPlain,
                &[pdt, z, Value::Str("reject".into())],
                sp,
            )
            .unwrap(),
        );
        val_eq!(
            goi(StdId::TimeZonedMs, &[zdt2], sp).unwrap(),
            Value::Int(1_797_666_840_000)
        );
        // UTC/fixed chạy mọi nền; IANA chỉ khi có tzdb.
        let tz = ok_inner(
            goi(StdId::TimeZoneParse, &[Value::Str("Asia/Tokyo".into())], sp)
                .unwrap_or(Value::Unit),
        );
        if matches!(tz, Value::Time(_)) {
            let gap = ok_inner(
                goi(
                    StdId::TimePlainDateTimeParse,
                    &[Value::Str("2026-03-08T02:30:00".into())],
                    sp,
                )
                .unwrap(),
            );
            let ny = ok_inner(
                goi(
                    StdId::TimeZoneParse,
                    &[Value::Str("America/New_York".into())],
                    sp,
                )
                .unwrap(),
            );
            assert!(matches!(
                goi(
                    StdId::TimeZonedFromPlain,
                    &[gap.clone(), ny.clone(), Value::Str("reject".into())],
                    sp
                )
                .unwrap(),
                Value::Enum(ref e) if e.variant == "Err"
            ));
            let later = ok_inner(
                goi(
                    StdId::TimeZonedFromPlain,
                    &[gap, ny, Value::Str("later".into())],
                    sp,
                )
                .unwrap(),
            );
            val_eq!(
                ok_inner(goi(StdId::TimeZonedFormat, &[later], sp).unwrap()),
                Value::Str("2026-03-08T03:30:00.000-04:00".into())
            );
        }
    }
}
