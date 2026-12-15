// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-732b (ADR-018/VD-766)** — E2E `http.serve`/`serve_once`/`resp` qua loopback thật.
//!
//! Phủ: (1) `serve_once` parity interp ≡ VM, path percent-decode + header do handler đặt;
//! (2) `serve` sống tiếp sau handler trap (500 rồi 200); (3) trần giao thức 431/413/501/400 và
//! server vẫn phục vụ tiếp; (4) thiếu `cap[Net]` ⇒ `VS0604` cả hai engine.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-http-srv-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

/// **ST-1033** — giữ khoá file theo cổng tới hết phạm vi test để nhiều tiến trình
/// nextest không nhận trùng một cổng trước khi child kịp bind.
struct GiuCong {
    path: PathBuf,
}

impl Drop for GiuCong {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Cổng trống kèm khoá liên tiến trình (bind `:0` rồi thử file `create_new` cho cổng đó).
fn cong_tu_do() -> (GiuCong, u16) {
    let base = {
        let l = TcpListener::bind("127.0.0.1:0").expect("bind :0");
        l.local_addr().expect("local_addr").port()
    };
    for off in 0..128usize {
        let cand = if off == 0 {
            base
        } else {
            (20000 + ((base as usize + off * 37) % 40000)) as u16
        };
        let path = std::env::temp_dir().join(format!("vis-http-srv-{cand}.lock"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut f) => {
                use std::io::Write;
                let _ = writeln!(f, "{}", std::process::id());
                // Với cổng suy ra ngoài base, xác nhận còn trống trước khi trả.
                if off != 0 {
                    if TcpListener::bind(("127.0.0.1", cand)).is_err() {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                }
                return (GiuCong { path }, cand);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("tạo khoá cổng: {e}"),
        }
    }
    panic!("không cấp được cổng trống cho test http_server");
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

/// Chạy server nền; stdout/stderr nuốt để không chặn pipe.
fn spawn(p: &Path, vm: bool) -> Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache").arg("--no-strict-caps");
    if !vm {
        c.arg("--interp");
    }
    c.arg(p)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c.spawn().expect("spawn vis server")
}

/// Dừng child (kill nếu chưa thoát) và trả mã thoát.
fn dung(mut c: Child) -> i32 {
    for _ in 0..500 {
        if let Ok(Some(st)) = c.try_wait() {
            return st.code().unwrap_or(-1);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = c.kill();
    let _ = c.wait();
    -1
}

/// Gửi đúng `req`, nửa-đóng ghi, đọc tới EOF; tự chờ server listen (5 s).
fn gui(dia_chi: &str, req: &[u8]) -> Vec<u8> {
    let han = Instant::now() + Duration::from_secs(5);
    loop {
        match TcpStream::connect(dia_chi) {
            Ok(mut s) => {
                s.set_read_timeout(Some(Duration::from_secs(5)))
                    .expect("timeout");
                s.write_all(req).expect("ghi request");
                let _ = s.shutdown(Shutdown::Write);
                let mut out = Vec::new();
                let _ = s.read_to_end(&mut out);
                return out;
            }
            Err(e) => {
                assert!(Instant::now() < han, "quá 5 s chưa nối được {dia_chi}: {e}");
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

fn status(resp: &[u8]) -> u16 {
    let s = String::from_utf8_lossy(resp);
    s.lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|x| x.parse().ok())
        .unwrap_or(0)
}

fn than(resp: &[u8]) -> String {
    let s = String::from_utf8_lossy(resp);
    match s.split_once("\r\n\r\n") {
        Some((_, b)) => b.to_string(),
        None => String::new(),
    }
}

fn co_header(resp: &[u8], ten: &str, gia_tri: &str) -> bool {
    let s = String::from_utf8_lossy(resp);
    s.lines().any(|l| {
        l.split_once(':')
            .map(|(k, v)| k.eq_ignore_ascii_case(ten) && v.trim() == gia_tri)
            .unwrap_or(false)
    })
}

fn chuong_trinh_once(port: u16) -> String {
    r#"use std/http
use std/map

fn main():
    match http.serve_once("127.0.0.1:{port}", req =>
        http.resp(200, {"X-A": "1"}, map.get_or(req, "method", "?") + " " + map.get_or(req, "path", "?"))):
        Ok(_): print("xong")
        Err(e): print("loi: " + e.message)
"#
    .replace("{port}", &port.to_string())
}

fn chuong_trinh_loop(port: u16) -> String {
    r#"use std/http
use std/map

fn main():
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "")
        if p == "/boom":
            panic("bùm")
        http.resp(200, {}, "ok")
    match http.serve("127.0.0.1:{port}", xu_ly):
        Ok(_): print("ket thuc")
        Err(e): print("loi: " + e.message)
"#
    .replace("{port}", &port.to_string())
}

#[test]
fn serve_once_parity_hai_engine() {
    for vm in [false, true] {
        let d = tam(if vm { "once-vm" } else { "once-i" });
        let (_giu, port) = cong_tu_do();
        let p = ghi(&d, "srv", &chuong_trinh_once(port));
        let c = spawn(&p, vm);
        let resp = gui(
            &format!("127.0.0.1:{port}"),
            b"GET /a%20b?x=1 HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        );
        let ma = dung(c);
        assert_eq!(ma, 0, "vm={vm}: server phải thoát 0");
        assert_eq!(
            status(&resp),
            200,
            "vm={vm}: {}",
            String::from_utf8_lossy(&resp)
        );
        assert!(co_header(&resp, "x-a", "1"), "vm={vm}: thiếu X-A");
        assert_eq!(than(&resp), "GET /a b", "vm={vm}: path percent-decode");
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn serve_song_tiep_sau_handler_trap() {
    for vm in [false, true] {
        let d = tam(if vm { "loop-vm" } else { "loop-i" });
        let (_giu, port) = cong_tu_do();
        let p = ghi(&d, "srv", &chuong_trinh_loop(port));
        let c = spawn(&p, vm);
        let addr = format!("127.0.0.1:{port}");
        let boom = gui(
            &addr,
            b"GET /boom HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(status(&boom), 500, "vm={vm}: trap phải 500");
        assert_eq!(than(&boom), "internal server error");
        let ok = gui(
            &addr,
            b"GET /ok HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(status(&ok), 200, "vm={vm}: server phải sống tiếp sau trap");
        assert_eq!(than(&ok), "ok");
        let _ = dung(c);
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn tran_giao_thuc_va_server_van_song() {
    let d = tam("limits");
    let (_giu, port) = cong_tu_do();
    let p = ghi(&d, "srv", &chuong_trinh_loop(port));
    let c = spawn(&p, false);
    let addr = format!("127.0.0.1:{port}");

    let chunked = gui(
        &addr,
        b"POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n\r\n",
    );
    assert_eq!(
        status(&chunked),
        501,
        "{}",
        String::from_utf8_lossy(&chunked)
    );

    let lon = gui(
        &addr,
        b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 8388609\r\n\r\n",
    );
    assert_eq!(status(&lon), 413, "{}", String::from_utf8_lossy(&lon));

    let mut nhieu = String::from("GET / HTTP/1.1\r\nHost: x\r\n");
    for i in 0..101 {
        nhieu.push_str(&format!("X-{i}: v\r\n"));
    }
    nhieu.push_str("\r\n");
    let qua = gui(&addr, nhieu.as_bytes());
    assert_eq!(status(&qua), 431, "{}", String::from_utf8_lossy(&qua));

    let hong = gui(&addr, b"GET / HTTP/1.1\r\nHost: x\r\nKhongColon\r\n\r\n");
    assert_eq!(status(&hong), 400, "{}", String::from_utf8_lossy(&hong));

    // **ST-996**: BWS trước `:` và obs-fold đều 400 (chống request smuggling sau proxy).
    let bws = gui(
        &addr,
        b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length : 5\r\n\r\nhello",
    );
    assert_eq!(status(&bws), 400, "{}", String::from_utf8_lossy(&bws));
    let fold = gui(
        &addr,
        b"GET / HTTP/1.1\r\nHost: x\r\nX-A: 1\r\n Y: 2\r\n\r\n",
    );
    assert_eq!(status(&fold), 400, "{}", String::from_utf8_lossy(&fold));
    let fold_tab = gui(
        &addr,
        b"GET / HTTP/1.1\r\nHost: x\r\nX-A: 1\r\n\tY: 2\r\n\r\n",
    );
    assert_eq!(
        status(&fold_tab),
        400,
        "{}",
        String::from_utf8_lossy(&fold_tab)
    );

    let ok = gui(
        &addr,
        b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(status(&ok), 200, "server phải sống sau các lỗi giao thức");
    let _ = dung(c);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn thieu_cap_net_la_vs0604_hai_engine() {
    let d = tam("caps");
    for vm in [false, true] {
        let (_giu, port) = cong_tu_do();
        let p = ghi(
            &d,
            if vm { "caps-vm" } else { "caps-i" },
            &chuong_trinh_once(port),
        );
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.arg("run").arg("--no-cache").arg("--strict-caps");
        if !vm {
            c.arg("--interp");
        }
        let o = c.arg(&p).output().expect("chạy vis");
        assert_eq!(o.status.code(), Some(2), "vm={vm}: thiếu cap phải exit 2");
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(err.contains("VS0604"), "vm={vm}: stderr={err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

fn chuong_trinh_resp_bytes(port: u16) -> String {
    r#"use std/bytes
use std/http

fn main():
    match http.serve_once("127.0.0.1:{port}", req =>
        match bytes.from_list([137, 80, 78, 71, 0, 255]):
            Ok(b): http.resp_bytes(200, {"Content-Type": "image/png"}, b)
            Err(e): http.resp(500, {}, e.message)):
        Ok(_): print("xong")
        Err(e): print("loi: " + e.message)
"#
    .replace("{port}", &port.to_string())
}

/// **ST-842 (ADR-020/VD-875)** — `http.resp_bytes` gửi byte nhị phân trực tiếp, interp ≡ VM.
#[test]
fn resp_bytes_nhi_phan_parity_hai_engine() {
    const THAN: [u8; 6] = [137, 80, 78, 71, 0, 255];
    for vm in [false, true] {
        let d = tam(if vm { "bytes-vm" } else { "bytes-i" });
        let (_giu, port) = cong_tu_do();
        let p = ghi(&d, "srv", &chuong_trinh_resp_bytes(port));
        let c = spawn(&p, vm);
        let resp = gui(
            &format!("127.0.0.1:{port}"),
            b"GET /img HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        );
        let ma = dung(c);
        assert_eq!(ma, 0, "vm={vm}: server phải thoát 0");
        assert_eq!(
            status(&resp),
            200,
            "vm={vm}: {}",
            String::from_utf8_lossy(&resp)
        );
        assert!(
            co_header(&resp, "content-type", "image/png"),
            "vm={vm}: thiếu Content-Type"
        );
        assert!(
            co_header(&resp, "content-length", "6"),
            "vm={vm}: Content-Length phải 6"
        );
        let sep = resp
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("phải có header/body")
            + 4;
        assert_eq!(&resp[sep..], &THAN, "vm={vm}: thân byte phải nguyên vẹn");
        let _ = std::fs::remove_dir_all(&d);
    }
}

fn chuong_trinh_loop_don_gian(port: u16) -> String {
    r#"use std/http

fn main():
    match http.serve("127.0.0.1:{port}", req => http.resp(200, {}, "ok")):
        Ok(_): print("ket thuc")
        Err(e): print("loi: " + e.message)
"#
    .replace("{port}", &port.to_string())
}

/// **ST-842 (ADR-020 §3.3)** — client A gửi nửa header rồi ngủ; client B phải được phục vụ
/// trước khi A hoàn tất. Test này **đỏ** trên vòng lặp tuần tự cũ.
#[test]
fn client_cham_khong_chan_client_nhanh() {
    let d = tam("concurrent");
    let (_giu, port) = cong_tu_do();
    let p = ghi(&d, "srv", &chuong_trinh_loop_don_gian(port));
    let c = spawn(&p, false);
    let addr = format!("127.0.0.1:{port}");

    // Chờ server listen.
    let han = Instant::now() + Duration::from_secs(5);
    let mut a = loop {
        match TcpStream::connect(&addr) {
            Ok(s) => break s,
            Err(_) => {
                assert!(Instant::now() < han, "server chưa listen");
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    };
    a.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    // Nửa header: cố ý chưa có `\r\n\r\n`.
    a.write_all(b"GET /a HTTP/1.1\r\nHost: 127.0.0.1\r\n")
        .unwrap();
    std::thread::sleep(Duration::from_millis(300));

    // B phải xong trong < 300 ms dù A còn treo.
    let t0 = Instant::now();
    let b = gui(
        &addr,
        b"GET /b HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    );
    let mat = t0.elapsed();
    assert_eq!(
        status(&b),
        200,
        "B phải 200: {}",
        String::from_utf8_lossy(&b)
    );
    assert_eq!(than(&b), "ok");
    assert!(mat < Duration::from_millis(300), "B bị chặn {mat:?}");
    let _ = a.write_all(b"Connection: close\r\n\r\n");
    let mut ra = Vec::new();
    let _ = a.read_to_end(&mut ra);
    assert_eq!(status(&ra), 200, "A phải 200 sau khi gửi nốt");
    // `http.serve` chạy vô hạn: dừng ngay sau khi kiểm xong, không giữ cổng 5 s.
    let mut c = c;
    let _ = c.kill();
    let _ = c.wait();
    let _ = std::fs::remove_dir_all(&d);
}
