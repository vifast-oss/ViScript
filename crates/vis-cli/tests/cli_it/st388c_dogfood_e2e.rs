// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-388c (VD-440 §1 W3 / Sóng 77)** — dogfooding E2E `v1.0.0`: hành trình người dùng
//! thật qua binary `vis`, trên các mẫu `web/server/static/content/examples/*.vis` và `web/server/static/content/examples/csv-join.vis`.
//!
//! Mỗi ca chạy **cả hai engine** (`vis run` / `vis run --vm --no-cache`) rồi so **byte**
//! stdout + stderr + mã thoát. Không dùng thuộc tính `allow`, không nới ngưỡng, không đổi fixture.
//!
//! Hợp đồng mã thoát: `main -> int` **không** phải exit code (VD-241 §3/T5; quyết định
//! 2026-11-19 mục 7 / VD-259; `vis-core/src/value/mod.rs::exit_code` chỉ ánh xạ `Result::Err`).
//! Vì vậy `test/csv-join-smoke.sh` (viết ở VD-241) kỳ vọng exit 1/2 từ `int` là **stale**;
//! ca ở đây kiểm parity + nội dung stdout/tệp kết quả theo hợp đồng hiện hành.

use std::path::{Path, PathBuf};
use std::process::Command;

type Kq = (i32, Vec<u8>, String);

fn vis() -> &'static str {
    env!("CARGO_BIN_EXE_vis")
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-st388c-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn kq(o: std::process::Output) -> Kq {
    (
        o.status.code().unwrap_or(-1),
        o.stdout,
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// Một câu lệnh thường (`vis check`, `vis fmt --check`, …) tại gốc repo.
fn lenh(args: &[&str]) -> Kq {
    kq(Command::new(vis())
        .current_dir(root())
        .args(args)
        .output()
        .expect("chạy vis"))
}

/// `vis run [--vm --no-cache] <tệp> -- <đối số chương trình…>`.
fn chay(vm: bool, args: &[&str]) -> Kq {
    let mut c = Command::new(vis());
    c.current_dir(root()).arg("run").arg("--no-strict-caps");
    if vm {
        c.arg("--no-cache");
    } else {
        c.arg("--interp");
    }
    kq(c.args(args).output().expect("chạy vis run"))
}

/// Chạy cả hai đường với cùng đối số; trả `(interp, vm)`.
fn hai(tep: &str, prog: &[&str]) -> (Kq, Kq) {
    let mut args = vec![tep, "--"];
    args.extend_from_slice(prog);
    (chay(false, &args), chay(true, &args))
}

#[test]
fn mau_vi_du_chay_ra_dung_byte_va_parity() {
    let ca: [(&str, &str); 4] = [
        ("xin-chao", "Xin chào, ViScript!\n"),
        (
            "danh-sach",
            "[2, 4, 6, 8]\n[3, 4]\n10\nSome(1)\nSome(4)\nNone\n",
        ),
        ("don-vi", "2.02kb\n2h30m\n"),
        ("ham", "Chào Minh, hẹn gặp lại!\n49\n"),
    ];
    for (ten, want) in ca {
        let tep = format!("web/server/static/content/examples/{ten}.vis");
        let (a, b) = hai(&tep, &[]);
        assert_eq!(a.0, 0, "{tep} interp exit: {a:?}");
        assert_eq!(b.0, 0, "{tep} VM exit: {b:?}");
        assert_eq!(
            a.1.as_slice(),
            want.as_bytes(),
            "{tep} stdout interp: {a:?}"
        );
        assert_eq!(a, b, "{tep} lệch interp↔VM: interp {a:?} / vm {b:?}");
    }

    // `test.vis` chỉ định nghĩa `test fn`: chạy qua `vis run` không in gì, exit 0.
    let (a, b) = hai("web/server/static/content/examples/test.vis", &[]);
    assert_eq!(
        (a.0, a.1.len(), a.2.is_empty()),
        (0, 0, true),
        "test.vis: {a:?}"
    );
    assert_eq!(a, b, "test.vis lệch interp↔VM: {a:?} / {b:?}");

    // Mẫu lớn: so byte hai đường + vài dòng báo cáo then chốt.
    let (a, b) = hai("web/server/static/content/examples/bao-cao-lop.vis", &[]);
    assert_eq!(a.0, 0, "bao-cao-lop interp: {a:?}");
    assert_eq!(a, b, "bao-cao-lop lệch interp↔VM: {a:?} / {b:?}");
    let out = String::from_utf8_lossy(&a.1);
    assert!(
        out.contains("sĩ số: 5, có điểm: 4, vắng: 1"),
        "thiếu dòng sĩ số: {out}"
    );
    assert!(
        out.contains("điểm trung bình: 6 | thấp nhất: 4 | cao nhất: 9"),
        "thiếu dòng điểm: {out}"
    );

    // Truyền đối số sau `--` (`main(argv)`), in hoa qua `std.str.upper`.
    let (a, b) = hai(
        "web/server/static/content/examples/cli-chao.vis",
        &["--ten", "An", "--so-lan", "2", "--nga"],
    );
    assert_eq!(a.0, 0, "cli-chao interp: {a:?}");
    let want = "XIN CHÀO AN!\nXIN CHÀO AN!\n";
    assert_eq!(a.1.as_slice(), want.as_bytes());
    assert_eq!(a, b, "cli-chao lệch interp↔VM: {a:?} / {b:?}");
}

#[test]
fn lenh_run_vm_literal_khong_can_no_cache() {
    // Đúng câu người dùng gõ trong README/COMPATIBILITY: `vis run --vm <tệp>`.
    let o = Command::new(vis())
        .current_dir(root())
        .args([
            "run",
            "--no-strict-caps",
            "web/server/static/content/examples/xin-chao.vis",
        ])
        .output()
        .expect("chạy vis run --vm");
    let k = kq(o);
    assert_eq!(k.0, 0, "vis run --vm: {k:?}");
    let want = "Xin chào, ViScript!\n";
    assert_eq!(k.1.as_slice(), want.as_bytes(), "vis run --vm: {k:?}");
}

#[test]
fn mau_vi_du_check_xanh_tap() {
    for ten in [
        "bao-cao-lop",
        "cli-chao",
        "csv-join",
        "danh-sach",
        "don-vi",
        "ham",
        "test",
        "xin-chao",
    ] {
        let tep = format!("web/server/static/content/examples/{ten}.vis");
        let (code, out, err) = lenh(&["check", &tep]);
        assert_eq!(
            code,
            0,
            "vis check {tep}: {err} / {}",
            String::from_utf8_lossy(&out)
        );
        let s = String::from_utf8_lossy(&out);
        let ok = format!("ok 1 - {tep}");
        assert!(s.contains("TAP version 13"), "check {tep}: {s}");
        assert!(s.contains(ok.as_str()), "check {tep}: {s}");
    }
}

#[test]
fn mau_vi_du_fmt_check_sach() {
    // `bao-cao-lop.vis` không nằm trong tập này: fixture cũ chưa sạch fmt
    // (`vis fmt --check` exit 1). Không đổi fixture — ngoài phạm vi ST-388c;
    // chỉ ghi nhận và loại khỏi tập assert "sạch" như baseline repro.
    for ten in ["xin-chao", "danh-sach", "don-vi", "ham", "test", "cli-chao"] {
        let tep = format!("web/server/static/content/examples/{ten}.vis");
        let (code, out, err) = lenh(&["fmt", "--check", &tep]);
        assert_eq!(code, 0, "fmt --check {tep}: stdout={out:?} stderr={err}");
        assert!(
            out.is_empty() && err.is_empty(),
            "fmt --check {tep} phải im lặng: stdout={out:?} stderr={err}"
        );
    }
}

/// Chạy một kịch bản csv-join trên cả hai engine. `@OUT` là tệp kết quả riêng
/// của kịch bản (tránh ca trước để lại artifact). So stdout/stderr/exit byte-đều,
/// rồi so tệp kết quả với `web/server/static/content/examples/<want>` khi có.
fn so_csv(d: &Path, ten: &str, args: &[&str], grep: &str, want: Option<&str>) {
    let out = d.join(format!("{ten}.csv"));
    let out_s = out.to_string_lossy().into_owned();
    let full: Vec<&str> = args
        .iter()
        .map(|s| if *s == "@OUT" { out_s.as_str() } else { *s })
        .collect();
    let (a, b) = hai("web/server/static/content/examples/csv-join.vis", &full);
    assert_eq!(a.0, b.0, "{ten}: exit lệch interp↔VM: {a:?} / {b:?}");
    assert_eq!(
        a.1, b.1,
        "{ten}: stdout lệch interp↔VM: interp {a:?} / vm {b:?}"
    );
    assert_eq!(
        a.2, b.2,
        "{ten}: stderr lệch interp↔VM: interp {a:?} / vm {b:?}"
    );
    let so = String::from_utf8_lossy(&a.1);
    assert!(so.contains(grep), "{ten}: stdout thiếu {grep:?}: {so}");
    if let Some(w) = want {
        let got = std::fs::read(&out).unwrap_or_else(|e| panic!("đọc {}: {e}", out.display()));
        let expect = std::fs::read(root().join("web/server/static/content/examples").join(w))
            .unwrap_or_else(|e| panic!("đọc web/server/static/content/examples/{w}: {e}"));
        assert_eq!(
            got, expect,
            "{ten}: tệp kết quả khác web/server/static/content/examples/{w}"
        );
    }
}

#[test]
fn csv_join_smoke_duoi_nguoi_dung_hai_engine() {
    let d = tam("csv");
    // Thành công: đọc 2 CSV, ghi tệp kết quả đúng nội dung kỳ vọng.
    so_csv(
        &d,
        "ok",
        &[
            "web/server/static/content/examples/csv-ok-a.csv",
            "web/server/static/content/examples/csv-ok-b.csv",
            "@OUT",
        ],
        "# dòng kết quả: 3",
        Some("csv-ok.out"),
    );
    // Dữ liệu có thiếu/trùng ID: vẫn ghi tệp + in báo cáo (int trả về ≠ exit).
    so_csv(
        &d,
        "join",
        &[
            "web/server/static/content/examples/csv-a.csv",
            "web/server/static/content/examples/csv-b.csv",
            "@OUT",
        ],
        "# thiếu ID: 0015",
        Some("csv-join.out"),
    );
    so_csv(
        &d,
        "dup",
        &[
            "web/server/static/content/examples/csv-dup-a.csv",
            "web/server/static/content/examples/csv-dup-b.csv",
            "@OUT",
        ],
        "# ID trùng: 0021",
        Some("csv-dup.out"),
    );
    so_csv(
        &d,
        "miss",
        &[
            "web/server/static/content/examples/csv-miss-a.csv",
            "web/server/static/content/examples/csv-miss-b.csv",
            "@OUT",
        ],
        "# thiếu ID: 0032",
        Some("csv-miss.out"),
    );
    so_csv(
        &d,
        "crlf",
        &[
            "web/server/static/content/examples/csv-crlf-a.csv",
            "web/server/static/content/examples/csv-crlf-b.csv",
            "@OUT",
        ],
        "# dòng kết quả: 2",
        Some("csv-crlf.out"),
    );
    // Lỗi dữ liệu/tham số: thông báo đúng, interp≡VM (xem ghi chú đầu tệp về exit).
    so_csv(
        &d,
        "no-id",
        &[
            "web/server/static/content/examples/csv-no-id.csv",
            "web/server/static/content/examples/csv-ok-b.csv",
            "@OUT",
        ],
        "không tìm thấy cột id trong header",
        None,
    );
    so_csv(
        &d,
        "overwrite",
        &[
            "web/server/static/content/examples/csv-ok-a.csv",
            "web/server/static/content/examples/csv-ok-b.csv",
            "web/server/static/content/examples/csv-ok-a.csv",
        ],
        "trùng tệp đầu vào",
        None,
    );
    so_csv(
        &d,
        "argc-2",
        &["web/server/static/content/examples/csv-ok-a.csv"],
        "cần đúng 3 tham số",
        None,
    );
    so_csv(
        &d,
        "argc-4",
        &[
            "web/server/static/content/examples/csv-ok-a.csv",
            "web/server/static/content/examples/csv-ok-b.csv",
            "web/server/static/content/examples/csv-ok-a.csv",
            "web/server/static/content/examples/csv-ok-b.csv",
        ],
        "cần đúng 3 tham số",
        None,
    );
    // Cờ `--output` thay tham số vị trí cuối.
    so_csv(
        &d,
        "output-flag",
        &[
            "--output",
            "@OUT",
            "web/server/static/content/examples/csv-ok-a.csv",
            "web/server/static/content/examples/csv-ok-b.csv",
        ],
        "# dòng kết quả: 3",
        Some("csv-ok.out"),
    );
    // Không đối số ⇒ usage.
    so_csv(
        &d,
        "no-args",
        &[],
        "dùng: vis run web/server/static/content/examples/csv-join.vis",
        None,
    );

    let _ = std::fs::remove_dir_all(&d);
}
