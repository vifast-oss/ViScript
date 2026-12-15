// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-599 (VD-666, nợ #249b)** — gọi method/chuỗi generic trên kết quả trả `TypeRef`
//! (`thay_gen` giữ `Hop[int]`) không còn `VS0412 cần Hop[T]`: `hop_nhat` buộc `T` theo vị trí.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st599-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, mode: &[&str]) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(mode);
    let o = c.arg(&f).output().expect("chạy vis");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

fn ok_hai_engine(tag: &str, src: &str, want: &str) {
    for vm in [false, true] {
        let mut args = vec!["run", "--no-cache"];
        if !vm {
            args.push("--interp");
        }
        let (c, o, e) = chay(tag, src, &args);
        assert_eq!(c, 0, "[{tag} vm={vm}] stderr: {e}");
        assert_eq!(o, want, "[{tag} vm={vm}] stdout");
    }
}

const HOP: &str = r#"type Hop[T]:
    v: T

impl Hop[T]:
    fn lay(self) -> T:
        return self.v
    fn lay_or(self, def: T) -> T:
        if self.v == self.v:
            return self.v
        return def

fn idh[T](h: Hop[T]) -> Hop[T]:
    return h
"#;

#[test]
fn hop_method_tren_ket_qua_generic() {
    let src = format!("{HOP}\nfn main():\n    print(idh(Hop(v: 5)).lay())\n");
    ok_hai_engine("hop-method", &src, "5\n");
}

#[test]
fn method_co_tham_so_va_tra_t() {
    let src = format!("{HOP}\nfn main():\n    print(idh(Hop(v: 7)).lay_or(9))\n");
    ok_hai_engine("hop-arg", &src, "7\n");
}

#[test]
fn pair_swap_method_theo_vi_tri() {
    let src = r#"type Pair[A, B]:
    a: A
    b: B

impl Pair[A, B]:
    fn lay_a(self) -> A:
        return self.a
    fn lay_b(self) -> B:
        return self.b

fn swap[A, B](p: Pair[A, B]) -> Pair[B, A]:
    return Pair(a: p.b, b: p.a)

fn main():
    print(swap(Pair(a: 1, b: "x")).lay_a())
    print(swap(Pair(a: 1, b: "x")).lay_b())
"#;
    ok_hai_engine("pair-method", src, "x\n1\n");
}

#[test]
fn chuoi_ham_generic_thuong() {
    let src = r#"fn un[T](x: T) -> T:
    return x

type Hop[T]:
    v: T

fn idh[T](h: Hop[T]) -> Hop[T]:
    return h

fn main():
    print(un(idh(Hop(v: 5))).v)
"#;
    ok_hai_engine("chain", src, "5\n");
}

#[test]
fn sai_instantiation_van_bi_choli() {
    let src = r#"type Hop[T]:
    v: T

fn can_int(h: Hop[int]) -> int:
    return h.v

fn main():
    print(can_int(Hop(v: "x")))
"#;
    let (c, o, _e) = chay("am", src, &["check"]);
    assert_eq!(c, 1, "phải bị chối tĩnh: {o}");
    assert!(o.contains("VS0412"), "cần VS0412: {o}");
}
