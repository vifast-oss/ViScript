// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1434 (0.15-3A/VD-1030)** — graceful drain `http.serve` qua header nội bộ
//! `X-Vis-Shutdown: 1`: bỏ header khỏi đáp, ngừng accept, để request đang xử lý hoàn tất, đóng
//! kết nối keep-alive nhàn rỗi ngay (không chờ idle 20 s), `http.serve` trả `Ok(())`; giá trị
//! khác `"1"` chỉ bị bỏ header và không dừng server; parity interp ≡ VM.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-http-shut-{tag}-{}", std::process::id()));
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
        let cand = (12000 + ((seed.wrapping_add(off * 59) ^ (seed >> 7)) % 16000)) as u16;
        let path = std::env::temp_dir().join(format!("vis-http-shut-{cand}.lock"));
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
    panic!("không cấp được cổng trống cho test graceful shutdown");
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
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache").arg("--no-strict-caps");
    if !vm {
        c.arg("--interp");
    }
    c.arg(p)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c.spawn().expect("spawn vis server")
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

fn gui(dia_chi: &str, req: &[u8]) -> Vec<u8> {
    let han = Instant::now() + Duration::from_secs(15);
    loop {
        match TcpStream::connect(dia_chi) {
            Ok(mut s) => {
                s.set_read_timeout(Some(Duration::from_secs(15)))
                    .expect("timeout");
                s.write_all(req).expect("ghi request");
                let _ = s.shutdown(Shutdown::Write);
                let mut out = Vec::new();
                let _ = s.read_to_end(&mut out);
                return out;
            }
            Err(e) => {
                assert!(
                    Instant::now() < han,
                    "quá 15 s chưa nối được {dia_chi}: {e}"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

fn status(resp: &[u8]) -> u16 {
    String::from_utf8_lossy(resp)
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|x| x.parse().ok())
        .unwrap_or(0)
}

fn tach_header(resp: &[u8]) -> (String, &[u8]) {
    let i = resp
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("phải có header/body");
    (
        String::from_utf8_lossy(&resp[..i]).to_string(),
        &resp[i + 4..],
    )
}

fn header_gia_tri(head: &str, ten: &str) -> Option<String> {
    head.lines().skip(1).find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim()
            .eq_ignore_ascii_case(ten)
            .then(|| v.trim().to_string())
    })
}

fn than(resp: &[u8]) -> String {
    String::from_utf8_lossy(tach_header(resp).1).to_string()
}

fn chuong_trinh(port: u16) -> String {
    r#"use std/http
use std/map
use std/time

fn main():
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "")
        if p == "/stop":
            http.resp(200, {"X-Vis-Shutdown": "1", "X-A": "v"}, "bye")
        else:
            if p == "/nostop":
                http.resp(200, {"X-Vis-Shutdown": "0"}, "van-song")
            else:
                if p == "/slow":
                    match time.sleep_ms(250):
                        Ok(_): http.resp(200, {}, "cham")
                        Err(e): http.resp(500, {}, e.message)
                else:
                    http.resp(200, {}, "ok")
    match http.serve("127.0.0.1:{port}", xu_ly):
        Ok(_): print("ket thuc")
        Err(e): print("loi: " + e.message)
"#
    .replace("{port}", &port.to_string())
}

/// Đọc đúng một đáp HTTP/1.1 keep-alive (header + Content-Length) và trả `(status, headers, body)`.
fn doc_keepalive(s: &mut TcpStream) -> (u16, String, Vec<u8>) {
    let mut raw = Vec::new();
    let mut buf = [0u8; 512];
    let sep = loop {
        if let Some(i) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        let n = s.read(&mut buf).expect("đọc header keepalive");
        assert!(
            n > 0,
            "EOF trước header: {:?}",
            String::from_utf8_lossy(&raw)
        );
        raw.extend_from_slice(&buf[..n]);
    };
    let head = String::from_utf8_lossy(&raw[..sep]).to_string();
    let st = status(head.as_bytes());
    let cl: usize = header_gia_tri(&head, "content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body = raw[sep + 4..].to_vec();
    while body.len() < cl {
        let n = s.read(&mut buf).expect("đọc thân keepalive");
        assert!(n > 0, "EOF trước thân");
        body.extend_from_slice(&buf[..n]);
    }
    body.truncate(cl);
    (st, head, body)
}

/// **ST-1434** — `X-Vis-Shutdown: 1` bị bỏ khỏi đáp, request `/slow` đang xử lý vẫn nhận đủ đáp
/// trước khi server thoát `Ok(())`; `X-Vis-Shutdown: 0` không dừng server.
#[test]
fn st1434_graceful_drain_giu_request_dang_xu_ly() {
    for vm in [false, true] {
        let d = tam(if vm { "vm" } else { "interp" });
        let (_giu, port) = cong_tu_do();
        let p = ghi(&d, "srv", &chuong_trinh(port));
        let mut c = spawn(&p, vm);
        let addr = format!("127.0.0.1:{port}");

        // `X-Vis-Shutdown: 0` không dừng server và vẫn bị strip.
        let ns = gui(
            &addr,
            b"GET /nostop HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(
            status(&ns),
            200,
            "vm={vm}: {}",
            String::from_utf8_lossy(&ns)
        );
        assert_eq!(than(&ns), "van-song");
        let (hns, _) = tach_header(&ns);
        assert!(
            header_gia_tri(&hns, "x-vis-shutdown").is_none(),
            "vm={vm}: {hns}"
        );
        let ok = gui(
            &addr,
            b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(
            status(&ok),
            200,
            "vm={vm}: server không được dừng với giá trị 0"
        );

        // Bắt đầu request chậm (handler ngủ 250 ms) rồi gửi lệnh dừng từ kết nối khác.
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
        std::thread::sleep(Duration::from_millis(50));
        let stop = gui(
            &addr,
            b"GET /stop HTTP/1.1\r\nHost: x\r\nConnection: keep-alive\r\n\r\n",
        );
        assert_eq!(
            status(&stop),
            200,
            "vm={vm}: {}",
            String::from_utf8_lossy(&stop)
        );
        assert_eq!(than(&stop), "bye");
        let (hs, _) = tach_header(&stop);
        assert!(
            header_gia_tri(&hs, "x-vis-shutdown").is_none(),
            "vm={vm}: header nội bộ rò: {hs}"
        );
        assert_eq!(header_gia_tri(&hs, "x-a").as_deref(), Some("v"), "vm={vm}");
        assert_eq!(
            header_gia_tri(&hs, "connection").as_deref(),
            Some("close"),
            "vm={vm}: {hs}"
        );

        // Request chậm đang xử lý vẫn nhận đủ đáp và được đóng sạch.
        let mut slow_out = Vec::new();
        slow.read_to_end(&mut slow_out).expect("đọc đáp slow");
        assert_eq!(
            status(&slow_out),
            200,
            "vm={vm}: {}",
            String::from_utf8_lossy(&slow_out)
        );
        assert_eq!(than(&slow_out), "cham", "vm={vm}");

        let st = ket_thuc(&mut c, Duration::from_secs(3))
            .unwrap_or_else(|| panic!("vm={vm}: server không thoát sau drain"));
        assert!(st.success(), "vm={vm}: exit={st:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// **ST-1434** — kết nối keep-alive nhàn rỗi bị đóng ngay khi drain (không chờ idle 20 s),
/// server thoát trong < 2 s.
#[test]
fn st1434_graceful_dong_keepalive_nhan_roi_nhanh() {
    let d = tam("idle");
    let (_giu, port) = cong_tu_do();
    let p = ghi(&d, "srv", &chuong_trinh(port));
    let mut c = spawn(&p, false);
    let addr = format!("127.0.0.1:{port}");

    let mut idle = loop {
        match TcpStream::connect(&addr) {
            Ok(s) => break s,
            Err(_) => std::thread::sleep(Duration::from_millis(10)),
        }
    };
    idle.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    idle.write_all(b"GET /ok HTTP/1.1\r\nHost: x\r\n\r\n")
        .unwrap();
    let (st, head, body) = doc_keepalive(&mut idle);
    assert_eq!((st, body.as_slice()), (200, b"ok".as_slice()), "{head}");

    let t0 = Instant::now();
    let stop = gui(
        &addr,
        b"GET /stop HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(status(&stop), 200);
    // Kết nối idle phải EOF ngay, không có dữ liệu thừa.
    let mut buf = [0u8; 16];
    let n = idle.read(&mut buf).expect("đọc EOF kết nối idle");
    assert_eq!(n, 0, "kết nối keepalive nhàn rỗi phải EOF sau drain");
    let st = ket_thuc(&mut c, Duration::from_secs(2))
        .expect("server phải thoát nhanh sau khi đóng kết nối idle");
    assert!(st.success(), "exit={st:?}");
    assert!(
        t0.elapsed() < Duration::from_secs(2),
        "drain kéo dài {:?} (không được chờ idle 20 s)",
        t0.elapsed()
    );
    let _ = std::fs::remove_dir_all(&d);
}
