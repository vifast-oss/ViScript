// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-412c (ADR-014 Pha 3B, VD-484): `dyn Trait` đa hình động 0 unsafe.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tag_sach(t: &str) -> String {
    t.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
fn tam(tag: &str) -> PathBuf {
    let tag = tag_sach(tag);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-dynv20-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}
fn vis_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_vis"))
}
fn chay(args: &[&str], cwd: &PathBuf) -> std::process::Output {
    let mut cmd = Command::new(vis_bin());
    // ST-412c/VD-484: tránh stale cache .visc giữa các lần chạy test.
    if args.first().copied() == Some("run") {
        cmd.arg("run").arg("--no-cache");
        for a in &args[1..] {
            cmd.arg(a);
        }
    } else {
        cmd.args(args);
    }
    cmd.current_dir(cwd).output().expect("chạy vis")
}
fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn stderr(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

const SRC_SHOW: &str = r#"
type Hcn:
    w: int
    h: int

impl Show for Hcn:
    fn show(self) -> str:
        "Hcn"

fn main() -> ():
    let a = Hcn(w: 2, h: 3)
    let b = Hcn(w: 4, h: 5)
    let ds: list[dyn Show] = [a, b, 3, "xin chao"]
    for x in ds:
        print(x.show())
"#;

const SRC_AREA: &str = r#"
trait Area:
    fn dien_tich(self) -> int

type Rect:
    w: int
    h: int

impl Area for Rect:
    fn dien_tich(self) -> int:
        self.w * self.h

type Square:
    side: int

impl Area for Square:
    fn dien_tich(self) -> int:
        self.side * self.side

fn tong(ds: list[dyn Area]) -> int:
    var s = 0
    for t in ds:
        s = s + t.dien_tich()
    s

fn main() -> ():
    let ds: list[dyn Area] = [Rect(w: 2, h: 3), Square(side: 4)]
    print(tong(ds))
"#;

#[test]
fn dyn_show_list_parity_interp_vm() {
    let d = tam("show");
    let f = d.join("main.vis");
    std::fs::write(&f, SRC_SHOW).unwrap();
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}\nstdout={}",
        vis_bin().display(),
        stderr(&b),
        stdout(&b)
    );
    let out = stdout(&a);
    assert!(out.contains("Hcn"));
    assert!(out.contains("3"));
    assert!(out.contains("xin chao"));
    assert_eq!(out, stdout(&b));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dyn_area_tong_parity_interp_vm() {
    let d = tam("area");
    let f = d.join("main.vis");
    std::fs::write(&f, SRC_AREA).unwrap();
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "22\n");
    assert_eq!(stdout(&a), stdout(&b));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dyn_area_async_spawn_parity() {
    let d = tam("async");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Area:
    fn dien_tich(self) -> int
type Rect:
    w: int
    h: int
impl Area for Rect:
    fn dien_tich(self) -> int:
        self.w * self.h
async fn tinh(x: dyn Area) -> int:
    x.dien_tich()
fn main() -> ():
    let t = spawn tinh(Rect(w: 3, h: 4))
    print(await t)
"#,
    )
    .unwrap();
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    assert_eq!(stdout(&a), "12\n");
    assert_eq!(stdout(&a), stdout(&b));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dyn_area_mismatch_vs0412() {
    let d = tam("mismatch");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Area:
    fn dien_tich(self) -> int
type Rect:
    w: int
    h: int
impl Area for Rect:
    fn dien_tich(self) -> int:
        self.w * self.h
type Foo:
    x: int
fn main() -> ():
    let ds: list[dyn Area] = [Foo(x: 1)]
    print("bad")
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(!o.status.success(), "phải lỗi type");
    assert!(s.contains("VS0412"), "cần VS0412, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn dyn_area_mismatch_list_hetero_vs0412() {
    let d = tam("mismatch2");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Area:
    fn dien_tich(self) -> int
type Rect:
    w: int
    h: int
impl Area for Rect:
    fn dien_tich(self) -> int:
        self.w * self.h
type Other:
    x: int
fn main() -> ():
    let ds: list[dyn Area] = [Rect(w: 1, h: 2), Other(x: 1)]
    print("bad")
"#,
    )
    .unwrap();
    let o = chay(&["check", "main.vis"], &d);
    let s = stderr(&o).to_string() + &stdout(&o);
    assert!(!o.status.success(), "phải lỗi type");
    assert!(s.contains("VS0412"), "cần VS0412, got: {s}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Bản ghi literal `{...}` có annot kiểu tên (let/var/tham số/trả về) phải mang
/// tên kiểu lúc chạy như constructor, nếu không dispatch `dyn` tra theo tên rỗng
/// và trap VS0501 dù gọi trực tiếp trên biến typed vẫn chạy.
#[test]
fn dyn_record_literal_co_annot_kieu_ten() {
    let d = tam("litannot");
    let f = d.join("main.vis");
    std::fs::write(
        &f,
        r#"
trait Hien:
    fn hien(self) -> str
type HocSinh:
    ten: str
    diem: int
impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten} được {self.diem} điểm"
fn nhan(x: dyn Hien) -> str:
    x.hien()
fn lam_hs() -> HocSinh:
    {ten: "Bình", diem: 7}
fn main() -> ():
    let hs: HocSinh = {ten: "An", diem: 9}
    print(hs.hien())
    print(nhan(hs))
    let ds: list[dyn Hien] = [hs, lam_hs()]
    for x in ds:
        print(x.hien())
    print(hs)
"#,
    )
    .unwrap();
    let a = chay(&["run", "main.vis"], &d);
    let b = chay(&["run", "--vm", "main.vis"], &d);
    assert!(a.status.success(), "interp fail: {}", stderr(&a));
    assert!(
        b.status.success(),
        "vm fail (bin={}): {}",
        vis_bin().display(),
        stderr(&b)
    );
    let want = "An được 9 điểm\nAn được 9 điểm\nAn được 9 điểm\nBình được 7 điểm\nHocSinh(ten: An, diem: 9)\n";
    assert_eq!(stdout(&a), want);
    assert_eq!(stdout(&b), want);
    let _ = std::fs::remove_dir_all(&d);
}
