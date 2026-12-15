// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-393b** — E2E `cmd --help`/`-h` qua seam `ha_stage` -> `HExpr::Lit(Str(help_text))`
//! (ADR-003-A, VD-449 §7.1, VD-450). Parity interp <-> VM, exit 0.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-cmdhelp-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn chay(d: &Path, tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let p = d.join(format!("{tag}.vish"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-strict-caps");
    if !vm {
        c.arg("--interp");
    }
    let o = c.arg(&p).output().expect("chạy");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

const SRC: &str = "cmd foo(x: int, --upper: bool = false) -> int:\n  x\n\nfoo --help\n";

#[test]
fn help_co_ban_in_ra_stdout_exit_0() {
    let d = tam("co-ban");
    let (c, o, e) = chay(&d, "h", SRC, false);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(
        o.contains("foo(x: int (bắt buộc), --upper) -> int"),
        "stdout: {o}"
    );
    assert!(o.contains("Tham số vị trí:"), "{o}");
    assert!(o.contains("Cờ:"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn help_co_ban_vm_parity() {
    let d = tam("vm");
    let (ci, oi, ei) = chay(&d, "i", SRC, false);
    let (cv, ov, ev) = chay(&d, "v", SRC, true);
    assert_eq!(ci, 0, "interp stderr: {ei}");
    assert_eq!(cv, 0, "vm stderr: {ev}");
    assert_eq!(oi, ov, "interp vs VM phải byte-identical");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn help_co_h_in_ra_stdout() {
    let d = tam("h-flag");
    let src = SRC.replace("foo --help", "foo -h");
    let (c, o, e) = chay(&d, "h", &src, false);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("foo(x: int (bắt buộc), --upper) -> int"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn help_tham_so_bat_buoc_van_in_duoc() {
    let d = tam("bat-buoc");
    let src = "cmd bar(n: int) -> int:\n  n\n\nbar --help\n";
    let (c, o, e) = chay(&d, "b", src, false);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("bar(n: int (bắt buộc)) -> int"), "{o}");
    assert!(o.contains("(bắt buộc)"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn opt_out_cmd_khai_help_khong_tu_sinh() {
    let d = tam("optout");
    let src = "cmd baz(--help: bool = false) -> int:\n  1\n\nbaz --help\n";
    let (c, o, e) = chay(&d, "o", src, false);
    // opt-out: cmd tự khai --help ⇒ không sinh help text; thân trả 1 (không in gì) ⇒ stdout "1", exit 0.
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(
        o.trim(),
        "1",
        "stdout phải là giá trị thân (1), không phải help text: {o}"
    );
    assert!(
        !o.contains("Tham số vị trí:"),
        "không được sinh help text khi opt-out: {o}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn help_pipe_lines() {
    let d = tam("pipe");
    let src = "cmd foo(x: int, --upper: bool = false) -> int:\n  x\n\nfoo --help | lines\n";
    let (c, o, e) = chay(&d, "p", src, false);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("foo(x: int (bắt buộc), --upper) -> int"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn help_echo_nhom_khong_kich_hoat() {
    let d = tam("echo-nhom");
    let src = "cmd foo(x: int, --upper: bool = false) -> int:\n  x\n\necho (foo --help)\n";
    let (c, _o, e) = chay(&d, "e", src, false);
    // Không được in help; lỗi cú pháp/type cho `help` ⇒ không exit 0 với help text.
    assert_ne!(c, 0, "phải lỗi, không sinh help");
    assert!(!e.is_empty(), "stderr phải có chẩn đoán");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn help_terminator_double_dash() {
    let d = tam("ddash");
    // `foo -- --help`: `--` kết thúc cờ, `--help` thành đối số vị trí ⇒ VS0602 (thiếu x) hoặc lỗi type.
    let src = "cmd foo(x: int, --upper: bool = false) -> int:\n  x\n\nfoo -- --help\n";
    let (c, _o, e) = chay(&d, "d", src, false);
    assert_ne!(c, 0, "phải lỗi vì thiếu x");
    assert!(!e.is_empty(), "stderr: {e}");
    let _ = std::fs::remove_dir_all(&d);
}
