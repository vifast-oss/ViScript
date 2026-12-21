// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1436 (0.15-2C/VD-1032)** — hook tín hiệu OS (`SIGINT`/`SIGTERM`) trên Unix:
//! - `http.serve` đang chạy: tín hiệu đầu ⇒ drain sạch (request `/slow` đang xử lý vẫn nhận đủ
//!   đáp, server thoát `0`), tín hiệu lần hai ⇒ thoát ngay mã tín hiệu;
//! - không có HTTP server: thoát theo mã shell (`130`/`143`) như bình thường.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-http-sig-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

struct GiuCong {
    path: PathBuf,
}

impl Drop for GiuCong {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn cong_tu_do() -> (GiuCong, u16) {
    let seed = (std::process::id() as usize).wrapping_add(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as usize)
            .unwrap_or(0),
    );
    for off in 0..128usize {
        let cand = (12000 + ((seed.wrapping_add(off * 61) ^ (seed >> 7)) % 16000)) as u16;
        let path = std::env::temp_dir().join(format!("vis-http-srv-{cand}.lock"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut f) => {
                let _ = writeln!(f, "{}", std::process::id());
                if TcpListener::bind(("127.0.0.1", cand)).is_err() {
                    let _ = std::fs::remove_file(&path);
                    continue;
                }
                return (GiuCong { path }, cand);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("tạo khoá cổng: {e}"),
        }
    }
    panic!("không cấp được cổng trống cho test tín hiệu");
}

fn ghi(d: &Path, ten: &str, src: &str) -> PathBuf {
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi chương trình");
    p
}

fn spawn(p: &Path, vm: bool) -> Child {
    spawn_them(p, vm, &[])
}

fn spawn_them(p: &Path, vm: bool, extra: &[&str]) -> Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache").arg("--no-strict-caps");
    if !vm {
        c.arg("--interp");
    }
    c.args(extra)
        .arg(p)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c.spawn().expect("spawn vis")
}

fn gui_tin_hieu(pid: u32, tin: &str) {
    let st = Command::new("kill")
        .args(["-s", tin, &pid.to_string()])
        .status()
        .expect("chạy kill");
    assert!(st.success(), "kill -s {tin} {pid} thất bại");
}

fn ket_thuc(c: &mut Child, han: Duration) -> Option<std::process::ExitStatus> {
    let t0 = Instant::now();
    while t0.elapsed() < han {
        if let Ok(Some(st)) = c.try_wait() {
            return Some(st);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = c.kill();
    let _ = c.wait();
    None
}

fn status(resp: &[u8]) -> u16 {
    String::from_utf8_lossy(resp)
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|x| x.parse().ok())
        .unwrap_or(0)
}

fn than(resp: &[u8]) -> String {
    match resp.windows(4).position(|w| w == b"\r\n\r\n") {
        Some(i) => String::from_utf8_lossy(&resp[i + 4..]).to_string(),
        None => String::new(),
    }
}

fn chuong_trinh_srv(port: u16, ngu_ms: u64) -> String {
    r#"use std/http
use std/io
use std/map
use std/time

fn main():
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "")
        if p == "/slow":
            let _ = io.eprintln("SLOW")
            match time.sleep_ms({ngu}):
                Ok(_): http.resp(200, {}, "cham")
                Err(e): http.resp(500, {}, e.message)
        else:
            if p == "/spin":
                let _ = io.eprintln("SPIN")
                var x = 0
                while x >= 0:
                    x = x + 1
                http.resp(200, {}, "thoat")
            else:
                http.resp(200, {}, "ok")
    match http.serve("127.0.0.1:{port}", xu_ly):
        Ok(_): print("ket thuc")
        Err(e): print("loi: " + e.message)
"#
    .replace("{port}", &port.to_string())
    .replace("{ngu}", &ngu_ms.to_string())
}

/// **ST-1436** — `SIGINT`/`SIGTERM` khi `http.serve` đang chạy: request `/slow` đang xử lý vẫn
/// nhận đủ đáp 200, server drain rồi thoát mã `0` (không bị kill thô), parity interp ≡ VM.
#[test]
fn st1436_sigint_sigterm_drain_http_serve() {
    for (vm, tin) in [
        (false, "INT"),
        (true, "TERM"),
        (true, "INT"),
        (false, "TERM"),
    ] {
        let d = tam(&format!(
            "{}-{}",
            if vm { "vm" } else { "interp" },
            tin.to_ascii_lowercase()
        ));
        let (_giu, port) = cong_tu_do();
        let p = ghi(&d, "srv", &chuong_trinh_srv(port, 250));
        let mut c = spawn(&p, vm);
        let addr = format!("127.0.0.1:{port}");
        let mut slow = loop {
            match TcpStream::connect(&addr) {
                Ok(s) => break s,
                Err(_) => std::thread::sleep(Duration::from_millis(10)),
            }
        };
        slow.set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        slow.write_all(b"GET /slow HTTP/1.1\r\nHost: x\r\n\r\n")
            .unwrap();
        // **ST-1462**: đồng bộ bằng dòng `SLOW` handler in ngay đầu `/slow` thay ngủ 50 ms —
        // dưới tải, tín hiệu tới trước khi handler chạy làm server drain đóng kết nối (flaky).
        let stderr = c.stderr.take().expect("stderr pipe");
        let mut reader = BufReader::new(stderr);
        let mut dong = String::new();
        loop {
            dong.clear();
            let n = reader.read_line(&mut dong).expect("đọc dòng SLOW");
            assert!(
                n > 0,
                "vm={vm} tin={tin}: EOF trước khi handler /slow bắt đầu"
            );
            if dong.contains("SLOW") {
                break;
            }
        }
        let _giu_doc = reader;
        gui_tin_hieu(c.id(), tin);
        let mut out = Vec::new();
        slow.read_to_end(&mut out).expect("đọc đáp slow");
        assert_eq!(
            status(&out),
            200,
            "vm={vm} tin={tin}: {}",
            String::from_utf8_lossy(&out)
        );
        assert_eq!(than(&out), "cham", "vm={vm} tin={tin}");
        let st = ket_thuc(&mut c, Duration::from_secs(3))
            .unwrap_or_else(|| panic!("vm={vm} tin={tin}: server không drain/thoát"));
        assert!(st.success(), "vm={vm} tin={tin}: exit={st:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// **ST-1436** — tín hiệu lần hai khi drain đang bị request dài giữ ⇒ thoát ngay mã 143.
#[test]
fn st1436_tin_hieu_lan_hai_thoat_ngay() {
    let d = tam("twice");
    let (_giu, port) = cong_tu_do();
    let p = ghi(&d, "srv", &chuong_trinh_srv(port, 4000));
    let mut c = spawn(&p, false);
    let addr = format!("127.0.0.1:{port}");
    let mut slow = loop {
        match TcpStream::connect(&addr) {
            Ok(s) => break s,
            Err(_) => std::thread::sleep(Duration::from_millis(10)),
        }
    };
    slow.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    slow.write_all(b"GET /slow HTTP/1.1\r\nHost: x\r\n\r\n")
        .unwrap();
    // **ST-1462**: chờ handler `/slow` thực sự bắt đầu trước khi gửi tín hiệu (thay ngủ 80 ms).
    let stderr = c.stderr.take().expect("stderr pipe");
    let mut reader = BufReader::new(stderr);
    let mut dong = String::new();
    loop {
        dong.clear();
        let n = reader.read_line(&mut dong).expect("đọc dòng SLOW");
        assert!(n > 0, "EOF trước khi handler /slow bắt đầu");
        if dong.contains("SLOW") {
            break;
        }
    }
    let _giu_doc = reader;
    let t0 = Instant::now();
    gui_tin_hieu(c.id(), "TERM");
    std::thread::sleep(Duration::from_millis(60));
    gui_tin_hieu(c.id(), "TERM");
    // Request `/slow` đang ngủ 4 s trong handler: tín hiệu lần 2 phải thoát ngay, không chờ drain.
    let mut buf = [0u8; 32];
    let _ = slow.read(&mut buf);
    let st = ket_thuc(&mut c, Duration::from_secs(2));
    // `try_wait` có thể đã thấy thoát; `ket_thuc` trả `Some` nếu chưa bị kill.
    let st = st.unwrap_or_else(|| {
        panic!(
            "tín hiệu lần hai phải thoát sớm (đã chờ {:?})",
            t0.elapsed()
        )
    });
    assert_eq!(st.code(), Some(143));
    assert!(
        t0.elapsed() < Duration::from_secs(2),
        "thoát quá chậm: {:?}",
        t0.elapsed()
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1436** — không có HTTP server: `SIGINT`/`SIGTERM` thoát ngay theo mã shell 130/143,
/// không bị hook giữ lại chờ drain.
#[test]
fn st1436_khong_http_thoat_ma_tin_hieu() {
    for (tin, mong) in [("INT", 130), ("TERM", 143)] {
        let d = tam(&format!("plain-{}", tin.to_ascii_lowercase()));
        let p = ghi(
            &d,
            "ngu",
            "use std/time\nuse std/io\nfn main():\n    let _ = io.eprintln(\"READY\")\n    let _ = time.sleep_ms(5000)\n",
        );
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"))
            .args(["run", "--no-cache", "--no-strict-caps"])
            .arg(&p)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn vis");
        let stderr = c.stderr.take().expect("stderr pipe");
        let mut reader = BufReader::new(stderr);
        let mut dong = String::new();
        loop {
            dong.clear();
            let n = reader.read_line(&mut dong).expect("đọc READY");
            assert!(n > 0, "EOF trước READY");
            if dong.contains("READY") {
                break;
            }
        }
        let t0 = Instant::now();
        gui_tin_hieu(c.id(), tin);
        let st = ket_thuc(&mut c, Duration::from_secs(2))
            .unwrap_or_else(|| panic!("tin={tin}: không thoát"));
        assert_eq!(st.code(), Some(mong), "tin={tin}");
        assert!(t0.elapsed() < Duration::from_secs(2), "tin={tin}: quá chậm");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// **ST-1438 (0.15-2C/VD-1034)** — handler dài (vòng lặp không thoát) bị trap huỷ tại safe point
/// khi tín hiệu dừng đến: server trả 500 cho request đang chạy rồi drain thoát `0` < 2 s, cả
/// interp lẫn VM (không chờ hết drain 5 s hay VM safety fuel).
#[test]
fn st1438_tin_hieu_huy_handler_vong_lap_dai() {
    for vm in [false, true] {
        let d = tam(&format!("spin-{}", if vm { "vm" } else { "interp" }));
        let (_giu, port) = cong_tu_do();
        let p = ghi(&d, "srv", &chuong_trinh_srv(port, 250));
        // **ST-1446**: `--unlimited-budget` tránh handler `/spin` đốt hết ngân sách 40M trên
        // máy nhanh (macOS debug=0) trước khi tín hiệu tới; đồng bộ bằng dòng `SPIN` trên stderr
        // thay vì ngủ 100 ms để tín hiệu gửi ngay khi handler thực sự bắt đầu.
        let mut c = spawn_them(&p, vm, &["--unlimited-budget"]);
        let addr = format!("127.0.0.1:{port}");
        let mut s = loop {
            match TcpStream::connect(&addr) {
                Ok(s) => break s,
                Err(_) => std::thread::sleep(Duration::from_millis(10)),
            }
        };
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        s.write_all(b"GET /spin HTTP/1.1\r\nHost: x\r\n\r\n")
            .unwrap();
        let stderr = c.stderr.take().expect("stderr pipe");
        let mut reader = BufReader::new(stderr);
        let mut dong = String::new();
        loop {
            dong.clear();
            let n = reader.read_line(&mut dong).expect("đọc dòng SPIN");
            assert!(n > 0, "vm={vm}: EOF trước khi handler /spin bắt đầu");
            if dong.contains("SPIN") {
                break;
            }
        }
        let _giu_doc = reader;
        let t0 = Instant::now();
        gui_tin_hieu(c.id(), "TERM");
        let mut out = Vec::new();
        s.read_to_end(&mut out).expect("đọc đáp handler bị huỷ");
        assert_eq!(
            status(&out),
            500,
            "vm={vm}: handler bị huỷ phải trả 500: {}",
            String::from_utf8_lossy(&out)
        );
        let st = ket_thuc(&mut c, Duration::from_secs(2))
            .unwrap_or_else(|| panic!("vm={vm}: handler dài không bị huỷ để drain"));
        if !st.success() {
            panic!("vm={vm}: exit={st:?}");
        }
        assert!(
            t0.elapsed() < Duration::from_secs(2),
            "vm={vm}: huỷ quá chậm {:?}",
            t0.elapsed()
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
