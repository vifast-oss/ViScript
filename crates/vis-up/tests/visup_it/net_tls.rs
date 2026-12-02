// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-406b** — TLS loopback thật cho `vis_up::net::get` (feature `net-sig`).

#[cfg(feature = "net-sig")]
mod tls_test {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    const CERT_LOCALHOST: &[u8] =
        include_bytes!("../../../../test/fixtures/vs3_tls/localhost.cert.der");
    const KEY_LOCALHOST: &[u8] =
        include_bytes!("../../../../test/fixtures/vs3_tls/localhost.key.der");

    fn der_to_pem(der: &[u8]) -> String {
        const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut b64 = String::new();
        let mut i = 0;
        while i + 3 <= der.len() {
            let n = ((der[i] as u32) << 16) | ((der[i + 1] as u32) << 8) | (der[i + 2] as u32);
            b64.push(B64[((n >> 18) & 63) as usize] as char);
            b64.push(B64[((n >> 12) & 63) as usize] as char);
            b64.push(B64[((n >> 6) & 63) as usize] as char);
            b64.push(B64[(n & 63) as usize] as char);
            i += 3;
        }
        let rem = der.len() - i;
        if rem == 1 {
            let n = (der[i] as u32) << 16;
            b64.push(B64[((n >> 18) & 63) as usize] as char);
            b64.push(B64[((n >> 12) & 63) as usize] as char);
            b64.push('=');
            b64.push('=');
        } else if rem == 2 {
            let n = ((der[i] as u32) << 16) | ((der[i + 1] as u32) << 8);
            b64.push(B64[((n >> 18) & 63) as usize] as char);
            b64.push(B64[((n >> 12) & 63) as usize] as char);
            b64.push(B64[((n >> 6) & 63) as usize] as char);
            b64.push('=');
        }
        let mut out = String::from("-----BEGIN CERTIFICATE-----\n");
        for (idx, ch) in b64.chars().enumerate() {
            if (idx + 1).is_multiple_of(64) {
                out.push('\n');
            }
            out.push(ch);
        }
        if !b64.is_empty() && !b64.len().is_multiple_of(64) {
            out.push('\n');
        }
        out.push_str("-----END CERTIFICATE-----\n");
        out
    }

    fn tls_server_n(response: Vec<u8>, n: usize) -> (String, std::thread::JoinHandle<()>) {
        let cert = rustls::pki_types::CertificateDer::from(CERT_LOCALHOST.to_vec());
        let key = rustls::pki_types::PrivateKeyDer::Pkcs8(
            rustls::pki_types::PrivatePkcs8KeyDer::from(KEY_LOCALHOST.to_vec()),
        );
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cfg = Arc::new(
            rustls::ServerConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("tls versions")
                .with_no_client_auth()
                .with_single_cert(vec![cert], key)
                .expect("cert"),
        );
        let l = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = l.local_addr().unwrap().to_string();
        let h = std::thread::spawn(move || {
            for _ in 0..n {
                let Ok((tcp, _)) = l.accept() else {
                    break;
                };
                let _ = tcp.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let cfg2 = Arc::clone(&cfg);
                let resp2 = response.clone();
                let conn = match rustls::ServerConnection::new(cfg2) {
                    Ok(c) => c,
                    Err(_) => continue,
                };
                let mut tls = rustls::StreamOwned::new(conn, tcp);
                let mut req = [0u8; 4096];
                let _ = tls.read(&mut req);
                let _ = tls.write_all(&resp2);
                tls.conn.send_close_notify();
                let _ = tls.flush();
            }
        });
        (addr, h)
    }

    #[test]
    fn https_tls_that_voi_ca_tin_cay_va_tu_choi_ca_la() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let body = b"{\"version\":\"1.4.0\",\"channel\":\"stable\"}";
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            std::str::from_utf8(body).unwrap()
        )
        .into_bytes();
        let (addr, h) = tls_server_n(resp, 2);
        let url = format!("https://{addr}/channel-stable.json");

        std::env::remove_var("VISUP_CA_CERT");
        let err = vis_up::net::get(&url).expect_err("phải từ chối TLS khi không tin CA");
        let em = err.to_ascii_lowercase();
        assert!(
            em.contains("tls") || em.contains("certificate") || em.contains("unknownissuer"),
            "lỗi phải liên quan TLS/cert: {err}"
        );

        let ca_pem = der_to_pem(CERT_LOCALHOST);
        let ca_path = std::env::temp_dir().join(format!(
            "visup-ca-{}-{}.pem",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(&ca_path, ca_pem.as_bytes()).unwrap();
        std::env::set_var("VISUP_CA_CERT", &ca_path);
        let r = vis_up::net::get(&url).expect("phải thành công khi tin CA");
        std::env::remove_var("VISUP_CA_CERT");
        let _ = std::fs::remove_file(&ca_path);
        h.join().unwrap();
        assert_eq!(r.status, 200);
        // vis_up::net::parse_json
        let j = vis_up::net::parse_json(std::str::from_utf8(&r.body).unwrap()).expect("parse");
        let ver = j
            .as_obj()
            .and_then(|o| o.get("version"))
            .and_then(|v| v.as_str())
            .unwrap();
        assert_eq!(ver, "1.4.0");
        let ch = j
            .as_obj()
            .and_then(|o| o.get("channel"))
            .and_then(|v| v.as_str())
            .unwrap();
        assert_eq!(ch, "stable");
    }

    #[test]
    fn https_redirect_ha_cap_sang_http_bi_chan_tren_tls_that() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let resp = b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/evil\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec();
        let (addr, h) = tls_server_n(resp, 1);
        let url = format!("https://{addr}/redirect");

        let ca_pem = der_to_pem(CERT_LOCALHOST);
        let ca_path = std::env::temp_dir().join(format!(
            "visup-ca-redir-{}-{}.pem",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(&ca_path, ca_pem.as_bytes()).unwrap();
        std::env::set_var("VISUP_CA_CERT", &ca_path);
        let err = vis_up::net::get(&url).expect_err("redirect hạ cấp phải bị chặn");
        std::env::remove_var("VISUP_CA_CERT");
        let _ = std::fs::remove_file(&ca_path);
        h.join().unwrap();
        assert!(
            err.contains("hạ cấp") || err.contains("https -> http") || err.contains("https->http"),
            "lỗi phải nêu hạ cấp: {err}"
        );
    }
}
