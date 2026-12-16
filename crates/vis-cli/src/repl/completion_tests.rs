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
