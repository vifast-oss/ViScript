// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1379 (ADR-039, 0.13-5b)** — e2e `std/net` UDP + DNS: loopback thật, parity interp↔VM,
//! `cap[Net]`/strict-caps fail-closed, biên dữ liệu/timeout, dữ liệu không UTF-8 ⇒ `Err`.

use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-udp-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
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

fn chay(p: &Path, vm: bool, extra: &[&str]) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache");
    if !vm {
        c.arg("--interp");
    }
    c.args(extra);
    let o = c.arg(p).output().expect("chạy `vis run`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chạy cả interp lẫn VM (không cache), so **cả** exit/stdout/stderr.
fn parity(p: &Path, extra: &[&str]) -> (i32, String, String) {
    let a = chay(p, false, extra);
    let b = chay(p, true, extra);
    assert_eq!(
        a, b,
        "interp ≠ `--vm --no-cache`\n  interp: {a:?}\n  vm: {b:?}"
    );
    a
}

/// Không bật `--no-strict-caps`: chạy default strict-caps.
fn chay_strict(p: &Path, vm: bool) -> (i32, String, String) {
    chay(p, vm, &[])
}

const UDP_SRC: &str = r#"use std/net
use std/map
use std/str

fn chay() -> Result[(), Error]:
    let a = net.udp_bind("127.0.0.1:0")?
    let b = net.udp_bind("127.0.0.1:0")?
    let aa = net.udp_local_addr(a)?
    let bb = net.udp_local_addr(b)?
    let n = net.udp_send_to(a, bb, "xin chào")?
    print("gui {n}")
    let goi = net.udp_recv_from(b, 64, 1000)?
    print(map.get_or(goi, "data", "?"))
    print(map.get_or(goi, "bytes", "?"))
    let fr = map.get_or(goi, "from", "?")
    print(str.starts_with(fr, "127.0.0.1:"))
    print(fr == aa)
    let n2 = net.udp_send_to(a, bb, "")?
    print("rong {n2}")
    let goi2 = net.udp_recv_from(b, 16, 1000)?
    print(map.get_or(goi2, "bytes", "?"))
    let _n3 = net.udp_send_to(a, bb, "abcdefghij")?
    let goi3 = net.udp_recv_from(b, 4, 1000)?
    print(map.get_or(goi3, "data", "?"))
    match net.udp_recv_from(b, 16, 80):
        Ok(_): print("khong-het-gio")
        Err(e): print("het-gio")
    match net.udp_recv_from(b, 0, 10):
        Ok(_): print("cap0-ok")
        Err(e): print("cap0-err")
    match net.udp_recv_from(b, 65508, 10):
        Ok(_): print("capmax-ok")
        Err(e): print("capmax-err")
    match net.udp_recv_from(b, 10, -1):
        Ok(_): print("am-ok")
        Err(e): print("am-err")
    let to = str.repeat("a", 65508)
    match net.udp_send_to(a, bb, to):
        Ok(_): print("big-ok")
        Err(e): print("big-err")
    match net.udp_local_addr("U999"):
        Ok(_): print("U999-ok")
        Err(e): print("U999-err")
    match net.udp_send_to("U999", bb, "x"):
        Ok(_): print("send999-ok")
        Err(e): print("send999-err")
    net.udp_close(a)?
    match net.udp_send_to(a, bb, "x"):
        Ok(_): print("sau-dong-ok")
        Err(e): print("sau-dong-err")
    net.close(b)?
    match net.udp_local_addr(b):
        Ok(_): print("b-con")
        Err(e): print("b-da-dong")
    Ok(())

fn main():
    match chay():
        Ok(_): print("xong")
        Err(e): print("loi: {e}")
"#;

#[test]
fn udp_loopback_parity_va_bien() {
    let d = tam("loopback");
    let p = ghi(&d, "udp", UDP_SRC);
    let (code, out, err) = parity(&p, &["--no-strict-caps"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(err, "", "stderr phải rỗng");
    let dong: Vec<&str> = out.lines().collect();
    assert_eq!(dong.len(), 18, "stdout: {out:?}");
    assert_eq!(dong[0], "gui 9", "số byte UTF-8 của 'xin chào'");
    assert_eq!(dong[1], "xin chào");
    assert_eq!(dong[2], "9");
    assert_eq!(dong[3], "true", "from phải có dạng 127.0.0.1:<cổng>");
    assert_eq!(dong[4], "true", "from phải bằng local_addr của A");
    assert_eq!(
        &dong[5..],
        &[
            "rong 0",
            "0",
            "abcd",
            "het-gio",
            "cap0-err",
            "capmax-err",
            "am-err",
            "big-err",
            "U999-err",
            "send999-err",
            "sau-dong-err",
            "b-da-dong",
            "xong",
        ]
    );
    let _ = std::fs::remove_dir_all(&d);
}

const DNS_SRC: &str = r#"use std/net

fn chay() -> Result[(), Error]:
    let v4 = net.resolve("127.0.0.1")?
    print("v4 {len(v4)} {v4[0]}")
    let v6 = net.resolve("::1")?
    print("v6 {v6[0]}")
    let lo = net.resolve("localhost")?
    let co = len(lo) > 0
    print("lo-nonempty {co}")
    match net.resolve(""):
        Ok(_): print("rong-ok")
        Err(e): print("rong-err")
    match net.resolve("bad host"):
        Ok(_): print("sai-ok")
        Err(e): print("sai-err")
    match net.resolve("localhost:80"):
        Ok(_): print("cong-ok")
        Err(e): print("cong-err")
    Ok(())

fn main():
    match chay():
        Ok(_): print("xong")
        Err(e): print("loi: {e}")
"#;

#[test]
fn dns_resolve_parity_va_rong_sai() {
    let d = tam("dns");
    let p = ghi(&d, "dns", DNS_SRC);
    let (code, out, err) = parity(&p, &["--no-strict-caps"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(
        out, "v4 1 127.0.0.1\nv6 ::1\nlo-nonempty true\nrong-err\nsai-err\ncong-err\nxong\n",
        "stdout: {out:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn strict_caps_chan_udp_va_dns_khi_thieu_cap() {
    let d = tam("strict");
    let p_udp = ghi(
        &d,
        "udp-khong-cap",
        "use std/net\nfn main():\n    match net.udp_bind(\"127.0.0.1:0\"):\n        Ok(h): print(\"ok\")\n        Err(e): print(\"err\")\n",
    );
    for vm in [false, true] {
        let (code, _out, err) = chay_strict(&p_udp, vm);
        assert_eq!(code, 2, "vm={vm}: phải trap VS0604; stderr: {err}");
        assert!(
            err.contains("VS0604") && err.contains("cap[Net]"),
            "vm={vm}: {err}"
        );
        // `--no-strict-caps` mở đúng đường cũ.
        let (c2, o2, e2) = chay(&p_udp, vm, &["--no-strict-caps"]);
        assert_eq!(c2, 0, "vm={vm}: stderr {e2}");
        assert_eq!(o2, "ok\n", "vm={vm}: stdout {o2:?}");
    }
    let p_dns = ghi(
        &d,
        "dns-khong-cap",
        "use std/net\nfn main():\n    match net.resolve(\"127.0.0.1\"):\n        Ok(v): print(\"ok\")\n        Err(e): print(\"err\")\n",
    );
    for vm in [false, true] {
        let (code, _out, err) = chay_strict(&p_dns, vm);
        assert_eq!(code, 2, "vm={vm}: phải trap VS0604; stderr: {err}");
        assert!(
            err.contains("VS0604") && err.contains("cap[Net]"),
            "vm={vm}: {err}"
        );
        let (c2, o2, e2) = chay(&p_dns, vm, &["--no-strict-caps"]);
        assert_eq!(c2, 0, "vm={vm}: stderr {e2}");
        assert_eq!(o2, "ok\n", "vm={vm}: stdout {o2:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn cap_net_cho_phep_udp_va_dns_dung_cap() {
    let d = tam("cap");
    let p = ghi(
        &d,
        "udp-cap",
        r#"use std/net
use std/map
fn main(mang: cap[Net] @ "127.0.0.1"):
    match net.udp_bind("127.0.0.1:0"):
        Ok(a):
            match net.udp_bind("127.0.0.1:0"):
                Ok(b):
                    let bb = match net.udp_local_addr(b):
                        Ok(s): s
                        Err(e): ""
                    match net.udp_send_to(a, bb, "hi"):
                        Ok(n): print("gui {n}")
                        Err(e): print("gui-err")
                    match net.udp_recv_from(b, 16, 1000):
                        Ok(m): print(map.get_or(m, "data", "?"))
                        Err(e): print("recv-err")
                Err(e): print("b-err")
        Err(e): print("a-err")
"#,
    );
    for vm in [false, true] {
        let (code, out, err) = chay_strict(&p, vm);
        assert_eq!(code, 0, "vm={vm}: stderr: {err}");
        assert_eq!(out, "gui 2\nhi\n", "vm={vm}: stdout {out:?}");
    }
    let p_dns = ghi(
        &d,
        "dns-cap",
        r#"use std/net
fn main(mang: cap[Net] @ "localhost"):
    match net.resolve("localhost"):
        Ok(v):
            let co = len(v) > 0
            print("ok {co}")
        Err(e): print("err")
"#,
    );
    for vm in [false, true] {
        let (code, out, err) = chay_strict(&p_dns, vm);
        assert_eq!(code, 0, "vm={vm}: stderr: {err}");
        assert_eq!(out, "ok true\n", "vm={vm}: stdout {out:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn cap_net_chan_dich_udp_va_resolve_ngoai_cap() {
    let d = tam("cap-chan");
    // Bind `localhost` được phép, nhưng `udp_local_addr` trả `127.0.0.1:<port>`; gửi tới
    // `127.0.0.1` không khớp cap cụ thể `localhost` ⇒ trap VS0604 (không nới quyền).
    let p_udp = ghi(
        &d,
        "udp-dich-ngoai-cap",
        r#"use std/net
fn main(mang: cap[Net] @ "localhost"):
    match net.udp_bind("localhost:0"):
        Ok(a):
            match net.udp_bind("localhost:0"):
                Ok(b):
                    let bb = match net.udp_local_addr(b):
                        Ok(s): s
                        Err(e): ""
                    match net.udp_send_to(a, bb, "x"):
                        Ok(n): print("gui {n}")
                        Err(e): print("err")
                Err(e): print("b-err")
        Err(e): print("a-err")
"#,
    );
    let p_dns = ghi(
        &d,
        "dns-ngoai-cap",
        "use std/net\nfn main(mang: cap[Net] @ \"localhost\"):\n    match net.resolve(\"127.0.0.1\"):\n        Ok(v): print(\"ok\")\n        Err(e): print(\"err\")\n",
    );
    for p in [&p_udp, &p_dns] {
        for vm in [false, true] {
            let (code, _out, err) = chay_strict(p, vm);
            assert_eq!(code, 2, "vm={vm}: phải trap VS0604; stderr: {err}");
            assert!(
                err.contains("VS0604") && err.contains("cap[Net]"),
                "vm={vm}: {err}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn udp_nhan_du_lieu_khong_utf8_tra_err() {
    let d = tam("utf8");
    let server = UdpSocket::bind("127.0.0.1:0").expect("bind peer");
    let addr = server.local_addr().expect("addr").to_string();
    let th = std::thread::spawn(move || {
        for _ in 0..2 {
            let mut buf = [0u8; 64];
            let (n, from) = server.recv_from(&mut buf).expect("peer recv");
            assert_eq!(&buf[..n], b"ping");
            server
                .send_to(&[0xff, 0xfe, 0x00], from)
                .expect("peer gửi byte không UTF-8");
        }
    });
    let p = ghi(
        &d,
        "utf8",
        &format!(
            r#"use std/net
fn chay() -> Result[(), Error]:
    let a = net.udp_bind("127.0.0.1:0")?
    let n = net.udp_send_to(a, "{addr}", "ping")?
    print("gui {{n}}")
    match net.udp_recv_from(a, 64, 1500):
        Ok(m): print("nhan-duoc")
        Err(e): print("loi-utf8")
    net.udp_close(a)
    Ok(())

fn main():
    match chay():
        Ok(_): print("xong")
        Err(e): print("loi: {{e}}")
"#
        ),
    );
    let (code, out, err) = parity(&p, &["--no-strict-caps"]);
    th.join().expect("join peer");
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(out, "gui 4\nloi-utf8\nxong\n", "stdout: {out:?}");
    let _ = std::fs::remove_dir_all(&d);
}
