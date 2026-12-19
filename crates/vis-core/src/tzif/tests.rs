// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;

fn ts(y: i64, m: i64, d: i64, h: i64, mi: i64, s: i64) -> i64 {
    days_from_civil(y, m, d) * 86_400 + h * 3600 + mi * 60 + s
}

fn charcnt(types: &[(i32, bool, &str)]) -> usize {
    types.iter().map(|(_, _, n)| n.len() + 1).sum()
}

fn build_header(version: u8, timecnt: usize, typecnt: usize, charcnt: usize) -> Vec<u8> {
    let mut h = Vec::with_capacity(44);
    h.extend_from_slice(b"TZif");
    h.push(version);
    h.extend_from_slice(&[0u8; 15]);
    for v in [0usize, 0, 0, timecnt, typecnt, charcnt] {
        h.extend_from_slice(&(v as u32).to_be_bytes());
    }
    h
}

fn build_block(tsize: usize, transitions: &[(i64, u8)], types: &[(i32, bool, &str)]) -> Vec<u8> {
    let mut chars = Vec::new();
    let mut abbr = Vec::new();
    for &(_, _, name) in types {
        abbr.push(chars.len() as u8);
        chars.extend_from_slice(name.as_bytes());
        chars.push(0);
    }
    let mut out = Vec::new();
    for &(t, _) in transitions {
        if tsize == 4 {
            out.extend_from_slice(&(t as i32).to_be_bytes());
        } else {
            out.extend_from_slice(&t.to_be_bytes());
        }
    }
    for &(_, idx) in transitions {
        out.push(idx);
    }
    for (i, &(off, dst, _)) in types.iter().enumerate() {
        out.extend_from_slice(&off.to_be_bytes());
        out.push(u8::from(dst));
        out.push(abbr[i]);
    }
    out.extend_from_slice(&chars);
    out
}

fn build_v1(transitions: &[(i64, u8)], types: &[(i32, bool, &str)]) -> Vec<u8> {
    let mut out = build_header(0, transitions.len(), types.len(), charcnt(types));
    out.extend_from_slice(&build_block(4, transitions, types));
    out
}

fn build_v2(
    tr1: &[(i64, u8)],
    types1: &[(i32, bool, &str)],
    tr2: &[(i64, u8)],
    types2: &[(i32, bool, &str)],
    footer: &str,
) -> Vec<u8> {
    let mut out = build_header(b'2', tr1.len(), types1.len(), charcnt(types1));
    out.extend_from_slice(&build_block(4, tr1, types1));
    out.extend_from_slice(&build_header(
        b'2',
        tr2.len(),
        types2.len(),
        charcnt(types2),
    ));
    out.extend_from_slice(&build_block(8, tr2, types2));
    out.push(b'\n');
    out.extend_from_slice(footer.as_bytes());
    out.push(b'\n');
    out
}

fn build_simple_v2(
    transitions: &[(i64, u8)],
    types: &[(i32, bool, &str)],
    footer: &str,
) -> Vec<u8> {
    build_v2(transitions, types, transitions, types, footer)
}

fn fixture_zone(footer: &str) -> Tzif {
    let data = build_simple_v2(&[], &[(-18000, false, "EST")], footer);
    parse_tzif(&data).expect("fixture v2 hợp lệ")
}

#[test]
fn v1_dung_khoi_32_bit_va_kieu_0_truoc_transition_dau() {
    let data = build_v1(
        &[(10, 1), (20, 0)],
        &[(3600, false, "AAA"), (7200, false, "BBB")],
    );
    let z = parse_tzif(&data).unwrap();
    assert_eq!(z.offset_seconds_at(0), 3600);
    assert_eq!(z.offset_seconds_at(9), 3600);
    assert_eq!(z.offset_seconds_at(10), 7200);
    assert_eq!(z.offset_seconds_at(19), 7200);
    assert_eq!(z.offset_seconds_at(20), 3600);
    assert_eq!(z.offset_seconds_at(i64::MAX), 3600);
    assert_eq!(z.offset_seconds_at(i64::MIN), 3600);
}

#[test]
fn v2_uu_tien_khoi_64_bit_va_footer() {
    let data = build_v2(
        &[(10, 1)],
        &[(3600, false, "OLD"), (7200, false, "OLD2")],
        &[(10, 1), (2_000_000_000, 0)],
        &[(3600, false, "OLD"), (10800, false, "NEW")],
        "NEW-3",
    );
    let z = parse_tzif(&data).unwrap();
    assert_eq!(z.offset_seconds_at(0), 3600);
    assert_eq!(z.offset_seconds_at(100), 10800, "phải dùng khối 64-bit");
    assert_eq!(z.offset_seconds_at(2_000_000_000), 3600);
    assert_eq!(
        z.offset_seconds_at(3_000_000_000),
        10800,
        "sau transition cuối dùng footer POSIX"
    );
}

#[test]
fn v3_cung_doc_khoi_64_bit_nhu_v2() {
    let mut data = build_simple_v2(&[], &[(32400, false, "JST")], "JST-9");
    // `build_simple_v2` không có transition, typecnt=1 (6 byte) + "JST\0" (4 byte) ⇒ header 2 ở 54.
    data[4] = b'3';
    data[54 + 4] = b'3';
    let z = parse_tzif(&data).unwrap();
    assert_eq!(z.offset_seconds_at(ts(2026, 1, 15, 12, 0, 0)), 32400);
}

#[test]
fn footer_new_york_co_dst_va_bien_gio() {
    let z = fixture_zone("EST5EDT,M3.2.0,M11.1.0");
    let winter = ts(2026, 1, 15, 12, 0, 0);
    let summer = ts(2026, 7, 15, 12, 0, 0);
    assert_eq!(z.offset_seconds_at(winter), -18000);
    assert_eq!(z.offset_seconds_at(summer), -14400);
    assert_eq!(z.offset_seconds_at(ts(2026, 3, 8, 6, 59, 59)), -18000);
    assert_eq!(z.offset_seconds_at(ts(2026, 3, 8, 7, 0, 0)), -14400);
    assert_eq!(z.offset_seconds_at(ts(2026, 11, 1, 5, 59, 59)), -14400);
    assert_eq!(z.offset_seconds_at(ts(2026, 11, 1, 6, 0, 0)), -18000);
    assert_eq!(z.offset_seconds_at(ts(2040, 1, 15, 12, 0, 0)), -18000);
    assert_eq!(z.offset_seconds_at(ts(2040, 7, 15, 12, 0, 0)), -14400);
    // `seconds_to_minutes` cắt phần giây lẻ của LMT (chia nguyên về 0).
    assert_eq!(seconds_to_minutes(-17762), -296);
    assert_eq!(seconds_to_minutes(33539), 558);
    assert_eq!(seconds_to_minutes(32400), 540);
    assert_eq!(seconds_to_minutes(-18000), -300);
}

#[test]
fn footer_london_tokyo_etc_va_nam_ban_cau() {
    let london = fixture_zone("GMT0BST,M3.5.0/1,M10.5.0");
    assert_eq!(london.offset_seconds_at(ts(2026, 1, 15, 12, 0, 0)), 0);
    assert_eq!(london.offset_seconds_at(ts(2026, 7, 15, 12, 0, 0)), 3600);
    assert_eq!(london.offset_seconds_at(ts(2026, 3, 29, 0, 59, 59)), 0);
    assert_eq!(london.offset_seconds_at(ts(2026, 3, 29, 1, 0, 0)), 3600);
    assert_eq!(london.offset_seconds_at(ts(2026, 10, 25, 0, 59, 59)), 3600);
    assert_eq!(london.offset_seconds_at(ts(2026, 10, 25, 1, 0, 0)), 0);

    let tokyo = fixture_zone("JST-9");
    assert_eq!(tokyo.offset_seconds_at(ts(2026, 1, 15, 12, 0, 0)), 32400);
    assert_eq!(tokyo.offset_seconds_at(ts(2099, 12, 31, 23, 0, 0)), 32400);

    let etc = fixture_zone("<-07>7");
    assert_eq!(etc.offset_seconds_at(ts(2026, 1, 15, 12, 0, 0)), -25200);
    let utc = fixture_zone("UTC0");
    assert_eq!(utc.offset_seconds_at(ts(2026, 1, 15, 12, 0, 0)), 0);

    let sydney = fixture_zone("AEST-10AEDT,M10.1.0,M4.1.0/3");
    assert_eq!(sydney.offset_seconds_at(ts(2026, 1, 15, 0, 0, 0)), 39600);
    assert_eq!(sydney.offset_seconds_at(ts(2026, 7, 15, 0, 0, 0)), 36000);
    // 2026-04-05 03:00 giờ DST (+11) = 2026-04-04 16:00 UTC.
    assert_eq!(sydney.offset_seconds_at(ts(2026, 4, 4, 15, 59, 59)), 39600);
    assert_eq!(sydney.offset_seconds_at(ts(2026, 4, 4, 16, 0, 0)), 36000);
}

#[test]
fn footer_julian_j60_va_n0_tinh_nhuan() {
    let j60 = fixture_zone("XST3XDT,J60/2,J300/2");
    // Năm nhuận 2024: J60 = 01/03, 02:00 giờ chuẩn (UTC-3) = 05:00 UTC.
    assert_eq!(j60.offset_seconds_at(ts(2024, 3, 1, 4, 59, 59)), -10800);
    assert_eq!(j60.offset_seconds_at(ts(2024, 3, 1, 5, 0, 0)), -7200);
    // Năm thường 2025: J60 = 01/03 luôn.
    assert_eq!(j60.offset_seconds_at(ts(2025, 3, 1, 4, 59, 59)), -10800);
    assert_eq!(j60.offset_seconds_at(ts(2025, 3, 1, 5, 0, 0)), -7200);

    let n59 = fixture_zone("XST3XDT,59/2,300/2");
    // Năm nhuận: n59 = 29/02, 05:00 UTC.
    assert_eq!(n59.offset_seconds_at(ts(2024, 2, 29, 4, 59, 59)), -10800);
    assert_eq!(n59.offset_seconds_at(ts(2024, 2, 29, 5, 0, 0)), -7200);
    // Năm thường: n59 = 01/03, 05:00 UTC.
    assert_eq!(n59.offset_seconds_at(ts(2025, 3, 1, 4, 59, 59)), -10800);
    assert_eq!(n59.offset_seconds_at(ts(2025, 3, 1, 5, 0, 0)), -7200);

    // Footer không hỗ trợ (DST thiếu luật) ⇒ fallback kiểu transition cuối.
    let data = build_simple_v2(
        &[(10, 1)],
        &[(3600, false, "AAA"), (7200, false, "BBB")],
        "ABC0DEF",
    );
    let z = parse_tzif(&data).unwrap();
    assert!(z.footer.is_none());
    assert_eq!(z.offset_seconds_at(100), 7200);
}

#[test]
fn parse_tzif_hong_va_cat_cut_deu_err() {
    for bad in [
        &b""[..],
        &b"TZif"[..],
        &b"XXXX0000000000000000000000000000000000000000"[..],
    ] {
        assert!(parse_tzif(bad).is_err());
    }
    let ok = build_v1(&[(0, 1)], &[(3600, false, "AAA"), (7200, false, "BBB")]);
    for cut in [0, 1, 4, 20, 43, 44, 45, 50, ok.len() - 1] {
        assert!(parse_tzif(&ok[..cut]).is_err(), "cắt {cut} phải Err");
    }
    let mut x = ok.clone();
    x[0] = b'X';
    assert!(parse_tzif(&x).is_err());
    let mut x = ok.clone();
    x[4] = b'9';
    assert!(parse_tzif(&x).is_err());
    let mut x = ok.clone();
    x[32..36].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(parse_tzif(&x).is_err(), "timecnt khổng lồ phải Err");
    let mut x = ok.clone();
    x[36..40].copy_from_slice(&0u32.to_be_bytes());
    assert!(parse_tzif(&x).is_err(), "typecnt=0 phải Err");
    let mut x = ok.clone();
    x[40..44].copy_from_slice(&0u32.to_be_bytes());
    assert!(parse_tzif(&x).is_err(), "charcnt=0 phải Err");

    // ttinfo hỏng: utoff ngoài biên, isdst lạ, abbrind ngoài bảng, thiếu NUL.
    let small = build_v1(&[(0, 0)], &[(3600, false, "AAA")]);
    // Header 44 + transition 4 + chỉ số 1 = ttinfo bắt đầu ở 49.
    let mut x = small.clone();
    x[49..53].copy_from_slice(&i32::MAX.to_be_bytes());
    assert!(parse_tzif(&x).is_err());
    let mut x = small.clone();
    x[53] = 2;
    assert!(parse_tzif(&x).is_err());
    let mut x = small.clone();
    x[54] = 99;
    assert!(parse_tzif(&x).is_err());
    let mut x = small.clone();
    x[55..59].copy_from_slice(b"AAAA");
    assert!(parse_tzif(&x).is_err());

    // Chỉ số type ngoài biên.
    let bad_type = build_v1(&[(10, 9)], &[(3600, false, "AAA")]);
    assert!(parse_tzif(&bad_type).is_err());
    // Transition không tăng dần.
    let unsorted = build_v1(&[(20, 0), (10, 0)], &[(3600, false, "AAA")]);
    assert!(parse_tzif(&unsorted).is_err());

    // v2 thiếu footer / footer hỏng / dữ liệu thừa.
    let v2 = build_simple_v2(&[], &[(3600, false, "AAA")], "AAA0");
    assert!(parse_tzif(&v2).is_ok());
    assert!(parse_tzif(&v2[..v2.len() - 1]).is_err());
    let mut no_footer = v2.clone();
    no_footer.pop();
    no_footer.pop();
    assert!(parse_tzif(&no_footer).is_err());
    let mut extra = v2.clone();
    extra.push(b'x');
    assert!(parse_tzif(&extra).is_err());
    let mut bad_utf8 = build_simple_v2(&[], &[(3600, false, "AAA")], "AAA0");
    let n = bad_utf8.len();
    bad_utf8[n - 2] = 0xff;
    assert!(parse_tzif(&bad_utf8).is_err());
    let mut bad_second = v2.clone();
    // Header thứ hai bắt đầu sau header 44 + block v1 (typecnt 1 => 6 + char 4 = 10).
    let h2 = 44 + 6 + 4;
    bad_second[h2 + 4] = b'0';
    assert!(parse_tzif(&bad_second).is_err());
}

#[test]
fn validate_tz_name_chan_traversal_va_ky_tu_la() {
    for good in [
        "Asia/Tokyo",
        "America/New_York",
        "Europe/London",
        "Etc/GMT+7",
        "America/Argentina/Buenos_Aires",
        "UTC",
        "utc",
    ] {
        assert!(validate_tz_name(good).is_ok(), "phải nhận {good}");
    }
    let deep = (0..20).map(|_| "a").collect::<Vec<_>>().join("/");
    let long = "a".repeat(256);
    for bad in [
        "",
        " ",
        "../etc/passwd",
        "/etc/passwd",
        "etc/../passwd",
        "Asia//Tokyo",
        "Asia/",
        "/Asia/Tokyo",
        "Asia\\Tokyo",
        "Asia Tokyo",
        "Asia/Tokyo\0",
        "Asia/Tôkyô",
        "Asia/./Tokyo",
        ".",
        "..",
        deep.as_str(),
        long.as_str(),
    ] {
        assert!(validate_tz_name(bad).is_err(), "phải từ chối {bad:?}");
    }
    assert!(zone_offset_minutes(0, "../etc/passwd").is_err());
    assert!(zone_offset_minutes(0, "").is_err());
    assert!(zone_offset_minutes(0, "Asia/Tokyo\0").is_err());
    assert_eq!(zone_offset_minutes(0, "UTC"), Ok(0));
    assert_eq!(zone_offset_minutes(0, "utc"), Ok(0));
    assert_eq!(zone_offset_minutes(i64::MAX, "UTC"), Ok(0));
    assert_eq!(zone_offset_minutes(i64::MIN, "UTC"), Ok(0));
    assert!(zone_offset_minutes(0, "Khong/CoZoneNay").is_err());
}

struct Tam(PathBuf);

impl Tam {
    fn moi(tag: &str) -> Self {
        let d = std::env::temp_dir().join(format!(
            "vis-tzif-test-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Self(d)
    }
    fn ghi(&self, rel: &str, bytes: &[u8]) {
        let p = self.0.join(rel);
        if let Some(cha) = p.parent() {
            std::fs::create_dir_all(cha).unwrap();
        }
        std::fs::write(p, bytes).unwrap();
    }
}

impl Drop for Tam {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn provider_doc_ro_cay_fixture_va_chan_symlink() {
    let t = Tam::moi("root");
    let tokyo = build_simple_v2(&[], &[(32400, false, "JST")], "JST-9");
    t.ghi("Asia/Tokyo", &tokyo);
    let ny_ts = ts(2026, 3, 8, 7, 0, 0);
    let ny_trans = [
        (ts(2026, 3, 8, 7, 0, 0), 1u8),
        (ts(2026, 11, 1, 6, 0, 0), 0u8),
    ];
    let ny_types = [(-18000, false, "EST"), (-14400, true, "EDT")];
    let ny = build_simple_v2(&ny_trans, &ny_types, "EST5EDT,M3.2.0,M11.1.0");
    t.ghi("America/New_York", &ny);

    let ms = ts(2026, 1, 15, 12, 0, 0) * 1000;
    assert!(validate_tz_name("Asia/Tokyo").is_ok());
    assert_eq!(offset_in_root(&t.0, ms, "Asia/Tokyo"), Ok(540));
    assert_eq!(
        offset_in_root(&t.0, ts(2026, 1, 15, 12, 0, 0) * 1000, "America/New_York"),
        Ok(-300)
    );
    assert_eq!(
        offset_in_root(&t.0, ts(2026, 7, 15, 12, 0, 0) * 1000, "America/New_York"),
        Ok(-240)
    );
    // Mốc ms sát transition: trước 1 ms vẫn giờ chuẩn, đúng mốc sang giờ hè.
    let tran_ms = ny_ts * 1000;
    assert_eq!(
        offset_in_root(&t.0, tran_ms - 1, "America/New_York"),
        Ok(-300)
    );
    assert_eq!(offset_in_root(&t.0, tran_ms, "America/New_York"), Ok(-240));
    assert!(offset_in_root(&t.0, i64::MAX, "America/New_York").is_ok());
    assert!(offset_in_root(&t.0, i64::MIN, "America/New_York").is_ok());
    assert!(offset_in_root(&t.0, 0, "Khong/Co").is_err());

    // Tệp > 1 MiB bị từ chối trước khi parse.
    let lon = vec![0u8; MAX_TZIF_BYTES + 1];
    t.ghi("Qua/Lon", &lon);
    let e = offset_in_root(&t.0, 0, "Qua/Lon").unwrap_err();
    assert!(e.contains("vượt trần"), "{e}");

    #[cfg(unix)]
    {
        let outside = Tam::moi("outside");
        outside.ghi("Asia/Tokyo", &tokyo);
        let link = t.0.join("Thoat");
        std::os::unix::fs::symlink(outside.0.join("Asia/Tokyo"), &link).unwrap();
        let e = offset_in_root(&t.0, 0, "Thoat").unwrap_err();
        assert!(e.contains("thoát khỏi"), "{e}");
        let link_in = t.0.join("Alias");
        std::os::unix::fs::symlink(t.0.join("Asia/Tokyo"), &link_in).unwrap();
        assert_eq!(
            offset_in_root(&t.0, ms, "Alias"),
            Ok(540),
            "symlink nội bộ gốc tzdb được phép sau canonicalize"
        );
    }
}

#[test]
fn doc_tzdb_he_thong_neu_co() {
    if std::env::var_os("VIS_TZDIR").is_some() || std::env::var_os("TZDIR").is_some() {
        return;
    }
    let base = Path::new(DEFAULT_TZDIR);
    let ms = |y, m, d, h, mi, s| ts(y, m, d, h, mi, s) * 1000;
    if base.join("Asia/Tokyo").is_file() {
        assert_eq!(
            zone_offset_minutes(ms(2026, 1, 15, 12, 0, 0), "Asia/Tokyo"),
            Ok(540)
        );
        assert_eq!(
            zone_offset_minutes(ms(2026, 7, 15, 12, 0, 0), "Asia/Tokyo"),
            Ok(540)
        );
    }
    if base.join("America/New_York").is_file() {
        assert_eq!(
            zone_offset_minutes(ms(2026, 1, 15, 12, 0, 0), "America/New_York"),
            Ok(-300)
        );
        assert_eq!(
            zone_offset_minutes(ms(2026, 7, 15, 12, 0, 0), "America/New_York"),
            Ok(-240)
        );
        assert_eq!(
            zone_offset_minutes(ms(2026, 3, 8, 6, 59, 59), "America/New_York"),
            Ok(-300)
        );
        assert_eq!(
            zone_offset_minutes(ms(2026, 3, 8, 7, 0, 0), "America/New_York"),
            Ok(-240)
        );
    }
    if base.join("Europe/London").is_file() {
        assert_eq!(
            zone_offset_minutes(ms(2026, 1, 15, 12, 0, 0), "Europe/London"),
            Ok(0)
        );
        assert_eq!(
            zone_offset_minutes(ms(2026, 7, 15, 12, 0, 0), "Europe/London"),
            Ok(60)
        );
    }
    if base.join("Etc/GMT+7").is_file() {
        assert_eq!(
            zone_offset_minutes(ms(2026, 1, 15, 12, 0, 0), "Etc/GMT+7"),
            Ok(-420)
        );
    }
}
