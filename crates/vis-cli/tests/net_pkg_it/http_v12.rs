// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-397a/b** (Sóng 86, Track v1.2) — HTTP gzip + async keep-alive.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::thread;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-httpv12-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

#[cfg(any(unix, windows))]
fn server_gzip(body: &str) -> String {
    let gz_path = tmp_dir("gz").join("x.gz");
    let body_py = format!("{:?}", body);
    let gz_s = gz_path.display().to_string().replace('\\', "/");
    let script = format!(
        "import gzip; open('{}','wb').write(gzip.compress({}.encode()))",
        gz_s, body_py
    );
    let status = Command::new("python3")
        .args(["-c", &script])
        .status()
        .expect("python");
    assert!(status.success());
    let gz = std::fs::read(&gz_path).expect("read gz");
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    thread::spawn(move || {
        if let Ok((mut s, _)) = l.accept() {
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                gz.len()
            );
            let _ = s.write_all(resp.as_bytes());
            let _ = s.write_all(&gz);
        }
    });
    addr
}

#[test]
#[cfg(any(unix, windows))]
fn http_gzip_sync_va_async_giai_nen_dung() {
    let d = tmp_dir("gzip");
    let addr = server_gzip("hello gzip");
    let url = format!("http://{}/", addr);
    use std::io::Write as _;
    use std::process::Command;
    // sync
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(&d)
        .args(["run", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    let src = format!("use std.http\n\nfn main():\n    match http.get(\"{}\"):\n        Ok(s): print(s)\n        Err(e): print(\"ERR {{e}}\")\n", url);
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(src.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert_eq!(
        o.status.code().unwrap_or(-1),
        0,
        "sync stderr: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("hello gzip"),
        "sync stdout: {}",
        String::from_utf8_lossy(&o.stdout)
    );

    // async
    let addr2 = server_gzip("hello gzip");
    let url2 = format!("http://{}/", addr2);
    let mut child2 = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(&d)
        .args(["run", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    let src2 = format!("use std.http\n\nasync fn lay(url: str) -> str:\n    match http.get(url):\n        Ok(s): s\n        Err(e): \"loi-http: {{e}}\"\n\nfn main():\n    print(await spawn lay(\"{}\"))\n", url2);
    child2
        .stdin
        .as_mut()
        .unwrap()
        .write_all(src2.as_bytes())
        .unwrap();
    let o2 = child2.wait_with_output().unwrap();
    assert_eq!(
        o2.status.code().unwrap_or(-1),
        0,
        "async stderr: {}",
        String::from_utf8_lossy(&o2.stderr)
    );
    assert!(
        String::from_utf8_lossy(&o2.stdout).contains("hello gzip"),
        "async stdout: {}",
        String::from_utf8_lossy(&o2.stdout)
    );
}

#[test]
#[cfg(any(unix, windows))]
fn http_gzip_zip_bomb_tra_err_sach() {
    // server sends gzip of MAX+64KiB zeros -> should error
    let gz_path = tmp_dir("zb").join("bomb.gz");
    let raw_size = 8388608 + 64 * 1024;
    let gz_s = gz_path.display().to_string().replace('\\', "/");
    let script = format!(
        "import gzip; open('{}','wb').write(gzip.compress(bytes({})))",
        gz_s, raw_size
    );
    let status = Command::new("python3")
        .args(["-c", &script])
        .status()
        .expect("python");
    assert!(status.success());
    let gz = std::fs::read(&gz_path).expect("read gz");
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    thread::spawn(move || {
        if let Ok((mut s, _)) = l.accept() {
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                gz.len()
            );
            let _ = s.write_all(resp.as_bytes());
            let _ = s.write_all(&gz);
        }
    });
    let url = format!("http://{}/", addr);
    use std::process::Command;
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["run", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    use std::io::Write as _;
    let src = format!("use std.http\n\nfn main():\n    match http.get(\"{}\"):\n        Ok(s): print(\"OK\")\n        Err(e): print(\"ERR {{e}}\")\n", url);
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(src.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&o.stderr);
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert!(stdout.contains("ERR"), "stdout: {stdout}, stderr: {stderr}");
    assert!(
        stdout.contains("vượt giới hạn") || stderr.contains("vượt giới hạn"),
        "stdout: {stdout}, stderr: {stderr}"
    );
}

#[test]
#[cfg(any(unix, windows))]
fn http_khong_nen_giu_nguyen_hanh_vi() {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    thread::spawn(move || {
        if let Ok((mut s, _)) = l.accept() {
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let _ =
                s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        }
    });
    let url = format!("http://{}/", addr);
    use std::process::Command;
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["run", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    use std::io::Write as _;
    let src = format!("use std.http\n\nfn main():\n    match http.get(\"{}\"):\n        Ok(s): print(s)\n        Err(e): print(\"ERR\")\n", url);
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(src.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert_eq!(o.status.code().unwrap_or(-1), 0);
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("ok"),
        "stdout: {}",
        String::from_utf8_lossy(&o.stdout)
    );
}

#[cfg(any(unix, windows))]
fn server_keepalive(count: &std::sync::Arc<std::sync::atomic::AtomicUsize>) -> String {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    let count = count.clone();
    thread::spawn(move || {
        // handle up to 2 requests on same connection
        if let Ok((mut s, _)) = l.accept() {
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            // read first request
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let _ = s.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nok",
            );
            // read second request
            let _ = s.read(&mut buf);
            let _ = s.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nok",
            );
        }
    });
    addr
}

#[test]
#[cfg(any(unix, windows))]
fn async_http1_keep_alive_tai_su_dung_ket_noi() {
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;
    let count = Arc::new(AtomicUsize::new(0));
    let addr = server_keepalive(&count);
    let url = format!("http://{}/", addr);
    let d = tmp_dir("ka");
    use std::process::Command;
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(&d)
        .args(["run", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    use std::io::Write as _;
    // simpler: inject url into src
    let src = format!(
        "use std.http\n\nasync fn lay(url: str) -> str:\n    match http.get(url):\n        Ok(s): s\n        Err(e): \"loi-http: {{e}}\"\n\nfn main():\n    let a = await spawn lay(\"{}\")\n    let b = await spawn lay(\"{}\")\n    print(a)\n    print(b)\n",
        url, url
    );
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(src.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&o.stderr);
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert!(stdout.contains("ok"), "stdout: {stdout}");
    // accept_count == 1
    assert_eq!(
        count.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "accept_count should be 1, got {}",
        count.load(std::sync::atomic::Ordering::SeqCst)
    );
}

#[cfg(any(unix, windows))]
#[test]
#[cfg(any(unix, windows))]
fn async_http1_connection_close_mo_ket_noi_moi() {
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;
    let count = Arc::new(AtomicUsize::new(0));
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    let count2 = count.clone();
    thread::spawn(move || {
        for _ in 0..2 {
            if let Ok((mut s, _)) = l.accept() {
                count2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let mut buf = [0u8; 4096];
                let _ = s.read(&mut buf);
                let _ = s.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
            }
        }
    });
    let url = format!("http://{}/", addr);
    use std::process::Command;
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["run", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    use std::io::Write as _;
    let src = format!(
        "use std.http\n\nasync fn lay(url: str) -> str:\n    match http.get(url):\n        Ok(s): s\n        Err(e): \"loi-http: {{e}}\"\n\nfn main():\n    let a = await spawn lay(\"{}\")\n    let b = await spawn lay(\"{}\")\n    print(a)\n    print(b)\n",
        url, url
    );
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(src.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&o.stderr);
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert!(stdout.contains("ok"), "stdout: {stdout}");
    assert_eq!(
        count.load(std::sync::atomic::Ordering::SeqCst),
        2,
        "accept_count should be 2"
    );
}

#[test]
#[cfg(any(unix, windows))]
fn async_http1_stale_idle_tu_thu_lai_mot_lan() {
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;
    let count = Arc::new(AtomicUsize::new(0));
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().unwrap().to_string();
    let count2 = count.clone();
    thread::spawn(move || {
        // first connection: respond then close immediately (stale)
        if let Ok((mut s, _)) = l.accept() {
            count2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let _ = s.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nok",
            );
            // close
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
        // second connection: normal
        if let Ok((mut s, _)) = l.accept() {
            count2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let _ = s.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nok",
            );
        }
    });
    let url = format!("http://{}/", addr);
    use std::process::Command;
    let mut child = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["run", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    use std::io::Write as _;
    let src = format!(
        "use std.http\n\nasync fn lay(url: str) -> str:\n    match http.get(url):\n        Ok(s): s\n        Err(e): \"loi-http: {{e}}\"\n\nfn main():\n    let a = await spawn lay(\"{}\")\n    # small delay to allow pool reuse\n    let b = await spawn lay(\"{}\")\n    print(a)\n    print(b)\n",
        url, url
    );
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(src.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&o.stderr);
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code().unwrap_or(-1), 0, "stderr: {stderr}");
    assert!(stdout.contains("ok"), "stdout: {stdout}, stderr: {stderr}");
    assert_eq!(
        count.load(std::sync::atomic::Ordering::SeqCst),
        2,
        "accept_count should be 2"
    );
}
