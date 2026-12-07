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
    if vm {
        c.arg("--vm");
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
