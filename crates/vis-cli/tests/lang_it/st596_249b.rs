// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-596 (VD-662, nợ #249b)** — đọc trường trên kết quả hàm generic trả `Hop[T]`/
//! `Pair[B,A]`: call-site giữ `TypeRef` chưa intern, trước đây rơi `VS0403` oan. Sau vá,
//! trường được tra theo template + args đã thay; kiểu trường vẫn **thật** (gán sai vẫn `VS0412`).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st596-{tag}-{}-{n}", std::process::id()));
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

fn chay_hai_engine(tag: &str, src: &str, want: &str) {
    let (c1, o1, e1) = chay(tag, src, &["run", "--interp", "--no-cache"]);
    assert_eq!(c1, 0, "[interp] phải chạy: {o1} {e1}");
    assert_eq!(o1, want, "[interp] stdout");
    let (c2, o2, e2) = chay(tag, src, &["run", "--no-cache"]);
    assert_eq!(c2, 0, "[vm] phải chạy: {o2} {e2}");
    assert_eq!(o2, want, "[vm] stdout");
}

const HOP: &str = r#"type Hop[T]:
    v: T

fn idh[T](h: Hop[T]) -> Hop[T]:
    return h
"#;

const PAIR: &str = r#"type Pair[A, B]:
    a: A
    b: B

fn swap[A, B](p: Pair[A, B]) -> Pair[B, A]:
    return Pair(a: p.b, b: p.a)
"#;

#[test]
fn hop_generic_tra_ve_doc_truong() {
    let src = format!("{HOP}\nfn main():\n    print(idh(Hop(v: 5)).v)\n");
    chay_hai_engine("hop", &src, "5\n");
}

#[test]
fn pair_swap_doc_truong_theo_vi_tri() {
    let src = format!(
        "{PAIR}\nfn main():\n    print(swap(Pair(a: 1, b: \"x\")).a)\n    print(swap(Pair(a: 1, b: \"x\")).b)\n"
    );
    chay_hai_engine("pair", &src, "x\n1\n");
}

#[test]
fn opt_inner_typeref_doc_truong() {
    let src = format!("{HOP}\nfn main():\n    let o = Some(idh(Hop(v: 5)))\n    print(o?.v)\n");
    chay_hai_engine("opt", &src, "Some(5)\n");
}

#[test]
fn kieu_truong_van_that_khong_chi_het_vs0403() {
    let src = format!(
        "{PAIR}\nfn main():\n    let n: int = swap(Pair(a: 1, b: \"x\")).a\n    print(n)\n"
    );
    let (c, o, _e) = chay("sai-kieu", &src, &["check"]);
    assert_eq!(c, 1, "phải bị chối tĩnh: {o}");
    assert!(o.contains("VS0412"), "cần VS0412: {o}");
    assert!(
        o.contains("`int`") && o.contains("`str`"),
        "phải nêu int/str: {o}"
    );
}

#[test]
fn thieu_truong_van_bao_vs0405() {
    let src = format!("{HOP}\nfn main():\n    print(idh(Hop(v: 5)).khong_co)\n");
    let (c, o, _e) = chay("thieu", &src, &["check"]);
    assert_eq!(c, 1, "phải bị chối tĩnh: {o}");
    assert!(o.contains("VS0405"), "cần VS0405: {o}");
    assert!(o.contains("khong_co"), "phải nêu tên trường: {o}");
}
