// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1437 (0.15-1D/VD-1033)** — audit `cap[Net]` fail-closed toàn module (P0):
//! mọi lối TCP/TLS/HTTP/HTTP2/serve/UDP/DNS thiếu cap ⇒ `VS0604` + exit 2 (không gọi host,
//! không in gì), cả interp lẫn VM; cap khai hẹp không nới sang host/đích khác; đối chứng cap
//! khớp host cho đi qua tới lỗi mạng dữ liệu (không bị `VS0604`).

use std::path::{Path, PathBuf};
use std::process::Command;

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-capnet-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn ghi(d: &Path, ten: &str, src: &str) -> PathBuf {
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    p
}

fn chay(p: &Path, vm: bool, strict: bool) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-cache");
    if strict {
        c.arg("--strict-caps");
    } else {
        c.arg("--no-strict-caps");
    }
    if vm {
        c.arg("--interp");
    }
    let o = c.arg(p).output().expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Mọi lối vào mạng thiếu `cap[Net]` ⇒ trap `VS0604` (exit 2, không stdout), interp ≡ VM.
#[test]
fn st1437_moi_loi_mang_thieu_cap_la_vs0604() {
    let d = tam("missing");
    let cases: Vec<(&str, &str)> = vec![
        (
            "http-get",
            "use std/http\nfn main():\n    match http.get(\"http://127.0.0.1:1/\"):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-get-timeout-https",
            "use std/http\nfn main():\n    match http.get_timeout(\"https://127.0.0.1:1/\", 50):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-get-bytes",
            "use std/http\nfn main():\n    match http.get_bytes(\"http://127.0.0.1:1/\"):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-get-bytes-timeout",
            "use std/http\nfn main():\n    match http.get_bytes_timeout(\"http://127.0.0.1:1/\", 50):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-get-bytes-async",
            "use std/http\nasync fn lay() -> str:\n    match http.get_bytes_timeout(\"http://127.0.0.1:1/\", 50):\n        Ok(_): \"ok\"\n        Err(_): \"err\"\nfn main():\n    print(await spawn lay())\n",
        ),
        (
            "http-request-bytes",
            "use std/http\nfn main():\n    match http.request_bytes(\"POST\", \"http://127.0.0.1:1/\", b\"x\", {}):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-request-bytes-timeout",
            "use std/http\nfn main():\n    match http.request_bytes_timeout(\"POST\", \"http://127.0.0.1:1/\", b\"x\", {}, 50):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-request-bytes-async",
            "use std/http\nasync fn lay() -> str:\n    match http.request_bytes_timeout(\"POST\", \"http://127.0.0.1:1/\", b\"x\", {}, 50):\n        Ok(_): \"ok\"\n        Err(_): \"err\"\nfn main():\n    print(await spawn lay())\n",
        ),
        (
            "http-get-resp",
            "use std/http\nfn main():\n    match http.get_resp(\"http://127.0.0.1:1/\"):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-get-resp-bytes",
            "use std/http\nfn main():\n    match http.get_resp_bytes(\"http://127.0.0.1:1/\"):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-get-resp-bytes-timeout",
            "use std/http\nfn main():\n    match http.get_resp_bytes_timeout(\"http://127.0.0.1:1/\", 50):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-get-resp-bytes-async",
            "use std/http\nasync fn lay() -> str:\n    match http.get_resp_bytes_timeout(\"http://127.0.0.1:1/\", 50):\n        Ok(_): \"ok\"\n        Err(_): \"err\"\nfn main():\n    print(await spawn lay())\n",
        ),
        (
            "http-request-timeout",
            "use std/http\nfn main():\n    match http.request_timeout(\"POST\", \"http://127.0.0.1:1/\", \"x\", {}, 50):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-head",
            "use std/http\nfn main():\n    match http.head_timeout(\"http://127.0.0.1:1/\", 50):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-serve",
            "use std/http\nfn main():\n    match http.serve(\"127.0.0.1:0\", req => http.resp(200, {}, \"ok\")):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-serve-once",
            "use std/http\nfn main():\n    match http.serve_once(\"127.0.0.1:0\", req => http.resp(200, {}, \"ok\")):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "http-serve-sse",
            "use std/http\nfn main():\n    match http.serve_once(\"127.0.0.1:0\", req => http.sse([\"x\"].stream())):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "net-connect",
            "use std/net\nfn main():\n    match net.connect(\"127.0.0.1:1\"):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "net-connect-timeout",
            "use std/net\nfn main():\n    match net.connect_timeout(\"127.0.0.1:1\", 50):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "net-listen",
            "use std/net\nfn main():\n    match net.listen(\"127.0.0.1:0\"):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "net-udp-bind",
            "use std/net\nfn main():\n    match net.udp_bind(\"127.0.0.1:0\"):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "net-resolve",
            "use std/net\nfn main():\n    match net.resolve(\"127.0.0.1\"):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
        ),
        (
            "async-http",
            "use std/http\nasync fn lay() -> str:\n    match http.get_timeout(\"http://127.0.0.1:1/\", 50):\n        Ok(s): s\n        Err(_): \"err\"\nfn main():\n    print(await spawn lay())\n",
        ),
    ];
    for (ten, src) in cases {
        let p = ghi(&d, ten, src);
        for vm in [false, true] {
            let (c, o, e) = chay(&p, vm, true);
            let ma_mong = if ten == "async-http"
                || ten == "http-get-bytes-async"
                || ten == "http-request-bytes-async"
                || ten == "http-get-resp-bytes-async"
            {
                101
            } else {
                2
            };
            assert_eq!(c, ma_mong, "ca={ten} vm={vm}: exit sai, stderr={e}");
            assert!(
                o.is_empty(),
                "ca={ten} vm={vm}: không được in stdout: {o:?}"
            );
            assert!(
                e.contains("VS0604") && e.contains("cap[Net]"),
                "ca={ten} vm={vm}: thiếu VS0604/cap[Net]: {e}"
            );
            // Async bọc thêm VS0506 (exit 101) nhưng vẫn giữ mã gốc VS0604 + cap[Net].
            if ten == "async-http"
                || ten == "http-request-bytes-async"
                || ten == "http-get-resp-bytes-async"
            {
                assert!(e.contains("VS0506"), "ca={ten} vm={vm}: thiếu VS0506: {e}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Cap hẹp cho một host không nới sang host/đích khác; cap khớp host cho đi tới lỗi mạng dữ liệu.
#[test]
fn st1437_cap_hep_chan_host_va_dich_khac() {
    let d = tam("narrow");
    let pi = ghi(
        &d,
        "http-wrong-host",
        "use std/http\nfn main(mang: cap[Net] @ \"api.example.com\"):\n    match http.get_timeout(\"http://127.0.0.1:1/\", 50):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
    );
    let pu = ghi(
        &d,
        "udp-wrong-dest",
        "use std/net\nfn main(mang: cap[Net] @ \"127.0.0.1\"):\n    match net.udp_bind(\"127.0.0.1:0\"):\n        Ok(h):\n            match net.udp_send_to(h, \"127.0.0.2:9\", \"x\"):\n                Ok(_): print(\"ok\")\n                Err(_): print(\"err\")\n        Err(_): print(\"binderr\")\n",
    );
    let pd = ghi(
        &d,
        "dns-wrong-host",
        "use std/net\nfn main(mang: cap[Net] @ \"localhost\"):\n    match net.resolve(\"127.0.0.1\"):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
    );
    let pl = ghi(
        &d,
        "listen-wrong-host",
        "use std/http\nfn main(mang: cap[Net] @ \"api.example.com\"):\n    match http.serve_once(\"127.0.0.1:0\", req => http.resp(200, {}, \"ok\")):\n        Ok(_): print(\"ok\")\n        Err(_): print(\"err\")\n",
    );
    for (ten, p) in [
        ("http-wrong-host", &pi),
        ("udp-wrong-dest", &pu),
        ("dns-wrong-host", &pd),
        ("listen-wrong-host", &pl),
    ] {
        for vm in [false, true] {
            let (c, o, e) = chay(p, vm, true);
            assert_eq!(c, 2, "ca={ten} vm={vm}: phải exit 2, stderr={e}");
            assert!(o.is_empty(), "ca={ten} vm={vm}: stdout={o:?}");
            assert!(
                e.contains("VS0604") && e.contains("cap[Net]"),
                "ca={ten} vm={vm}: {e}"
            );
        }
    }
    // Đối chứng dương: cap khớp host ⇒ không bị VS0604; đi tới lỗi mạng dữ liệu (cổng đóng).
    let pok = ghi(
        &d,
        "http-right-host",
        "use std/http\nfn main(mang: cap[Net] @ \"127.0.0.1\"):\n    let _ = mang\n    match http.get_timeout(\"http://127.0.0.1:1/\", 50):\n        Ok(_): print(\"ok\")\n        Err(e): print(\"err|\" + e.kind)\n",
    );
    for vm in [false, true] {
        let (c, o, e) = chay(&pok, vm, true);
        assert_eq!(c, 0, "vm={vm}: stderr={e}");
        assert_eq!(o, "err|network\n", "vm={vm}: stdout={o:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
