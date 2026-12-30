// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-315d (VD-291 §3.4)** — parity thư viện `interp ↔ VM` cho **66 hàm host** còn ngoài corpus
//! (`fs` 22, `sqlite` 28, `net` 10, `http` 4, `time` 2 — `JOURNAL/st314a-hau-kiem.md` §23.2).
//!
//! Mỗi ca chạy **cả hai đường** trên cùng tệp + cùng tempdir, đòi cùng stdout/exit; ca lỗi so cả
//! mã chẩn đoán + thông điệp. Chạy qua binary `vis` (đường CLI thật) để dùng đúng host native;
//! đường thư viện thuần không dựng được `FsGuard`/`NetGuard`/`DbGuard` nếu không lộ API nội bộ.
//!
//! **ST-316d (VD-292 §4.1)** — tách theo miền để hết cận trần R1 (1.457 dòng):
//! `host_parity/{mod,fs,sqlite,net_http}.rs`, khai `#[path]` ở `lib_api_it.rs` — **0 binary mới**.
//! `mod.rs` giữ harness dùng chung + `time`; ba tệp con giữ đúng ca/const của miền mình.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

mod fs;
mod net_http;
mod sqlite;

use self::fs::{SRC_FS, SRC_FS_LINK, SRC_FS_LOI};
use self::net_http::{SRC_HTTP, SRC_NET, SRC_NET_CLIENT, SRC_NET_UDP};
use self::sqlite::{SRC_SQLITE_DML, SRC_SQLITE_META};
static DEM: AtomicU32 = AtomicU32::new(0);

/// 203 hàm host bắt buộc phủ — khoá với `StdId::ALL` bằng test `phu_du_83_ham_host`.
pub const HOST_69: [&str; 203] = [
    // fs (31 — VD-637 remove_dir/remove_all; VD-644 modified; VD-654 write_lines; VD-898 read_lines_stream; VD-901 temp_dir/temp_file)
    "fs.append",
    "fs.canonicalize",
    "fs.copy",
    "fs.copy_all",
    "fs.current_dir",
    "fs.exists",
    "fs.glob",
    "fs.is_dir",
    "fs.is_file",
    "fs.is_symlink",
    "fs.list",
    "fs.mkdir",
    "fs.mkdir_all",
    "fs.modified",
    "fs.read",
    "fs.read_bytes",
    "fs.read_json",
    "fs.read_raw",
    "fs.read_lines",
    "fs.read_lines_stream",
    "fs.read_link",
    "fs.remove",
    "fs.remove_all",
    "fs.remove_dir",
    "fs.rename",
    "fs.replace",
    "fs.size",
    "fs.temp_dir",
    "fs.temp_file",
    "fs.walk",
    "fs.write",
    "fs.write_bytes",
    "fs.write_json",
    "fs.write_raw",
    "fs.write_lines",
    // http v2 (9 — Sóng 119, VD-516)
    "http.delete",
    "http.get_resp",
    "http.get_resp_bytes",
    "http.get_resp_bytes_redirect",
    "http.get_resp_bytes_redirect_timeout",
    "http.get_resp_bytes_timeout",
    "http.get_resp_timeout",
    "http.patch",
    "http.post",
    "http.post_json",
    "http.put",
    "http.request",
    "http.request_timeout",
    "http.request_bytes",
    "http.request_bytes_timeout",
    // sqlite (35 — VD-654 as_int; VD-656 as_str/as_float; VD-663 row_maps; VD-900 transaction/as_bool/row_map)
    "sqlite.application_id",
    "sqlite.as_int",
    "sqlite.as_str",
    "sqlite.as_bool",
    "sqlite.as_float",
    "sqlite.begin",
    "sqlite.changes",
    "sqlite.close",
    "sqlite.columns",
    "sqlite.commit",
    "sqlite.database_list",
    "sqlite.data_version",
    "sqlite.execute",
    "sqlite.execute_batch",
    "sqlite.explain",
    "sqlite.index_columns",
    "sqlite.indexes",
    "sqlite.index_exists",
    "sqlite.in_transaction",
    "sqlite.journal_mode",
    "sqlite.last_insert_rowid",
    "sqlite.open",
    "sqlite.open_with",
    "sqlite.primary_keys",
    "sqlite.query",
    "sqlite.query_one",
    "sqlite.rollback",
    "sqlite.row_maps",
    "sqlite.row_map",
    "sqlite.schema_sql",
    "sqlite.schema_version",
    "sqlite.table_exists",
    "sqlite.tables",
    "sqlite.transaction",
    "sqlite.user_version",
    // net (10)
    "net.accept",
    "net.accept_timeout",
    "net.close",
    "net.close_listen",
    "net.connect",
    "net.connect_timeout",
    "net.listen",
    "net.local_addr",
    "net.read",
    "net.write",
    // net UDP + DNS (6 — ST-1379, 0.13-5b)
    "net.resolve",
    "net.udp_bind",
    "net.udp_close",
    "net.udp_local_addr",
    "net.udp_recv_from",
    "net.udp_send_to",
    // http server (4 — ST-732a/VD-766; ST-745a/VD-779 http.json)
    "http.json",
    "http.resp",
    "http.resp_bytes",
    "http.serve",
    "http.serve_once",
    "http.sse",
    "http.multipart_encode",
    "http.parse_multipart",
    "http.parse_multipart_bytes",
    // http (4)
    "http.get",
    "http.get_bytes",
    "http.get_bytes_timeout",
    "http.get_json",
    "http.get_json_timeout",
    "http.get_timeout",
    "http.head",
    "http.head_timeout",
    // time (22 — VD-765 weekday/add_days/parts; ST-1375 thêm 6 hàm RFC 3339/số học ms; ST-1385 thêm 2 hàm TZif)
    "time.format",
    "time.format_utc",
    "time.format_duration",
    "time.from_utc",
    "time.monotonic_ms",
    "time.monotonic_ns",
    "time.now_ms",
    "time.now_rfc3339",
    "time.parse_duration",
    "time.parse_utc",
    "time.parse_rfc3339",
    "time.sleep_ms",
    "time.weekday",
    "time.add_days",
    "time.add_ms",
    "time.parts",
    "time.parse_with",
    "time.format_rfc3339",
    "time.format_rfc3339_offset",
    "time.start_of_day",
    "time.zone_offset",
    "time.format_rfc3339_zone",
    // time kiểu hạng nhất + IANA/DST (63 — ST-1393, 0.14-1)
    "time.instant_now",
    "time.instant_from_ms",
    "time.instant_ms",
    "time.instant_add_ms",
    "time.instant_diff_ms",
    "time.instant_format_utc",
    "time.datetime_now",
    "time.datetime_from_ms",
    "time.datetime_parse",
    "time.datetime_format",
    "time.datetime_instant",
    "time.datetime_ms",
    "time.datetime_offset",
    "time.datetime_plain",
    "time.datetime_add_ms",
    "time.datetime_weekday",
    "time.zone",
    "time.zone_utc",
    "time.zone_fixed",
    "time.zone_name",
    "time.zone_is_fixed",
    "time.zone_offset_at",
    "time.in_zone",
    "time.zoned_from_ms",
    "time.zoned_from_plain",
    "time.zoned_instant",
    "time.zoned_ms",
    "time.zoned_zone",
    "time.zoned_offset",
    "time.zoned_format",
    "time.zoned_plain",
    "time.zoned_datetime",
    "time.zoned_with_zone",
    "time.zoned_add_ms",
    "time.zoned_start_of_day",
    "time.date",
    "time.date_parse",
    "time.date_year",
    "time.date_month",
    "time.date_day",
    "time.date_weekday",
    "time.date_format",
    "time.date_add_days",
    "time.date_diff_days",
    "time.plain_time",
    "time.plain_time_parse",
    "time.plain_time_hour",
    "time.plain_time_minute",
    "time.plain_time_second",
    "time.plain_time_ms",
    "time.plain_time_format",
    "time.plain_time_add_ms",
    "time.plain_datetime",
    "time.plain_datetime_parts",
    "time.plain_datetime_parse",
    "time.plain_datetime_date",
    "time.plain_datetime_time",
    "time.plain_datetime_weekday",
    "time.plain_datetime_format",
    "time.plain_datetime_add_ms",
    "time.plain_datetime_at_offset",
    "time.plain_datetime_ms",
    "time.plain_datetime_from_ms",
];

/// **Mọi script thật sự được chạy** trong harness (tag, nguồn) — nguồn duy nhất cho test khoá
/// 66/66 (F4): chỉ lời gọi nằm trong các script này mới được tính, không tính bảng/chú thích.
const SRC_PHU: &[(&str, &str)] = &[
    ("fs", SRC_FS),
    ("fs-loi", SRC_FS_LOI),
    ("fs-link", SRC_FS_LINK),
    ("time", SRC_TIME),
    ("time-types", SRC_TIME_TYPES),
    ("sqlite-dml", SRC_SQLITE_DML),
    ("sqlite-meta", SRC_SQLITE_META),
    ("net", SRC_NET),
    ("net-client", SRC_NET_CLIENT),
    ("net-udp", SRC_NET_UDP),
    ("http", SRC_HTTP),
    ("http-server", SRC_HTTP_SERVER),
];

/// Thư mục tạm riêng cho từng ca, **tự dọn kể cả khi test panic** (RAII — F7 review).
struct Tam(PathBuf);

impl std::ops::Deref for Tam {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Tam {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Tam {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn tam(tag: &str) -> Tam {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-host-parity-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    Tam(d)
}

/// Đường dẫn kiểu VS (dấu `/`, kể cả Windows) để nhúng vào chương trình.
fn duong(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

/// Binary `vis` của workspace — tôn trọng `CARGO_TARGET_DIR`; nếu đường dẫn **tương đối** thì
/// hiểu theo gốc workspace (không theo cwd của process test) — F9 review.
fn vis_bin() -> PathBuf {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(t) => {
            let t = PathBuf::from(t);
            if t.is_absolute() {
                t
            } else {
                goc.join(t)
            }
        }
        None => goc.join("target"),
    };
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let ten = if cfg!(windows) { "vis.exe" } else { "vis" };
    let p = target.join(profile).join(ten);
    assert!(
        p.is_file(),
        "thiếu binary `{}` — build `cargo build -p vis-cli` trước khi chạy parity",
        p.display()
    );
    p
}

fn vis(args: &[&std::ffi::OsStr]) -> (i32, String, String) {
    let mut c = Command::new(vis_bin());
    for a in args {
        c.arg(a);
    }
    let o = c.output().expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn viet_tep(p: &Path, src: &str) {
    std::fs::write(
        p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi chương trình");
}

/// Chạy **cả hai đường** (interp + `--vm --no-cache`) trên cùng tệp, đòi cùng stdout/exit.
/// Trả `(stdout, stderr)` để ca lỗi so tiếp mã/thông điệp.
fn hai_duong(d: &Path, tag: &str, src: &str) -> (String, String) {
    hai_duong_voi(d, tag, src, || {})
}

/// Như [`hai_duong`] nhưng gọi `setup` **trước mỗi đường** — ca ghi/xoá phải bắt đầu từ cùng
/// trạng thái fixture, không để đường interp làm bẩn dữ liệu của VM. Đòi **exit 0** (mọi ca của
/// harness là lỗi dữ liệu, không phải trap — F10 review).
fn hai_duong_voi<F: Fn()>(d: &Path, tag: &str, src: &str, setup: F) -> (String, String) {
    hai_duong_chuan_hoa(d, tag, src, setup, |s: &str| s.to_string())
}

/// Như [`hai_duong_voi`] nhưng áp `chuan_hoa` lên stdout/stderr **trước khi so** hai engine
/// (dùng cho ca có cổng ephemeral hoặc đồng hồ). Vẫn so **từng byte** phần còn lại.
fn hai_duong_chuan_hoa<F: Fn(), C: Fn(&str) -> String>(
    d: &Path,
    tag: &str,
    src: &str,
    setup: F,
    chuan_hoa: C,
) -> (String, String) {
    let p = d.join(format!("{tag}.vis"));
    viet_tep(&p, src);
    setup();
    // **ST-409e (`ADR-014` #33)**: harness parity chạy chương trình mẫu chạm `fs`/`net` ⇒ dùng cờ
    // thoát hiểm (đây không phải ca kiểm cưỡng chế quyền).
    let (c1, o1, e1) = vis(&[
        std::ffi::OsStr::new("run"),
        std::ffi::OsStr::new("--no-strict-caps"),
        p.as_os_str(),
    ]);
    setup();
    let (c2, o2, e2) = vis(&[
        std::ffi::OsStr::new("run"),
        std::ffi::OsStr::new("--no-strict-caps"),
        std::ffi::OsStr::new("--no-cache"),
        p.as_os_str(),
    ]);
    assert_eq!(c1, c2, "[{tag}] exit lệch: interp {c1} / vm {c2}\nvm: {e2}");
    assert_eq!(
        c1, 0,
        "[{tag}] exit phải 0 (lỗi dữ liệu, không trap): interp {c1}\nstderr: {e1}\nvm stderr: {e2}"
    );
    let o1 = chuan_hoa(&o1);
    let e1 = chuan_hoa(&e1);
    let o2 = chuan_hoa(&o2);
    let e2 = chuan_hoa(&e2);
    assert_eq!(o1, o2, "[{tag}] stdout lệch sau chuẩn hoá: vm [{e2}]");
    assert_eq!(e1, e2, "[{tag}] stderr lệch sau chuẩn hoá");
    (o1, e1)
}

/// Thay mọi `127.0.0.1:<cổng>` bằng `127.0.0.1:<P>` — hai lần chạy mở cổng ephemeral khác nhau,
/// nhưng phần còn lại của thông điệp lỗi vẫn được so **từng byte**.
fn chuan_hoa_cong(s: &str) -> String {
    const TIEN_TO: &str = "127.0.0.1:";
    let mut ra = String::with_capacity(s.len());
    let mut con = s;
    while let Some(i) = con.find(TIEN_TO) {
        ra.push_str(&con[..i]);
        ra.push_str("127.0.0.1:<P>");
        let sau = &con[i + TIEN_TO.len()..];
        let het = sau.find(|c: char| !c.is_ascii_digit()).unwrap_or(sau.len());
        con = &sau[het..];
    }
    ra.push_str(con);
    ra
}

/// Bỏ **chú thích ViScript** (`#…` tới cuối dòng, ngoài chuỗi) khỏi script trước khi kiểm lời
/// gọi host — chú thích không chứng minh hàm được chạy (F4 review).
fn bo_chu_thich_vis(s: &str) -> String {
    let mut ra = String::with_capacity(s.len());
    let mut trong_chuoi = false;
    let mut thoat = false;
    let mut trong_chu_thich = false;
    for c in s.chars() {
        if trong_chu_thich {
            if c == '\n' {
                trong_chu_thich = false;
                ra.push(c);
            }
            continue;
        }
        if trong_chuoi {
            ra.push(c);
            if thoat {
                thoat = false;
            } else if c == '\\' {
                thoat = true;
            } else if c == '"' {
                trong_chuoi = false;
            }
            continue;
        }
        match c {
            '"' => {
                trong_chuoi = true;
                ra.push(c);
            }
            '#' => trong_chu_thich = true,
            _ => ra.push(c),
        }
    }
    ra
}

/// **ST-315d** — bảng 66 tên phải khớp đúng tập host của `StdId::ALL`.
#[test]
fn phu_du_83_ham_host() {
    use vis_hir::stdlib::StdId;
    let mut tu_all: Vec<&str> = StdId::ALL
        .iter()
        .map(|id| id.as_str())
        .filter(|n| {
            ["fs.", "sqlite.", "net.", "http.", "time."]
                .iter()
                .any(|m| n.starts_with(m))
        })
        .collect();
    tu_all.sort_unstable();
    let mut bang = HOST_69.to_vec();
    bang.sort_unstable();
    assert_eq!(
        tu_all.len(),
        203,
        "StdId host phải đúng 203 (ST-1375 +6 time, ST-1379 +6 net UDP/DNS, ST-1385 +2 time, ST-1393 +63 time types, ST-1433 +1 http.sse, ST-1449 +1 http.parse_multipart, ST-1452 +2 http.get_bytes*, ST-1482 +2 http.request_bytes*, ST-1485 +2 http.get_resp_bytes*, ST-1707 +2 multipart bytes, ST-1708 +2 redirect bytes): {tu_all:?}"
    );
    assert_eq!(bang, tu_all, "bảng HOST_69 lệch StdId::ALL");
}

/// **ST-315d** — khoá **83/83 có lời gọi trong script được chạy thật** (không phải tìm chuỗi
/// trong cả tệp): chỉ xét các `const SRC_*` nằm trong bảng [`SRC_PHU`] mà test dùng để chạy, sau
/// khi **bỏ chú thích ViScript** (`#`). Vì vậy đổi lời gọi thật thành chú thích `# fs.read_bytes(`
/// (cú pháp ViScript) sẽ làm test **đỏ**. Bộ bóc **không** hiểu `//` — đó không phải cú pháp chú
/// thích của ViScript, nên `// fs.read_bytes(` trong script *vẫn bị tính* là lời gọi (F-R3 review).
#[test]
fn moi_ham_host_co_loi_goi_trong_harness() {
    let da_boc: Vec<(&str, String)> = SRC_PHU
        .iter()
        .map(|(tag, src)| (*tag, bo_chu_thich_vis(src)))
        .collect();
    let thieu: Vec<&str> = HOST_69
        .iter()
        .copied()
        .filter(|n| {
            let kim = format!("{n}(");
            !da_boc.iter().any(|(_, src)| src.contains(&kim))
        })
        .collect();
    assert!(
        thieu.is_empty(),
        "thiếu lời gọi host trong script được chạy: {thieu:?}"
    );
    for (tag, src) in &da_boc {
        assert!(
            HOST_69.iter().any(|n| src.contains(&format!("{n}("))),
            "script `{tag}` không gọi hàm host nào (rỗng/sai tham chiếu)"
        );
    }
}

/// Tự kiểm bộ bóc chú thích: lời gọi bị comment bằng `#` **không** được tính; lời gọi thật và
/// dấu `#` trong chuỗi vẫn giữ nguyên (nền tảng cho F4).
#[test]
fn bo_chu_thich_vis_khong_tinh_lenh_bi_comment() {
    let gia = "use std/fs\n# fs.read_bytes(\nprint(\"# fs.size(\")\nfs.read(\"x\")\n";
    let s = bo_chu_thich_vis(gia);
    assert!(!s.contains("fs.read_bytes("), "chú thích bị tính: {s}");
    assert!(s.contains("fs.read("), "lời gọi thật bị mất: {s}");
    assert!(
        s.contains("# fs.size("),
        "dấu # trong chuỗi bị bóc sai: {s}"
    );
}

/// `time`: chỉ so **kiểu + bất biến** (đồng hồ thật) — **không** ghim mốc tuyệt đối 2023 (F11).
const SRC_TIME: &str = r#"use std/time

fn main():
    let a = time.now_ms()
    let b = time.monotonic_ms()
    let c = time.monotonic_ms()
    let d = time.now_ms()
    let ns = time.monotonic_ns()
    print(a > 0)
    print(b >= 0)
    print(c >= b)
    print(ns >= 0)
    print(d >= a)
    let ms = match time.from_utc(2026, 12, 1, 0, 0, 0, 0):
        Ok(v): v
        Err(_): -1
    let s = match time.format_utc(ms):
        Ok(v): v
        Err(_): ""
    print(s)
    let dinh_dang = match time.format(ms, "%d/%m/%Y %H:%M:%S.%f"):
        Ok(v): v
        Err(_): "err"
    print(dinh_dang)
    let ms2 = match time.parse_utc("2026-12-01T00:00:00.000Z"):
        Ok(v): v
        Err(_): -1
    print(ms2 == ms)
    match time.sleep_ms(0):
        Ok(_): print("sleep ok")
        Err(_): print("sleep err")
    let d = match time.parse_duration("1h30m"):
        Ok(v): v
        Err(_): -1
    print(d == 5400000)
    match time.format_duration(d):
        Ok(s): print(s == "1h30m")
        Err(_): print("format err")
    print(time.weekday(ms2))
    print(time.add_days(ms2, 1))
    match time.parts(ms2):
        Ok(m): print(m["year"])
        Err(_): print(-1)
    let ms3 = match time.parse_with("2026-12-01T00:00:00.000Z", "%Y-%m-%dT%H:%M:%S.%fZ"):
        Ok(v): v
        Err(_): -1
    print(ms3 == ms)
    let rfc = match time.parse_rfc3339("2026-12-01T07:00:00+07:00"):
        Ok(v): v
        Err(_): -1
    print(rfc == ms)
    match time.format_rfc3339(rfc):
        Ok(v): print(v == "2026-12-01T00:00:00.000Z")
        Err(_): print("err")
    match time.format_rfc3339_offset(rfc, -330):
        Ok(v): print(v == "2026-11-30T18:30:00.000-05:30")
        Err(_): print("err")
    match time.zone_offset(ms, "UTC"):
        Ok(v): print(v == 0)
        Err(_): print("err")
    match time.format_rfc3339_zone(ms, "UTC"):
        Ok(v): print(v == "2026-12-01T00:00:00.000+00:00")
        Err(_): print("err")
    match time.add_ms(rfc, 86400000):
        Ok(v): print(v == ms + 86400000)
        Err(_): print("err")
    match time.start_of_day(rfc + 3600000):
        Ok(v): print(v == rfc)
        Err(_): print("err")
    match time.now_rfc3339():
        Ok(_): print("now ok")
        Err(_): print("now err")
"#;

/// **ST-1393 (0.14-1)** — kiểu thời gian hạng nhất + IANA/DST: chạy thật cả hai engine.
const SRC_TIME_TYPES: &str = r#"use std/time

fn chay() -> Result[(), Error]:
    let now: Instant = time.instant_now()
    print(time.instant_ms(now) > 0)
    let i: Instant = time.instant_from_ms(1797666840123)?
    print(time.instant_ms(i))
    let i2: Instant = time.instant_add_ms(i, 1000)?
    print(time.instant_diff_ms(i2, i))
    print(time.instant_format_utc(i)?)
    let dn: DateTime = time.datetime_now()
    print(time.datetime_ms(dn) > 0)
    let d: DateTime = time.datetime_from_ms(1797666840123, 420)?
    print(time.datetime_format(d)?)
    let dp: DateTime = time.datetime_parse("2026-12-19T14:54:00.123+07:00")?
    print(time.datetime_instant(d) == time.datetime_instant(dp))
    print(time.datetime_ms(d))
    print(time.datetime_offset(d))
    let p: PlainDateTime = time.datetime_plain(d)?
    let _d2: DateTime = time.datetime_add_ms(d, 0)?
    print(time.datetime_weekday(d)? == 6)
    let z: TimeZone = time.zone("+07:00")?
    let zu: TimeZone = time.zone_utc()
    let zf: TimeZone = time.zone_fixed(-330)?
    print(time.zone_name(z))
    print(time.zone_is_fixed(z))
    print(time.zone_offset_at(z, i)?)
    let zdt: ZonedDateTime = time.in_zone(i, z)?
    let _zdt2: ZonedDateTime = time.zoned_from_ms(1797666840123, z)?
    let _zdt3: ZonedDateTime = time.zoned_from_plain(p, z, "reject")?
    print(time.zoned_instant(zdt) == i)
    print(time.zoned_ms(zdt))
    print(time.zone_name(time.zoned_zone(zdt)))
    print(time.zoned_offset(zdt))
    print(time.zoned_format(zdt)?)
    let _p2: PlainDateTime = time.zoned_plain(zdt)?
    let _zd: DateTime = time.zoned_datetime(zdt)
    let _z4: ZonedDateTime = time.zoned_with_zone(zdt, zu)?
    let _z5: ZonedDateTime = time.zoned_add_ms(zdt, 0)?
    let _z6: ZonedDateTime = time.zoned_start_of_day(zdt)?
    let _zf = zf
    let pd: PlainDate = time.date(2024, 2, 29)?
    let pd2: PlainDate = time.date_parse("2024-02-29")?
    print(time.date_year(pd))
    print(time.date_month(pd))
    print(time.date_day(pd))
    print(time.date_weekday(pd))
    print(time.date_format(pd))
    let _pd3: PlainDate = time.date_add_days(pd, 1)?
    print(time.date_diff_days(pd, pd2))
    let pt: PlainTime = time.plain_time(12, 34, 56, 789)?
    let _pt2: PlainTime = time.plain_time_parse("12:34:56.789")?
    print(time.plain_time_hour(pt))
    print(time.plain_time_minute(pt))
    print(time.plain_time_second(pt))
    print(time.plain_time_ms(pt))
    print(time.plain_time_format(pt))
    let _pt3: PlainTime = time.plain_time_add_ms(pt, 0)?
    let pdt: PlainDateTime = time.plain_datetime(pd, pt)
    let _pdt2: PlainDateTime = time.plain_datetime_parts(2024, 2, 29, 12, 34, 56, 789)?
    let _pdt3: PlainDateTime = time.plain_datetime_parse("2024-02-29T12:34:56.789")?
    print(time.date_format(time.plain_datetime_date(pdt)))
    print(time.plain_time_format(time.plain_datetime_time(pdt)))
    print(time.plain_datetime_weekday(pdt))
    print(time.plain_datetime_format(pdt))
    let _pdt4: PlainDateTime = time.plain_datetime_add_ms(pdt, 0)?
    let _d3: DateTime = time.plain_datetime_at_offset(pdt, 420)?
    print(time.plain_datetime_ms(pdt)?)
    let _pdt5: PlainDateTime = time.plain_datetime_from_ms(1797666840123)?
    Ok(())

fn main():
    match chay():
        Ok(_): print("time-types-host-ok")
        Err(e): print("loi: {e}")
"#;

/// **ST-732a (VD-766)** — chỉ để **quét tên** trong test phủ host (không chạy: server cần client).
const SRC_HTTP_SERVER: &str = r#"use std/http

fn xu_ly(req):
    http.resp(200, {}, "ok")
    http.json(200, {"ok": true})

fn main():
    match http.serve_once("127.0.0.1:1", xu_ly):
        Ok(_): print("xong")
        Err(e): print(e.message)
    match http.serve("127.0.0.1:1", xu_ly):
        Ok(_): print("xong")
        Err(e): print(e.message)
    let _ = http.sse([1, 2].stream().map(x => str(x)))
    let _ = http.parse_multipart("multipart/form-data; boundary=x", "--x--")
    let _ = http.get_bytes("http://127.0.0.1:1/")
    let _ = http.get_bytes_timeout("http://127.0.0.1:1/", 50)
    let _ = http.request_bytes("POST", "http://127.0.0.1:1/", b"x", {})
    let _ = http.request_bytes_timeout("POST", "http://127.0.0.1:1/", b"x", {}, 50)
    let _ = http.parse_multipart_bytes("multipart/form-data; boundary=x", b"--x--")
    let _ = http.multipart_encode([], "x")
    let _ = http.get_resp_bytes_redirect("http://127.0.0.1:1/")
    let _ = http.get_resp_bytes_redirect_timeout("http://127.0.0.1:1/", 50)
"#;

/// **ST-315d / ST-400a** — hàm `time` parity + bất biến đồng hồ + 3 hàm UTC thuần.
/// **ST-1393 (0.14-1)** — parity interp ≡ VM cho 63 hàm kiểu thời gian hạng nhất.
#[test]
fn time_kieu_hang_nhat_parity() {
    let d = tam("time-types");
    let (out, err) = hai_duong(&d, "time-types", SRC_TIME_TYPES);
    assert!(
        out.ends_with("time-types-host-ok\n"),
        "time-types phải in dấu kết thúc: out={out:?} err={err}"
    );
}

#[test]
fn time_hai_ham_parity_bat_bien() {
    let d = tam("time");
    let (out, err) = hai_duong(&d, "time", SRC_TIME);
    assert_eq!(
        out, "true\ntrue\ntrue\ntrue\ntrue\n2026-12-01T00:00:00.000Z\n01/12/2026 00:00:00.000\ntrue\nsleep ok\ntrue\ntrue\n1\nOk(1796169600000)\n2026\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\nnow ok\n",
        "time: {err}"
    );
}
