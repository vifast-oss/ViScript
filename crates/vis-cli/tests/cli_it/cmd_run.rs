// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-18 — `.vish` chạy được: `vis check` = parse + `cmd_lower` + tyck, `vis run` chạy qua interp.
//!
//! Chạy **qua binary** (`CARGO_BIN_EXE_vis`) như `sem.rs`: mỗi ca là một tệp `.vish` tạm, so
//! **stdout byte**, mã thoát và mã chẩn đoán. Đỏ trước ST-18 vì `vis run *.vish` còn `Bail out!`.

use std::path::PathBuf;
use std::process::Command;

fn vis() -> &'static str {
    env!("CARGO_BIN_EXE_vis")
}

fn tam(ten: &str, noi_dung: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vis-cmd-run-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tạo thư mục tạm");
    let p = dir.join(format!("{ten}.vish"));
    std::fs::write(&p, noi_dung).expect("ghi tệp tạm");
    p
}

fn chay(ten: &str, src: &str) -> (i32, String, String) {
    let p = tam(ten, src);
    let out = Command::new(vis())
        .arg("run")
        .arg("--no-strict-caps")
        .arg(&p)
        .output()
        .expect("chạy vis run");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn check(ten: &str, src: &str) -> (i32, String) {
    let p = tam(ten, src);
    let out = Command::new(vis())
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr),
    )
}

#[test]
fn pipeline_ba_stage_chay() {
    let (code, out, err) = chay("ba-stage", "echo \"x\\ny\\nz\" | lines | take 2\n");
    assert_eq!((code, out.as_str()), (0, "[x, y]\n"), "stderr: {err}");
}

#[test]
fn flag_co_default() {
    // `--flag` + default: `--upper: bool = false` ⇒ bật thì in hoa (§A.7 `flag`, VD-40 #2).
    let (code, out, err) = chay("flag", "echo \"a\" \"b\" --upper\n");
    assert_eq!((code, out.as_str()), (0, "A B\n"), "stderr: {err}");
}

#[test]
fn hai_item_bang_cham_phay() {
    let (code, out, err) = chay("semi", "echo \"a\"; echo \"b\"\n");
    assert_eq!((code, out.as_str()), (0, "a\nb\n"), "stderr: {err}");
}

#[test]
fn lenh_khong_ton_tai_la_vs0501() {
    // **SỬA KÈM LÝ DO (ST-27)**: lệnh lạ nay là **chương trình ngoài** (§9.3) — không tìm thấy
    // chương trình là lỗi **lúc chạy** (`VS0501`), không còn `VS0601` tĩnh (exit 2).
    // **R9 (VD-178, C1)**: lỗi chạy có mã ⇒ exit **101** (trước: 1).
    let (code, out, err) = chay("khong-co", "khong_co \"x\"\n");
    assert_eq!(
        code, 101,
        "không tìm thấy chương trình = lỗi chạy: {err} / {out}"
    );
    assert!(err.contains("VS0501"), "stderr: {err}");
    assert!(err.contains("khong_co"), "phải nêu tên chương trình: {err}");
}

#[test]
fn sai_doi_so_la_vs0602() {
    let (code, _, err) = chay("sai-args", "echo\n");
    assert_eq!(code, 2, "stderr: {err}");
    assert!(err.contains("VS0602"), "stderr: {err}");
}

#[test]
fn noi_khong_duoc_la_vs0603() {
    let (code, _, err) = chay("noi", "echo \"a\" | take 1\n");
    assert_eq!(code, 2, "stderr: {err}");
    assert!(err.contains("VS0603"), "stderr: {err}");
}

#[test]
fn chay_nen_la_vs0605() {
    // **R9 (VD-178)**: chạy nền `&` ⇒ `VS0605` (tách khỏi `VS0604`).
    let (code, _, err) = chay("nen", "echo \"a\" &\n");
    assert_eq!(code, 2, "stderr: {err}");
    assert!(err.contains("VS0605"), "stderr: {err}");
}

#[test]
fn check_khong_con_bail_out() {
    let (code, out) = check("ok", "echo \"a\" | lines\n");
    assert_eq!(code, 0, "vis check phải xanh: {out}");
    assert!(!out.contains("Bail out!"), "không còn Bail out: {out}");
}

#[test]
fn check_no_extern_bao_vs0601() {
    // **SỬA KÈM LÝ DO (ST-27)**: mặc định `vis check` **cho** chương trình ngoài (xanh); chỉ khi
    // `--no-extern` mới `VS0601` — mã cũ, nghĩa mới ("không có lệnh và ngoài bị tắt").
    let p = tam("bad", "khong_co \"x\"\n");
    let out = Command::new(vis())
        .args(["check", "--no-extern"])
        .arg(&p)
        .output()
        .expect("chạy vis check --no-extern");
    let code = out.status.code().unwrap_or(-1);
    let tap = String::from_utf8_lossy(&out.stdout).to_string()
        + String::from_utf8_lossy(&out.stderr).as_ref();
    assert_eq!(code, 1, "TAP `not ok`: {tap}");
    assert!(tap.contains("VS0601"), "TAP: {tap}");
    // Mặc định (không cờ) phải **xanh**.
    let (code2, tap2) = check("bad2", "khong_co \"x\"\n");
    assert_eq!(code2, 0, "mặc định cho chương trình ngoài: {tap2}");
}

/// **ST-426 (VD-507)** — `vis run -e '<mã>'` chạy một dòng, parity tuyệt đối VM ≡ interp.
#[test]
fn run_e_mot_dong_parity_vm_interp() {
    let chay = |co: &[&str]| {
        let out = Command::new(vis())
            .arg("run")
            .args(co)
            .arg("--no-strict-caps")
            .arg("-e")
            .arg("print(1 + 2)")
            .output()
            .expect("chạy vis run -e");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let (ma, ra, loi) = chay(&[]);
    assert_eq!(ma, 0, "stderr: {loi}");
    assert_eq!(ra, "3\n");
    let (mi, ri, loi_i) = chay(&["--interp"]);
    assert_eq!(mi, 0, "stderr: {loi_i}");
    assert_eq!(ri, ra, "parity VM ≡ interp cho -e");
}

/// **ST-426 (VD-507)** — `vis <tệp.vis>` tự định tuyến như `vis run` (kể cả cờ đứng trước tệp).
#[test]
fn tu_dinh_tuyen_tep_vis() {
    let d = std::env::temp_dir().join(format!("vis-auto-route-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("tmp");
    let f = d.join("a.vis");
    std::fs::write(&f, "print(9)\n").expect("ghi");
    for co in [vec![], vec!["--interp"]] {
        let out = Command::new(vis())
            .args(&co)
            .arg(&f)
            .output()
            .expect("chạy vis <tệp>");
        assert_eq!(out.status.code().unwrap_or(-1), 0);
        assert_eq!(String::from_utf8_lossy(&out.stdout), "9\n");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **Sóng 159 (VD-557)** — `ulimit -n` thấp làm `mio::Poll/Waker::new` lỗi: CLI phải in lỗi
/// user-facing + exit ≠ 101, không `panicked at`; `ulimit` đủ cao vẫn chạy bình thường.
#[test]
#[cfg(unix)]
fn ulimit_thap_khong_panic_async_net() {
    let dir = std::env::temp_dir().join(format!("vis-cmd-ulimit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tạo thư mục tạm");
    let p = dir.join("ulimit.vis");
    std::fs::write(&p, "print(\"ok\")\n").expect("ghi tệp");
    // **ST-00 (macOS)**: giữ **một** fd phụ (3) mở rồi hạ trần xuống 5 — `exec` còn
    // đúng một fd trống, nạp được binary, nhưng `mio` không đủ 2 fd ⇒ ra đúng lỗi
    // user-facing. Dùng `4` thì macOS abort trong `dyld` khi fd 3 bị harness giữ
    // (stderr rỗng, exit 134); Linux cũng nhất quán với cách này.
    let script = format!(
        "exec 3>/dev/null; ulimit -n 5; exec {} run --no-cache --no-strict-caps {}",
        vis(),
        p.display()
    );
    let out = Command::new("sh")
        .arg("-c")
        .arg(&script)
        .output()
        .expect("chạy sh");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stderr.contains("panicked at"),
        "không được panic: {stderr}"
    );
    assert_ne!(out.status.code(), Some(101), "exit 101 là panic: {stderr}");
    assert!(
        stderr.contains("không khởi tạo được mạng async"),
        "stderr: {stderr}"
    );

    let script = format!(
        "ulimit -n 64; exec {} run --no-cache --no-strict-caps {}",
        vis(),
        p.display()
    );
    let out = Command::new("sh")
        .arg("-c")
        .arg(&script)
        .output()
        .expect("chạy sh");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "ok\n");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **ST-426 (VD-507)** — shebang `#!...` ở dòng 1 là comment `#`, bỏ qua được ở **cả hai** engine.
#[test]
fn shebang_dong_dau_chay_duoc() {
    let d = std::env::temp_dir().join(format!("vis-shebang-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("tmp");
    let f = d.join("s.vis");
    std::fs::write(&f, "#!/usr/bin/env vis\nprint(7)\n").expect("ghi");
    for co in [vec![], vec!["--interp"]] {
        let out = Command::new(vis())
            .arg("run")
            .args(&co)
            .arg("--no-strict-caps")
            .arg(&f)
            .output()
            .expect("chạy shebang");
        assert_eq!(out.status.code().unwrap_or(-1), 0);
        assert_eq!(String::from_utf8_lossy(&out.stdout), "7\n");
    }
    let _ = std::fs::remove_dir_all(&d);
}
