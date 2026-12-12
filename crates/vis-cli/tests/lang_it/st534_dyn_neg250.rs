// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-534 (PA1, nợ #250)** — khoá hành vi **hiện tại** của phần hẹp Tier B:
//! `Box[N]` (biến) không lên được `Box[dyn Base]`; `map`/`set` có khoá/phần tử
//! `dyn` bị chối ngay tại annotation (kể cả rỗng). Ca dương `map[str, dyn Base]`
//! giữ nguyên parity hai engine. Đây là test ghim, **không** đóng phần hẹp #250.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st534-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, vm: bool) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-cache"]);
    if vm {
        c.arg("--vm");
    } else {
        c.arg("--interp");
    }
    let o = c.arg(&f).output().expect("chạy vis run");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

/// Cả hai engine phải từ chối với `VS0412`, exit 2 (không chạy được).
fn am_hai_engine(tag: &str, src: &str) {
    for vm in [false, true] {
        let (c, o, e) = chay(tag, src, vm);
        let ten = if vm { "vm" } else { "interp" };
        assert_eq!(c, 2, "{tag} [{ten}]: exit {c}, stdout: {o}, stderr: {e}");
        assert!(
            e.contains("VS0412"),
            "{tag} [{ten}]: cần VS0412, stderr: {e}"
        );
    }
}

const TRUNG: &str = r#"trait Base:
    fn b(self) -> int
type N:
    v: int
impl Base for N:
    fn b(self) -> int: self.v
"#;

/// Biến `Box[N]` không lên được `Box[dyn Base]` (nghịch biến Tier B).
#[test]
fn box_bien_n_sang_dyn_am() {
    am_hai_engine(
        "box-bien",
        &format!(
            r#"{TRUNG}type Box[T]:
    w: T
fn main():
    let bn: Box[N] = Box(w: N(v: 5))
    let x: Box[dyn Base] = bn
    print(x.w.b())
"#
        ),
    );
}

/// `map` có khoá `dyn` bị chối tại annotation, kể cả map rỗng.
#[test]
fn map_key_dyn_am() {
    am_hai_engine(
        "map-key",
        &format!(
            r#"{TRUNG}fn main():
    let m: map[dyn Base, int] = {{}}
    print(m.len())
"#
        ),
    );
}

/// `set[dyn]` bị chối tại annotation, kể cả set rỗng.
#[test]
fn set_dyn_am() {
    am_hai_engine(
        "set-dyn",
        &format!(
            r#"{TRUNG}fn main():
    let s: set[dyn Base] = set{{}}
    print(s.len())
"#
        ),
    );
}

/// Ca dương: `map[str, dyn Base]` nhận giá trị concrete và dispatch đúng.
#[test]
fn map_val_dyn_duong() {
    let src = format!(
        r#"{TRUNG}fn main():
    let m: map[str, dyn Base] = {{"a": N(v: 7)}}
    print(m["a"].b())
"#
    );
    let (ci, oi, ei) = chay("map-val", &src, false);
    let (cv, ov, ev) = chay("map-val", &src, true);
    assert_eq!(ci, 0, "[interp] exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "[vm] exit {cv}, stderr: {ev}");
    assert_eq!(oi, "7\n", "[interp] stdout khác kỳ vọng");
    assert_eq!(oi, ov, "VM khác byte stdout");
}
