// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1383 (0.13-6d, ADR-040)** — snapshot test cho `vis test`: `<tên>.snap` so **stdout thô
//! byte-chính-xác** (không bỏ SPDX, kể cả newline cuối), ưu tiên hơn `.out`; `--update-snapshots`
//! (bí danh `--snapshot-update`) ghi đè `.snap` đã có hoặc tạo mới khi fixture không có kỳ vọng
//! nào khác; `.err`/`.trap`/`.out_prefix` giữ hành vi cũ, không dùng `.snap`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn tam(tag: &str) -> PathBuf {
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st1383-snap-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn vis(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn ghi(d: &Path, ten: &str, noi_dung: &str) {
    std::fs::write(d.join(ten), noi_dung).expect("ghi tệp");
}

fn ghi_test(d: &Path, ten: &str, src: &str) {
    ghi(d, ten, src);
}

fn ghi_out_spdx(d: &Path, ten: &str, than: &str) {
    ghi(
        d,
        ten,
        &format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{than}"),
    );
}

/// Dòng kết quả TAP của một ca theo tên (bắt đầu `ok ` hoặc `not ok ` và kết thúc ` - <tên>`).
fn dong_ca<'a>(tap: &'a str, ten: &str) -> &'a str {
    let duoi = format!(" - {ten}");
    tap.lines()
        .find(|l| (l.starts_with("ok ") || l.starts_with("not ok ")) && l.ends_with(&duoi))
        .unwrap_or_else(|| panic!("không thấy dòng ca `{ten}` trong TAP: {tap:?}"))
}

/// (1) `.snap` khớp ⇒ ok; lệch (thiếu newline cuối / còn dòng SPDX) ⇒ not ok exit 1 kèm gợi ý;
/// `.snap` ưu tiên hơn `.out` khi cả hai tồn tại; TAP/JSON của ca khớp giữ đúng khuôn cũ.
#[test]
fn snap_khop_lech_va_uu_tien_hon_out() {
    let d = tam("co-ban");
    ghi_test(&d, "khop.vis", "print(\"xin chao\")\n");
    ghi(&d, "khop.snap", "xin chao\n");
    ghi_test(&d, "thieu-nl.vis", "print(\"ok\")\n");
    ghi(&d, "thieu-nl.snap", "ok"); // thiếu newline cuối ⇒ lệch tuyệt đối
    ghi_test(&d, "co-spdx.vis", "print(\"ok\")\n");
    ghi_out_spdx(&d, "co-spdx.snap", "ok\n"); // `.snap` không bỏ dòng SPDX
    ghi_test(&d, "uu-tien.vis", "print(\"moi\")\n");
    ghi(&d, "uu-tien.snap", "moi\n");
    ghi_out_spdx(&d, "uu-tien.out", "cu\n"); // `.out` sai nhưng `.snap` đúng ⇒ vẫn ok
    let ds = d.to_str().unwrap();

    let (c, o, e) = vis(&["test", "--no-strict-caps", ds]);
    assert_eq!(c, 1, "stderr={e}\nTAP={o}");
    assert_eq!(o.lines().next(), Some("TAP version 13"), "{o:?}");
    assert_eq!(o.lines().nth(1), Some("1..4"), "{o:?}");
    for ten in ["khop.vis", "uu-tien.vis"] {
        let l = dong_ca(&o, ten);
        assert!(l.starts_with("ok "), "{ten} phải ok: {l:?}\n{o}");
    }
    for ten in ["thieu-nl.vis", "co-spdx.vis"] {
        let l = dong_ca(&o, ten);
        assert!(
            l.starts_with("not ok "),
            "{ten} phải lệch .snap: {l:?}\n{o}"
        );
    }
    assert!(
        o.contains("VS0000 stdout khác snapshot"),
        "thông điệp phải nêu snapshot: {o}"
    );
    assert!(
        o.contains("--update-snapshots"),
        "thông điệp lệch phải gợi ý --update-snapshots: {o}"
    );

    // Ca khớp qua `.snap`: TAP và JSON mặc định đúng khuôn cũ (chỉ lọc 1 ca).
    let (cf, of, ef) = vis(&["test", "--no-strict-caps", "--filter", "khop.vis", ds]);
    assert_eq!(cf, 0, "stderr={ef}\n{of}");
    assert_eq!(of, "TAP version 13\n1..1\nok 1 - khop.vis\n");
    assert!(ef.is_empty(), "không cờ không báo stderr: {ef:?}");
    let (cj, oj, ej) = vis(&[
        "test",
        "--no-strict-caps",
        "--json",
        "--filter",
        "khop.vis",
        ds,
    ]);
    assert_eq!(cj, 0, "stderr={ej}\n{oj}");
    assert_eq!(
        oj,
        "{\"total\":1,\"ok\":1,\"failed\":0,\"cases\":[{\"name\":\"khop.vis\",\"ok\":true,\"message\":\"\"}]}\n"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// (2) `--update-snapshots` ghi đè `.snap` đã có đúng stdout thô, tạo `.snap` mới khi fixture
/// không có kỳ vọng nào khác, không tự đổi `.out` thành `.snap`, rồi chạy lại bình thường pass.
#[test]
fn update_snap_ghi_de_va_tao_moi() {
    let d = tam("update");
    ghi_test(&d, "cu.vis", "print(\"moi\")\n");
    ghi(&d, "cu.snap", "cu\n");
    ghi_test(&d, "moi.vis", "print(\"tao moi\")\n");
    ghi_test(&d, "out.vis", "print(\"legacy\")\n");
    ghi_out_spdx(&d, "out.out", "legacy\n");
    let ds = d.to_str().unwrap();

    // Không cờ: fixture chưa có `.out/.snap` giữ hành vi cũ (so với rỗng ⇒ đỏ) và không tạo snap.
    let (c0, o0, _) = vis(&["test", "--no-strict-caps", "--filter", "moi.vis", ds]);
    assert_eq!(c0, 1, "hành vi cũ phải đỏ: {o0}");
    assert!(
        !d.join("moi.snap").exists(),
        "không cờ không được tạo .snap"
    );

    let (c, o, e) = vis(&["test", "--no-strict-caps", "--update-snapshots", ds]);
    assert_eq!(c, 0, "stderr={e}\nTAP={o}");
    assert_eq!(
        o,
        "TAP version 13\n1..3\nok 1 - cu.vis\nok 2 - moi.vis\nok 3 - out.vis\n"
    );
    assert!(
        e.contains("# snapshots: đã ghi 2 tệp .snap"),
        "phải báo rõ số snapshot đã ghi (2: đè cu + tạo moi): {e:?}"
    );
    assert_eq!(std::fs::read(d.join("cu.snap")).unwrap(), b"moi\n");
    assert_eq!(std::fs::read(d.join("moi.snap")).unwrap(), b"tao moi\n");
    assert!(
        !d.join("out.snap").exists(),
        "fixture chỉ có .out không tự chuyển sang .snap"
    );

    // Chạy lại bình thường: mọi ca xanh, stdout y hệt, không báo snapshots.
    let (c2, o2, e2) = vis(&["test", "--no-strict-caps", ds]);
    assert_eq!(c2, 0, "stderr={e2}\nTAP={o2}");
    assert_eq!(
        o2,
        "TAP version 13\n1..3\nok 1 - cu.vis\nok 2 - moi.vis\nok 3 - out.vis\n"
    );
    assert!(!e2.contains("# snapshots:"), "không cờ không báo: {e2:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (3) `--update-snapshots` kết hợp `--filter`, `--interp`, `--jobs 1` và bí danh
/// `--snapshot-update`; `--repeat` không làm hỏng nội dung.
#[test]
fn update_snap_filter_interp_alias() {
    let d = tam("loc");
    ghi_test(&d, "mot.vis", "print(\"mot\")\n");
    ghi_test(&d, "hai.vis", "print(\"hai\")\n");
    let ds = d.to_str().unwrap();
    let (c, o, e) = vis(&[
        "test",
        "--no-strict-caps",
        "--interp",
        "--update-snapshots",
        "--jobs",
        "1",
        "--filter",
        "mot",
        ds,
    ]);
    assert_eq!(c, 0, "stderr={e}\nTAP={o}");
    assert_eq!(o, "TAP version 13\n1..1\nok 1 - mot.vis\n");
    assert!(
        e.contains("# snapshots: đã ghi 1 tệp .snap"),
        "chỉ ghi ca khớp --filter: {e:?}"
    );
    assert_eq!(std::fs::read(d.join("mot.snap")).unwrap(), b"mot\n");
    assert!(!d.join("hai.snap").exists());

    // Bí danh `--snapshot-update` cập nhật ca còn lại.
    let (c2, o2, e2) = vis(&["test", "--no-strict-caps", "--snapshot-update", ds]);
    assert_eq!(c2, 0, "stderr={e2}\nTAP={o2}");
    assert!(o2.contains("ok 1 - hai.vis"), "{o2}");
    assert!(o2.contains("ok 2 - mot.vis"), "{o2}");
    assert!(
        e2.contains("# snapshots: đã ghi 2 tệp .snap"),
        "đè mot.snap + tạo hai.snap: {e2:?}"
    );
    assert_eq!(std::fs::read(d.join("hai.snap")).unwrap(), b"hai\n");
    assert_eq!(std::fs::read(d.join("mot.snap")).unwrap(), b"mot\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (4) `--update-snapshots` không đi với `--list` hoặc `--jobs > 1` (exit 2, stdout rỗng, stderr
/// nêu cờ); `--jobs 1` vẫn được phép.
#[test]
fn update_snap_list_va_jobs_xung_dot_exit_2() {
    let d = tam("xung-dot");
    ghi_test(&d, "a.vis", "print(\"a\")\n");
    let ds = d.to_str().unwrap();
    for args in [
        &[
            "test",
            "--no-strict-caps",
            "--update-snapshots",
            "--list",
            ds,
        ][..],
        &[
            "test",
            "--no-strict-caps",
            "--update-snapshots",
            "--jobs",
            "2",
            ds,
        ][..],
        &[
            "test",
            "--no-strict-caps",
            "--snapshot-update",
            "--jobs=2",
            ds,
        ][..],
    ] {
        let (c, o, e) = vis(args);
        assert_eq!(c, 2, "{args:?} phải exit 2; stderr={e}");
        assert_eq!(o, "", "{args:?} không in stdout");
        assert!(
            e.contains("--update-snapshots"),
            "{args:?} stderr phải nêu cờ: {e:?}"
        );
    }
    assert!(!d.join("a.snap").exists(), "ca bị từ chối không ghi snap");
    let (c, o, e) = vis(&[
        "test",
        "--no-strict-caps",
        "--update-snapshots",
        "--jobs",
        "1",
        ds,
    ]);
    assert_eq!(c, 0, "stderr={e}\nTAP={o}");
    assert_eq!(std::fs::read(d.join("a.snap")).unwrap(), b"a\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (5) `.err`/`.trap`/`.out_prefix` giữ nguyên hành vi cũ và **không dùng/ghi đè** `.snap` dù có
/// tệp `.snap` cũ (kể cả khi chạy `--update-snapshots`).
#[test]
fn err_trap_prefix_giu_hanh_vi_cu_khong_dung_snap() {
    let d = tam("uu-tien-cu");
    // .err: lỗi kiểu VS0412, exit 2; `.snap` sai hoàn toàn vẫn phải pass nhờ `.err`.
    ghi_test(&d, "err.vis", "print([1, 2, 3].filter(x => x + 1))\n");
    ghi(&d, "err.err", "VS0412\n");
    ghi(&d, "err.snap", "sai-hoan-toan\n");
    // .trap: VS0503, exit ≠ 0.
    ghi_test(&d, "trap.vis", "fn main():\n    print([1, 2][5])\n");
    ghi(&d, "trap.trap", "VS0503\n");
    ghi(&d, "trap.snap", "sai-hoan-toan\n");
    // .out_prefix: stdout bắt đầu bằng prefix (bỏ SPDX header của .out_prefix).
    ghi_test(&d, "pre.vis", "print(\"xin chao\")\n");
    ghi_out_spdx(&d, "pre.out_prefix", "xin");
    ghi(&d, "pre.snap", "sai-hoan-toan\n");
    let ds = d.to_str().unwrap();

    let (c, o, e) = vis(&["test", "--no-strict-caps", ds]);
    assert_eq!(c, 0, "stderr={e}\nTAP={o}");
    assert_eq!(
        o,
        "TAP version 13\n1..3\nok 1 - err.vis\nok 2 - pre.vis\nok 3 - trap.vis\n"
    );

    // `--update-snapshots` không được đụng `.snap` của các ca dùng `.err`/`.trap`/`.out_prefix`.
    let (cu, ou, eu) = vis(&["test", "--no-strict-caps", "--update-snapshots", ds]);
    assert_eq!(cu, 0, "stderr={eu}\nTAP={ou}");
    assert!(
        eu.contains("# snapshots: đã ghi 0 tệp .snap"),
        "không ghi .snap nào: {eu:?}"
    );
    for ten in ["err.snap", "trap.snap", "pre.snap"] {
        assert_eq!(
            std::fs::read(d.join(ten)).unwrap(),
            b"sai-hoan-toan\n",
            "{ten} không được bị ghi đè"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// (6) Usage (`vis test --help`, `vis --help`) và completion bash nêu `--update-snapshots`.
#[test]
fn help_va_completion_neu_update_snapshots() {
    for args in [&["test", "--help"][..], &["--help"][..]] {
        let (c, o, e) = vis(args);
        assert_eq!(c, 0, "{args:?}: {e}");
        assert!(
            o.contains("--update-snapshots"),
            "{args:?} phải nêu --update-snapshots: {o}"
        );
    }
    let (c, o, e) = vis(&["completion", "bash"]);
    assert_eq!(c, 0, "{e}");
    assert!(
        o.contains("--update-snapshots"),
        "completion thiếu --update-snapshots: {o}"
    );
}
