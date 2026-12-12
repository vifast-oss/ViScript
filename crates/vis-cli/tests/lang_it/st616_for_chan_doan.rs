// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-616 (VD-682)** — `for` trên kiểu không duyệt được phải báo **tĩnh** `VS0412` kèm gợi ý,
//! thay vì `vis check` xanh rồi trap `VS0501` lúc chạy. Giữ im lặng cho `Error`/`Unknown`/`dyn`
//! (giá trị động có thể là list) và `T` generic (đã có ca riêng ST-515).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st616-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, mode: &str) -> (i32, String, String) {
    let d = tam(tag);
    let f = d.join("main.vis");
    std::fs::write(&f, src).expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg(mode);
    if mode == "run" {
        c.args(["--no-cache", "--vm"]);
    }
    let o = c.arg(&f).output().expect("chạy vis");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

#[test]
fn for_tren_so_bi_tu_choi_tinh() {
    for (tag, src, kieu) in [
        ("int", "fn main():\n    for i in 3:\n        print(i)\n", "`int`"),
        (
            "float",
            "fn main():\n    for x in 1.5:\n        print(x)\n",
            "`float`",
        ),
        (
            "bool",
            "fn main():\n    for x in true:\n        print(x)\n",
            "`bool`",
        ),
        (
            "char",
            "fn main():\n    for x in 'a':\n        print(x)\n",
            "`char`",
        ),
        (
            "record",
            "type D:\n    a: int\nfn main():\n    let d = D(a: 1)\n    for x in d:\n        print(x)\n",
            "`D`",
        ),
        (
            "option",
            "fn main():\n    let o: int? = Some(1)\n    for x in o:\n        print(x)\n",
            "`int?`",
        ),
        (
            "result",
            "fn main():\n    let r: Result[int, str] = Ok(1)\n    for x in r:\n        print(x)\n",
            "`Result[int, str]`",
        ),
        (
            "bytes",
            "fn main():\n    let b = b\"abc\"\n    for x in b:\n        print(x)\n",
            "`bytes`",
        ),
        (
            "fn",
            "fn main():\n    let f = fn(x: int) -> int: x\n    for x in f:\n        print(x)\n",
            "`fn(int) -> int`",
        ),
    ] {
        let (c, out, err) = chay(tag, src, "check");
        assert_eq!(c, 1, "[{tag}] phải đỏ tĩnh: {out}{err}");
        let all = format!("{out}{err}");
        assert!(all.contains("VS0412"), "[{tag}] cần VS0412: {all}");
        assert!(
            all.contains("`for` không duyệt được"),
            "[{tag}] cần thông điệp `for` rõ: {all}"
        );
        assert!(all.contains(kieu), "[{tag}] cần nêu kiểu {kieu}: {all}");
        assert!(
            all.contains("`range`"),
            "[{tag}] cần gợi ý kiểu duyệt được: {all}"
        );
    }
}

#[test]
fn for_tren_kieu_duyet_duoc_van_xanh() {
    let src = r#"type Ten = list[str]
fn main():
    let xs: Ten = ["a", "b"]
    for x in xs:
        print(x)
    for c in "hi":
        print(c)
    for i in 0..2:
        print(i)
    for (k, v) in {"a": 1}:
        print("{k}={v}")
    for x in (1, 2):
        print(x)
"#;
    let (c, out, err) = chay("ok", src, "check");
    assert_eq!(c, 0, "phải xanh: {out}{err}");
    // Chạy thật để chắc ngữ nghĩa không đổi.
    let (c, out, err) = chay("ok-run", src, "run");
    assert_eq!(c, 0, "vm: {out}{err}");
    assert_eq!(out, "a\nb\n'h'\n'i'\n0\n1\na=1\n1\n2\n");
}

#[test]
fn for_tren_dyn_khong_bi_chan_oan() {
    // `dyn Hien` giữ giá trị `list[int]`; kiểu tĩnh không biết nên phải để runtime quyết.
    let src = r#"trait Hien:
    fn hien(self) -> str

impl Hien for list[int]:
    fn hien(self) -> str:
        "L"

fn f(d: dyn Hien):
    for x in d:
        print(x)

fn main():
    f([1, 2])
"#;
    let (c, out, err) = chay("dyn", src, "check");
    assert_eq!(c, 0, "dyn không được chặn oan: {out}{err}");
    let (c, out, err) = chay("dyn-run", src, "run");
    assert_eq!(c, 0, "dyn chạy: {out}{err}");
    assert_eq!(out, "1\n2\n");
}
