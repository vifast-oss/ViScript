// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-292 (P4b)** — CLI `--workers`/`--max-budget`: exit/VS0510/VS0506.
//!
//! Phần API thư viện (10 test) đã sang `vis-conformance/tests/worker_api_it/vs3_worker_frame_lib.rs`
//! (ST-313c/VD-289).

fn cli_run(args: &[&str], src: &str, tag: &str) -> std::process::Output {
    let p = std::env::temp_dir().join(format!("st292-{}-{}.vis", std::process::id(), tag));
    std::fs::write(&p, src).expect("ghi tạm");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-strict-caps")
        .args(args)
        .arg(&p)
        .output()
        .expect("chạy vis");
    let _ = std::fs::remove_file(&p);
    out
}

#[test]
fn p4b_cli_workers_0_exit_2() {
    let o = cli_run(&["--workers", "0"], "fn main():\n    print(1)\n", "w0");
    assert_eq!(o.status.code(), Some(2), "stderr: {:?}", o.stderr);
}

#[test]
fn p4b_cli_budget_workers_4_giu_vs0510() {
    let src = r#"async fn dem(n: int) -> int:
    var i = 0
    var s = 0
    while i < n:
        s = s + i
        i = i + 1
    s

fn main():
    let a = spawn dem(5000)
    let _ = await a
    print("xong")
"#;
    let w1 = cli_run(&["--max-budget", "5000"], src, "b1");
    let w4 = cli_run(&["--workers", "4", "--max-budget", "5000"], src, "b4");
    assert_eq!(w1.status.code(), Some(101), "W1 stderr: {:?}", w1.stderr);
    assert_eq!(w4.status.code(), Some(101), "W4 stderr: {:?}", w4.stderr);
    let s1 = String::from_utf8_lossy(&w1.stderr);
    let s4 = String::from_utf8_lossy(&w4.stderr);
    assert!(s1.contains("VS0510"), "W1: {s1}");
    assert!(s4.contains("VS0510"), "W4: {s4}");
    assert!(
        s1.contains("VS0506") && s4.contains("VS0506"),
        "hợp đồng task-error"
    );
}

fn cli_run_env(env: &[(&str, &str)], args: &[&str], src: &str, tag: &str) -> std::process::Output {
    let p = std::env::temp_dir().join(format!("st411d-{}-{}.vis", std::process::id(), tag));
    std::fs::write(&p, src).expect("ghi tạm");
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_vis"));
    cmd.arg("run").arg("--no-strict-caps");
    cmd.env_remove("VIS_WORKERS");
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.args(args).arg(&p).output().expect("chạy vis");
    let _ = std::fs::remove_file(&p);
    out
}

#[test]
fn st411d_vis_workers_4_khong_vuot_budget() {
    let src = r#"async fn dem(n: int) -> int:
    var i = 0
    var s = 0
    while i < n:
        s = s + i
        i = i + 1
    s

fn main():
    let a = spawn dem(5000)
    let _ = await a
    print("xong")
"#;
    let o = cli_run_env(
        &[("VIS_WORKERS", "4")],
        &["--max-budget", "5000"],
        src,
        "vw4_budget",
    );
    assert_eq!(
        o.status.code(),
        Some(101),
        "stderr: {:?}",
        String::from_utf8_lossy(&o.stderr)
    );
    let s = String::from_utf8_lossy(&o.stderr);
    assert!(s.contains("VS0510"), "thiếu VS0510: {s}");
    assert!(s.contains("VS0506"), "thiếu VS0506: {s}");
}

#[test]
fn st411d_vis_workers_byte_bang_va_ghi_de() {
    let src = "fn main():\n    print(42)\n";
    let w1 = cli_run_env(&[("VIS_WORKERS", "1")], &[], src, "vw1");
    let w4 = cli_run_env(&[("VIS_WORKERS", "4")], &[], src, "vw4");
    let wa = cli_run_env(&[("VIS_WORKERS", "auto")], &[], src, "vwa");
    assert_eq!(w1.status.code(), Some(0));
    assert_eq!(w4.status.code(), Some(0));
    assert_eq!(wa.status.code(), Some(0));
    assert_eq!(w1.stdout, w4.stdout, "W1!=W4");
    assert_eq!(w1.stdout, wa.stdout, "W1!=auto");

    let bad0 = cli_run_env(&[("VIS_WORKERS", "0")], &[], src, "vw0");
    let badx = cli_run_env(&[("VIS_WORKERS", "abc")], &[], src, "vwabc");
    assert_eq!(bad0.status.code(), Some(2));
    assert_eq!(badx.status.code(), Some(2));

    // --workers 2 ghi đè VIS_WORKERS=0
    let over = cli_run_env(&[("VIS_WORKERS", "0")], &["--workers", "2"], src, "vwover");
    assert_eq!(
        over.status.code(),
        Some(0),
        "stderr: {:?}",
        String::from_utf8_lossy(&over.stderr)
    );
    assert_eq!(over.stdout, w1.stdout);
}

/// ST-411d (VD-480): rendezvous chan(0) xuyên worker OS thread, W=4, interp&VM.
#[test]
fn st411d_chan0_rendezvous_qua_worker_w4_interp_vm() {
    let src = r#"async fn gui(c: Chan[int], v: int) -> int:
    c.send(v)
    1

async fn nhan(c: Chan[int]) -> int:
    match c.recv():
        Some(x): x
        None: 0 - 1

fn main():
    let c = chan[int](0)
    let t1 = spawn gui(c, 42)
    let t2 = spawn nhan(c)
    let a = await t1
    let b = await t2
    print(a)
    print(b)
"#;
    let i4 = cli_run(&["--workers", "4", "--interp"], src, "chan0_i4");
    let v4 = cli_run(&["--workers", "4", "--no-cache"], src, "chan0_v4");
    assert_eq!(
        i4.status.code(),
        Some(0),
        "interp stderr: {:?}",
        String::from_utf8_lossy(&i4.stderr)
    );
    assert_eq!(
        v4.status.code(),
        Some(0),
        "vm stderr: {:?}",
        String::from_utf8_lossy(&v4.stderr)
    );
    assert_eq!(i4.stdout, b"1\n42\n");
    assert_eq!(v4.stdout, b"1\n42\n");
}

/// **ST-1226** — shared-chan `send` giá trị không Sendable trong worker W>1: lỗi nổi ra
/// mang `VS0508` (trước đây trap trong `method_shared` dùng mã `RT`/VS0501 dù chữ ghi VS0508).
#[test]
fn st1226_shared_chan_send_khong_sendable_vs0508() {
    let src = r#"async fn gui(c: chan[stream[int]]):
    let s = stream([1, 2])
    let _ = c.send(s)

fn main():
    let c = chan[stream[int]](1)
    let t = spawn gui(c)
    let _ = await t
"#;
    let o = cli_run(&["--workers", "2"], src, "st1226");
    assert_eq!(o.status.code(), Some(101), "stderr: {:?}", o.stderr);
    let e = String::from_utf8_lossy(&o.stderr);
    // Ghim **mã kề**: worker bọc trap thành chuỗi "{mã}: `send`: … (VS0508)…" —
    // trước ST-1226 chuỗi mở đầu "VS0501: `send`" dù chữ chứa "(VS0508)".
    assert!(e.contains("VS0508: `send`"), "{e}");
    assert!(e.contains("không Sendable"), "{e}");
    assert!(!e.contains("VS0501: `send`"), "{e}");
    // Ca `send_timeout` (cùng đường shared-chan) cũng phải VS0508.
    let src2 = src.replace("c.send(s)", "c.send_timeout(10, s)");
    let o = cli_run(&["--workers", "2"], &src2, "st1226t");
    assert_eq!(o.status.code(), Some(101), "stderr: {:?}", o.stderr);
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(e.contains("VS0508: `send_timeout`"), "{e}");
    assert!(!e.contains("VS0501: `send_timeout`"), "{e}");
}

/// **ST-1246** — ngân sách worker cạn: bản dịch giữ `remaining` (đường `TaskErr::Budget`).
#[test]
fn st1246_worker_budget_remaining_lang() {
    let src = r#"async fn dem(n: int) -> int:
    var i = 0
    var s = 0
    while i < n:
        s = s + i
        i = i + 1
    s

fn main():
    let a = spawn dem(5000)
    let _ = await a
    print("xong")
"#;
    let vi = cli_run(&["--workers", "4", "--max-budget", "5000"], src, "st1246vi");
    assert_eq!(vi.status.code(), Some(101), "stderr: {:?}", vi.stderr);
    let e = String::from_utf8_lossy(&vi.stderr);
    assert!(e.contains("VS0510") && e.contains("còn"), "vi: {e}");
    let en = cli_run(
        &["--workers", "4", "--max-budget", "5000", "--lang", "en"],
        src,
        "st1246en",
    );
    assert_eq!(en.status.code(), Some(101), "stderr: {:?}", en.stderr);
    let e = String::from_utf8_lossy(&en.stderr);
    assert!(
        e.contains("worker semantic budget exceeded (remaining"),
        "en: {e}"
    );
    assert!(e.contains("VS0506"), "en giữ mã ngoài: {e}");
    assert!(
        !e.contains("error inside the task body"),
        "en mẫu chung: {e}"
    );
}
