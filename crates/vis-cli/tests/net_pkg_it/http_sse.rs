// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1433 (0.15-3A/VD-1029)** — E2E `http.sse(stream[str])`: header `text/event-stream`,
//! chunked, kéo lười từng sự kiện (đo nhịp thật), `HEAD` không kéo stream, `http.serve` sống
//! tiếp sau khi SSE đóng, parity interp ≡ VM; tyck từ chối đối số không phải `stream[str]`.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-http-sse-{tag}-{}", std::process::id()));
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
        let cand = (12000 + ((seed.wrapping_add(off * 53) ^ (seed >> 7)) % 16000)) as u16;
        let path = std::env::temp_dir().join(format!("vis-http-sse-{cand}.lock"));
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
    panic!("không cấp được cổng trống cho test http.sse");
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
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c.spawn().expect("spawn vis server")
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
    let s = String::from_utf8_lossy(resp);
    s.lines()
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
    let (_, b) = tach_header(resp);
    String::from_utf8_lossy(b).to_string()
}

fn giai_chunked(mut body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let i = body
            .windows(2)
            .position(|w| w == b"\r\n")
            .expect("chunk thiếu CRLF kích thước");
        let line = std::str::from_utf8(&body[..i]).expect("kích thước ASCII");
        let size = usize::from_str_radix(line.split(';').next().unwrap().trim(), 16)
            .expect("kích thước chunk hex");
        body = &body[i + 2..];
        if size == 0 {
            assert!(
                body.starts_with(b"\r\n") || body.is_empty(),
                "chunk kết thúc sai"
            );
            break;
        }
        assert!(body.len() >= size + 2, "chunk cụt: cần {size} byte");
        out.extend_from_slice(&body[..size]);
        assert_eq!(&body[size..size + 2], b"\r\n", "chunk thiếu CRLF cuối");
        body = &body[size + 2..];
    }
    out
}

fn chuong_trinh_sse(port: u16) -> String {
    r#"use std/http
use std/map
use std/time

fn main():
    let cham = fn(x):
        match time.sleep_ms(120):
            Ok(_): x
            Err(_): x
    let events = ["mot", "hai\ndong", ""].stream().map(cham)
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "")
        if p == "/sse":
            http.sse(events)
        else:
            if p == "/sse10":
                http.sse(["mot\nhai", "ba"].stream())
            else:
                http.resp(404, {}, "khong")
    match http.serve("127.0.0.1:{port}", xu_ly):
        Ok(_): print("ket thuc")
        Err(e): print("loi: " + e.message)
"#
    .replace("{port}", &port.to_string())
}

/// **ST-1433** — `HEAD /sse` không kéo stream; `GET /sse` nhận header SSE + chunked, từng sự
/// kiện đến dần theo nhịp sleep 120 ms, nội dung đa dòng/rỗng đúng chuẩn, đóng sạch và server
/// vẫn phục vụ request kế tiếp; interp ≡ VM.
#[test]
fn st1433_sse_chunked_luoi_head_va_parity() {
    let mut ket_qua = Vec::new();
    for vm in [false, true] {
        let d = tam(if vm { "vm" } else { "interp" });
        let (_giu, port) = cong_tu_do();
        let p = ghi(&d, "srv", &chuong_trinh_sse(port));
        let mut c = spawn(&p, vm);
        let addr = format!("127.0.0.1:{port}");

        // HEAD trước: phải trả 200, Content-Length 0, không kéo stream (nếu kéo thì GET mất sự kiện).
        let head = gui(
            &addr,
            b"HEAD /sse HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(
            status(&head),
            200,
            "vm={vm} HEAD: {}",
            String::from_utf8_lossy(&head)
        );
        let (hh, hb) = tach_header(&head);
        assert_eq!(
            header_gia_tri(&hh, "content-length").as_deref(),
            Some("0"),
            "vm={vm} HEAD {hh}"
        );
        assert_eq!(
            header_gia_tri(&hh, "connection").as_deref(),
            Some("close"),
            "vm={vm} HEAD {hh}"
        );
        assert!(hb.is_empty(), "vm={vm} HEAD phải không có thân");

        // GET stream: đọc header rồi đọc dần để đo thời điểm sự kiện đầu.
        let t0 = Instant::now();
        let mut s = TcpStream::connect(&addr).expect("connect");
        s.set_read_timeout(Some(Duration::from_secs(15)))
            .expect("timeout");
        s.write_all(b"GET /sse HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .expect("ghi GET");
        let mut raw = Vec::new();
        let mut buf = [0u8; 1024];
        let sep;
        loop {
            let n = s.read(&mut buf).expect("đọc header SSE");
            assert!(n > 0, "EOF trước header SSE");
            raw.extend_from_slice(&buf[..n]);
            if let Some(i) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                sep = i;
                break;
            }
        }
        let head = String::from_utf8_lossy(&raw[..sep]).to_string();
        assert_eq!(status(&raw[..sep]), 200, "vm={vm}: {head}");
        assert_eq!(
            header_gia_tri(&head, "content-type").as_deref(),
            Some("text/event-stream; charset=utf-8"),
            "vm={vm}: {head}"
        );
        assert_eq!(
            header_gia_tri(&head, "transfer-encoding").as_deref(),
            Some("chunked"),
            "vm={vm}: {head}"
        );
        assert_eq!(
            header_gia_tri(&head, "connection").as_deref(),
            Some("close")
        );
        let mut body_raw = raw[sep + 4..].to_vec();
        while !body_raw.windows(11).any(|w| w == b"data: mot\n\n") {
            let n = s.read(&mut buf).expect("đọc sự kiện đầu");
            assert!(n > 0, "EOF trước sự kiện đầu");
            body_raw.extend_from_slice(&buf[..n]);
        }
        let t_dau = t0.elapsed();
        let mut tmp = [0u8; 1024];
        loop {
            let n = s.read(&mut tmp).expect("đọc phần còn lại SSE");
            if n == 0 {
                break;
            }
            body_raw.extend_from_slice(&tmp[..n]);
        }
        let tong = t0.elapsed();
        // Sự kiện 2 và 3 mỗi sự kiện ngủ 120 ms: tổng phải trễ hơn mốc sự kiện đầu rõ rệt.
        assert!(
            tong.saturating_sub(t_dau) >= Duration::from_millis(120),
            "vm={vm}: stream không gửi dần (đầu {t_dau:?}, tổng {tong:?})"
        );
        let decoded = String::from_utf8(giai_chunked(&body_raw)).expect("SSE UTF-8");
        let mong = "data: mot\n\ndata: hai\ndata: dong\n\ndata: \n\n";
        assert_eq!(decoded, mong, "vm={vm}: nội dung SSE");
        ket_qua.push((head.clone(), decoded));

        // HTTP/1.0: SSE gửi thô (không chunked), đóng sau sự kiện cuối.
        let raw10 = gui(&addr, b"GET /sse10 HTTP/1.0\r\nHost: x\r\n\r\n");
        assert_eq!(
            status(&raw10),
            200,
            "vm={vm}: {}",
            String::from_utf8_lossy(&raw10)
        );
        let (h10, b10) = tach_header(&raw10);
        assert!(
            header_gia_tri(&h10, "transfer-encoding").is_none(),
            "vm={vm} 1.0 {h10}"
        );
        assert_eq!(header_gia_tri(&h10, "connection").as_deref(), Some("close"));
        assert_eq!(
            String::from_utf8_lossy(b10),
            "data: mot\ndata: hai\n\ndata: ba\n\n",
            "vm={vm}: SSE HTTP/1.0"
        );

        // Server vẫn sống sau khi SSE đóng.
        let khac = gui(
            &addr,
            b"GET /khac HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(
            status(&khac),
            404,
            "vm={vm}: {}",
            String::from_utf8_lossy(&khac)
        );
        assert_eq!(than(&khac), "khong", "vm={vm}");
        // `http.serve` chạy vô hạn: dừng child sau khi kiểm xong.
        let _ = c.kill();
        let _ = c.wait();
        let _ = std::fs::remove_dir_all(&d);
    }
    assert_eq!(ket_qua[0].1, ket_qua[1].1, "interp ≡ VM nội dung SSE");
}

/// **ST-1433** — tyck chặn `http.sse` với đối số không phải `stream[str]` (`VS0412`).
#[test]
fn st1433_http_sse_tyck_tu_choi_khong_phai_stream() {
    let d = tam("tyck");
    let p = ghi(
        &d,
        "sai",
        "use std/http\nfn main():\n    let _ = http.sse([1, 2, 3])\n",
    );
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let out = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code(), Some(1), "phải exit 1: {out}");
    assert!(out.contains("VS0412"), "thiếu VS0412: {out}");
    assert!(out.contains("stream"), "thông điệp phải nêu stream: {out}");
    let _ = std::fs::remove_dir_all(&d);
}
