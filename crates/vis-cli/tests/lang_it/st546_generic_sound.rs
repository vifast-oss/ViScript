// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-546 (soundness)** — chặn upcast generic record/enum **khác đối số** ở `coerce`:
//! trước đây `chuan()` hạ `TypeRef` về bản gốc, trường generic đã erase `{error}` nên
//! `Hop[M] → Hop[dyn Base]` (M không cài `Base`) lọt `check` rồi trap `VS0501` khi gọi
//! phương thức. Các ca dưới khoá: ca lọt bị chối tĩnh; ctor trực tiếp cùng đối số vẫn
//! chạy đúng hai engine; generic hàm `wrap(T) -> Box[T]` dùng đúng đối số vẫn xanh.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st546-{tag}-{}-{n}", std::process::id()));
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

fn check(tag: &str, src: &str) -> (i32, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&f)
        .output()
        .expect("chạy vis check");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

fn chay_duoc(tag: &str, src: &str, mong: &str) {
    let (ci, oi, ei) = chay(tag, src, false);
    let (cv, ov, ev) = chay(tag, src, true);
    assert_eq!(ci, 0, "{tag} [interp]: exit {ci}, stderr: {ei}");
    assert_eq!(cv, 0, "{tag} [vm]: exit {cv}, stderr: {ev}");
    assert_eq!(oi, mong, "{tag} [interp]: stdout khác kỳ vọng");
    assert_eq!(oi, ov, "{tag}: VM khác byte stdout");
}

/// `wrap(M)` trả `Box[M]` gán vào `Box[dyn Base]` khi `M` KHÔNG cài `Base`
/// từng lọt `check` rồi trap `VS0501` — nay phải bị chối tĩnh.
#[test]
fn generic_return_khac_doi_so_bi_choi() {
    let (code, out) = check(
        "lech-args",
        r#"trait Base:
    fn chao(self) -> str
type N:
    v: int
impl Base for N:
    fn chao(self) -> str: "N"
type M:
    v: int
type Box[T]:
    w: T
fn wrap[T](x: T) -> Box[T]:
    Box(w: x)
fn main():
    let b: Box[dyn Base] = wrap(M(v: 5))
    print(b.w.chao())
"#,
    );
    assert_ne!(code, 0, "phải chối tĩnh, output: {out}");
    assert!(out.contains("VS0412"), "cần VS0412, got: {out}");
    assert!(
        out.contains("đối số generic"),
        "cần thông điệp đối số generic, got: {out}"
    );
}

/// Ctor trực tiếp với `N` cài `Base` vẫn được nhận (hành vi ST-517h) và chạy
/// đúng hai engine — vá không được đóng đường dương này.
#[test]
fn ctor_truc_tiep_dung_trait_chay() {
    chay_duoc(
        "ctor-ok",
        r#"trait Base:
    fn chao(self) -> str
type N:
    v: int
impl Base for N:
    fn chao(self) -> str: "N"
type Box[T]:
    w: T
fn main():
    let b: Box[dyn Base] = Box(w: N(v: 5))
    print(b.w.chao())
    let xs: list[Box[dyn Base]] = [Box(w: N(v: 7))]
    print(xs[0].w.chao())
"#,
        "N\nN\n",
    );
}

/// Hàm generic `wrap[T](x: T) -> Box[T]` với đối số cùng kiểu vẫn xanh và chạy.
#[test]
fn generic_return_cung_doi_so_chay() {
    chay_duoc(
        "cung-args",
        r#"type N:
    v: int
type Box[T]:
    w: T
fn wrap[T](x: T) -> Box[T]:
    Box(w: x)
fn main():
    let b: Box[N] = wrap(N(v: 5))
    print(b.w.v)
"#,
        "5\n",
    );
}

/// Enum generic cùng đối số vẫn xanh (đường dương không bị `generic_family` đóng).
#[test]
fn enum_generic_cung_doi_so_chay() {
    let (code, out) = check(
        "enum-lech",
        r#"type Hop[T]:
    x: T
enum Or[T]:
    A(x: T)
    B
fn main():
    let h: Hop[str] = Hop(x: "s")
    let o: Or[int] = Or.A(1)
    print(h.x)
    match o:
        A(n): print(n)
        B: print("b")
"#,
    );
    assert_eq!(code, 0, "ca enum cùng đối số phải xanh: {out}");
}
