// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1193 (VD-927 0.8-C)** — test PTY giả Tab completion của `vis repl`.

use super::{run_with, Format, Lang};
use std::io::Cursor;
use vish_edit::History;

fn chay(input: &str, tty: bool) -> (i32, String, String) {
    let mut inp = Cursor::new(input.as_bytes().to_vec());
    let mut out = Vec::new();
    let mut err = Vec::new();
    let ma = run_with(
        &mut inp,
        &mut out,
        &mut err,
        tty,
        Format::Text,
        Lang::Vi,
        History::default(),
    )
    .expect("phiên repl");
    (
        ma,
        String::from_utf8(out).expect("stdout UTF-8"),
        String::from_utf8(err).expect("stderr UTF-8"),
    )
}

#[test]
fn st1193_tab_lenh_load_path_ten_phien_va_pipe() {
    // Lệnh một ứng viên `:t` -> `:type`.
    let (ma, out, err) = chay(":ty\t 1\r:quit\r", true);
    assert_eq!(ma, 0, "{err}");
    assert_eq!(out, "int\n", "int err={err:?}");
    // Liệt kê lệnh mơ hồ.
    let (ma, _out, err) = chay(":\t\r:quit\r", true);
    assert_eq!(ma, 0, "{err}");
    for ten in ["help", "type", "doc", "env", "load", "reset", "quit"] {
        assert!(err.contains(ten), "listing thiếu {ten}: {err}");
    }
    // `:lo` -> `:load` thiếu đường dẫn.
    let (ma, _out, err) = chay(":lo\t\r:quit\r", true);
    assert_eq!(ma, 0, "{err}");
    assert!(err.contains(":load cần đường dẫn"), "{err}");
    // Path cho :load.
    let d = std::env::temp_dir().join(format!("vis-repl-1193-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("nap.vis");
    std::fs::write(&f, "print(42)\n").unwrap();
    let input = format!(":load {}/na\t\r:quit\r", d.display());
    let (ma, out, err) = chay(&input, true);
    assert_eq!(ma, 0, "{err}");
    assert_eq!(out, "42\n", "out={out:?} err={err:?}");
    let _ = std::fs::remove_dir_all(&d);
    // Tên phiên không chú thích kiểu.
    let (ma, out, err) = chay("let alpha = 5\ralp\t\r:quit\r", true);
    assert_eq!(ma, 0, "{err}");
    assert!(out.contains("=> 5 : int"), "{out}");
    // Pipe không hoàn thành (hàng rào non-TTY).
    let (ma, _out, err) = chay(":lo\n:quit\n", false);
    assert_eq!(ma, 0, "{err}");
    assert!(err.contains("lệnh lạ `:lo`"), "pipe err={err:?}");
}

/// **ST-1315 (VD-957)** — Tab sau `:doc ` gợi ý/hoàn thành tên std/builtin/method và khai báo
/// người dùng trong phiên (kể cả `Type.method`).
#[test]
fn st1315_tab_doc_goi_y_std_va_khai_bao_phien() {
    let input = "fn gap(x: int) -> int:\r    x * 2\r\rtype Diem:\r    x: int\r\r:doc ga\t\r:doc str.upp\t\r:doc Diem.x\t\r:quit\r";
    let (ma, out, err) = chay(input, true);
    assert_eq!(ma, 0, "{err}");
    assert!(
        out.contains("gap  fn gap(x: int) -> int"),
        "Tab :doc chưa hoàn thành hàm phiên: out={out:?} err={err:?}"
    );
    assert!(
        out.contains("str.upper  str.upper(str) -> str"),
        "Tab :doc chưa hoàn thành std: out={out:?} err={err:?}"
    );
    // `Diem.x` không phải phương thức (trường bắt đầu `x`), Tab sẽ hoàn thành `Diem.x` không có
    // trong danh sách doc ⇒ không ghi gì; chỉ cần không panic và các ứng viên trước vẫn đúng.
    assert!(!err.contains("panic"), "{err}");

    // Phương thức impl: `Diem.tong` là ứng viên unique sau `Diem.to`.
    let input2 = "type Diem:\r    x: int\r\rimpl Diem:\r    fn tong(self) -> int:\r        self.x\r\r:doc Diem.to\t\r:quit\r";
    let (ma2, out2, err2) = chay(input2, true);
    assert_eq!(ma2, 0, "{err2}");
    assert!(
        out2.contains("Diem.tong  fn Diem.tong(self) -> int"),
        "Tab :doc chưa hoàn thành Diem.tong: out={out2:?} err={err2:?}"
    );
}

/// **ST-1331 (VD-970)** — Tab sau `:doc ` hoàn thành trường bản ghi `Type.field` và biến thể
/// enum `Enum.Variant` trong phiên (kể cả sau dấu chấm).
#[test]
fn st1331_tab_doc_truong_va_bien_the_enum() {
    let input = "type Diem:\r    x: int\r\renum Mau:\r    Do\r\r:doc Diem.\t\r:doc Mau.\t\r:quit\r";
    let (ma, out, err) = chay(input, true);
    assert_eq!(ma, 0, "{err}");
    assert!(
        out.contains("Diem.x  x: int"),
        "Tab :doc chưa hoàn thành trường Diem.x: out={out:?} err={err:?}"
    );
    assert!(
        out.contains("Mau.Do  Do"),
        "Tab :doc chưa hoàn thành biến thể Mau.Do: out={out:?} err={err:?}"
    );
}

/// **ST-1413** — Tab `:doc` hoàn thành method sugar của 7 kiểu thời gian (`Instant.ep` →
/// `Instant.epoch_ms`, `PlainDate.ad` → `PlainDate.add_days`, `timezone.n` → `timezone.name`).
#[test]
fn st1413_tab_doc_method_thoi_gian() {
    let input = ":doc Instant.ep\t\r:doc PlainDate.ad\t\r:doc timezone.n\t\r:quit\r";
    let (ma, out, err) = chay(input, true);
    assert_eq!(ma, 0, "{err}");
    assert!(
        out.contains("Instant.epoch_ms  time.instant_ms(Instant) -> int"),
        "Tab Instant.epoch_ms thiếu: out={out:?} err={err:?}"
    );
    assert!(
        out.contains(
            "PlainDate.add_days  time.date_add_days(PlainDate, int) -> Result[PlainDate, Error]"
        ),
        "Tab PlainDate.add_days thiếu: out={out:?} err={err:?}"
    );
    assert!(
        out.contains("timezone.name  time.zone_name(TimeZone) -> str"),
        "Tab timezone.name thiếu: out={out:?} err={err:?}"
    );
}
