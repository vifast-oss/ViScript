// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-77 (VD-108)** — `vis fmt` cho cú pháp mới ở mức CLI: `.vish` (CmdCST) + `--check` trên
//! **thư mục** (và toàn `test/`). Ba ca mạnh: trước ST-77 fmt **bail out** `.vish`, **không nhận**
//! thư mục, và làm **mất thụt lề** khối `cmd` nếu chỉ dùng render script.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-fmt-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn vis(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn vis_stdin(cwd: &Path, args: &[&str], stdin: &str) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn vis");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let o = child.wait_with_output().expect("wait");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// `.vish` có **tab** ở thân `cmd` ⇒ `vis fmt` phải thành công, tab → 4 dấu cách, **giữ** thụt lề.
#[test]
fn fmt_vish_than_cmd_giu_thu_le() {
    let d = tam("vish");
    let p = d.join("a.vish");
    std::fs::write(
        &p,
        "cmd h() -> list[int]:\n\tlet a = [1]\n\ta\n\nprint(h())\n",
    )
    .expect("ghi");
    let (ma, out, err) = vis(&["fmt", p.to_str().unwrap()]);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(
        out,
        "cmd h() -> list[int]:\n    let a = [1]\n    a\n\nprint(h())\n"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// `--check <thư mục>` đệ quy `.vis` + `.vish`; in tệp lệch, exit 1; sau `--write` thì sạch.
#[test]
fn fmt_check_thu_muc_co_vish() {
    let d = tam("dir");
    std::fs::write(d.join("a.vis"), "fn f():\n  1\n").expect("ghi");
    std::fs::write(d.join("b.vish"), "cmd h() -> int:\n\t1\n").expect("ghi");
    let (ma, out, _) = vis(&["fmt", "--check", d.to_str().unwrap()]);
    assert_eq!(ma, 1, "phải exit 1 khi có tệp lệch");
    assert!(out.contains("a.vis"), "stdout: {out}");
    assert!(out.contains("b.vish"), "stdout: {out}");
    let (ma, _, err) = vis(&["fmt", "--write", d.to_str().unwrap()]);
    assert_eq!(ma, 0, "stderr: {err}");
    let (ma, out, err) = vis(&["fmt", "--check", d.to_str().unwrap()]);
    assert_eq!(ma, 0, "stderr: {err}; stdout: {out}");
    assert_eq!(out, "");
    let _ = std::fs::remove_dir_all(&d);
}

/// Ca mạnh nhất: `vis fmt --check test/` xanh trên **toàn bộ** fixture (trừ input cố ý: `test/fmt`,
/// `test/check`, `test/doc-examples`, tệp có sibling `.err` — allowlist nhỏ nhất, có lý do trong mã).
#[test]
fn fmt_check_toan_bo_test() {
    let viscript = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (ma, out, err) = vis(&["fmt", "--check", viscript.join("test").to_str().unwrap()]);
    assert_eq!(ma, 0, "stdout: {out}\nstderr: {err}");
    assert_eq!(out, "", "không được còn tệp lệch");
}

/// **ST-879**: `vis fmt --normalize-use` (stdin + tệp + `--check`) gom `use std:` và hỗ trợ
/// `pub(pkg)`, idempotent.
#[test]
fn fmt_normalize_use_stdin_tep_va_check() {
    let d = tam("norm-use");
    let p = d.join("a.vis");
    let src = "use std/str\nuse std/fs\npub(pkg) fn f() -> int:\n  return 1\n";
    std::fs::write(&p, src).expect("ghi");
    let (c, o, e) = vis_stdin(
        &d,
        &["fmt", "--stdin", "--normalize-use", "--normalize-space"],
        src,
    );
    assert_eq!(c, 0, "stderr: {e}");
    let muon = "use std: fs, str\npub(pkg) fn f() -> int:\n    return 1\n";
    assert_eq!(o, muon, "stdout normalize-use");
    let (c2, o2, e2) = vis_stdin(
        &d,
        &["fmt", "--stdin", "--normalize-use", "--normalize-space"],
        &o,
    );
    assert_eq!(c2, 0, "stderr: {e2}");
    assert_eq!(o2, o, "idempotent");
    let (c, _, e) = vis(&[
        "fmt",
        "--normalize-use",
        "--normalize-space",
        "--write",
        p.to_str().unwrap(),
    ]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(std::fs::read_to_string(&p).expect("đọc"), muon, "ghi tệp");
    let (c, out, e) = vis(&["fmt", "--check", "--normalize-use", p.to_str().unwrap()]);
    assert_eq!(c, 0, "stderr: {e}; stdout: {out}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-868b (VD-894)**: `.vish` vùng khai báo có `use` nhóm `:` + `from ... use ... as` — giữ
/// được thụt lề khối nhóm và idempotent.
#[test]
fn fmt_vish_vung_khai_bao_use_nhom_va_from() {
    let d = tam("vish-use-v2");
    let p = d.join("a.vish");
    let src = "use std:\n    fs, math\nfrom ./lib use abc as inc\n\nprint(1)\n";
    std::fs::write(&p, src).expect("ghi");
    let (ma, _, err) = vis(&["fmt", p.to_str().unwrap()]);
    assert_eq!(ma, 0, "stderr: {err}");
    let ra = std::fs::read_to_string(&p).expect("đọc");
    assert_eq!(ra, src, "fmt không được đổi nội dung đã chuẩn");
    let (ma, out, err) = vis(&["fmt", "--check", p.to_str().unwrap()]);
    assert_eq!(ma, 0, "stderr: {err}; stdout: {out}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1405** — `vis fmt --line-width <N>`: ngắt dòng tại dấu phẩy/pipe an toàn, idempotent,
/// tôn trọng `--check`/`--write`/`--stdin`, `.vish` giữ nguyên, lỗi dùng exit 2.
#[test]
fn fmt_line_width_ngat_dong_va_idempotent() {
    let d = tam("line-width");
    let src = "fn main():\n    let xs = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]\n    let y = xs.map(x => x * 2).filter(x => x > 4).collect()\n";
    let (c, o, e) = vis_stdin(&d, &["fmt", "--stdin", "--line-width", "30"], src);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(
        o.lines().count() >= 5,
        "phải ngắt ít nhất một dòng dài: {o:?}"
    );
    assert!(
        o.contains("\n        7, 8, 9, 10]"),
        "ngắt sau dấu phẩy: {o:?}"
    );
    let (c2, o2, e2) = vis_stdin(&d, &["fmt", "--stdin", "--line-width=30"], &o);
    assert_eq!(c2, 0, "stderr: {e2}");
    assert_eq!(o2, o, "phải idempotent");
    assert!(
        vis_syntax::parse(&o, vis_syntax::Mode::Script)
            .diagnostics
            .is_empty(),
        "kết quả phải parse sạch: {o}"
    );

    let p = d.join("a.vis");
    std::fs::write(&p, src).expect("ghi");
    let ps = p.to_str().unwrap();
    let (c, out, e) = vis(&["fmt", "--check", "--line-width", "30", ps]);
    assert_eq!(c, 1, "cần sửa trước: {out} {e}");
    assert_eq!(out.trim(), ps, "in tệp cần sửa: {out:?}");
    let (c, _, e) = vis(&["fmt", "--write", "--line-width", "30", ps]);
    assert_eq!(c, 0, "ghi: {e}");
    assert_eq!(std::fs::read_to_string(&p).unwrap(), o, "nội dung ghi");
    let (c, out, e) = vis(&["fmt", "--check", "--line-width=30", ps]);
    assert_eq!(c, 0, "sau --write phải sạch: {out} {e}");

    // Tệp `.vish` không bị ngắt bởi --line-width.
    let v = d.join("b.vish");
    let vsrc = "cmd h() -> int:\n    1\n";
    std::fs::write(&v, vsrc).unwrap();
    let (c, out, e) = vis(&["fmt", "--line-width", "20", v.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(out, vsrc, ".vish giữ nguyên: {out:?}");

    for bad in [
        vec!["fmt", "--stdin", "--line-width"],
        vec!["fmt", "--stdin", "--line-width", "19"],
        vec!["fmt", "--stdin", "--line-width=abc"],
        vec!["fmt", "--stdin", "--line-width", "1001"],
        vec!["fmt", "--stdin", "--line-width", "30", "--line-width", "40"],
        vec!["fmt", "--stdin", "--mode", "command", "--line-width", "30"],
        vec!["fmt", "--check", "--line-width", "19", ps],
    ] {
        let (c, o, _e) = vis_stdin(&d, &bad, src);
        assert_eq!(c, 2, "{bad:?}: stdout={o}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
