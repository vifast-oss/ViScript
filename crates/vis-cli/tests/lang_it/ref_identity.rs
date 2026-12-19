// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1369 (ADR-035 hướng A)** — `ref(expr)` **không còn** là identity cũ (ST-56/VD-92):
//! nay tạo ô nhớ heap thật `ref[T]`. Ca kiểm: `ref(1) + 1` và `ref(p).x` bị từ chối tĩnh vì
//! `ref[int]`/`ref[P]` khác `int`/`P`; `print(ref(1))` in `<ref>`; `ref(x)` vẫn chụp **giá trị**
//! ban đầu của `x` (không alias biến `x`); `ref(1, 2)` vẫn lỗi cú pháp `VS0201`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-st56-ref-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn ghi(d: &Path, ten: &str, src: &str) -> PathBuf {
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    p
}

fn chay(p: &Path, vm: bool) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-strict-caps");
    if vm {
        c.arg("--no-cache");
    } else {
        c.arg("--interp");
    }
    let o = c.arg(p).output().expect("chạy `vis run`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn hai_duong(d: &Path, ten: &str, src: &str) -> (i32, String, String) {
    let p = ghi(d, ten, src);
    let a = chay(&p, false);
    let b = chay(&p, true);
    assert_eq!(
        (a.0, &a.1, &a.2),
        (b.0, &b.1, &b.2),
        "interp ≠ `--vm` (exit/stdout/stderr)\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

fn check(d: &Path, ten: &str, src: &str) -> (i32, String, String) {
    let p = ghi(d, ten, src);
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy `vis check`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn ref_khong_con_la_identity() {
    let d = tam("khong-identity");
    // `ref(1)` là `ref[int]`, không cộng được với `int`; `ref(p).x` không đọc được trường.
    let (c, out, err) = check(&d, "cong", "fn main():\n    print(ref(1) + 1)\n");
    let all = format!("{out}{err}");
    assert_ne!(c, 0, "`ref(1) + 1` phải bị chối tĩnh: {all}");
    assert!(all.contains("VS0414"), "{all}");
    let (c, out, err) = check(
        &d,
        "truong",
        "type P:\n    x: int\nfn main():\n    let p: P = {x: 7}\n    print(ref(p).x)\n",
    );
    let all = format!("{out}{err}");
    assert_ne!(c, 0, "`ref(p).x` phải bị chối tĩnh: {all}");
    assert!(all.contains("VS0403"), "{all}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn ref_chup_gia_tri_ban_dau_khong_alias_bien() {
    // Ô nhớ tạo từ **giá trị** lúc gọi `ref(x)` (không phải tham chiếu biến `x`):
    // gán lại `x` không đổi ô; đổi ô không đổi `x`.
    let d = tam("khong-muon");
    let src = "fn main():\n    var x = 1\n    let r = ref(x)\n    x = 2\n    print(r.get())\n    r.set(9)\n    print(x)\n    print(r.get())\n";
    let (c, o, e) = hai_duong(&d, "khong-muon", src);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o, "1\n2\n9\n");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn ref_khong_con_chan_doan_khi_chay() {
    let d = tam("sach");
    let src = "fn main():\n    print(ref(1))\n";
    let (c, out, err) = check(&d, "sach", src);
    assert_eq!(c, 0, "`check` phải sạch: {out}{err}");
    let (c, out, e) = hai_duong(&d, "sach", src);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(out, "<ref>\n");
    assert!(e.is_empty(), "không được có chẩn đoán: {e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn ref_hai_doi_so_van_la_vs0201() {
    let d = tam("hai-doi-so");
    let (c, _, e) = hai_duong(&d, "hai-doi-so", "fn main():\n    print(ref(1, 2))\n");
    assert_eq!(c, 2, "lỗi cú pháp ⇒ exit 2, stderr: {e}");
    assert!(e.contains("VS0201"), "stderr: {e}");
    let _ = std::fs::remove_dir_all(&d);
}
