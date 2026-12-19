// SPDX-License-Identifier: MIT OR Apache-2.0
//! Chuyển từ `repl.rs` (ST-1216): test PTY giả của REPL, kể cả `--lang` chẩn đoán.

//! **ST-313c (VD-289)** — 4 ca PTY giả chuyển từ `vis-cli/tests/cli_it/repl_term.rs`
//! (test API thư viện về đúng crate chủ; không thêm dependency cho conformance).

use super::{run_with, Format, Lang};
use std::io::Cursor;
use vish_edit::History;

fn chay_phien_lang(input: &str, tty: bool, format: Format, lang: Lang) -> (i32, String, String) {
    let mut inp = Cursor::new(input.as_bytes().to_vec());
    let mut out = Vec::new();
    let mut err = Vec::new();
    let ma = run_with(
        &mut inp,
        &mut out,
        &mut err,
        tty,
        format,
        lang,
        History::default(),
    )
    .expect("phiên repl");
    (
        ma,
        String::from_utf8(out).expect("stdout UTF-8"),
        String::from_utf8(err).expect("stderr UTF-8"),
    )
}

fn chay_phien(input: &str, tty: bool, format: Format) -> (i32, String, String) {
    chay_phien_lang(input, tty, format, Lang::Vi)
}

#[test]
fn pty_gia_editor_text_va_prompt_stderr() {
    let (ma, out, err) = chay_phien("print(1)\r:quit\r", true, Format::Text);
    assert_eq!(ma, 0);
    assert_eq!(out, "1\n", "stdout chỉ có kết quả chương trình");
    assert!(!out.contains('\x1b'), "stdout không được có ANSI: {out:?}");
    assert!(err.contains("vis> "), "prompt phải ở stderr: {err:?}");
    assert!(err.contains(":help"), "lời chào ở stderr: {err:?}");
}

#[test]
fn pty_gia_editor_giu_trang_thai_va_rollback() {
    let input =
        "let x = 1\rprint(x)\rlet y: int = \"s\"\rprint(x + 1)\r:type x\r:reset\rprint(2)\r:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::Text);
    assert_eq!(ma, 0);
    assert_eq!(
        out, "1\n2\nint\n(đã xoá trạng thái)\n2\n",
        "stdout: {out:?}"
    );
    assert!(err.contains("VS0412"), "lỗi kiểu phải ở stderr: {err:?}");
}

#[test]
fn pty_gia_doc_in_chu_ky_std_va_method() {
    let (ma, out, err) = chay_phien(
        ":doc str.split\r:doc map.entries\r:doc khong.co\r:quit\r",
        true,
        Format::Text,
    );
    assert_eq!(ma, 0);
    assert!(
        out.contains("str.split(str, str) -> list[str]"),
        "thiếu chữ ký std: {out:?}"
    );
    assert!(
        out.contains("map.entries(map[K, V]) -> list[tuple[K, V]]"),
        "thiếu chữ ký method: {out:?}"
    );
    assert!(
        err.contains("không thấy `khong.co`"),
        "lỗi :doc phải ở stderr: {err:?}"
    );
}

#[test]
fn pty_gia_editor_viterm_hello_text_diag_bye() {
    let input = "print(1)\rprint(1 +)\r:type 2\r:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::ViTerm);
    assert_eq!(ma, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert!(
        lines[0].starts_with(r#"{"v":1,"t":"hello","proto":"vish-term/1""#),
        "khung đầu phải hello: {out:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains(r#""t":"text""#) && l.contains(r#""s":"1\n""#)),
        "thiếu text 1: {out:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains(r#""t":"diag""#) && l.contains("VS")),
        "thiếu diag: {out:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains(r#""t":"text""#) && l.contains(r#""s":"int\n""#)),
        "thiếu text int: {out:?}"
    );
    assert_eq!(lines.last().copied(), Some(r#"{"v":1,"t":"bye"}"#));
    assert!(!out.contains('\x1b'), "khung không được có ANSI");
    assert!(err.contains("vis> "), "editor vẫn prompt stderr: {err:?}");
}

#[test]
fn pty_gia_ctrl_c_thoat_130_va_dong_khung() {
    let (ma, out, _err) = chay_phien("print(1)\r\x03", true, Format::ViTerm);
    assert_eq!(ma, 130);
    assert_eq!(out.lines().last(), Some(r#"{"v":1,"t":"bye"}"#));
}

#[test]
fn st893_repl_tran_buffer_va_khoi_comment_lon() {
    let mut input = String::from("let x = (\n");
    input.push_str(&format!("# {}\n", "a".repeat(1024 * 1024 + 10)));
    input.push_str("print(2)\n:quit\n");
    let (ma, out, err) = chay_phien(&input, false, Format::Text);
    assert_eq!(ma, 0);
    assert!(out.contains("2\n"), "phiên phải sống tiếp: {out:?} {err:?}");
    assert!(err.contains("vượt quá"), "phải báo tràn buffer: {err:?}");
    let input = format!("let x = (\n{}1)\nprint(x)\n:quit\n", "# c\n".repeat(2000));
    let (ma, out, err) = chay_phien(&input, false, Format::Text);
    assert_eq!(ma, 0, "{err}");
    assert!(
        out.contains("1\n"),
        "khối comment lớn phải chạy: {out:?} {err:?}"
    );
}
#[test]
fn st1064_repl_load_tu_choi_tep_qua_tran() {
    let d = std::env::temp_dir().join(format!("vis-repl-1064-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("lon.vis");
    let f = std::fs::File::create(&p).unwrap();
    f.set_len(16 * 1024 * 1024 + 1).unwrap();
    drop(f);
    let input = format!(":load {}\nprint(2)\n:quit\n", p.display());
    let (ma, out, err) = chay_phien(&input, false, Format::Text);
    assert_eq!(ma, 0, "{err}");
    assert!(out.contains("2\n"), "phiên sống tiếp: {out:?}");
    assert!(err.contains("vượt trần"), "{err:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1216** — `--lang` dịch chẩn đoán có `MsgId` (text + viterm); Vi giữ nguyên byte.
#[test]
fn st1216_repl_lang_dich_chan_doan_text_va_viterm() {
    let input = "let y: int = \"s\"\n:quit\n";
    let (ma, _out, err_vi) = chay_phien_lang(input, false, Format::Text, Lang::Vi);
    assert_eq!(ma, 0);
    assert!(
        err_vi.contains("khai báo `let`") && err_vi.contains("cần `int`"),
        "{err_vi}"
    );
    let (ma, _out, err_en) = chay_phien_lang(input, false, Format::Text, Lang::En);
    assert_eq!(ma, 0);
    assert!(err_en.contains("type mismatch"), "{err_en}");
    assert!(!err_en.contains("khai báo `let`"), "{err_en}");
    let (ma, out, _err) = chay_phien_lang(input, false, Format::ViTerm, Lang::En);
    assert_eq!(ma, 0);
    assert!(out.contains(r#""t":"diag""#), "{out}");
    assert!(out.contains("type mismatch"), "{out}");
    assert!(!out.contains("khai báo `let`"), "{out}");
}

/// **ST-1312 (VD-956)** — `:doc` tra cả khai báo người dùng trong phiên: hàm, bản ghi,
/// phương thức `Type.method`; vẫn fallback std và báo lỗi khi không thấy.
#[test]
fn pty_gia_doc_khai_bao_nguoi_dung_trong_phien() {
    let input = "fn gap(x: int) -> int:\r    x * 2\r\r:doc gap\rtype Diem:\r    x: int\r    y: int\r\r:doc Diem\rimpl Diem:\r    fn tong(self) -> int:\r        self.x + self.y\r\r:doc Diem.tong\r:doc str.split\r:doc khong.co\r:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::Text);
    assert_eq!(ma, 0);
    assert!(
        out.contains("gap  fn gap(x: int) -> int"),
        "thiếu hàm phiên: {out:?}"
    );
    assert!(
        out.contains("Diem  type Diem { x: int, y: int }"),
        "thiếu bản ghi phiên: {out:?}"
    );
    assert!(
        out.contains("Diem.tong  fn Diem.tong(self) -> int"),
        "thiếu phương thức impl: {out:?}"
    );
    assert!(
        out.contains("str.split  str.split(str, str) -> list[str]"),
        "mất fallback std: {out:?}"
    );
    assert!(
        err.contains("không thấy `khong.co`"),
        "lỗi :doc phải ở stderr: {err:?}"
    );
}

/// **ST-1327 (VD-966)** — `:doc <receiver>.` liệt kê thành viên: trường + phương thức phiên,
/// hàm std và method lõi; receiver lạ vẫn báo lỗi như cũ.
#[test]
fn st1327_doc_liet_ke_thanh_vien() {
    let input = "type Diem:\r    x: int\r    y: int\r\rimpl Diem:\r    fn tong(self) -> int:\r        self.x + self.y\r\r:doc Diem.\r:doc list.\r:doc str.\r:doc khong.\r:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::Text);
    assert_eq!(ma, 0, "{err}");
    for item in [
        "Diem.y  y: int",
        "Diem.x  x: int",
        "Diem.tong  fn Diem.tong(self) -> int",
        "list.len  list.len(list[T]) -> int",
        "str.split  str.split(str, str) -> list[str]",
        "str.center  str.center(str, int, str) -> str",
    ] {
        assert!(out.contains(item), "thiếu `{item}`: out={out:?}");
    }
    assert!(
        err.contains("không thấy `khong.`"),
        "receiver lạ phải báo lỗi: {err:?}"
    );
}

/// **ST-1330 (VD-969)** — `:doc Type.field` và `:doc Enum.Variant` tra trường/biến thể trong phiên.
#[test]
fn st1330_doc_truong_va_bien_the_enum() {
    let input = "type Diem:\r    x: int\r    y: int\r\renum Mau:\r    Do\r    Xanh\r    Cap(r: int, g: int, b: int)\r\r:doc Diem.x\r:doc Mau.Do\r:doc Mau.Cap\r:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::Text);
    assert_eq!(ma, 0, "{err}");
    for item in [
        "Diem.x  x: int",
        "Mau.Do  Do",
        "Mau.Cap  Cap(r: int, g: int, b: int)",
    ] {
        assert!(out.contains(item), "thiếu `{item}`: out={out:?}");
    }
}

/// **ST-1350 (VD-989)** — `:doc <Enum>.` liệt kê đủ biến thể enum trong phiên (rỗng + có trường),
/// kể cả sau khi đã có `impl`/phương thức, sắp theo nhãn.
#[test]
fn st1350_doc_liet_ke_bien_the_enum() {
    let input = "enum Mau:\r    Do\r    Xanh\r    Cap(r: int, g: int, b: int)\r\r:doc Mau.\r:doc list.\r:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::Text);
    assert_eq!(ma, 0, "{err}");
    for item in [
        "Mau.Do  Do",
        "Mau.Xanh  Xanh",
        "Mau.Cap  Cap(r: int, g: int, b: int)",
        "list.len  list.len(list[T]) -> int",
    ] {
        assert!(out.contains(item), "thiếu `{item}`: out={out:?}");
    }
    assert!(!out.contains("Mau.Do  Do\r\nMau.Do"), "trùng lặp: {out:?}");
}

/// **ST-1351 (VD-990)** — `:doc <extern cmd>` giữ `--tên` cho tham số có tên và `...rest: T`
/// (không in lớp `list[T]` của variadic); tên extern vẫn hoàn thành sau `:doc`.
#[test]
fn st1351_doc_extern_cmd_du_tham_so() {
    let input = "extern cmd git(sub: str, --oneline: bool, ...rest: str)\r:doc git\r:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::Text);
    assert_eq!(ma, 0, "{err}");
    assert!(
        out.contains("extern cmd git(sub: str, --oneline: bool, ...rest: str)"),
        "thiếu chữ ký extern đủ tham số: out={out:?}"
    );
}

/// **ST-1353 (VD-992)** — `:doc std.` liệt kê mọi module chuẩn kèm số hàm (sắp byte, không lỗi).
#[test]
fn st1353_doc_liet_ke_module_std() {
    let input = ":doc std.\r:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::Text);
    assert_eq!(ma, 0, "{err}");
    for item in [
        "std.fs  std/fs (",
        "std.str  std/str (",
        "std.list  std/list (",
        "std.path  std/path (",
    ] {
        assert!(out.contains(item), "thiếu `{item}`: out={out:?}");
    }
    let lines = out.lines().filter(|l| l.starts_with("std.")).count();
    assert_eq!(
        lines,
        vis_hir::stdlib::MODULES.len(),
        "số module std: out={out:?}"
    );
    assert!(!err.contains("không thấy"), "không được báo lỗi: {err:?}");
}

/// **ST-1360 (VD-999)** — `:doc std.<module>` liệt kê thành viên module và
/// `:doc std.<module>.<fn>` tra chữ ký như dạng không có tiền tố `std.`.
#[test]
fn st1360_doc_biet_danh_std_module() {
    let input = ":doc std.str\r:doc std.str.split\r:doc std.fs.\r:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::Text);
    assert_eq!(ma, 0, "{err}");
    for item in [
        "str.split  str.split(str, str) -> list[str]",
        "str.upper  str.upper(str) -> str",
        "fs.read  fs.read(str | path) -> Result[str, Error]",
    ] {
        assert!(out.contains(item), "thiếu `{item}`: out={out:?}");
    }
    assert!(!err.contains("không thấy"), "không được báo lỗi: {err:?}");
}

/// **ST-1372** — hồi quy PTY giả: trạng thái `var` phải sống qua `if`, `for`, lời gọi hàm
/// đột biến trong biểu thức (kể cả tuple), và lỗi kiểu không làm mất trạng thái trước.
#[test]
fn st1372_ptty_trang_thai_qua_if_for_bieu_thuc() {
    let input = "\
var x = 0\r
if true: x = 1\r
print(x)\r
for i in 0..4:\r
    x += i\r
\r
print(x)\r
fn bump(n: int) -> int:\r
    x = x + n\r
    x\r
\r
let z = bump(2)\r
print(z)\r
let w = (bump(3), x)\r
print(w)\r
print(x)\r
let bad: int = \"s\"\r
print(x)\r
:quit\r";
    let (ma, out, err) = chay_phien(input, true, Format::Text);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(
        out, "1\n7\n9\n[12, 12]\n12\n12\n",
        "stdout: {out:?} stderr: {err:?}"
    );
    assert!(err.contains("VS0412"), "lỗi kiểu phải ở stderr: {err:?}");
}

/// **ST-1412** — REPL TTY ghi lịch sử bền khi truyền `History::new(Some(path))` (cùng đường
/// `vis repl --history <tệp>`/mặc định `$VIS_HOME/repl-history`) và nạp lại phiên sau; tệp tạo
/// mới có quyền 0600 trên Unix.
#[test]
fn st1412_repl_history_ghi_va_nap_lai() {
    let d = std::env::temp_dir().join(format!("vis-repl-hist-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    let p = d.join("history");
    let mut inp = Cursor::new("let x = 1\rprint(x)\r:quit\r".as_bytes().to_vec());
    let mut out = Vec::new();
    let mut err = Vec::new();
    let h = History::new(Some(p.clone())).expect("history mới");
    let ma = run_with(
        &mut inp,
        &mut out,
        &mut err,
        true,
        Format::Text,
        Lang::Vi,
        h,
    )
    .expect("phiên repl");
    assert_eq!(ma, 0);
    assert_eq!(String::from_utf8(out).unwrap(), "1\n");
    let h2 = History::new(Some(p.clone())).expect("nạp lại history");
    let ds = h2.entries();
    assert!(
        ds.iter().any(|s| s == "let x = 1"),
        "thiếu dòng lệnh: {ds:?}"
    );
    assert!(ds.iter().any(|s| s == "print(x)"), "thiếu print: {ds:?}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&p).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            mode & 0o077,
            0,
            "history phải private (0600), mode={mode:o}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
