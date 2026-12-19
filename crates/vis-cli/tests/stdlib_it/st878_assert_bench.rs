// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-878 (VD-904)** — `assert_eq`/`assert_ne`/`assert_err` có diff cấu trúc, `bench fn` +
//! `vis bench` (đo trong tiến trình, parity interp↔VM), `time.monotonic_ns`.

use std::path::Path;
use std::process::Command;

fn chay(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn chay_src(d: &Path, tag: &str, src: &str, engine: &str) -> (i32, String, String) {
    let p = d.join(format!("{tag}.vis"));
    std::fs::write(&p, src).expect("ghi tệp");
    let mut argv = vec!["run", "--no-cache", "--no-strict-caps"];
    if engine != "--vm" {
        argv.push(engine);
    }
    argv.push(p.to_str().unwrap());
    chay(d, &argv)
}

#[test]
fn st878_assert_eq_ne_err_parity() {
    let d = super::TamDir::moi("vis-st878-assert");
    let ok = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/time

type Diem:
    x: int
    y: int

enum Mau:
    Do
    Xanh(int)

fn hong() -> Result[int, str]:
    Err("boom")

fn thanh_cong() -> Result[int, str]:
    Ok(7)

fn main():
    assert_eq(1, 1)
    assert_eq([1, 2], [1, 2])
    assert_eq([[1, 2], [3, 4]], [[1, 2], [3, 4]])
    assert_eq({"a": 1, "b": 2}, {"a": 1, "b": 2})
    assert_eq(Diem(x: 1, y: 2), Diem(x: 1, y: 2))
    assert_eq(Mau.Xanh(3), Mau.Xanh(3))
    assert_ne(1, 2)
    assert_ne("a", "b", "khác nhau")
    assert_err(hong())
    assert_err(hong(), "phải lỗi")
    let t = time.monotonic_ns()
    assert t >= 0
    assert time.monotonic_ns() >= t
    let ms = time.monotonic_ms()
    assert time.monotonic_ns() >= ms * 1000000
    print("ok")
"#;
    let (ci, oi, ei) = chay_src(&d.0, "assert_ok", ok, "--interp");
    assert_eq!(ci, 0, "interp stderr={ei}");
    let (cv, ov, ev) = chay_src(&d.0, "assert_ok", ok, "--vm");
    assert_eq!(cv, 0, "vm stderr={ev}");
    assert_eq!(oi, "ok\n");
    assert_eq!(oi, ov, "interp ≢ vm");

    let cases: Vec<(&str, &str)> = vec![
        (
            "fn main():\n    assert_eq([[1, 2], [3, 4]], [[1, 2], [3, 9]])\n",
            "tại $[1][1]: trái = 4, phải = 9",
        ),
        (
            "fn main():\n    assert_eq([1, 2, 3], [1, 2])\n",
            "độ dài trái 3 ≠ phải 2",
        ),
        (
            "fn main():\n    assert_eq({\"a\": 1, \"b\": 2}, {\"a\": 1, \"b\": 3})\n",
            "tại $[\"b\"]: trái = 2, phải = 3",
        ),
        (
            "fn main():\n    assert_eq({\"a\": 1}, {})\n",
            "tại $[\"a\"]: thiếu ở phải",
        ),
        (
            "type D:\n    x: int\n    y: int\nfn main():\n    assert_eq(D(x: 1, y: 2), D(x: 1, y: 3))\n",
            "tại $.y: trái = 2, phải = 3",
        ),
        (
            "enum M:\n    A(int)\n    B(int)\nfn main():\n    let a: M = M.A(1)\n    let b: M = M.A(2)\n    assert_eq(a, b)\n",
            "tại $::A.0: trái = 1, phải = 2",
        ),
        (
            "fn main():\n    assert_ne([1, 2], [1, 2], \"phải khác\")\n",
            "assert_ne thất bại: phải khác: trái == phải = [1, 2]",
        ),
        (
            "fn main():\n    assert_err(Ok(5), \"không lỗi\")\n",
            "assert_err thất bại: không lỗi: nhận Ok(5)",
        ),
        (
            "fn main():\n    assert_err(5)\n",
            "assert_err cần Result, được 5",
        ),
        (
            "enum M:\n    A(int)\n    B(int)\nfn main():\n    let a: M = M.A(1)\n    let b: M = M.B(2)\n    assert_eq(a, b)\n",
            "tại $: trái = A(1), phải = B(2)",
        ),
        (
            "fn main():\n    assert_eq(b\"ab\", b\"ac\")\n",
            "tại $: bytes khác từ vị trí 1 (trái = 98, phải = 99)",
        ),
        (
            "fn main():\n    assert_eq(b\"ab\", b\"ab\\x00\")\n",
            "tại $: bytes khác từ vị trí 2 (trái = EOF, phải = 0)",
        ),
    ];
    for (i, (src, mong)) in cases.iter().enumerate() {
        let tag = format!("assert_fail_{i}");
        let (ci, _oi, ei) = chay_src(&d.0, &tag, src, "--interp");
        assert_eq!(ci, 101, "interp ca {i}: {ei}");
        assert!(ei.contains("VS0501"), "mã trap: {ei}");
        assert!(ei.contains(mong), "ca {i} thiếu `{mong}`:\n{ei}");
        let (cv, _ov, ev) = chay_src(&d.0, &tag, src, "--vm");
        assert_eq!(cv, 101, "vm ca {i}: {ev}");
        assert!(ev.contains(mong), "vm ca {i} thiếu `{mong}`:\n{ev}");
        assert_eq!(ei, ev, "stderr interp ≢ vm ca {i}");
    }

    // Trần diff: đúng 8 mục + dòng báo còn khác biệt, tất định hai engine.
    let trunc =
        "fn main():\n    assert_eq([0,1,2,3,4,5,6,7,8,9], [10,11,12,13,14,15,16,17,18,19])\n";
    let (ci, _, ei) = chay_src(&d.0, "assert_trunc", trunc, "--interp");
    let (cv, _, ev) = chay_src(&d.0, "assert_trunc", trunc, "--vm");
    assert_eq!((ci, cv), (101, 101));
    assert_eq!(ei, ev);
    assert_eq!(ei.matches("  tại $[").count(), 8, "{ei}");
    assert!(ei.contains("… (còn khác biệt khác)"), "{ei}");

    // Thông điệp tuỳ chọn + đúng kiểu ở tầng tĩnh.
    let (c, _, e) = chay_src(
        &d.0,
        "assert_msg_type",
        "fn main():\n    assert_eq(1, 2, 3)\n",
        "--interp",
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0412"), "{e}");
    let (c, _, e) = chay_src(
        &d.0,
        "assert_argc",
        "fn main():\n    assert_err()\n",
        "--interp",
    );
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("VS0401"), "{e}");
}

#[test]
fn st878_bench_cli_va_parity() {
    let d = super::TamDir::moi("vis-st878-bench");
    let file = d.0.join("benches.vis");
    std::fs::write(
        &file,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
fn main():
    print("KHONG_CHAY_MAIN")

bench fn anh_xa():
    var s = 0
    for i in 0..200:
        s += i % 7
    assert s >= 0

bench fn nhanh():
    assert 1 + 1 == 2

test fn khong_lien_quan():
    print("KHONG_CHAY_TEST")
"#,
    )
    .expect("ghi benches");

    let f = file.to_str().unwrap();
    {
        let engine = "--interp";
        let (c, o, e) = chay(
            &d.0,
            &[
                "bench",
                "--no-strict-caps",
                engine,
                "--warmup",
                "1",
                "--iters",
                "2",
                "--samples",
                "2",
                f,
            ],
        );
        assert_eq!(c, 0, "{engine}: stdout={o}\nstderr={e}");
        assert!(o.contains("bench anh_xa"), "{engine}: {o}");
        assert!(o.contains("bench nhanh"), "{engine}: {o}");
        assert!(
            o.contains("iters=2 samples=2 min=") && o.contains(" p95=") && o.contains(" max="),
            "{engine}: {o}"
        );
        assert!(!o.contains("KHONG_CHAY_MAIN"), "{engine}: {o}");
        assert!(!o.contains("KHONG_CHAY_TEST"), "{engine}: {o}");
        assert_eq!(o.lines().count(), 2, "{engine}: {o}");
    }

    let (c, o, _) = chay(&d.0, &["bench", "--list", f]);
    assert_eq!(c, 0);
    assert_eq!(o, "anh_xa\nnhanh\n");

    let (c, o, _) = chay(&d.0, &["bench", "--list", "--json", f]);
    assert_eq!(c, 0);
    assert_eq!(o, "{\"benchmarks\":[\"anh_xa\",\"nhanh\"]}\n");

    // **ST-1332 (VD-971)**: `--filter` không phân biệt hoa/thường; nhiều từ khoảng trắng là AND.
    let (c, o, e) = chay(&d.0, &["bench", "--list", "--filter", "ANH xa", f]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o, "anh_xa\n", "lọc AND/CI: {o:?} {e:?}");
    let (c, o, e) = chay(&d.0, &["bench", "--list", "--filter", "xa nhanh", f]);
    assert_eq!(c, 0, "{e}");
    assert_eq!(o, "", "AND không khớp phải rỗng: {o:?} {e:?}");

    let json_out = d.0.join("out.json");
    let jo = json_out.to_str().unwrap();
    let (c, o, e) = chay(
        &d.0,
        &[
            "bench",
            "--interp",
            "--no-strict-caps",
            "--json",
            "--json-out",
            jo,
            "--filter",
            "nhanh",
            "--warmup",
            "0",
            "--iters",
            "3",
            "--samples",
            "1",
            f,
        ],
    );
    assert_eq!(c, 0, "{o}\n{e}");
    assert!(o.starts_with('{'), "{o}");
    assert!(o.contains("\"total\":1"), "{o}");
    assert!(o.contains("\"name\":\"nhanh\""), "{o}");
    assert!(o.contains("\"ok\":true"), "{o}");
    assert!(o.contains("\"iters\":3"), "{o}");
    assert!(o.contains("\"p95_ns\":"), "{o}");
    assert!(o.contains("\"max_ns\":"), "{o}");
    let ra = std::fs::read_to_string(&json_out).expect("đọc json-out");
    assert_eq!(o, ra);

    // Tự hiệu chỉnh số vòng khi không truyền --iters.
    let (c, o, e) = chay(
        &d.0,
        &[
            "bench",
            "--interp",
            "--no-strict-caps",
            "--filter",
            "nhanh",
            "--warmup",
            "0",
            "--samples",
            "1",
            f,
        ],
    );
    assert_eq!(c, 0, "{o}\n{e}");
    let line = o.lines().next().unwrap_or("");
    let iters: u64 = line
        .split_whitespace()
        .find_map(|w| w.strip_prefix("iters="))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    assert!(iters >= 1 && line.contains("samples=1"), "{line}");

    // `vis test` không chạy `bench fn`; `vis fmt` giữ `bench fn` idempotent.
    let mix = d.0.join("mix.vis");
    std::fs::write(
        &mix,
        "test fn t():\n    assert true\nbench fn no():\n    assert false\n",
    )
    .expect("ghi mix");
    let (c, o, e) = chay(
        &d.0,
        &[
            "test",
            "--interp",
            "--no-strict-caps",
            mix.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "{o}\n{e}");
    assert!(o.contains("ok 1 - t"), "{o}");
    let (c, o, e) = chay(
        &d.0,
        &[
            "bench",
            "--interp",
            "--no-strict-caps",
            "--warmup",
            "0",
            "--iters",
            "1",
            "--samples",
            "1",
            mix.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 1, "{o}\n{e}");
    assert!(e.contains("assert thất bại"), "{e}");
    let src = std::fs::read_to_string(&file).expect("đọc benches");
    let p = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("fmt")
        .arg("--stdin")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn();
    let mut child = p.expect("fmt --stdin");
    {
        use std::io::Write;
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(src.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let formatted = String::from_utf8_lossy(&out.stdout);
    assert_eq!(formatted, src, "fmt không giữ nguyên bench fn");

    // `use std/time as t` + `fn main` sẵn có: runner không ghi đè/không chạy main gốc.
    let aliased = d.0.join("aliased.vis");
    std::fs::write(
        &aliased,
        "use std/time as t\nfn main():\n    print(\"MAIN_GOC\")\nbench fn nhip():\n    assert t.monotonic_ns() >= 0\n",
    )
    .expect("ghi aliased");
    let (c, o, e) = chay(
        &d.0,
        &[
            "bench",
            "--interp",
            "--no-strict-caps",
            "--warmup",
            "0",
            "--iters",
            "1",
            "--samples",
            "1",
            aliased.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "{o}\n{e}");
    assert!(o.contains("bench nhip"), "{o}");
    assert!(!o.contains("MAIN_GOC"), "{o}");

    let (c, o, e) = chay(
        &d.0,
        &["bench", "--list", d.0.join("rong.vis").to_str().unwrap()],
    );
    assert_eq!(c, 2, "thiếu tệp phải là lỗi dùng: {o}\n{e}");
}

#[cfg(unix)]
#[test]
fn st1078_bench_quet_thu_muc_tu_choi_fifo_khong_treo() {
    let d = super::TamDir::moi("vis-st1078-bench-fifo");
    let fifo = d.0.join("b.vis");
    assert!(Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    let (c, o, e) = chay(&d.0, &["bench", "--list", d.0.to_str().unwrap()]);
    assert_ne!(c, 0, "{o}\n{e}");
    assert!(e.contains("b.vis"), "{e}");
    assert!(e.contains("tệp thường"), "{e}");
}

#[test]
fn st1084_bench_stdout_lon_van_giu_marker_duoi() {
    let d = super::TamDir::moi("vis-st1084-bench-big");
    let f = d.0.join("to.vis");
    std::fs::write(
        &f,
        r#"# SPDX-License-Identifier: MIT OR Apache-2.0
use std/str

bench fn in_nhieu():
    print(str.repeat("x", 2000000))
"#,
    )
    .unwrap();
    let (c, o, e) = chay(
        &d.0,
        &[
            "bench",
            "--interp",
            "--no-strict-caps",
            "--warmup",
            "0",
            "--iters",
            "1",
            "--samples",
            "1",
            f.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 0, "stdout={o}\nstderr={e}");
    assert!(o.contains("bench in_nhieu"), "{o}");
    assert!(
        o.len() < 4096,
        "stdout bench không được chứa output con: {}",
        o.len()
    );
}

#[cfg(unix)]
#[test]
fn st1102_bench_bo_qua_symlink_vong() {
    let d = super::TamDir::moi("vis-st1102-bench-sym");
    let f = d.0.join("a.vis");
    std::fs::write(&f, "bench fn b1():\n    assert 1 == 1\n").unwrap();
    std::os::unix::fs::symlink(".", d.0.join("loop")).unwrap();
    let (c, o, e) = chay(&d.0, &["bench", "--list", d.0.to_str().unwrap()]);
    assert_eq!(c, 0, "{o}\n{e}");
    assert_eq!(o, "b1\n");
}

/// **ST-1187 (VD-927 0.8-C)** — `vis bench --compare <baseline.json>`: đọc baseline từ
/// `--json-out`, in delta ra stderr (stdout bảng/JSON giữ nguyên), lỗi baseline/lặp/`--list` exit 2.
#[test]
fn st1187_bench_compare_baseline_va_loi_dung() {
    let d = super::TamDir::moi("vis-st1187-compare");
    let f = d.0.join("b.vis");
    std::fs::write(
        &f,
        "bench fn nhanh():\n    let x = 1 + 2\n    assert x == 3\n",
    )
    .unwrap();
    let fs = f.to_string_lossy().to_string();
    let base = d.0.join("base.json");
    let bs = base.to_string_lossy().to_string();
    let (c, o, e) = chay(
        &d.0,
        &[
            "bench",
            "--interp",
            "--no-strict-caps",
            "--json-out",
            &bs,
            "--warmup",
            "0",
            "--iters",
            "1",
            "--samples",
            "1",
            &fs,
        ],
    );
    assert_eq!(c, 0, "{o}\n{e}");
    assert!(base.is_file(), "phải ghi baseline --json-out");
    let (c, o, e) = chay(
        &d.0,
        &[
            "bench",
            "--interp",
            "--no-strict-caps",
            "--compare",
            &bs,
            "--warmup",
            "0",
            "--iters",
            "1",
            "--samples",
            "1",
            &fs,
        ],
    );
    assert_eq!(c, 0, "{o}\n{e}");
    assert!(o.contains("bench nhanh"), "{o}");
    assert!(
        !o.contains("so với baseline"),
        "stdout không lẫn compare: {o}"
    );
    assert!(
        e.contains("so với baseline nhanh"),
        "stderr thiếu delta: {e}"
    );
    assert!(e.contains("median_ns"), "stderr thiếu median: {e}");
    // Đường dẫn khác cwd (tương đối `b.vis` so với baseline tuyệt đối) khớp theo tên duy nhất.
    let (c, o, e) = chay(
        &d.0,
        &[
            "bench",
            "--interp",
            "--no-strict-caps",
            "--compare",
            &bs,
            "--warmup",
            "0",
            "--iters",
            "1",
            "--samples",
            "1",
            "b.vis",
        ],
    );
    assert_eq!(c, 0, "{o}\n{e}");
    assert!(e.contains("so với baseline nhanh"), "fallback tên: {e}");
    assert!(
        !e.contains("không có baseline"),
        "không được báo thiếu baseline: {e}"
    );
    let (c, o, e) = chay(
        &d.0,
        &[
            "bench",
            "--interp",
            "--no-strict-caps",
            "--json",
            "--compare",
            &bs,
            "--warmup",
            "0",
            "--iters",
            "1",
            "--samples",
            "1",
            &fs,
        ],
    );
    assert_eq!(c, 0, "{o}\n{e}");
    assert!(o.starts_with('{'), "stdout JSON giữ nguyên: {o}");
    assert!(e.contains("so với baseline nhanh"), "{e}");
    let bad = d.0.join("bad.json");
    std::fs::write(&bad, "{").unwrap();
    let bads = bad.to_string_lossy().to_string();
    for args in [
        vec!["bench", "--compare", &bads, &fs],
        vec!["bench", "--compare", &bs, "--compare", &bs, &fs],
        vec!["bench", "--list", "--compare", &bs, &fs],
        vec!["bench", "--compare"],
    ] {
        let (c, o, _e) = chay(&d.0, &args);
        assert_eq!(c, 2, "{args:?}: stdout={o}");
        assert!(o.is_empty(), "{args:?}: lỗi dùng không in stdout: {o}");
    }
    // Baseline sai cấu trúc (thiếu median_ns) cũng exit 2.
    let bad2 = d.0.join("bad2.json");
    std::fs::write(
        &bad2,
        "{\"benchmarks\":[{\"name\":\"nhanh\",\"file\":\"b.vis\",\"ok\":true}]}",
    )
    .unwrap();
    let (c, o, _e) = chay(&d.0, &["bench", "--compare", bad2.to_str().unwrap(), &fs]);
    assert_eq!(c, 2, "{o}");
    assert!(o.is_empty());
}

/// **ST-1400** — `vis bench --compare <baseline> --threshold <pct>`: cổng CI theo median_ns;
/// vượt ngưỡng/thiếu baseline/benchmark lỗi ⇒ exit 1 kèm tổng kết stderr; stdout giữ nguyên;
/// dùng `--threshold` không có `--compare`/giá trị âm/rỗng/lặp ⇒ exit 2.
#[test]
fn st1400_bench_compare_threshold_cong_ci() {
    let d = super::TamDir::moi("vis-st1400-threshold");
    let f = d.0.join("cham.vis");
    std::fs::write(
        &f,
        "bench fn cham():
    var s = 0
    for i in 0..200:
        s = s + i
    assert s == 19900
",
    )
    .unwrap();
    let fs = f.to_string_lossy().to_string();
    let high = d.0.join("high.json");
    std::fs::write(
        &high,
        "{\"benchmarks\":[{\"name\":\"cham\",\"file\":\"cham.vis\",\"ok\":true,\"median_ns\":1000000000000}]}",
    )
    .unwrap();
    let hs = high.to_string_lossy().to_string();
    let low = d.0.join("low.json");
    std::fs::write(
        &low,
        "{\"benchmarks\":[{\"name\":\"cham\",\"file\":\"cham.vis\",\"ok\":true,\"median_ns\":1}]}",
    )
    .unwrap();
    let ls = low.to_string_lossy().to_string();
    let thieu = d.0.join("thieu.json");
    std::fs::write(
        &thieu,
        "{\"benchmarks\":[{\"name\":\"khac\",\"file\":\"khac.vis\",\"ok\":true,\"median_ns\":1000}]}",
    )
    .unwrap();
    let ts = thieu.to_string_lossy().to_string();
    let common = [
        "--interp",
        "--no-strict-caps",
        "--warmup",
        "0",
        "--iters",
        "1",
        "--samples",
        "1",
    ];

    let mut a = vec!["bench", "--compare", &hs, "--threshold", "10"];
    a.extend(common);
    a.push(&fs);
    let (c, o, e) = chay(&d.0, &a);
    assert_eq!(c, 0, "threshold đạt phải exit 0: {o}\n{e}");
    assert!(o.contains("bench cham"), "{o}");
    assert!(e.contains("ngưỡng hồi quy 10%: PASS"), "{e}");
    assert!(!e.contains("VƯỢT NGƯỠNG"), "{e}");

    let mut a = vec!["bench", "--compare", &ls, "--threshold=0%"];
    a.extend(common);
    a.push(&fs);
    let (c, o, e) = chay(&d.0, &a);
    assert_eq!(c, 1, "vượt ngưỡng phải exit 1: {o}\n{e}");
    assert!(!o.is_empty(), "stdout vẫn in bảng");
    assert!(e.contains("VƯỢT NGƯỠNG 0%"), "{e}");
    assert!(e.contains("ngưỡng hồi quy 0%: FAIL"), "{e}");
    assert!(e.contains("1 vượt ngưỡng"), "{e}");

    let mut a = vec!["bench", "--compare", &ts, "--threshold", "50"];
    a.extend(common);
    a.push(&fs);
    let (c, o, e) = chay(&d.0, &a);
    assert_eq!(c, 1, "thiếu baseline phải exit 1: {o}\n{e}");
    assert!(e.contains("không có baseline"), "{e}");
    assert!(e.contains("1 thiếu baseline"), "{e}");

    let mut a = vec!["bench", "--compare", &hs, "--json", "--threshold", "10"];
    a.extend(common);
    a.push(&fs);
    let (c, o, e) = chay(&d.0, &a);
    assert_eq!(c, 0, "{o}\n{e}");
    assert!(o.starts_with('{'), "--json giữ stdout: {o}");
    assert!(e.contains("ngưỡng hồi quy 10%: PASS"), "{e}");

    for bad in [
        vec!["bench", "--threshold", "10", &fs],
        vec!["bench", "--compare", &hs, "--threshold", "-1", &fs],
        vec!["bench", "--compare", &hs, "--threshold", "abc", &fs],
        vec!["bench", "--compare", &hs, "--threshold", "", &fs],
        vec![
            "bench",
            "--compare",
            &hs,
            "--threshold",
            "1",
            "--threshold",
            "2",
            &fs,
        ],
        vec!["bench", "--compare", &hs, "--threshold"],
        vec!["bench", "--compare=", "--threshold=5", &fs],
    ] {
        let (c, o, _e) = chay(&d.0, &bad);
        assert_eq!(c, 2, "{bad:?}: stdout={o}");
        assert!(o.is_empty(), "{bad:?}: lỗi dùng không in stdout: {o}");
    }
}
