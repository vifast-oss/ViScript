// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310b (VD-285)** — `vis repl` dùng `vish-edit` + `vish-term`:
//! - **PTY giả** = chuỗi byte qua `run_with` (editor thật, không cần tty của HĐH) — xanh 3 OS.
//! - Non-TTY = ống thật: stdout **sạch** (không ANSI, không khung), stderr chỉ chẩn đoán.
//! - `--format viterm` = khung JSON Lines `vish-term/1` (`hello` … `bye`).

use std::io::Write;
use std::process::{Command, Stdio};

fn chay_vis_env(
    args: &[&str],
    stdin: &str,
    envs: &[(&str, &str)],
    cwd: Option<&std::path::Path>,
) -> (i32, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_vis"));
    cmd.args(args)
        .env_remove("VIS_LANG")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in envs {
        cmd.env(k, v);
    }
    if let Some(d) = cwd {
        cmd.current_dir(d);
    }
    let mut con = cmd.spawn().expect("spawn vis");
    let mut vao = con.stdin.take().expect("stdin");
    // **ST-1457**: child có thể thoát sớm (vd flag sai ⇒ exit 2) trước khi đọc hết stdin;
    // BrokenPipe là hợp lệ, chỉ panic với lỗi ghi khác.
    if let Err(e) = vao.write_all(stdin.as_bytes()) {
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "ghi stdin: {e}");
    }
    drop(vao);
    let o = con.wait_with_output().expect("chờ vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn chay_vis(args: &[&str], stdin: &str) -> (i32, String, String) {
    chay_vis_env(args, stdin, &[], None)
}

#[test]
fn non_tty_pipe_sach_khong_prompt_khong_ansi() {
    let (ma, out, err) = chay_vis(&["repl"], "print(1)\n:type 1\n:quit\n");
    assert_eq!(ma, 0);
    assert_eq!(out, "1\nint\n", "stdout pipe: {out:?}");
    assert!(!out.contains('\x1b'));
    assert!(!out.contains("\"t\":"));
    assert!(!err.contains("vis> "), "non-TTY không prompt: {err:?}");
    assert!(!err.contains(":help"), "non-TTY không lời chào: {err:?}");
}

#[test]
fn format_viterm_qua_ong_mo_hello_dong_bye() {
    let (ma, out, err) = chay_vis(
        &["repl", "--format", "viterm"],
        "print(1)\nprint(1 +)\n:quit\n",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    let lines: Vec<&str> = out.lines().collect();
    assert!(
        lines[0].starts_with(r#"{"v":1,"t":"hello","proto":"vish-term/1""#),
        "khung đầu phải hello: {out:?}"
    );
    assert!(lines.iter().any(|l| l.contains(r#""t":"text""#)));
    assert!(lines.iter().any(|l| l.contains(r#""t":"diag""#)));
    assert_eq!(lines.last().copied(), Some(r#"{"v":1,"t":"bye"}"#));
    assert!(
        lines.iter().all(|l| l.starts_with(r#"{"v":1,"t":""#)),
        "mọi dòng stdout phải là khung: {out:?}"
    );
    assert!(err.is_empty(), "viterm không rò stderr: {err:?}");
}

#[test]
fn format_viterm_dang_dau_bang() {
    let (ma, out, _err) = chay_vis(&["repl", "--format=viterm"], "print(1)\n:quit\n");
    assert_eq!(ma, 0);
    assert!(out.starts_with(r#"{"v":1,"t":"hello""#), "{out:?}");
}

#[test]
fn format_la_la_loi_dung_exit_2() {
    let (ma, out, err) = chay_vis(&["repl", "--format", "xml"], ":quit\n");
    assert_eq!(ma, 2);
    assert!(out.is_empty(), "{out:?}");
    assert!(err.contains("--format"), "{err:?}");
    assert!(err.contains("text|viterm"), "{err:?}");
}

// ---------------------------------------------------------------------------
// **ST-824** — REPL v2: nhập đa dòng, tự in giá trị, `:env`/`:load`.
// ---------------------------------------------------------------------------

#[test]
fn st824_da_dong_va_tu_in_gia_tri() {
    let (ma, out, err) = chay_vis(
        &["repl"],
        "fn f(x: int) -> int:\n    x + 1\n\nprint(f(4))\nf(5)\n1 + 2\n\"hi\"\n:quit\n",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(
        out, "5\n=> 6 : int\n=> 3 : int\n=> \"hi\" : str\n",
        "stdout: {out:?} stderr: {err:?}"
    );
}

#[test]
fn st824_ngoac_mo_va_khoi_khong_loi() {
    let (ma, out, err) = chay_vis(
        &["repl"],
        "print(1 +\n2)\nif true:\n    print(9)\n\n:quit\n",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "3\n9\n", "stdout: {out:?}");
}

#[test]
fn st824_print_khong_lap_va_env() {
    let (ma, out, err) = chay_vis(&["repl"], "let x = 5\nprint(x)\nx + 1\n:env\n:quit\n");
    assert_eq!(ma, 0, "stderr: {err}");
    let dong: Vec<&str> = out.lines().collect();
    assert_eq!(dong[0], "5", "print(x) một lần: {out:?}");
    assert_eq!(dong[1], "=> 6 : int", "{out:?}");
    assert!(dong.contains(&"x: int"), "env phải có `x: int`: {out:?}");
}

/// **ST-839 (`ST-824b`)** — state bền: đột biến **bên trong hàm** và **vòng lặp** không
/// mất qua lượt (env cấp tệp được khôi phục thay vì phát lại prefix).
#[test]
fn st839_state_ben_qua_ham_va_vong_lap() {
    let (ma, out, err) = chay_vis(
        &["repl"],
        "var c = 0\nfn inc(): c = c + 1\ninc()\ninc()\nc\nfor i in 0..3:\n    c = c + 1\n\nc\n:quit\n",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(
        out, "=> 2 : int\n=> 5 : int\n",
        "stdout: {out:?} stderr: {err:?}"
    );
}

/// **ST-879 (VD-892/VD-902)** — đột biến `var` cấp tệp qua `if`/`elif`/`while`/`for` lồng nhau
/// phải sống sang lượt sau, không phụ thuộc prefix chỉ giữ câu lệnh cấp tệp.
#[test]
fn st879_dot_bien_qua_if_elif_while_for_long_nhau() {
    let (ma, out, err) = chay_vis(
        &["repl"],
        "\
var c = 0
let n = 0
if c == 0:
    c = 1
if false:
    c = 99
elif c == 1:
    c = 2
else:
    c = 50

c
while c < 5:
    c = c + 1

c
for i in 0..3:
    if i % 2 == 0:
        c = c + 10
    else:
        c = c + 1

c
:quit
",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(
        out, "=> 2 : int\n=> 5 : int\n=> 26 : int\n",
        "stdout: {out:?} stderr: {err:?}"
    );
}

/// **ST-839** — khai báo mới dựa trên state đã đột biến phải giữ đúng giá trị qua lượt.
#[test]
fn st839_khai_bao_moi_doc_state_da_dot_bien() {
    let (ma, out, err) = chay_vis(
        &["repl"],
        "var c = 0\nfn inc(): c = c + 1\ninc()\nlet d = c * 10\nd\n:quit\n",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "=> 10 : int\n", "stdout: {out:?} stderr: {err:?}");
}

#[test]
fn st824_load_tep_nguyen_tu() {
    let d = std::env::temp_dir().join(format!("vis-repl-load-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục");
    let f = d.join("nap.vis");
    std::fs::write(
        &f,
        "fn double(n: int) -> int:\n    n * 2\n\nlet y = 7\nprint(double(y))\n",
    )
    .expect("ghi tệp");
    let input = format!(":load {}\ny\ndouble(3)\n:quit\n", f.display());
    let (ma, out, err) = chay_vis(&["repl"], &input);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "14\n=> 7 : int\n=> 6 : int\n", "stdout: {out:?}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1080_repl_ong_dong_qua_tran_van_dong_bo_dong_sau() {
    let mut input = "a".repeat(2 * 1024 * 1024);
    input.push_str("\nprint(7)\n:quit\n");
    let (ma, out, err) = chay_vis(&["repl"], &input);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "7\n", "stdout: {out:?}");
    assert!(
        err.contains("vượt quá 1048576 byte"),
        "stderr phải báo vượt trần đúng một lần: {err:?}"
    );
}

// ---------------------------------------------------------------------------
// **ST-1216** — `--lang` / `VIS_LANG` / `[diagnostics] lang` cho chẩn đoán REPL.
// ---------------------------------------------------------------------------

#[test]
fn st1216_repl_lang_cli_env_va_loi_dung() {
    let input = "let y: int = \"s\"\n:quit\n";
    for args in [vec!["repl", "--lang", "en"], vec!["repl", "--lang=en"]] {
        let (ma, _out, err) = chay_vis(&args, input);
        assert_eq!(ma, 0, "stderr: {err}");
        assert!(err.contains("type mismatch"), "{args:?}: {err}");
        assert!(!err.contains("khai báo `let`"), "{args:?}: {err}");
    }
    let (ma, _out, err) = chay_vis_env(&["repl"], input, &[("VIS_LANG", "en")], None);
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(
        err.contains("type mismatch") && !err.contains("khai báo `let`"),
        "{err}"
    );
    let (ma, out, err) = chay_vis(&["repl", "--lang", "xx"], ":quit\n");
    assert_eq!(ma, 2);
    assert!(out.is_empty(), "{out:?}");
    assert!(
        err.contains("--lang") && err.contains("vi|en|ja|zh|ko"),
        "{err}"
    );
    // Vi mặc định byte-identical: câu Việt như trước.
    let (ma, _out, err) = chay_vis(&["repl"], input);
    assert_eq!(ma, 0);
    assert!(err.contains("khai báo `let`"), "{err}");
}

#[test]
fn st1216_repl_lang_tu_vis_toml() {
    let d = std::env::temp_dir().join(format!("vis-repl-lang-toml-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[diagnostics]\nlang = \"en\"\n",
    )
    .unwrap();
    let input = "let y: int = \"s\"\n:quit\n";
    let (ma, _out, err) = chay_vis_env(&["repl"], input, &[], Some(&d));
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(err.contains("type mismatch"), "vis.toml lang=en: {err}");
    // CLI thắng vis.toml.
    let (ma, _out, err) = chay_vis_env(&["repl", "--lang", "vi"], input, &[], Some(&d));
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(err.contains("khai báo `let`"), "{err}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1372** — `:load` chạy tệp vào cùng phiên, giữ đột biến trong `if`/`for`/biểu thức;
/// tệp lỗi kiểu hoặc lỗi runtime không phá biến đã có trong phiên.
#[test]
fn st1372_repl_load_giu_trang_thai_va_loi_khong_pha() {
    let d = std::env::temp_dir().join(format!("vis-repl-1372-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục");
    let ok = d.join("nap_state.vis");
    std::fs::write(
        &ok,
        "\
var loaded = 10
fn bump_loaded(n: int) -> int:
    loaded = loaded + n
    loaded

if true:
    bump_loaded(2)

for i in 0..3:
    loaded += i

let expr = (bump_loaded(1), loaded)
",
    )
    .expect("ghi tệp");
    let bad_type = d.join("bad_type.vis");
    std::fs::write(&bad_type, "let bad: int = \"s\"\nlet newvar = 99\n").expect("ghi tệp");
    let bad_runtime = d.join("bad_runtime.vis");
    std::fs::write(&bad_runtime, "loaded = 999\npanic(\"no\")\n").expect("ghi tệp");
    let input = format!(
        "var keep = 5\n:load {}\nloaded\nexpr\nbump_loaded(4)\nloaded\n:load {}\nkeep\nloaded\n:load {}\nkeep\nloaded\n:quit\n",
        ok.display(),
        bad_type.display(),
        bad_runtime.display()
    );
    let (ma, out, err) = chay_vis(&["repl"], &input);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(
        out, "=> 16 : int\n=> [16, 16] : tuple[int, int]\n=> 20 : int\n=> 20 : int\n=> 5 : int\n=> 20 : int\n=> 5 : int\n=> 20 : int\n",
        "stdout: {out:?}"
    );
    assert!(err.contains("VS0412"), "lỗi kiểu: {err:?}");
    assert!(err.contains("VS0501"), "lỗi runtime: {err:?}");
    assert!(
        !out.contains("999"),
        "đột biến của lượt lỗi không được commit: {out:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1372** — `fn main` trong REPL/`:load` chỉ là hàm thường: không tự chạy mỗi lượt,
/// không chặn câu lệnh cấp tệp; gọi tay `main()` vẫn chạy.
#[test]
fn st1372_repl_main_khong_chiem_phien() {
    let d = std::env::temp_dir().join(format!("vis-repl-1372-main-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục");
    let f = d.join("co_main.vis");
    std::fs::write(
        &f,
        "\
fn main():
    print(\"main\")

var loaded = 7
if true:
    loaded += 1

print(loaded)
",
    )
    .expect("ghi tệp");
    let input = format!(":load {}\nloaded\nmain()\n:quit\n", f.display());
    let (ma, out, err) = chay_vis(&["repl"], &input);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(
        out, "8\n=> 8 : int\nmain\n",
        "stdout: {out:?} stderr: {err:?}"
    );
    let input = "fn main():\n    print(\"main\")\n\nlet x = 2\nprint(x)\nmain()\n:quit\n";
    let (ma, out, err) = chay_vis(&["repl"], input);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "2\nmain\n", "stdout: {out:?} stderr: {err:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1372** — `await` cấp tệp chạy trong REPL, kể cả task tạo ở lượt trước; đột biến
/// trong tác vụ async vẫn giữ qua lượt.
#[test]
fn st1372_repl_top_level_await_giu_trang_thai() {
    let input = "\
var count = 0
async fn tinh(n: int) -> int:
    count = count + 1
    n * 2

let task = tinh(21)
count
await task
count
:quit
";
    let (ma, out, err) = chay_vis(&["repl"], input);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(
        out, "=> 1 : int\n=> 42 : int\n=> 1 : int\n",
        "stdout: {out:?} stderr: {err:?}"
    );
}

/// **ST-1258** — lỗi chuỗi một dòng/interpolation hở không được coi là chuỗi ba nháy đang
/// chờ: phải báo lỗi và nộp dòng kế tiếp, không nuốt đến `:quit`.
#[test]
fn st1258_repl_chuoi_mot_dong_ho_khong_treo() {
    for (input, ma_loi) in [
        ("let x = \"abc\n1+1\n:quit\n", "VS0101"),
        ("let x = \"a {b\"\n1+1\n:quit\n", "VS0108"),
    ] {
        let (ma, out, err) = chay_vis(&["repl"], input);
        assert_eq!(ma, 0, "{ma_loi}: stderr: {err}");
        assert!(err.contains(ma_loi), "{ma_loi}: thiếu chẩn đoán: {err:?}");
        assert!(
            out.contains("=> 2 : int"),
            "{ma_loi}: dòng sau không được thực thi: {out:?}"
        );
    }
}

/// **ST-1399** — `use`/`from … use` sống qua lượt như mọi khai báo prefix; `:doc <module>`
/// không cần `std.`; chẩn đoán kiểu/runtime có `dòng:cột` thật (không còn `0:0`) ở cả text
/// và khung `viterm`.
#[test]
fn st1399_use_giu_qua_luot_va_chan_doan_co_vi_tri() {
    let (ma, out, err) = chay_vis(
        &["repl"],
        "use std/time\nlet z = time.zone_utc()\nz.name()\n:type z\n:doc time.now_ms\n:doc time\n:quit\n",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(err.is_empty(), "stderr: {err:?}");
    assert_eq!(
        out.lines().next(),
        Some("=> \"UTC\" : str"),
        "use phải sống qua lượt: {out:?}"
    );
    assert_eq!(out.lines().nth(1), Some("TimeZone"), "{out:?}");
    assert!(
        out.contains("time.now_ms  time.now_ms() -> int"),
        ":doc std.time.now_ms: {out:?}"
    );
    assert!(
        out.contains("time.instant_now  time.instant_now() -> Instant"),
        ":doc time liệt kê module: {out:?}"
    );

    let (ma, out, err) = chay_vis(&["repl"], "from std/str use upper\nupper(\"ok\")\n:quit\n");
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "=> \"OK\" : str\n", "{out:?}");

    let (ma, _out, err) = chay_vis(&["repl"], "let a = 1\nlet b: int = \"x\"\n:quit\n");
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(err.contains("-:2:14: VS0412"), "vị trí kiểu: {err:?}");
    assert!(!err.contains("0:0"), "không còn 0:0: {err:?}");

    let (ma, _out, err) = chay_vis(&["repl"], "let a = 1\na / 0\n:quit\n");
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(err.contains("-:2:1: VS0502"), "vị trí runtime: {err:?}");

    let (ma, out, err) = chay_vis(
        &["repl", "--format", "viterm"],
        "let a = 1\nlet b: int = \"x\"\na / 0\n:quit\n",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    let diag: Vec<&str> = out
        .lines()
        .filter(|l| l.contains("\"t\":\"diag\""))
        .collect();
    assert_eq!(diag.len(), 2, "hai chẩn đoán: {out:?}");
    assert!(
        diag[0].contains(r#""location":{"path":"-","line":2,"col":14}"#),
        "kiểu trong viterm: {}",
        diag[0]
    );
    assert!(
        diag[1].contains(r#""location":{"path":"-","line":2,"col":1}"#),
        "runtime trong viterm: {}",
        diag[1]
    );
}

/// **ST-1406** — `:doc` liệt kê method sugar của bảy kiểu thời gian (`:doc Instant.`,
/// `:doc PlainDate.`, `:doc timezone.`) kèm chữ ký hàm `std/time` tương ứng; một nguồn bảng
/// alias với tyck/runtime.
#[test]
fn st1406_doc_method_thoi_gian_va_alias_bang() {
    let (ma, out, err) = chay_vis(
        &["repl"],
        ":doc Instant.\n:doc PlainDate.\n:doc timezone.\n:quit\n",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    assert!(err.is_empty(), "stderr: {err:?}");
    assert!(
        out.contains("Instant.epoch_ms  time.instant_ms(Instant) -> int"),
        ":doc Instant.: {out:?}"
    );
    assert!(
        out.contains("Instant.format_utc  time.instant_format_utc(Instant) -> Result[str, Error]"),
        ":doc Instant.: {out:?}"
    );
    assert!(
        out.contains(
            "PlainDate.add_days  time.date_add_days(PlainDate, int) -> Result[PlainDate, Error]"
        ),
        ":doc PlainDate.: {out:?}"
    );
    assert!(
        out.contains("timezone.name  time.zone_name(TimeZone) -> str"),
        ":doc timezone.: {out:?}"
    );
    // Không lặp nhãn, sắp theo byte trong từng nhóm.
    let instant: Vec<&str> = out.lines().filter(|l| l.starts_with("Instant.")).collect();
    let mut sap = instant.clone();
    sap.sort();
    assert_eq!(instant, sap, "phải sắp theo byte: {instant:?}");
}

/// **ST-1412** — cờ `vis repl --history <tệp>` / `--no-history`: lỗi dùng exit 2; non-TTY vẫn
/// chạy sạch với `--no-history`; `--history=` rỗng/lặp bị từ chối.
#[test]
fn st1412_repl_co_lich_su_loi_dung_va_no_history() {
    let (ma, out, err) = chay_vis(&["repl", "--no-history"], "print(2)\n:quit\n");
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "2\n");
    assert!(err.is_empty(), "{err:?}");
    for args in [
        vec!["repl", "--history"],
        vec!["repl", "--history="],
        vec!["repl", "--history", "a", "--history", "b"],
        vec!["repl", "--no-history", "--history", "a"],
        vec!["repl", "--unknown"],
    ] {
        let (ma, out, err) = chay_vis(&args, ":quit\n");
        assert_eq!(ma, 2, "{args:?}: stderr={err}");
        assert!(out.is_empty(), "{args:?}: stdout={out}");
        assert!(err.contains("vis repl:"), "{args:?}: {err}");
    }
}
