// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-704 (VD-755)** — E2E `vis watch`: `--once` (CI) + vòng lặp phát hiện thay đổi.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn tam(tag: &str) -> PathBuf {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let d = std::env::temp_dir().join(format!("vis-watch-it-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn chay(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn watch_once_check_ok_va_loi_tra_ma_thoat() {
    let d = tam("once");
    let ok = d.join("ok.vis");
    std::fs::write(&ok, "fn main():\n    print(1)\n").unwrap();
    let (c, o, e) = chay(&["watch", "--once", "check", ok.to_str().unwrap()]);
    assert_eq!(c, 0, "stderr: {e}");
    assert!(o.contains("ok 1"), "{o}");

    let bad = d.join("bad.vis");
    std::fs::write(&bad, "fn main():\n    print(\n").unwrap();
    let (c, o, _e) = chay(&["watch", "--once", "check", bad.to_str().unwrap()]);
    assert_eq!(c, 1, "lỗi cú pháp phải trả 1");
    assert!(o.contains("not ok"), "{o}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn watch_chan_thu_muc_voi_check_va_run() {
    let d = tam("dir-check");
    std::fs::write(d.join("a.vis"), "fn main():\n    print(1)\n").unwrap();
    let (c, _o, e) = chay(&["watch", "--once", "check", d.to_str().unwrap()]);
    assert_eq!(c, 2, "check + thư mục phải exit 2: {e}");
    assert!(e.contains("cần tệp, không nhận thư mục"), "{e}");
    let (c, _o, e) = chay(&["watch", "--once", "run", d.to_str().unwrap()]);
    assert_eq!(c, 2, "run + thư mục phải exit 2: {e}");
    assert!(e.contains("cần tệp, không nhận thư mục"), "{e}");
    // `test` nhận thư mục: không bị watch chặn (mã thoát do `vis test` quyết định).
    let (_c, _o, e) = chay(&["watch", "--once", "test", d.to_str().unwrap()]);
    assert!(!e.contains("cần tệp, không nhận thư mục"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn watch_once_run_chuyen_tham_so_sau_hai_gach() {
    let d = tam("args");
    let p = d.join("args.vis");
    std::fs::write(&p, "fn main(argv: list[str]):\n    print(argv)\n").unwrap();
    let (c, o, e) = chay(&[
        "watch",
        "--once",
        "run",
        p.to_str().unwrap(),
        "--",
        "--x",
        "2",
    ]);
    assert_eq!(c, 0, "stderr: {e}");
    assert_eq!(o.trim(), "[--x, 2]");
    let _ = std::fs::remove_dir_all(&d);
}

fn doc_den(rx: &mpsc::Receiver<String>, mong: &str, han: Duration) -> bool {
    let deadline = std::time::Instant::now() + han;
    while let Some(con) = deadline.checked_duration_since(std::time::Instant::now()) {
        match rx.recv_timeout(con) {
            Ok(line) if line.trim() == mong => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
    }
    false
}

#[test]
fn watch_phat_hien_thay_doi_va_chay_lai() {
    let d = tam("live");
    let p = d.join("live.vis");
    std::fs::write(&p, "fn main():\n    print(\"A\")\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["watch", "--poll", "80", "run", p.to_str().unwrap()])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn watch");
    let stdout = child.stdout.take().expect("stdout");
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    assert!(
        doc_den(&rx, "A", Duration::from_secs(15)),
        "không thấy lần chạy đầu"
    );
    std::fs::write(&p, "fn main():\n    print(\"B2\")\n").unwrap();
    let thay = doc_den(&rx, "B2", Duration::from_secs(15));
    child.kill().ok();
    child.wait().ok();
    let _ = std::fs::remove_dir_all(&d);
    assert!(thay, "không thấy lần chạy lại sau khi sửa tệp");
}
