// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;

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

fn st1385_ms(s: &str) -> i64 {
    vis_core::rfc3339::parse_rfc3339_ms(s).expect("mốc hợp lệ")
}

#[test]
fn st1385_zone_offset_va_format_zone_tzdb_that_neu_co() {
    if std::env::var_os("VIS_TZDIR").is_some() || std::env::var_os("TZDIR").is_some() {
        return;
    }
    let base = std::path::Path::new("/usr/share/zoneinfo");
    if !base.join("Asia/Tokyo").is_file() || !base.join("America/New_York").is_file() {
        return;
    }
    let sp = Span::new(0, 0);
    let zone = |ms: i64, tz: &str| -> i64 {
        let v = lay_ok(
            goi(
                StdId::TimeZoneOffset,
                &[Value::Int(ms), Value::Str(tz.into())],
                sp,
            )
            .unwrap(),
        );
        match v {
            Value::Int(x) => x,
            other => panic!("phải Int: {}", other.show()),
        }
    };
    let fmt = |ms: i64, tz: &str| -> String {
        let v = lay_ok(
            goi(
                StdId::TimeFormatRfc3339Zone,
                &[Value::Int(ms), Value::Str(tz.into())],
                sp,
            )
            .unwrap(),
        );
        match v {
            Value::Str(s) => s,
            other => panic!("phải Str: {}", other.show()),
        }
    };
    let tokyo_day = st1385_ms("2026-01-15T20:30:00Z");
    assert_eq!(zone(tokyo_day, "Asia/Tokyo"), 540);
    assert_eq!(
        fmt(tokyo_day, "Asia/Tokyo"),
        "2026-01-16T05:30:00.000+09:00"
    );
    let ny_winter = st1385_ms("2026-01-15T12:00:00Z");
    assert_eq!(zone(ny_winter, "America/New_York"), -300);
    assert_eq!(
        fmt(ny_winter, "America/New_York"),
        "2026-01-15T07:00:00.000-05:00"
    );
    let ny_summer = st1385_ms("2026-07-15T12:00:00Z");
    assert_eq!(zone(ny_summer, "America/New_York"), -240);
    assert_eq!(
        fmt(ny_summer, "America/New_York"),
        "2026-07-15T08:00:00.000-04:00"
    );
    let truoc = st1385_ms("2026-03-08T06:59:59Z");
    let sau = st1385_ms("2026-03-08T07:00:00Z");
    assert_eq!(zone(truoc, "America/New_York"), -300);
    assert_eq!(zone(sau, "America/New_York"), -240);
    assert_eq!(
        fmt(truoc, "America/New_York"),
        "2026-03-08T01:59:59.000-05:00"
    );
    assert_eq!(
        fmt(sau, "America/New_York"),
        "2026-03-08T03:00:00.000-04:00"
    );
    let ny_morning = st1385_ms("2026-01-15T02:00:00Z");
    assert_eq!(
        fmt(ny_morning, "America/New_York"),
        "2026-01-14T21:00:00.000-05:00"
    );
    for (m, tz) in [
        (tokyo_day, "Asia/Tokyo"),
        (ny_winter, "America/New_York"),
        (ny_summer, "America/New_York"),
    ] {
        assert_eq!(st1385_ms(&fmt(m, tz)), m, "{tz}");
    }
    assert_eq!(
        fmt(vis_core::rfc3339::MAX_UTC_MS, "UTC"),
        "9999-12-31T23:59:59.999+00:00"
    );
    assert!(lay_err(
        goi(
            StdId::TimeFormatRfc3339Zone,
            &[
                Value::Int(vis_core::rfc3339::MAX_UTC_MS),
                Value::Str("Asia/Tokyo".into()),
            ],
            sp,
        )
        .unwrap()
    )
    .contains("time.format_rfc3339_zone"));
}
