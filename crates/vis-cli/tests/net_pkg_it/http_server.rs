// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-732b (ADR-018/VD-766)** — E2E `http.serve`/`serve_once`/`resp` qua loopback thật.
//!
//! Phủ: (1) `serve_once` parity interp ≡ VM, path percent-decode + header do handler đặt;
//! (2) `serve` sống tiếp sau handler trap (500 rồi 200); (3) trần giao thức 431/413/501/400 và
//! server vẫn phục vụ tiếp; (4) thiếu `cap[Net]` ⇒ `VS0604` cả hai engine; (5) **ST-972**
//! keep-alive nhiều yêu cầu, chunked hợp lệ/không hợp lệ, pipelining, HEAD/204/304 và
//! `serve_once` ép đóng.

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
    // **ST-1303**: tránh dải ephemeral (`bind :0` của các test khác có thể nhận cùng cổng
    // ngay sau khi listener tạm nhả) — chọn số hiệu trong 12000..27999, khoá file + kiểm bind
    // lại cho **mọi** ứng viên (kể cả ứng viên đầu). Seed theo pid+thời gian để nhiều tiến
    // trình test không giẫm cùng dải khởi đầu.
    let seed = (std::process::id() as usize).wrapping_add(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as usize)
            .unwrap_or(0),
    );
    for off in 0..128usize {
        let cand = (12000 + ((seed.wrapping_add(off * 37) ^ (seed >> 7)) % 16000)) as u16;
        let path = std::env::temp_dir().join(format!("vis-http-srv-{cand}.lock"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut f) => {
                use std::io::Write;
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
    spawn_them(p, vm, &[])
}

fn spawn_them(p: &Path, vm: bool, extra: &[&str]) -> Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache").arg("--no-strict-caps");
    if !vm {
        c.arg("--interp");
    }
    c.args(extra);
    c.arg(p)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c.spawn().expect("spawn vis server")
}

/// Dừng child (kill nếu chưa thoát) và trả mã thoát.
fn dung(mut c: Child) -> i32 {
    // **ST-1469**: 20 s thay 5 s — dưới tải nặng (fuzz/gate song song) child debug có thể cần
    // hơn 5 s để drain/exit, tránh kill oan làm đỏ `serve_once_parity_hai_engine`.
    for _ in 0..2000 {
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

/// Đọc tuần tự nhiều đáp trên một socket keep-alive (giữ byte dư cho đáp kế tiếp).
struct BoDoc {
    s: TcpStream,
    buf: Vec<u8>,
}

impl BoDoc {
    fn moi(s: TcpStream) -> Self {
        s.set_read_timeout(Some(Duration::from_secs(15))).unwrap();
        Self { s, buf: Vec::new() }
    }

    fn doc_mot(&mut self, la_head: bool) -> (u16, Vec<(String, String)>, Vec<u8>) {
        let sep = loop {
            if let Some(i) = self.buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break i;
            }
            let mut tmp = [0u8; 1024];
            let n = self.s.read(&mut tmp).expect("đọc header");
            assert!(
                n > 0,
                "EOF trước header: {:?}",
                String::from_utf8_lossy(&self.buf)
            );
            self.buf.extend_from_slice(&tmp[..n]);
        };
        let head = String::from_utf8_lossy(&self.buf[..sep]).to_string();
        let mut lines = head.split("\r\n");
        let status: u16 = lines
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|x| x.parse().ok())
            .unwrap_or(0);
        let mut headers = Vec::new();
        let mut cl = 0usize;
        for l in lines {
            if let Some((k, v)) = l.split_once(':') {
                let (k, v) = (k.trim().to_string(), v.trim().to_string());
                if k.eq_ignore_ascii_case("content-length") {
                    cl = v.parse().unwrap_or(0);
                }
                headers.push((k, v));
            }
        }
        self.buf.drain(..sep + 4);
        let khong_than = la_head || (100..=199).contains(&status) || status == 204 || status == 304;
        let can = if khong_than { 0 } else { cl };
        while self.buf.len() < can {
            let mut tmp = [0u8; 1024];
            let n = self.s.read(&mut tmp).expect("đọc thân");
            assert!(
                n > 0,
                "EOF trước thân: {:?}",
                String::from_utf8_lossy(&self.buf)
            );
            self.buf.extend_from_slice(&tmp[..n]);
        }
        let body = self.buf.drain(..can).collect();
        (status, headers, body)
    }

    fn ket_thuc(&mut self) {
        let mut tmp = [0u8; 64];
        let n = self
            .s
            .read(&mut tmp)
            .expect("đọc EOF sau Connection: close");
        assert_eq!(n, 0, "phải EOF sau Connection: close");
    }
}

fn gap_bo_doc(dia_chi: &str) -> BoDoc {
    let han = Instant::now() + Duration::from_secs(15);
    loop {
        match TcpStream::connect(dia_chi) {
            Ok(s) => return BoDoc::moi(s),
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

fn header_gia_tri<'a>(headers: &'a [(String, String)], ten: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(ten))
        .map(|(_, v)| v.as_str())
}

fn chuong_trinh_echo(port: u16) -> String {
    r#"use std/http
use std/map

fn main():
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "")
        match p:
            "/echo": http.resp(200, {}, map.get_or(req, "body", ""))
            "/204": http.resp(204, {}, "than-phai-bo")
            "/304": http.resp(304, {}, "than-phai-bo")
            "/101": http.resp(101, {}, "")
            "/103": http.resp(103, {}, "")
            _: http.resp(200, {}, "ok")
    match http.serve("127.0.0.1:{port}", xu_ly):
        Ok(_): print("ket thuc")
        Err(e): print("loi: " + e.message)
"#
    .replace("{port}", &port.to_string())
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
        b"POST / HTTP/1.1\r\nHost: x\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n",
    );
    assert_eq!(
        status(&chunked),
        200,
        "{}",
        String::from_utf8_lossy(&chunked)
    );
    let te_gop = gui(
        &addr,
        b"POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: gzip, chunked\r\n\r\n",
    );
    assert_eq!(status(&te_gop), 501, "{}", String::from_utf8_lossy(&te_gop));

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

    // **ST-1473**: thử lại tối đa 3 lượt nếu A bị hạn header 5 s phía server cắt do luồng
    // test bị treo/giãn lịch dưới tải nặng giữa B và lúc gửi nốt A (status 0/408); lỗi khi
    // chưa sát hạn vẫn panic. Mỗi lượt dùng kết nối A mới trên cùng server.
    for lan in 1..=3u8 {
        let t_a = Instant::now();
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
        // **ST-1227**: 30s (trước 5s) — gate chạy tải cao từng làm socket này hết hạn đọc
        // (`read_to_end` rỗng ⇒ status 0) dù server không có read-timeout riêng.
        a.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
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
        // 5s thay 300ms: ý đồ là "B xong khi A chưa gửi nốt" (server tuần tự sẽ treo vô hạn),
        // không phải mốc hiệu năng — tránh flaky khi máy tải cao.
        assert!(mat < Duration::from_secs(5), "B bị chặn {mat:?}");
        let _ = a.write_all(b"Connection: close\r\n\r\n");
        let mut ra = Vec::new();
        let _ = a.read_to_end(&mut ra);
        if status(&ra) == 200 {
            break;
        }
        let da = t_a.elapsed();
        if da + Duration::from_millis(100) >= Duration::from_secs(5) && lan < 3 {
            continue;
        }
        panic!(
            "A phải 200 sau khi gửi nốt (lượt {lan}, da={:.3}s): status={} body={:?}",
            da.as_secs_f64(),
            status(&ra),
            String::from_utf8_lossy(&ra)
        );
    }
    // `http.serve` chạy vô hạn: dừng ngay sau khi kiểm xong, không giữ cổng 5 s.
    let mut c = c;
    let _ = c.kill();
    let _ = c.wait();
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-972** — keep-alive nhiều request, chunked, pipelining, HEAD/204/304, serve_once ép đóng.
#[test]
fn st972_keep_alive_chunked_pipelining_hai_engine() {
    for vm in [false, true] {
        let d = tam(if vm { "ka-vm" } else { "ka-i" });
        let (_giu, port) = cong_tu_do();
        let p = ghi(&d, "srv", &chuong_trinh_echo(port));
        let mut c = spawn(&p, vm);
        let addr = format!("127.0.0.1:{port}");

        // E1: 3 GET cùng socket; hai đáp đầu keep-alive, đáp cuối close rồi EOF.
        let mut bo = gap_bo_doc(&addr);
        for i in 0..2 {
            bo.s.write_all(b"GET /ok HTTP/1.1\r\nHost: x\r\n\r\n")
                .unwrap();
            let (st, hs, body) = bo.doc_mot(false);
            assert_eq!(
                (st, body.as_slice()),
                (200, b"ok".as_slice()),
                "vm={vm} req{i}"
            );
            assert_eq!(header_gia_tri(&hs, "connection"), Some("keep-alive"));
        }
        bo.s.write_all(b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .unwrap();
        let (st, hs, body) = bo.doc_mot(false);
        assert_eq!((st, body.as_slice()), (200, b"ok".as_slice()));
        assert_eq!(header_gia_tri(&hs, "connection"), Some("close"));
        bo.ket_thuc();

        // E2: HTTP/1.0 mặc định đóng; có keep-alive thì dùng lại được.
        let mut bo = gap_bo_doc(&addr);
        bo.s.write_all(b"GET /ok HTTP/1.0\r\n\r\n").unwrap();
        let (st, hs, _) = bo.doc_mot(false);
        assert_eq!(st, 200);
        assert_eq!(header_gia_tri(&hs, "connection"), Some("close"));
        bo.ket_thuc();
        let mut bo = gap_bo_doc(&addr);
        bo.s.write_all(b"GET /ok HTTP/1.0\r\nConnection: keep-alive\r\n\r\n")
            .unwrap();
        let (st, hs, _) = bo.doc_mot(false);
        assert_eq!(st, 200);
        assert_eq!(header_gia_tri(&hs, "connection"), Some("keep-alive"));
        bo.s.write_all(b"GET /ok HTTP/1.0\r\nConnection: close\r\n\r\n")
            .unwrap();
        let (st, _, body) = bo.doc_mot(false);
        assert_eq!((st, body.as_slice()), (200, b"ok".as_slice()));
        bo.ket_thuc();

        // E3: chunked hợp lệ có extension + trailer, ghi chia lát; GET ngay sau cùng socket.
        let mut bo = gap_bo_doc(&addr);
        bo.s.write_all(
            b"POST /echo HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n\r\n4;ext=1\r\nXi",
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(60));
        bo.s.write_all(b"n \r\n5\r\nch\xc3\xa0o\r\n0\r\nX-T: 1\r\n\r\n")
            .unwrap();
        let (st, _, body) = bo.doc_mot(false);
        assert_eq!(st, 200, "vm={vm} chunked");
        assert_eq!(body, "Xin chào".as_bytes());
        bo.s.write_all(b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .unwrap();
        let (st, _, body) = bo.doc_mot(false);
        assert_eq!((st, body.as_slice()), (200, b"ok".as_slice()));
        bo.ket_thuc();

        // E4: chunked lỗi ⇒ 400 + EOF, server vẫn sống cho kết nối mới.
        let mut bo = gap_bo_doc(&addr);
        bo.s.write_all(
            b"POST /echo HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n",
        )
        .unwrap();
        let (st, hs, _) = bo.doc_mot(false);
        assert_eq!(st, 400, "vm={vm} hex sai");
        assert_eq!(header_gia_tri(&hs, "connection"), Some("close"));
        bo.ket_thuc();
        let ok = gui(
            &addr,
            b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(status(&ok), 200, "server phải sống sau chunked lỗi");

        // E5: dòng size > 8 MiB ⇒ 413 ngay, không cần gửi thân.
        let mut bo = gap_bo_doc(&addr);
        bo.s.write_all(
            b"POST /echo HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n\r\n800001\r\n",
        )
        .unwrap();
        let (st, hs, _) = bo.doc_mot(false);
        assert_eq!(st, 413, "vm={vm} chunk quá lớn");
        assert_eq!(header_gia_tri(&hs, "connection"), Some("close"));
        bo.ket_thuc();

        // E6: pipelining hai request trọn + nửa request kế tiếp.
        let mut bo = gap_bo_doc(&addr);
        let r1 = b"POST /echo HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\n\r\nmot";
        let r2 =
            b"POST /echo HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\nConnection: close\r\n\r\nhai";
        let mut hai = Vec::new();
        hai.extend_from_slice(r1);
        hai.extend_from_slice(r2);
        bo.s.write_all(&hai).unwrap();
        let (st, _, body) = bo.doc_mot(false);
        assert_eq!(
            (st, body.as_slice()),
            (200, b"mot".as_slice()),
            "vm={vm} pipe1"
        );
        let (st, _, body) = bo.doc_mot(false);
        assert_eq!(
            (st, body.as_slice()),
            (200, b"hai".as_slice()),
            "vm={vm} pipe2"
        );
        bo.ket_thuc();

        let mut bo = gap_bo_doc(&addr);
        let nua1 = b"GET /ok HTTP/1.1\r\nHost: x\r\n\r\nPOST /echo HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\n\r\nh";
        bo.s.write_all(nua1).unwrap();
        let (st, _, body) = bo.doc_mot(false);
        assert_eq!((st, body.as_slice()), (200, b"ok".as_slice()));
        bo.s.write_all(b"ai").unwrap();
        let (st, _, body) = bo.doc_mot(false);
        assert_eq!(
            (st, body.as_slice()),
            (200, b"hai".as_slice()),
            "vm={vm} nửa pipe"
        );

        // E7: HEAD rồi GET cùng socket — HEAD không được làm lệch khung byte.
        let mut bo = gap_bo_doc(&addr);
        bo.s.write_all(b"HEAD /ok HTTP/1.1\r\nHost: x\r\n\r\n")
            .unwrap();
        let (st, hs, body) = bo.doc_mot(true);
        assert_eq!(st, 200);
        assert_eq!(header_gia_tri(&hs, "content-length"), Some("2"));
        assert!(body.is_empty());
        bo.s.write_all(b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .unwrap();
        let (st, _, body) = bo.doc_mot(false);
        assert_eq!((st, body.as_slice()), (200, b"ok".as_slice()));
        bo.ket_thuc();

        // E8: 204/304 giữ keep-alive (khác bản cũ luôn close).
        for (path, code) in [("/204", 204u16), ("/304", 304u16)] {
            let mut bo = gap_bo_doc(&addr);
            let req = format!("GET {path} HTTP/1.1\r\nHost: x\r\n\r\n");
            bo.s.write_all(req.as_bytes()).unwrap();
            let (st, hs, body) = bo.doc_mot(false);
            assert_eq!(st, code, "vm={vm} {path}");
            assert_eq!(header_gia_tri(&hs, "content-length"), Some("0"));
            assert_eq!(header_gia_tri(&hs, "connection"), Some("keep-alive"));
            assert!(body.is_empty());
            bo.s.write_all(b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
                .unwrap();
            let (st, _, body) = bo.doc_mot(false);
            assert_eq!((st, body.as_slice()), (200, b"ok".as_slice()));
            bo.ket_thuc();
        }

        // E9: mọi 1xx (101/103) buộc đóng, không ghép đáp 200 vào cùng kết nối.
        for path in ["/101", "/103"] {
            let mut bo = gap_bo_doc(&addr);
            let req = format!(
                "GET {path} HTTP/1.1\r\nHost: x\r\n\r\nGET /ok HTTP/1.1\r\nHost: x\r\n\r\n"
            );
            bo.s.write_all(req.as_bytes()).unwrap();
            let (st, hs, _) = bo.doc_mot(false);
            assert!(st == 101 || st == 103, "vm={vm} {path}: {st}");
            assert_eq!(header_gia_tri(&hs, "connection"), Some("close"));
            bo.ket_thuc();
        }
        let ok = gui(
            &addr,
            b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(status(&ok), 200, "server phải sống sau 1xx");

        let _ = c.kill();
        let _ = c.wait();
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// **ST-972** — `serve_once` ép đóng kể cả khi client xin keep-alive (không treo tới HAN_IDLE).
#[test]
fn st972_serve_once_ep_dong_du_client_xin_keep_alive() {
    for vm in [false, true] {
        let d = tam(if vm { "once-ka-vm" } else { "once-ka-i" });
        let (_giu, port) = cong_tu_do();
        let p = ghi(&d, "srv", &chuong_trinh_once(port));
        let c = spawn(&p, vm);
        let addr = format!("127.0.0.1:{port}");
        let mut bo = gap_bo_doc(&addr);
        bo.s.write_all(
            b"POST /x HTTP/1.1\r\nHost: x\r\nConnection: keep-alive\r\nContent-Length: 2\r\n\r\nhi",
        )
        .unwrap();
        let (st, hs, body) = bo.doc_mot(false);
        assert_eq!(st, 200, "vm={vm}");
        assert_eq!(header_gia_tri(&hs, "connection"), Some("close"), "vm={vm}");
        assert_eq!(String::from_utf8_lossy(&body), "POST /x");
        bo.ket_thuc();
        let ma = dung(c);
        assert_eq!(ma, 0, "vm={vm}: serve_once phải thoát 0");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// **ST-972** — chunked chậm không chặn client khác (event loop hợp tác vẫn xen lát).
///
/// **ST-1291**: bỏ `sleep(300ms)` cố định trước B — nó ăn vào hạn thân tuyệt đối 5 s của server
/// rồi đẩy tổng thời gian A chờ vượt 5 s khi gate chạy song song tải cao (server đáp 408/đóng A
/// ⇒ lần ghi nốt nhận `ConnectionReset`). Thứ tự connect A→B + accept FIFO bảo đảm A được xử lý
/// trước B trong cùng vòng event loop. Nếu cả tiến trình bị môi trường treo quá hạn 5 s (A chỉ
/// lỗi/408 sau khi đã chạm hạn), thử lại phép đo; lỗi nhanh, B ≠ 200 hay nội dung sai vẫn đỏ ngay.
#[test]
fn st972_chunked_cham_khong_chan_client_khac() {
    let d = tam("chunked-slow");
    let (_giu, port) = cong_tu_do();
    let p = ghi(&d, "srv", &chuong_trinh_echo(port));
    let mut c = spawn(&p, false);
    let addr = format!("127.0.0.1:{port}");
    let mut lan = 0usize;
    loop {
        lan += 1;
        // **ST-1329 (VD-968)**: bắt đầu đo trước `connect`/`accept`; nếu đo sau `gap_bo_doc`,
        // deadline 5 s phía server (tính từ accept) có thể tới trước mốc 5 s của test vài ms
        // làm `cham_han` sai ⇒ panic `ConnectionReset` dù đúng là server đã chạm hạn.
        let t_a = Instant::now();
        let mut a = gap_bo_doc(&addr);
        a.s.write_all(
            b"POST /echo HTTP/1.1\r\nHost: x\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nXi",
        )
        .unwrap();
        let t0 = Instant::now();
        let b = gui(
            &addr,
            b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        let mat = t0.elapsed();
        assert_eq!(status(&b), 200, "{}", String::from_utf8_lossy(&b));
        // 5s thay 300ms (ST-1227b): cùng lý do mốc B ở test client-chậm — ý đồ là không chặn.
        assert!(mat < Duration::from_secs(5), "B bị chặn {mat:?}");
        let mut out = Vec::new();
        let doc =
            a.s.write_all(b"n \r\n0\r\n\r\n")
                .and_then(|()| a.s.read_to_end(&mut out));
        let da = t_a.elapsed();
        let cham_han = da >= Duration::from_secs(5);
        // **ST-1472**: dưới tải, hạn 5 s phía server có thể đóng kết nối vài ms trước khi
        // đồng hồ test kịp vượt 5 s (flush/close/đo lệch thứ tự) ⇒ chấp nhận biên 100 ms cho
        // nhánh timeout 408/ConnectionReset; lỗi sớm hơn vẫn là lỗi thật.
        let sap_han = da + Duration::from_millis(100) >= Duration::from_secs(5);
        match doc {
            Ok(_) if status(&out) == 200 && than(&out) == "Xin " => break,
            Ok(_) => {
                if status(&out) == 408 && sap_han && lan < 4 {
                    continue;
                }
                panic!(
                    "đáp chunked A sai sau {lan} lượt (chạm hạn={cham_han}, da={:.3}s): {}",
                    da.as_secs_f64(),
                    String::from_utf8_lossy(&out)
                );
            }
            Err(e) => {
                if sap_han && lan < 4 {
                    continue;
                }
                panic!(
                    "gửi/đọc nốt chunked A lỗi sau {lan} lượt (chạm hạn={cham_han}, da={:.3}s): {e}",
                    da.as_secs_f64()
                );
            }
        }
    }
    let _ = c.kill();
    let _ = c.wait();
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1296 (VD-950)** — server VM dài hạn không được chết vì tổng `VM_SAFETY_FUEL` 100M lệnh
/// tích lũy: mỗi request phải được đặt lại fuel an toàn (handler 100k vòng × 100 request > 100M
/// lệnh tổng; trước khi vá request 77 trả 500 rồi mọi request sau 500 vĩnh viễn).
#[test]
fn st1296_http_serve_dat_lai_fuel_theo_yeu_cau() {
    let d = tam("st1296-fuel");
    let (_giu, port) = cong_tu_do();
    let src = format!(
        r#"use std/http
use std/map

fn main():
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "")
        if p == "/work":
            var x = 0
            var i = 0
            while i < 100000:
                x = x + i
                i = i + 1
            http.resp(200, {{}}, str(x))
        else:
            http.resp(200, {{}}, "ok")
    match http.serve("127.0.0.1:{port}", xu_ly):
        Ok(_): print("ket thuc")
        Err(e): print("loi: " + e.message)
"#
    );
    let p = ghi(&d, "srv", &src);
    let mut c = spawn_them(&p, true, &["--unlimited-budget"]);
    let addr = format!("127.0.0.1:{port}");
    for i in 1..=100 {
        let r = gui(
            &addr,
            b"GET /work HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(
            status(&r),
            200,
            "request {i}: {}",
            String::from_utf8_lossy(&r)
        );
        assert_eq!(than(&r), "4999950000", "request {i}");
    }
    let ok = gui(
        &addr,
        b"GET /ok HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(status(&ok), 200, "{}", String::from_utf8_lossy(&ok));
    assert_eq!(than(&ok), "ok");
    let _ = c.kill();
    let _ = c.wait();
    let _ = std::fs::remove_dir_all(&d);
}
