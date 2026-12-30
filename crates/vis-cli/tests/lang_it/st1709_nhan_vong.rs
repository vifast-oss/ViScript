// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1709 (v0.91.0, VD-1209)** — nhãn vòng lặp `ten: for/while/loop` + `break <nhãn>` /
//! `continue <nhãn>`; parity interp ≡ VM, chạy đúng `defer` trong vòng bị thoát, báo lỗi tĩnh
//! khi nhãn không tồn tại.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st1709-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(cwd: &Path, src: &str, vm: bool, tag: &str) -> (i32, String, String) {
    let p = cwd.join(format!("{tag}.vis"));
    std::fs::write(&p, src).expect("ghi tệp");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache").arg("--no-strict-caps");
    if !vm {
        c.arg("--interp");
    }
    let o = c.arg(&p).output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st1709_nhan_vong_break_continue_parity() {
    let d = tam("nhan");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/str

fn main():
    var out: list[str] = []
    let m = [[1, 2], [3, 4], [5, 6]]
    outer: for row in m:
        for v in row:
            if v == 3:
                break outer
            out.push("{v}")
    print(str.join(out, "-"))

    var s = 0
    ngoai: for i in 0..4:
        for j in 0..4:
            if j == 2:
                continue ngoai
            s = s + i * 10 + j
    print(s)

    var t = 0
    a: for i in 0..3:
        var k = 0
        b: while k < 5:
            k += 1
            if i == 1 and k == 2:
                continue a
            if i == 2 and k == 1:
                break a
            t += 1
    print(t)

    var u = 0
    lp: loop:
        u += 1
        if u >= 3:
            break lp
    print(u)

    d1: for i in 0..3:
        defer print("ngoai{i}")
        for j in 0..3:
            defer print("trong{i}-{j}")
            if i == 1 and j == 0:
                break d1
"#;
    let (ci, oi, ei) = chay(&d, src, false, "nhan-interp");
    assert_eq!(ci, 0, "interp: {ei}");
    let (cv, ov, ev) = chay(&d, src, true, "nhan-vm");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, ov, "interp ≢ vm");
    assert_eq!(
        oi, "1-2\n124\n6\n3\ntrong0-0\ntrong0-1\ntrong0-2\nngoai0\ntrong1-0\nngoai1\n",
        "stdout: {oi:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn st1709_nhan_khong_ton_tai_bao_loi_tinh() {
    let d = tam("loi");
    let src = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
fn main():
    for i in 0..2:
        break khong_co
"#;
    let p = d.join("loi.vis");
    std::fs::write(&p, src).expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    assert!(!o.status.success(), "nhãn lạ phải bị chặn tĩnh");
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(
        out.contains("break khong_co") || out.contains("VS0412"),
        "output: {out}"
    );
    let _ = std::fs::remove_dir_all(&d);
}
