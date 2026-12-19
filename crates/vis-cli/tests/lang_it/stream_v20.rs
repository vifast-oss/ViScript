// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-412e (VD-483)** — vá stream[T]: frame interp, for lười, take(0), type gaps.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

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
    let d = std::env::temp_dir().join(format!("vis-streamv20-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay1(tag: &str, src: &str, vm: bool) -> (i32, String, String, u128) {
    let d = tam(tag);
    let p = d.join(format!("{}.vis", tag_sach(tag)));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-strict-caps").arg("--no-cache");
    if !vm {
        c.arg("--interp");
    }
    c.arg(&p);
    let t0 = Instant::now();
    let o = c.output().expect("chạy vis");
    let ms = t0.elapsed().as_millis();
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
        ms,
    )
}

fn chay_ca_hai(tag: &str, src: &str) -> [(i32, String, String, u128); 2] {
    [
        chay1(tag, src, false),
        chay1(&(tag.to_string() + "-vm"), src, true),
    ]
}

fn ok_eq(tag: &str, src: &str, expect: &str) {
    let [a, b] = chay_ca_hai(tag, src);
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "exit != 0: stdout={} stderr={}", r.1, r.2);
        assert_eq!(r.1, expect, "stdout lệch: stderr={}", r.2);
    }
}

#[test]
fn stream_lazy_collect_va_take0_khong_goi_map() {
    // (i)
    let src = r#"
fn main():
    let xs = stream(0..1000000000).map((x) => x * 2).filter((x) => x % 4 == 0).skip(1).take(4).collect()
    print(xs)
    let out = stream([1, 2, 3]).map((x) => 1 / (x - x)).take(0).collect()
    print(out)
    print(0)
"#;
    let [a, b] = chay_ca_hai("lazy", src);
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "exit != 0: stdout={} stderr={}", r.1, r.2);
        assert_eq!(
            r.1, "[4, 8, 12, 16]\n[]\n0\n",
            "stdout lệch: stderr={}",
            r.2
        );
        assert!(r.3 < 5000, "quá chậm ({}ms): phải lười O(1)", r.3);
    }
}

#[test]
fn stream_count_first_set_pipeline_parity() {
    // (ii)
    let src = r#"
fn main():
    print([1, 2, 3, 4].stream().filter((x) => x > 1).count())
    print([1, 2, 3, 4].stream().filter((x) => x > 1).first())
    print(set{3, 1, 2}.stream().collect())
    let s = stream([1, 2, 3, 4])
    print(s.collect())
"#;
    ok_eq("count", src, "3\nSome(2)\n[3, 1, 2]\n[1, 2, 3, 4]\n");
}

#[test]
fn stream_async_spawn_goi_method() {
    // (ii) async fn + spawn gọi method stream
    let src = r#"
async fn dem(xs: list[int]) -> int:
    return xs.stream().filter((x) => x > 1).count()

fn main():
    let t = spawn dem([1, 2, 3, 4])
    print(await t)
"#;
    let [a, b] = chay_ca_hai("async", src);
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "exit != 0: stdout={} stderr={}", r.1, r.2);
        assert_eq!(r.1.trim(), "3", "stdout lệch: stderr={}", r.2);
    }
}

#[test]
fn stream_for_luoi_va_map_filter() {
    // (iii)
    let src = r#"
fn main():
    var n = 0
    for x in stream(0..100000000):
        if x == 3:
            break
        n = n + 1
    print(n)
    var out = []
    for x in stream(1..=4).map((x) => x * 2):
        out = out.push(x)
    print(out)
"#;
    let [a, b] = chay_ca_hai("forlazy", src);
    for r in [&a, &b] {
        assert_eq!(r.0, 0, "exit != 0: stdout={} stderr={}", r.1, r.2);
        assert_eq!(r.1, "3\n[2, 4, 6, 8]\n", "stdout lệch: stderr={}", r.2);
        assert!(r.3 < 5000, "for stream quá chậm ({}ms)", r.3);
    }
}

#[test]
fn stream_generic_va_check_filter_sai_kieu() {
    // (iv)
    let src = r#"
fn lay_dau[T](s: stream[T]) -> T?:
    return s.first()

fn main():
    print(lay_dau(stream([10, 20])))
"#;
    ok_eq("generic", src, "Some(10)\n");

    // vis check từ chối filter sai kiểu
    let d = tam("checkbad");
    let p = d.join("bad.vis");
    std::fs::write(
        &p,
        "fn main():\n    let x = stream([1, 2]).filter(123)\n    print(x)\n",
    )
    .expect("ghi");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["check"])
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let code = o.status.code().unwrap_or(-1);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    let _ = std::fs::remove_dir_all(&d);
    assert_ne!(code, 0, "check phải từ chối");
    let all = format!("{out}\n{err}");
    assert!(all.contains("VS0412"), "phải có VS0412: {all}");
}

/// **ST-860**: `for` trên stream chạy trong vòng fast (`IterNextStoreLocal` mở cho stream) —
/// kiểm break/continue/lồng + lỗi callback giữa chừng (không in lặp hiệu ứng phụ), parity
/// interp ≡ VM.
fn chay_engine(src: &str, eng: &str, tag: &str) -> (i32, String, String) {
    let d = tam(tag);
    let p = d.join(format!("{}.vis", tag_sach(tag)));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.args(["run", "--no-strict-caps", "--no-cache"]);
    if eng != "--vm" {
        c.arg(eng);
    }
    let o = c.arg(&p).output().expect("chạy vis");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st860_stream_fast_loop_nested_break_trap_parity() {
    let ok_src = r#"
fn main():
    var s = 0
    for x in stream(0..3000).filter((x) => x % 7 == 0).map((x) => x * 2):
        if x % 3 == 0:
            continue
        if x > 200:
            break
        s = s + x
    print(s)
    var t = 0
    for a in stream(0..4):
        for b in stream(0..3).map((y) => y + a):
            t = t + b
    print(t)
"#;
    let (ci, oi, ei) = chay_engine(ok_src, "--interp", "st860-ok-i");
    let (cv, ov, ev) = chay_engine(ok_src, "--vm", "st860-ok-v");
    assert_eq!((ci, cv), (0, 0), "interp: {ei}\nvm: {ev}");
    assert_eq!(oi, ov, "stdout lệch interp/VM");
    assert_eq!(oi, "1050\n30\n", "stdout: {oi}");

    let trap_src = r#"
fn main():
    for x in stream(0..10).map((x) => 100 // (x - 3)):
        print(x)
    print("khong-chay")
"#;
    let (ci, oi, ei) = chay_engine(trap_src, "--interp", "st860-trap-i");
    let (cv, ov, ev) = chay_engine(trap_src, "--vm", "st860-trap-v");
    assert_ne!(ci, 0, "interp phải trap: {ei}");
    assert_ne!(cv, 0, "vm phải trap: {ev}");
    assert_eq!(oi, ov, "stdout trước trap lệch interp/VM");
    assert_eq!(
        oi.matches('\n').count(),
        3,
        "phải in đúng 3 phần tử trước trap: {oi:?}"
    );
    assert!(!ov.contains("khong-chay"));
}

/// **ST-861**: hợp nhất stream `filter(Tiny RemEq).map(Tiny Mul).take(k)` trong vòng fast —
/// kiểm parity interp ≡ VM cho: cắt `take`, lọc hết, nguồn hết, số âm (bail về đường chuẩn),
/// phần tử không phải `int`, và tràn `x*x` giữa chừng (trap đúng sau các phần tử trước đó).
#[test]
fn st861_stream_fuse_filter_map_take_parity() {
    let ok_src = r#"
fn main():
    let n = 30
    var xs: list[int] = []
    var i = 0
    while i < n:
        xs.push(i)
        i = i + 1
    var s = 0
    for v in xs.stream().filter(x => x % 3 == 0).map(x => x * x).take(5):
        s = s + v
    print(s)
    var c = 0
    for v in xs.stream().filter(x => x % 7 == 0).map(x => x * x).take(100):
        c = c + 1
        print(v)
    print(c)
    var z = 0
    for v in xs.stream().filter(x => x % 100 == 0).map(x => x * x).take(3):
        z = z + v
    print(z)
    let neg = [-4, -3, 0, 3, 6]
    var out: list[int] = []
    for v in neg.stream().filter(x => x % 3 == 0).map(x => x * x).take(4):
        out = out.push(v)
    print(out)
    let mixed: list[int] = [1, 2, 3, 4, 5]
    var m = 0
    for v in mixed.stream().filter(x => x % 2 == 1).map(x => x * x).take(10):
        m = m + v
    print(m)
"#;
    let (ci, oi, ei) = chay_engine(ok_src, "--interp", "st861-ok-i");
    let (cv, ov, ev) = chay_engine(ok_src, "--vm", "st861-ok-v");
    assert_eq!((ci, cv), (0, 0), "interp: {ei}\nvm: {ev}");
    assert_eq!(oi, ov, "stdout lệch interp/VM");
    assert_eq!(oi, "270\n0\n49\n196\n441\n784\n5\n0\n[9, 0, 9, 36]\n35\n");

    let trap_src = r#"
fn main():
    let big: list[int] = [1, 2, 3037000501]
    for v in big.stream().filter(x => x % 2 == 1).map(x => x * x).take(2):
        print(v)
    print("khong-chay")
"#;
    let (ci, oi, ei) = chay_engine(trap_src, "--interp", "st861-trap-i");
    let (cv, ov, ev) = chay_engine(trap_src, "--vm", "st861-trap-v");
    assert_ne!(ci, 0, "interp phải trap: {ei}");
    assert_ne!(cv, 0, "vm phải trap: {ev}");
    assert_eq!(oi, ov, "stdout trước trap lệch interp/VM");
    assert_eq!(oi, "1\n", "chỉ in phần tử 1 trước tràn: {oi:?}");
    assert!(!ov.contains("khong-chay"));
}

/// **ST-1409** — `zip` không kéo thừa phía dài khi ước lượng được: range vô hạn bên trái +
/// list bên phải chỉ gọi `map` bên trái đúng số cặp; list ngắn bên trái + map bên phải dài cũng
/// vậy; parity interp/VM.
#[test]
fn stream_zip_khong_keo_thua_phia_dai() {
    let src = r#"
var dem = 0

fn tang(x: int) -> int:
    dem = dem + 1
    return x

fn main():
    let a = stream(0..1000000000).map(tang).zip([10, 20]).collect()
    print(a)
    print(dem)
    dem = 0
    let b = stream([1, 2]).zip(stream(0..1000000000).map(tang)).collect()
    print(b)
    print(dem)
"#;
    ok_eq(
        "zip-no-overpull",
        src,
        "[[0, 10], [1, 20]]\n2\n[[1, 0], [2, 1]]\n2\n",
    );
}
