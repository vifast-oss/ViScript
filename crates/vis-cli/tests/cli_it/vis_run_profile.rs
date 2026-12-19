// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1390 (0.13-6d, ADR-040)** — `vis run --profile <tệp>`: báo cáo JSON một dòng, tất định.
//!
//! Hợp đồng được kiểm:
//! - chỉ ghi khi runtime chạy; stdout/stderr/mã thoát của chương trình không đổi khi thành công;
//! - JSON đúng một dòng + newline, khoá đúng thứ tự, parse lại được bằng `vis_core::json`;
//! - `engine` đúng (`vm` mặc định, `interp` với `--interp`); `steps`/`elapsed_us` hợp lệ;
//! - `stdout_bytes`/`stderr_bytes` đúng; `exit_code` 0/1 (`Result::Err`)/101 (trap);
//! - `functions` đếm lời gọi hàm người dùng, sắp theo byte tên;
//! - `--profile` không đi với `--dry`/`--dump-bytecode`/`--dump-deps`; lặp cờ/rỗng ⇒ exit 2;
//! - lỗi ghi hồ sơ ⇒ stderr + exit 2; lỗi trước runtime (tyck) ⇒ không ghi tệp;
//! - `--profile` đi được với `--stdin`, `-e`, `--tap`, `--time`; dạng `--profile=<tệp>` cũng nhận.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use vis_core::value::Value;

type Kq = (i32, String, String);

fn vis() -> &'static str {
    env!("CARGO_BIN_EXE_vis")
}

fn tam(tag: &str) -> PathBuf {
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-run-profile-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn ghi(d: &Path, ten: &str, src: &str) -> PathBuf {
    let p = d.join(ten);
    std::fs::write(&p, src).expect("ghi tệp tạm");
    p
}

fn ket_qua(o: std::process::Output) -> Kq {
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8(o.stdout).expect("stdout phải là UTF-8"),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

fn chay_tep(co: &[&str], tep: &Path) -> Kq {
    let o = Command::new(vis())
        .arg("run")
        .arg("--no-strict-caps")
        .args(co)
        .arg(tep)
        .output()
        .expect("chạy vis run");
    ket_qua(o)
}

fn chay_args(args: &[&str]) -> Kq {
    let o = Command::new(vis())
        .arg("run")
        .arg("--no-strict-caps")
        .args(args)
        .output()
        .expect("chạy vis run");
    ket_qua(o)
}

fn chay_stdin(args: &[&str], src: &str) -> Kq {
    let mut con = Command::new(vis())
        .arg("run")
        .arg("--no-strict-caps")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("chạy vis run --stdin");
    let mut si = con.stdin.take().expect("stdin đã pipe");
    match si.write_all(src.as_bytes()) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => {}
        Err(e) => panic!("ghi stdin: {e}"),
    }
    drop(si);
    ket_qua(con.wait_with_output().expect("chờ vis run"))
}

const KHOAS: [&str; 8] = [
    "schema_version",
    "engine",
    "steps",
    "elapsed_us",
    "exit_code",
    "stdout_bytes",
    "stderr_bytes",
    "functions",
];

/// Đọc + kiểm hình dạng chung (một dòng, newline cuối, đúng thứ tự khoá) rồi trả map khoá→giá trị.
fn doc_ho_so(duong: &Path) -> Vec<(String, Value)> {
    let raw = std::fs::read_to_string(duong)
        .unwrap_or_else(|e| panic!("không đọc được hồ sơ `{}`: {e}", duong.display()));
    assert!(
        raw.ends_with('\n'),
        "hồ sơ phải kết thúc bằng newline: {raw:?}"
    );
    assert_eq!(
        raw.matches('\n').count(),
        1,
        "hồ sơ phải đúng một dòng + newline: {raw:?}"
    );
    let v = vis_core::json::decode(raw.trim_end_matches('\n')).expect("hồ sơ phải là JSON hợp lệ");
    let Value::Map(kv) = v else {
        panic!("hồ sơ phải là object JSON: {v:?}")
    };
    let ds: Vec<(String, Value)> = kv
        .iter()
        .map(|(k, v)| match k {
            Value::Str(s) => (s.clone(), v.clone()),
            _ => panic!("khoá JSON phải là chuỗi: {k:?}"),
        })
        .collect();
    let khoa: Vec<&str> = ds.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(khoa, KHOAS, "thứ tự khoá cố định: {raw:?}");
    assert!(
        matches!(truong(&ds, "schema_version"), Value::Int(1)),
        "schema_version phải là 1"
    );
    ds
}

fn truong<'a>(ds: &'a [(String, Value)], ten: &str) -> &'a Value {
    ds.iter()
        .find(|(k, _)| k == ten)
        .map(|(_, v)| v)
        .unwrap_or_else(|| panic!("thiếu khoá `{ten}`"))
}

fn so(ds: &[(String, Value)], ten: &str) -> i64 {
    match truong(ds, ten) {
        Value::Int(n) => *n,
        v => panic!("`{ten}` phải là số nguyên: {v:?}"),
    }
}

fn chuoi<'a>(ds: &'a [(String, Value)], ten: &str) -> &'a str {
    match truong(ds, ten) {
        Value::Str(s) => s.as_str(),
        v => panic!("`{ten}` phải là chuỗi: {v:?}"),
    }
}

/// Danh sách `(tên hàm, số lần gọi)` theo đúng thứ tự mảng JSON.
fn danh_sach_goi(ds: &[(String, Value)]) -> Vec<(String, i64)> {
    let Value::List(items) = truong(ds, "functions") else {
        panic!("`functions` phải là mảng: {:?}", truong(ds, "functions"));
    };
    items
        .iter()
        .map(|x| {
            let Value::Map(m) = x else {
                panic!("phần tử `functions` phải là object: {x:?}")
            };
            let mut ten = None;
            let mut calls = None;
            for (k, v) in m.iter() {
                let Value::Str(k) = k else {
                    panic!("khoá phần tử phải là chuỗi: {k:?}")
                };
                match k.as_str() {
                    "name" => match v {
                        Value::Str(s) => ten = Some(s.clone()),
                        other => panic!("`name` phải là chuỗi: {other:?}"),
                    },
                    "calls" => match v {
                        Value::Int(n) => calls = Some(*n),
                        other => panic!("`calls` phải là int: {other:?}"),
                    },
                    khac => panic!("khoá phần tử lạ `{khac}`"),
                }
            }
            (ten.expect("thiếu name"), calls.expect("thiếu calls"))
        })
        .collect()
}

fn so_i64(ds: &[(String, Value)], ten: &str) -> i64 {
    let goi = danh_sach_goi(ds);
    goi.iter()
        .find(|(n, _)| n == ten)
        .map(|(_, c)| *c)
        .unwrap_or_else(|| panic!("thiếu hàm `{ten}` trong {goi:?}"))
}

const SRC_HAI_HAM: &str = "fn tang(x: int) -> int:\n    x + 1\n\nfn nhan(x: int) -> int:\n    x * 2\n\nfn main():\n    var i = 0\n    var s = 1\n    while i < 4:\n        s = tang(s)\n        s = nhan(s)\n        i = i + 1\n    print(s)\n";

/// (1) Mặc định VM: stdout/stderr/exit không đổi, JSON đúng schema, đếm đúng `tang`/`nhan` 4 lần
/// và `functions` sắp theo byte tên. Nhận cả `--profile <tệp>` lẫn `--profile=<tệp>`.
#[test]
fn vm_sach_ghi_json_dung_schema_va_dem_ham() {
    let d = tam("vm-sach");
    let f = ghi(&d, "hai_ham.vis", SRC_HAI_HAM);
    let p1 = d.join("p1.json");
    let p2 = d.join("p2.json");
    let (ma, out, err) = chay_tep(&["--profile", p1.to_str().unwrap()], &f);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "46\n", "stdout phải giữ nguyên");
    assert_eq!(err, "", "stderr chương trình sạch phải rỗng: {err:?}");

    let ds = doc_ho_so(&p1);
    assert_eq!(chuoi(&ds, "engine"), "vm");
    assert!(so(&ds, "steps") > 0, "steps phải > 0");
    assert!(so(&ds, "elapsed_us") >= 0, "elapsed_us phải >= 0");
    assert_eq!(so(&ds, "exit_code"), 0);
    assert_eq!(so(&ds, "stdout_bytes"), 3);
    assert_eq!(so(&ds, "stderr_bytes"), 0);
    let goi = danh_sach_goi(&ds);
    let ten: Vec<&str> = goi.iter().map(|(n, _)| n.as_str()).collect();
    let mut sap = ten.clone();
    sap.sort();
    assert_eq!(ten, sap, "functions phải sắp theo byte tên: {goi:?}");
    let dem = |ten: &str| {
        goi.iter()
            .find(|(n, _)| n == ten)
            .map(|(_, c)| *c)
            .unwrap_or_else(|| panic!("thiếu hàm `{ten}` trong {goi:?}"))
    };
    assert_eq!(dem("tang"), 4, "tang gọi 4 lần: {goi:?}");
    assert_eq!(dem("nhan"), 4, "nhan gọi 4 lần: {goi:?}");

    let arg2 = format!("--profile={}", p2.display());
    let (ma2, out2, err2) = chay_tep(&[&arg2], &f);
    assert_eq!(ma2, 0, "stderr: {err2}");
    assert_eq!(
        (out2.as_str(), err2.as_str()),
        (out.as_str(), err.as_str()),
        "dạng `--profile=<tệp>` cho cùng hành vi"
    );
    let ds2 = doc_ho_so(&p2);
    assert_eq!(chuoi(&ds2, "engine"), "vm");
    assert_eq!(danh_sach_goi(&ds2), goi, "số đếm hàm phải tất định");
    let _ = std::fs::remove_dir_all(&d);
}

/// (2) `--interp`: engine `interp`, cùng stdout/stderr/exit và cùng số lần gọi hàm.
#[test]
fn interp_engine_va_ham_tuong_duong() {
    let d = tam("interp");
    let f = ghi(&d, "hai_ham.vis", SRC_HAI_HAM);
    let p = d.join("p.json");
    let (ma, out, err) = chay_tep(&["--interp", "--profile", p.to_str().unwrap()], &f);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "46\n");
    assert_eq!(err, "");
    let ds = doc_ho_so(&p);
    assert_eq!(chuoi(&ds, "engine"), "interp");
    assert!(so(&ds, "steps") > 0);
    assert!(so(&ds, "elapsed_us") >= 0);
    assert_eq!(so(&ds, "exit_code"), 0);
    assert_eq!(so(&ds, "stdout_bytes"), 3);
    assert_eq!(so(&ds, "stderr_bytes"), 0);
    let goi = danh_sach_goi(&ds);
    let dem = |ten: &str| {
        goi.iter()
            .find(|(n, _)| n == ten)
            .map(|(_, c)| *c)
            .unwrap_or_else(|| panic!("thiếu hàm `{ten}` trong {goi:?}"))
    };
    assert_eq!(dem("tang"), 4, "{goi:?}");
    assert_eq!(dem("nhan"), 4, "{goi:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (3) `main -> Result::Err` ⇒ exit 1, stderr rỗng, **vẫn** ghi hồ sơ với `exit_code: 1`.
#[test]
fn result_err_exit_1_van_ghi_ho_so() {
    let d = tam("result-err");
    let f = ghi(
        &d,
        "err.vis",
        "fn main() -> Result[int, str]:\n    Err(\"that bai\")\n",
    );
    for (co, engine) in [(&[][..], "vm"), (&["--interp"][..], "interp")] {
        let p = d.join(format!("{engine}.json"));
        let (ma, out, err) = chay_tep(&[co, &["--profile", p.to_str().unwrap()][..]].concat(), &f);
        assert_eq!(ma, 1, "co={co:?}; stderr: {err}");
        assert_eq!(out, "", "co={co:?}");
        assert_eq!(err, "", "Result::Err không in lỗi; co={co:?}");
        let ds = doc_ho_so(&p);
        assert_eq!(chuoi(&ds, "engine"), engine);
        assert_eq!(so(&ds, "exit_code"), 1);
        assert_eq!(so(&ds, "stdout_bytes"), 0);
        assert_eq!(so(&ds, "stderr_bytes"), 0);
        assert!(so(&ds, "steps") > 0);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// (4) Trap lúc chạy ⇒ exit 101, vẫn ghi hồ sơ; `stderr_bytes` bằng đúng độ dài dòng chẩn đoán engine.
#[test]
fn trap_van_ghi_va_stderr_bytes_dung_chan_doan() {
    let d = tam("trap");
    let f = ghi(&d, "panic.vis", "fn main():\n    panic(\"hỏng\")\n");
    for (co, engine) in [(&[][..], "vm"), (&["--interp"][..], "interp")] {
        let p = d.join(format!("{engine}.json"));
        let (ma, out, err) = chay_tep(&[co, &["--profile", p.to_str().unwrap()][..]].concat(), &f);
        assert_eq!(ma, 101, "co={co:?}; stderr: {err}");
        assert_eq!(out, "", "co={co:?}");
        assert!(err.contains("VS0501"), "co={co:?}; stderr: {err:?}");
        let ds = doc_ho_so(&p);
        assert_eq!(chuoi(&ds, "engine"), engine);
        assert_eq!(so(&ds, "exit_code"), 101, "co={co:?}");
        assert_eq!(so(&ds, "stdout_bytes"), 0);
        assert_eq!(
            so(&ds, "stderr_bytes"),
            err.len() as i64,
            "stderr_bytes = độ dài dòng chẩn đoán engine; co={co:?}; err={err:?}"
        );
        assert!(so(&ds, "steps") > 0);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// (5) Cờ không hợp lệ: `--profile` với `--dry`/`--dump-bytecode`/`--dump-deps`, lặp cờ, đường
/// rỗng/thiếu ⇒ exit 2 + usage ở stderr, **không** tạo tệp hồ sơ.
#[test]
fn profile_tu_choi_dry_dump_lap_va_rong() {
    let d = tam("tu-choi");
    let f = ghi(&d, "ok.vis", "fn main():\n    print(\"ok\")\n");
    let p = d.join("khong_duoc_tao.json");
    let ps = p.to_str().unwrap();
    for co in [
        vec!["--profile", ps, "--dry"],
        vec!["--profile", ps, "--dump-bytecode"],
        vec!["--profile", ps, "--dump-deps"],
    ] {
        let (ma, out, err) = chay_tep(&co, &f);
        assert_eq!(ma, 2, "co={co:?}; stderr: {err}");
        assert_eq!(out, "", "co={co:?}; không được in stdout");
        assert!(
            err.contains("dùng: vis run") && err.contains("--profile"),
            "phải in usage rõ; co={co:?}; stderr: {err:?}"
        );
        assert!(
            !p.exists(),
            "co={co:?}; không được tạo hồ sơ khi bị từ chối"
        );
    }
    let (ma, out, err) = chay_tep(&["--profile", ps, "--profile", ps], &f);
    assert_eq!(ma, 2, "stderr: {err}");
    assert_eq!(out, "");
    assert!(err.contains("--profile"), "stderr: {err:?}");
    assert!(!p.exists(), "lặp cờ không được tạo hồ sơ");
    // Đường rỗng / thiếu giá trị / `--profile=`.
    for co in [
        vec!["--profile", "", f.to_str().unwrap()],
        vec!["--profile=", f.to_str().unwrap()],
        vec!["--profile"],
    ] {
        let (ma, out, err) = chay_args(&co);
        assert_eq!(ma, 2, "co={co:?}; stderr: {err}");
        assert_eq!(out, "", "co={co:?}");
        assert!(!err.is_empty(), "co={co:?}; phải có thông điệp lỗi");
    }
    let (ma, _, err) = chay_tep(&["--profile", "--dry"], &f);
    assert_eq!(ma, 2, "`--profile --dry` thiếu đường dẫn ⇒ 2: {err}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (6) Lỗi trước runtime (tyck) ⇒ không ghi hồ sơ (dù đường dẫn hợp lệ).
#[test]
fn loi_truoc_runtime_khong_ghi_ho_so() {
    let d = tam("truoc-runtime");
    let f = ghi(&d, "sai_kieu.vis", "fn main():\n    let x: int = \"s\"\n");
    let p = d.join("khong_co.json");
    let (ma, out, err) = chay_tep(&["--profile", p.to_str().unwrap()], &f);
    assert_eq!(ma, 2, "stderr: {err}");
    assert_eq!(out, "");
    assert!(err.contains("VS0412"), "stderr: {err}");
    assert!(
        !p.exists(),
        "lỗi tyck trước runtime ⇒ không được ghi hồ sơ: {}",
        p.display()
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// (7) `--profile` đi được với `--stdin`, `-e`, `--tap`, `--time`; stdout/stderr/exit không đổi.
#[test]
fn profile_stdin_e_tap_time_duoc_phep() {
    let d = tam("duoc-phep");
    let p = d.join("stdin.json");
    let (ma, out, err) = chay_stdin(
        &["--stdin", "--profile", p.to_str().unwrap()],
        "fn main():\n    print(\"ok\")\n",
    );
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "ok\n");
    assert_eq!(err, "");
    let ds = doc_ho_so(&p);
    assert_eq!(chuoi(&ds, "engine"), "vm");
    assert_eq!(so(&ds, "exit_code"), 0);
    assert_eq!(so(&ds, "stdout_bytes"), 3);

    let pe = d.join("e.json");
    let (ma, out, err) = chay_args(&["--profile", pe.to_str().unwrap(), "-e", "print(\"ok\")"]);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "ok\n");
    assert_eq!(err, "");
    assert_eq!(so(&doc_ho_so(&pe), "stdout_bytes"), 3);

    let f = ghi(&d, "ok.vis", "fn main():\n    print(\"ok\")\n");
    let pt = d.join("time.json");
    let (ma, out, err) = chay_tep(&["--profile", pt.to_str().unwrap(), "--time"], &f);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "ok\n");
    assert!(
        err.starts_with("# time: ") && err.lines().count() == 1,
        "stderr: {err:?}"
    );
    let ds = doc_ho_so(&pt);
    assert_eq!(so(&ds, "stderr_bytes"), 0, "không đếm dòng --time");
    assert_eq!(so(&ds, "stdout_bytes"), 3);

    let ptap = d.join("tap.json");
    let (ma, out, err) = chay_tep(&["--profile", ptap.to_str().unwrap(), "--tap"], &f);
    assert_eq!(ma, 0, "stderr: {err}");
    assert_eq!(out, "ok\n");
    assert!(err.contains("TAP version 13"), "stderr: {err:?}");
    let ds = doc_ho_so(&ptap);
    assert_eq!(so(&ds, "stderr_bytes"), 0, "không đếm dòng TAP");
    assert_eq!(so(&ds, "stdout_bytes"), 3);
    let _ = std::fs::remove_dir_all(&d);
}

/// (8) Không ghi được hồ sơ (đường dẫn là thư mục) ⇒ stderr + exit 2.
#[test]
fn loi_ghi_ho_so_ra_stderr_va_exit_2() {
    let d = tam("loi-ghi");
    let f = ghi(&d, "ok.vis", "fn main():\n    print(\"ok\")\n");
    let (ma, _out, err) = chay_tep(&["--profile", d.to_str().unwrap()], &f);
    assert_eq!(ma, 2, "stderr: {err}");
    assert!(
        err.contains("không ghi được hồ sơ"),
        "phải báo rõ lỗi ghi hồ sơ: {err:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// (9) `--profile` đếm đủ tác vụ async/`spawn`/`await` trên cả VM lẫn interp, kể cả
/// `async fn main` và `--workers > 1` (bộ đếm toàn cục gom worker thread).
#[test]
fn profile_dem_async_task_va_async_main_hai_engine_workers() {
    let d = tam("async-workers");
    let src = "async fn viec(x: int) -> int:\n    x + 1\n\nasync fn main():\n    let a = spawn viec(1)\n    let b = spawn viec(2)\n    let c = spawn viec(3)\n    print((await a) + (await b) + (await c))\n";
    let f = ghi(&d, "async.vis", src);
    for (co, engine) in [(&[][..], "vm"), (&["--interp"][..], "interp")] {
        for workers in ["1", "2"] {
            let p = d.join(format!("{engine}-w{workers}.json"));
            let args: Vec<&str> = [
                co,
                &["--workers", workers, "--profile", p.to_str().unwrap()][..],
            ]
            .concat();
            let (ma, out, err) = chay_tep(&args, &f);
            assert_eq!(ma, 0, "engine={engine} workers={workers}: {err}");
            assert_eq!(out, "9\n", "engine={engine} workers={workers}");
            assert_eq!(err, "", "engine={engine} workers={workers}");
            let ds = doc_ho_so(&p);
            assert_eq!(chuoi(&ds, "engine"), engine);
            let goi = danh_sach_goi(&ds);
            let ten: Vec<&str> = goi.iter().map(|(n, _)| n.as_str()).collect();
            assert_eq!(
                ten,
                vec!["main", "viec"],
                "engine={engine} workers={workers}: {goi:?}"
            );
            assert_eq!(so_i64(&ds, "main"), 1);
            assert_eq!(so_i64(&ds, "viec"), 3);
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}
