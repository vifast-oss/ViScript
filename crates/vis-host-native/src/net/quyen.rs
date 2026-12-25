// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VS3-4a/4b (VD-271)** — cầu `cap[Net]` cho mọi thao tác mạng của CLI + parser `host:port`.
//!
//! Tách khỏi `quyen.rs` (R1 ≤ 1500 dòng) nhưng vẫn là một phần của cùng cơ chế quyền: `NetGuard`
//! kiểm `cap[Net]` **trước** khi gọi host thật, kể cả `connect_tls`, `connect_http` và `tra_http`.
//! `host_cua` chuẩn hoá `[::1]:443`, `[::1]`, `::1` về cùng một host `::1` để so với `cap[Net]`;
//! **không** tự coi `::1` là loopback (không nới quyền).

use vis_core::host::NetHost;

use crate::quyen::Quyen;

/// Bọc `NetHost` để kiểm `cap[Net]`.
pub struct NetGuard<'a> {
    pub trong: &'a mut dyn NetHost,
    pub quyen: &'a Quyen,
}

impl NetHost for NetGuard<'_> {
    fn connect(&mut self, dia_chi: &str, timeout_ms: u64) -> Result<String, String> {
        self.quyen.kiem_net(dia_chi)?;
        self.trong.connect(dia_chi, timeout_ms)
    }
    /// **VS3-4a (VD-271)**: TLS dùng cùng cổng `cap[Net]` trên `host:port` như TCP trần.
    fn connect_tls(&mut self, dia_chi: &str, timeout_ms: u64) -> Result<String, String> {
        self.quyen.kiem_net(dia_chi)?;
        self.trong.connect_tls(dia_chi, timeout_ms)
    }
    /// **VS3-1d/W1f-HTTP**: đường async tự gọi reactor nên CLI kiểm `cap[Net]` qua hook này
    /// trước khi mở kết nối; không thực hiện I/O.
    fn check_net(&mut self, dia_chi: &str) -> Result<(), String> {
        self.quyen.kiem_net(dia_chi)
    }

    /// **VS3-4b**: kể cả lấy kết nối từ pool, mỗi lần `connect_http` vẫn kiểm `cap[Net]` trên host.
    fn connect_http(
        &mut self,
        dia_chi: &str,
        tls: bool,
        cho_phep_pool: bool,
        timeout_ms: u64,
    ) -> Result<(String, bool), String> {
        self.quyen.kiem_net(dia_chi)?;
        self.trong
            .connect_http(dia_chi, tls, cho_phep_pool, timeout_ms)
    }
    /// Trả kết nối HTTP về host; không cần kiểm cap lần nữa (đã kiểm lúc mở).
    fn tra_http(&mut self, tay: &str, giu_lai: bool) -> Result<(), String> {
        self.trong.tra_http(tay, giu_lai)
    }
    fn cookie_jar(&mut self) -> Option<&mut vis_core::cookie::CookieJar> {
        self.trong.cookie_jar()
    }
    /// **VS3-4b2**: HTTP/2 cũng là truy cập mạng ⇒ kiểm `cap[Net]` trước khi host mở TLS.
    #[cfg(all(feature = "http2", not(target_arch = "wasm32")))]
    fn http2_get(
        &mut self,
        dia_chi: &str,
        target: &str,
        method: &str,
        headers: &[(String, String)],
        timeout_ms: u64,
    ) -> Result<Option<vis_core::host::KetQuaHttp2>, String> {
        self.quyen.kiem_net(dia_chi)?;
        self.trong
            .http2_get(dia_chi, target, method, headers, timeout_ms)
    }
    #[cfg(all(feature = "http2", not(target_arch = "wasm32")))]
    fn http2_request(
        &mut self,
        dia_chi: &str,
        target: &str,
        method: &str,
        headers: &[(String, String)],
        body: &[u8],
        timeout_ms: u64,
    ) -> Result<Option<vis_core::host::KetQuaHttp2>, String> {
        self.quyen.kiem_net(dia_chi)?;
        self.trong
            .http2_request(dia_chi, target, method, headers, body, timeout_ms)
    }
    fn listen(&mut self, dia_chi: &str) -> Result<String, String> {
        self.quyen.kiem_net(dia_chi)?;
        self.trong.listen(dia_chi)
    }
    fn local_addr(&mut self, tay: &str) -> Result<String, String> {
        self.trong.local_addr(tay)
    }
    fn accept(&mut self, tay: &str, timeout_ms: u64) -> Result<String, String> {
        self.trong.accept(tay, timeout_ms)
    }
    fn read(&mut self, tay: &str, toi_da: usize, timeout_ms: u64) -> Result<Vec<u8>, String> {
        self.trong.read(tay, toi_da, timeout_ms)
    }
    fn write(&mut self, tay: &str, du_lieu: &[u8]) -> Result<(), String> {
        self.trong.write(tay, du_lieu)
    }
    /// **ST-842 (ADR-020)** — forward lát không chờ; cap đã kiểm lúc `listen`/`connect`.
    fn thu_accept(&mut self, tay: &str) -> Result<Option<String>, String> {
        self.trong.thu_accept(tay)
    }
    fn thu_doc(&mut self, tay: &str, toi_da: usize) -> vis_core::host::KetQuaThuDoc {
        self.trong.thu_doc(tay, toi_da)
    }
    fn thu_ghi(&mut self, tay: &str, du_lieu: &[u8]) -> Result<usize, String> {
        self.trong.thu_ghi(tay, du_lieu)
    }
    fn close(&mut self, tay: &str) -> Result<(), String> {
        self.trong.close(tay)
    }
    /// **ST-1379**: bind UDP là truy cập mạng ⇒ kiểm `cap[Net]` trên địa chỉ bind.
    fn udp_bind(&mut self, dia_chi: &str) -> Result<String, String> {
        self.quyen.kiem_net(dia_chi)?;
        self.trong.udp_bind(dia_chi)
    }
    fn udp_local_addr(&mut self, tay: &str) -> Result<String, String> {
        self.trong.udp_local_addr(tay)
    }
    /// **ST-1379**: mỗi lần gửi UDP kiểm `cap[Net]` cho **đích** — không gửi tới đích ngoài cap.
    fn udp_send_to(&mut self, tay: &str, dia_chi: &str, du_lieu: &[u8]) -> Result<usize, String> {
        self.quyen.kiem_net(dia_chi)?;
        self.trong.udp_send_to(tay, dia_chi, du_lieu)
    }
    fn udp_recv_from(
        &mut self,
        tay: &str,
        toi_da: usize,
        timeout_ms: u64,
    ) -> Result<(Vec<u8>, String), String> {
        self.trong.udp_recv_from(tay, toi_da, timeout_ms)
    }
    fn udp_close(&mut self, tay: &str) -> Result<(), String> {
        self.trong.udp_close(tay)
    }
    /// **ST-1379**: DNS resolve là truy cập mạng ⇒ kiểm `cap[Net]` cho `host` trước khi phân giải.
    fn resolve(&mut self, host: &str) -> Result<Vec<String>, String> {
        self.quyen.kiem_net(host)?;
        self.trong.resolve(host)
    }
    fn ghi_nhat_ky(&mut self, dong: &str) {
        self.trong.ghi_nhat_ky(dong);
    }
}

/// Lấy **host** thuần từ `host`, `host:port`, `[IPv6]`, `[IPv6]:port` — không cấp quyền, chỉ tách.
///
/// - `[::1]:443` / `[::1]` → `::1`
/// - `::1` (IPv6 trần, không cổng) → `::1`
/// - `example.com:443` → `example.com`
/// - chuỗi hỏng `[::1` → giữ nguyên (không khớp cap để tránh đoán sai).
pub(crate) fn host_cua(dia_chi: &str) -> &str {
    let s = dia_chi.trim();
    if let Some(rest) = s.strip_prefix('[') {
        return match rest.split_once(']') {
            Some((host, _)) => host,
            None => s,
        };
    }
    if s.matches(':').count() == 1 {
        if let Some((host, _)) = s.rsplit_once(':') {
            return host;
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::{host_cua, NetGuard};
    use crate::quyen::{Quyen, QuyenCap};
    use std::path::PathBuf;
    use vis_core::host::NetHost;

    fn quyen_co_net(roots: &[&str]) -> Quyen {
        Quyen {
            moc: roots
                .iter()
                .enumerate()
                .map(|(i, root)| QuyenCap {
                    pos: i as u32,
                    kind: "Net".to_string(),
                    root: (*root).to_string(),
                    write: false,
                    allow: Vec::new(),
                })
                .collect(),
            bat: true,
            siet: true,
            audit: false,
            goc: PathBuf::new(),
            allow_proc: None,
        }
    }

    #[test]
    fn host_cua_tach_dung_ipv4_ipv6_va_cong() {
        assert_eq!(host_cua("127.0.0.1:8080"), "127.0.0.1");
        assert_eq!(host_cua("localhost"), "localhost");
        assert_eq!(host_cua("[::1]:443"), "::1");
        assert_eq!(host_cua("[::1]"), "::1");
        assert_eq!(host_cua("::1"), "::1");
        assert_eq!(host_cua("example.com:443"), "example.com");
        assert_eq!(host_cua("[::1"), "[::1");
    }

    /// **VS3-4b**: `cap[Net]` khai `::1`/`[::1]` phải khớp `[::1]:443` và `::1`; **không** nới
    /// quyền: không có cap thì IPv6 vẫn bị từ chối (không tự coi là loopback).
    #[test]
    fn kiem_net_khop_cap_ipv6_va_khong_noi_quyen() {
        let q = quyen_co_net(&["::1"]);
        assert!(
            q.kiem_net("[::1]:443").is_ok(),
            "cap ::1 phải khớp [::1]:443"
        );
        assert!(q.kiem_net("::1").is_ok(), "cap ::1 phải khớp ::1");
        assert!(q.kiem_net("[::1]").is_ok(), "cap ::1 phải khớp [::1]");
        assert!(
            q.kiem_net("[::2]:443").is_err(),
            "host khác cap phải bị từ chối"
        );

        let q = quyen_co_net(&["[::1]"]);
        assert!(q.kiem_net("[::1]:443").is_ok(), "cap [::1] phải chuẩn hoá");

        let q = quyen_co_net(&[]);
        assert!(
            q.kiem_net("[::1]:443").is_err(),
            "không có cap Net thì IPv6 không được tự cho qua"
        );
        assert!(
            q.kiem_net("127.0.0.1:80").is_err(),
            "không có cap Net thì IPv4 cũng không được tự cho qua"
        );
    }

    /// **ST-935 (F3)**: cap host cụ thể không tự mở loopback; cap trần chỉ mở loopback.
    #[test]
    fn kiem_net_cap_cu_the_khong_tu_mo_loopback() {
        let q = quyen_co_net(&["api.example.com"]);
        assert!(q.kiem_net("api.example.com:443").is_ok());
        assert!(q.kiem_net("127.0.0.1:8080").is_err());
        assert!(q.kiem_net("localhost:9999").is_err());
        assert!(q.kiem_net("[::1]:443").is_err());

        let q = quyen_co_net(&[""]); // cap trần
        assert!(q.kiem_net("localhost:9999").is_ok());
        assert!(q.kiem_net("127.0.0.1:8080").is_ok());
        assert!(q.kiem_net("[::1]:443").is_ok());
        assert!(q.kiem_net("api.example.com:443").is_err());

        let q = quyen_co_net(&["127.0.0.1"]);
        assert!(q.kiem_net("127.0.0.1:65000").is_ok());
        assert!(q.kiem_net("127.0.0.2:80").is_err());
        assert!(q.kiem_net("localhost:80").is_err());

        // F11: chuẩn hoá hoa/thường + chấm cuối.
        let q = quyen_co_net(&["API.Example.COM."]);
        assert!(q.kiem_net("api.example.com:443").is_ok());
        let q = quyen_co_net(&["localhost"]);
        assert!(q.kiem_net("LOCALHOST:9").is_ok());
    }

    /// `NetGuard` chuyển tiếp `connect_tls` + `connect_http`/`tra_http` (thêm ở VS3-4b) qua cùng
    /// một lần kiểm cap; ca này khoá việc guard không bỏ qua cap với TLS.
    #[test]
    fn net_guard_kiem_cap_truoc_khi_connect() {
        struct Gia;
        impl NetHost for Gia {
            fn connect(&mut self, _: &str, _: u64) -> Result<String, String> {
                Ok("C1".to_string())
            }
            fn connect_tls(&mut self, _: &str, _: u64) -> Result<String, String> {
                Ok("C2".to_string())
            }
            fn listen(&mut self, _: &str) -> Result<String, String> {
                Ok("L1".to_string())
            }
            fn local_addr(&mut self, _: &str) -> Result<String, String> {
                Ok("127.0.0.1:1".to_string())
            }
            fn accept(&mut self, _: &str, _: u64) -> Result<String, String> {
                Ok("C3".to_string())
            }
            fn read(&mut self, _: &str, _: usize, _: u64) -> Result<Vec<u8>, String> {
                Ok(Vec::new())
            }
            fn write(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
                Ok(())
            }
            fn close(&mut self, _: &str) -> Result<(), String> {
                Ok(())
            }
        }
        let q = quyen_co_net(&["::1"]);
        let mut trong = Gia;
        let mut g = NetGuard {
            trong: &mut trong,
            quyen: &q,
        };
        assert_eq!(g.connect_tls("[::1]:443", 10).unwrap(), "C2");
        assert!(g.connect_tls("[::2]:443", 10).is_err());
        assert_eq!(g.connect("[::1]:80", 10).unwrap(), "C1");
        let (tay, tai_su_dung) = g.connect_http("[::1]:443", true, true, 10).unwrap();
        assert_eq!(tay, "C2");
        assert!(!tai_su_dung, "host giả không có pool");
        assert!(g.connect_http("[::2]:443", true, true, 10).is_err());
        assert!(g.tra_http("C2", true).is_ok());
    }

    /// **ST-1379**: `NetGuard` kiểm `cap[Net]` cho `udp_bind`/`udp_send_to`/`resolve`; handle UDP
    /// đã bind/đóng chỉ đi qua guard, còn strict-caps không có cap thì từ chối cả bind lẫn DNS.
    #[test]
    fn net_guard_kiem_cap_udp_va_dns() {
        use vis_core::host::DAU_QUYEN;
        #[derive(Default)]
        struct GiaUdp {
            goi: Vec<String>,
        }
        impl NetHost for GiaUdp {
            fn connect(&mut self, _: &str, _: u64) -> Result<String, String> {
                Err("unused".into())
            }
            fn listen(&mut self, _: &str) -> Result<String, String> {
                Err("unused".into())
            }
            fn local_addr(&mut self, _: &str) -> Result<String, String> {
                Err("unused".into())
            }
            fn accept(&mut self, _: &str, _: u64) -> Result<String, String> {
                Err("unused".into())
            }
            fn read(&mut self, _: &str, _: usize, _: u64) -> Result<Vec<u8>, String> {
                Err("unused".into())
            }
            fn write(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
                Err("unused".into())
            }
            fn close(&mut self, _: &str) -> Result<(), String> {
                Err("unused".into())
            }
            fn udp_bind(&mut self, d: &str) -> Result<String, String> {
                self.goi.push(format!("bind:{d}"));
                Ok("U1".into())
            }
            fn udp_local_addr(&mut self, t: &str) -> Result<String, String> {
                self.goi.push(format!("local:{t}"));
                Ok("127.0.0.1:1234".into())
            }
            fn udp_send_to(&mut self, t: &str, d: &str, du: &[u8]) -> Result<usize, String> {
                self.goi.push(format!("send:{t}:{d}:{}", du.len()));
                Ok(du.len())
            }
            fn udp_recv_from(
                &mut self,
                t: &str,
                n: usize,
                _: u64,
            ) -> Result<(Vec<u8>, String), String> {
                self.goi.push(format!("recv:{t}:{n}"));
                Ok((b"ok".to_vec(), "127.0.0.1:9".into()))
            }
            fn udp_close(&mut self, t: &str) -> Result<(), String> {
                self.goi.push(format!("close:{t}"));
                Ok(())
            }
            fn resolve(&mut self, h: &str) -> Result<Vec<String>, String> {
                self.goi.push(format!("resolve:{h}"));
                Ok(vec!["127.0.0.1".into()])
            }
        }

        let q = quyen_co_net(&["127.0.0.1"]);
        let mut trong = GiaUdp::default();
        let mut g = NetGuard {
            trong: &mut trong,
            quyen: &q,
        };
        assert_eq!(g.udp_bind("127.0.0.1:0").unwrap(), "U1");
        let e = g.udp_bind("10.0.0.1:0").unwrap_err();
        assert!(e.starts_with(DAU_QUYEN) && e.contains("cap[Net]"), "{e}");
        assert_eq!(g.udp_local_addr("U1").unwrap(), "127.0.0.1:1234");
        assert_eq!(g.udp_send_to("U1", "127.0.0.1:9", b"ab").unwrap(), 2);
        let e = g.udp_send_to("U1", "10.0.0.1:9", b"ab").unwrap_err();
        assert!(e.starts_with(DAU_QUYEN) && e.contains("cap[Net]"), "{e}");
        assert_eq!(
            g.udp_recv_from("U1", 8, 1).unwrap(),
            (b"ok".to_vec(), "127.0.0.1:9".into())
        );
        g.udp_close("U1").unwrap();
        assert_eq!(g.resolve("127.0.0.1").unwrap(), vec!["127.0.0.1"]);
        let e = g.resolve("example.com").unwrap_err();
        assert!(e.starts_with(DAU_QUYEN) && e.contains("cap[Net]"), "{e}");
        // Cap cụ thể 127.0.0.1 không tự mở "localhost" (ST-935).
        assert!(g.resolve("localhost").is_err());

        // Strict caps không khai cap nào: chặn cả UDP lẫn DNS bằng VS0604.
        let q0 = quyen_co_net(&[]);
        let mut trong0 = GiaUdp::default();
        let mut g0 = NetGuard {
            trong: &mut trong0,
            quyen: &q0,
        };
        let e = g0.udp_bind("127.0.0.1:0").unwrap_err();
        assert!(e.starts_with(DAU_QUYEN) && e.contains("VS0604"), "{e}");
        let e = g0.resolve("127.0.0.1").unwrap_err();
        assert!(e.starts_with(DAU_QUYEN) && e.contains("cap[Net]"), "{e}");
    }
}
