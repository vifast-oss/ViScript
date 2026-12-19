// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1393 (0.14-1, VD-1010)** — bảy kiểu thời gian hạng nhất:
//! `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime`,
//! múi giờ cố định + IANA/DST gap/fold, TOML local date/time, show/eq/cmp/hash và parity
//! interp ≡ VM qua `vis run --no-cache`.

use std::path::Path;
use std::process::Command;

fn chay(cwd: &Path, src: &str, engine: &str, tag: &str) -> (i32, String, String) {
    let p = cwd.join(format!("{tag}.vis"));
    std::fs::write(&p, src).expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn parity(cwd: &Path, src: &str, tag: &str) -> String {
    let i = chay(cwd, src, "--interp", tag);
    let v = chay(cwd, src, "--vm", tag);
    assert_eq!(i, v, "interp ≠ vm cho {tag}\ninterp={i:?}\nvm={v:?}");
    assert_eq!(i.0, 0, "exit khác 0: {i:?}");
    assert_eq!(i.2, "", "stderr phải rỗng: {i:?}");
    i.1
}

const SRC: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/time

fn chay() -> Result[(), Error]:
    let d: DateTime = time.datetime_parse("2026-12-19T14:54:00.123+07:00")?
    print(d.datetime_format()?)
    print(d.datetime_offset())
    print(d.datetime_ms())
    let i: Instant = d.datetime_instant()
    print(i.instant_ms())
    print(i.instant_format_utc()?)
    let z: TimeZone = time.zone("+07:00")?
    print(z.zone_name())
    let zdt: ZonedDateTime = i.in_zone(z)?
    print(zdt.zoned_format()?)
    print(zdt.zoned_offset())
    let p: PlainDateTime = d.datetime_plain()?
    print(p.plain_datetime_format())
    print(p.plain_datetime_weekday())
    let d2: DateTime = p.plain_datetime_at_offset(420)?
    print(d2.datetime_format()?)
    print(d == d2)
    print(d.cmp(d2))
    print(d.hash() == d2.hash())
    let pd: PlainDate = time.date(2024, 2, 29)?
    print(pd.date_format())
    let pd_sau: PlainDate = pd.date_add_days(1)?
    print(pd_sau.date_format())
    let pd_truoc: PlainDate = time.date(2024, 2, 28)?
    print(pd.date_diff_days(pd_truoc))
    let pt: PlainTime = time.plain_time(23, 59, 59, 900)?
    let pt2 = pt.plain_time_add_ms(200)?
    print(pt2.plain_time_format())
    print(pt2.plain_time_ms())
    let u: ZonedDateTime = time.in_zone(i, time.zone_utc())?
    print(u.zoned_format()?)
    let up: PlainDateTime = u.zoned_plain()?
    print(up.plain_datetime_format())
    let z2: TimeZone = time.zone_fixed(-330)?
    print(z2.zone_name())
    print(z2.zone_is_fixed())
    let b: bool = time.datetime_parse("2026-12-19T14:54:00.123+07:00")? == d
    print(b)
    Ok(())

fn main():
    match chay():
        Ok(_): print("time-types-ok")
        Err(e): print("loi: {e}")
"#;

#[test]
fn st1393_time_types_parity_va_method_sugar() {
    let d = super::TamDir::moi("vis-st1393-time");
    let out = parity(&d.0, SRC, "main");
    let mong = "\
2026-12-19T14:54:00.123+07:00
420
1797666840123
1797666840123
2026-12-19T07:54:00.123Z
+07:00
2026-12-19T14:54:00.123+07:00
420
2026-12-19T14:54:00.123
5
2026-12-19T14:54:00.123+07:00
true
0
true
2024-02-29
2024-03-01
1
00:00:00.100
100
2026-12-19T07:54:00.123+00:00
2026-12-19T07:54:00.123
-05:30
true
true
time-types-ok
";
    assert_eq!(out, mong);
}

#[test]
fn st1393_dst_gap_fold_va_toml_local_khi_co_tzdb() {
    let has_tzdb = Path::new("/usr/share/zoneinfo/America/New_York").is_file();
    let d = super::TamDir::moi("vis-st1393-dst");
    let gap_src = if has_tzdb {
        r#"    let ny: TimeZone = time.zone("America/New_York")?
    let gap: PlainDateTime = time.plain_datetime_parse("2026-03-08T02:30:00")?
    match time.zoned_from_plain(gap, ny, "reject"):
        Ok(_): print("gap-bad")
        Err(_): print("gap-reject")
    let l: ZonedDateTime = time.zoned_from_plain(gap, ny, "later")?
    print(l.zoned_format()?)
    let e: ZonedDateTime = time.zoned_from_plain(gap, ny, "earlier")?
    print(e.zoned_format()?)
    let c: ZonedDateTime = time.zoned_from_plain(gap, ny, "compatible")?
    print(c.zoned_format()?)
    let fold: PlainDateTime = time.plain_datetime_parse("2026-11-01T01:30:00")?
    let fe: ZonedDateTime = time.zoned_from_plain(fold, ny, "earlier")?
    let fl: ZonedDateTime = time.zoned_from_plain(fold, ny, "later")?
    print(fe.zoned_format()?)
    print(fl.zoned_format()?)
    print(fl.zoned_ms() - fe.zoned_ms())
"#
    } else {
        "    print(\"no-tzdb\")\n"
    };
    let src = format!(
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/time
use std/toml

fn chay() -> Result[(), Error]:
    match toml.decode("d = 1979-05-27\nt = 07:32:00\ndt = 1979-05-27 07:32:00.123\n"):
        Ok(v):
            match toml.encode(v):
                Ok(out): print(out)
                Err(e): print("encode-err")
        Err(e): print("decode-err")
{gap_src}    Ok(())

fn main():
    match chay():
        Ok(_): print("dst-toml-ok")
        Err(e): print("loi: {{e}}")
"#
    );
    let out = parity(&d.0, &src, "dst");
    assert!(out.contains("d = 1979-05-27\n"), "{out}");
    assert!(out.contains("t = 07:32:00\n"), "{out}");
    assert!(out.contains("dt = 1979-05-27T07:32:00.123\n"), "{out}");
    assert!(out.ends_with("dst-toml-ok\n"), "{out}");
    if has_tzdb {
        for s in [
            "gap-reject\n",
            "2026-03-08T03:30:00.000-04:00\n",
            "2026-03-08T01:30:00.000-05:00\n",
            "2026-11-01T01:30:00.000-04:00\n",
            "2026-11-01T01:30:00.000-05:00\n",
            "3600000\n",
        ] {
            assert!(out.contains(s), "thiếu {s:?} trong:\n{out}");
        }
    }
}

#[test]
fn st1393_chan_kieu_va_arity() {
    let d = super::TamDir::moi("vis-st1393-err");
    let bad = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/time
fn main():
    let x: Instant = "abc"
"#;
    let (code, _out, err) = chay(&d.0, bad, "--interp", "bad");
    assert_ne!(code, 0);
    assert!(err.contains("VS0412"), "{err}");
    let bad2 = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/time
fn main():
    let z: TimeZone = time.zone("+07:00")?
"#;
    let (code2, _out2, err2) = chay(&d.0, bad2, "--interp", "bad2");
    assert_ne!(code2, 0);
    assert!(err2.contains("VS0501") || err2.contains("VS0412"), "{err2}");
}
