// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1379 (ADR-039, 0.13-5b)** — UDP + DNS thật cho host native (`Net` sync và `AsyncNet`).
//!
//! Handle UDP mờ `"U<n>"`. `recv_from` cắt datagram theo `max_bytes` (phần dư bị OS bỏ, đúng
//! ngữ nghĩa UDP); `timeout_ms = 0` ⇒ chặn, còn lại đặt `read_timeout` hữu hạn. `send_to` có trần
//! payload 65 507 byte (IPv4) để báo lỗi dữ liệu sớm thay vì để OS trả theo nền. DNS không panic:
//! IP literal trả một phần tử; tên miền dùng `to_socket_addrs` cổng 0, lọc trùng và sắp ổn định
//! (IPv4 trước rồi theo chuỗi). Không có OS/cap trong module này — `NetGuard` kiểm `cap[Net]`.

use std::net::{IpAddr, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use super::dia_chi::{dia_chi_nghe, la_het_gio};

/// Trần payload UDP IPv4 (`65 535 - 20 - 8`). IPv6 nhỏ hơn 7 byte nhưng OS vẫn từ chối gói lớn.
pub(crate) const UDP_TOI_DA: usize = 65_507;

/// Sổ handle UDP dùng chung cho `Net` (sync) và `AsyncNet` (async proxy).
pub(crate) struct UdpKho {
    ds: Vec<(String, UdpSocket)>,
    tiep: u32,
}

impl UdpKho {
    pub(crate) fn moi() -> Self {
        Self {
            ds: Vec::new(),
            tiep: 0,
        }
    }

    pub(crate) fn bind(&mut self, dia_chi: &str) -> Result<String, String> {
        let ds = dia_chi_nghe(dia_chi)?;
        let mut loi_cuoi: Option<(std::net::SocketAddr, std::io::Error)> = None;
        for addr in ds {
            match UdpSocket::bind(addr) {
                Ok(s) => {
                    self.tiep += 1;
                    let tay = format!("U{}", self.tiep);
                    self.ds.push((tay.clone(), s));
                    return Ok(tay);
                }
                Err(e) => loi_cuoi = Some((addr, e)),
            }
        }
        let (addr, e) =
            loi_cuoi.ok_or_else(|| format!("địa chỉ `{dia_chi}` không có kết quả phân giải"))?;
        Err(if e.kind() == std::io::ErrorKind::AddrInUse {
            format!("cổng UDP `{dia_chi}` đang bận (đã có tiến trình bind)")
        } else {
            format!("lỗi bind UDP trên `{dia_chi}` ({addr}): {e}")
        })
    }

    fn tim_mut(&mut self, tay: &str) -> Result<&mut UdpSocket, String> {
        self.ds
            .iter_mut()
            .find(|(t, _)| t == tay)
            .map(|(_, s)| s)
            .ok_or_else(|| format!("tay UDP `{tay}` không tồn tại (chưa bind hoặc đã `udp_close`)"))
    }

    pub(crate) fn local_addr(&mut self, tay: &str) -> Result<String, String> {
        let s = self.tim_mut(tay)?;
        s.local_addr()
            .map(|a| a.to_string())
            .map_err(|e| format!("không lấy được địa chỉ local của `{tay}`: {e}"))
    }

    pub(crate) fn send_to(
        &mut self,
        tay: &str,
        dia_chi: &str,
        du_lieu: &[u8],
    ) -> Result<usize, String> {
        if du_lieu.len() > UDP_TOI_DA {
            return Err(format!(
                "gói UDP {} byte vượt trần {} byte",
                du_lieu.len(),
                UDP_TOI_DA
            ));
        }
        let ds = dia_chi_nghe(dia_chi)?;
        let s = self.tim_mut(tay)?;
        let _ = s.set_write_timeout(Some(Duration::from_millis(5_000)));
        let mut loi_cuoi: Option<(std::net::SocketAddr, std::io::Error)> = None;
        for addr in ds {
            match s.send_to(du_lieu, addr) {
                Ok(n) => return Ok(n),
                Err(e) => loi_cuoi = Some((addr, e)),
            }
        }
        let (addr, e) = loi_cuoi.ok_or_else(|| "không có địa chỉ đích để gửi UDP".to_string())?;
        Err(if la_het_gio(&e) {
            format!("quá thời gian gửi UDP tới `{dia_chi}`")
        } else {
            format!("lỗi gửi UDP tới `{dia_chi}` ({addr}): {e}")
        })
    }

    pub(crate) fn recv_from(
        &mut self,
        tay: &str,
        toi_da: usize,
        timeout_ms: u64,
    ) -> Result<(Vec<u8>, String), String> {
        if toi_da == 0 || toi_da > UDP_TOI_DA {
            return Err(format!(
                "`udp_recv_from`: max_bytes phải trong 1..={}, được {toi_da}",
                UDP_TOI_DA
            ));
        }
        let s = self.tim_mut(tay)?;
        let han = if timeout_ms == 0 {
            None
        } else {
            Some(Instant::now() + Duration::from_millis(timeout_ms))
        };
        // **ST-1379/Windows**: cấp buffer đủ chứa datagram UDP tối đa (65 535 B) rồi cắt
        // theo `toi_da`, thay vì cấp đúng `toi_da`. Trên Winsock, `recv_from` với buffer nhỏ
        // hơn datagram trả WSAEMSGSIZE (10040) thay vì trả phần đầu như POSIX; đọc đủ rồi
        // tự cắt giữ cùng ngữ nghĩa "phần dư bị bỏ" trên mọi nền tảng.
        const UDP_BUF_TOI_DA: usize = 65_535;
        let mut buf = vec![0u8; UDP_BUF_TOI_DA];
        loop {
            if let Some(h) = han {
                let Some(con) = h
                    .checked_duration_since(Instant::now())
                    .filter(|d| !d.is_zero())
                else {
                    return Err(format!(
                        "quá thời gian chờ dữ liệu UDP từ `{tay}` sau {timeout_ms} ms"
                    ));
                };
                s.set_read_timeout(Some(con))
                    .map_err(|e| format!("không đặt được timeout đọc UDP cho `{tay}`: {e}"))?;
            } else {
                s.set_read_timeout(None)
                    .map_err(|e| format!("không bỏ được timeout đọc UDP cho `{tay}`: {e}"))?;
            }
            match s.recv_from(&mut buf) {
                Ok((n, from)) => {
                    buf.truncate(n.min(toi_da));
                    return Ok((buf, from.to_string()));
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) if la_het_gio(&e) => {
                    return Err(format!(
                        "quá thời gian chờ dữ liệu UDP từ `{tay}` sau {timeout_ms} ms"
                    ))
                }
                Err(e) => return Err(format!("lỗi nhận UDP trên `{tay}`: {e}")),
            }
        }
    }

    /// Bỏ handle nếu có; trả `true` khi thực sự đóng (dùng cho `net.close` hợp nhất).
    pub(crate) fn xoa(&mut self, tay: &str) -> bool {
        if let Some(i) = self.ds.iter().position(|(t, _)| t == tay) {
            self.ds.remove(i);
            true
        } else {
            false
        }
    }

    pub(crate) fn close(&mut self, tay: &str) -> Result<(), String> {
        if self.xoa(tay) {
            Ok(())
        } else {
            Err(format!(
                "tay UDP `{tay}` không tồn tại (chưa bind hoặc đã `udp_close`)"
            ))
        }
    }
}

/// **ST-1379** — phân giải `host` thành danh sách IP dạng chuỗi: IP literal ⇒ 1 phần tử; tên
/// miền ⇒ `to_socket_addrs((host, 0))`, lọc trùng, sắp ổn định IPv4 trước rồi theo chuỗi.
pub(crate) fn phan_giai_dns(host: &str) -> Result<Vec<String>, String> {
    let h = host.trim();
    if h.is_empty() {
        return Err("tên miền rỗng".to_string());
    }
    if h.chars().any(|c| c.is_whitespace() || c == '\0') {
        return Err(format!("tên miền `{host}` không hợp lệ"));
    }
    // Chấp nhận IP literal (kể cả IPv6 trần hoặc bọc `[...]`).
    let trong_ngoac = h
        .strip_prefix('[')
        .and_then(|r| r.strip_suffix(']'))
        .unwrap_or(h);
    if let Ok(ip) = trong_ngoac.parse::<IpAddr>() {
        return Ok(vec![ip.to_string()]);
    }
    if h.contains(':') {
        return Err(format!(
            "`resolve` chỉ nhận hostname hoặc IP literal, không kèm cổng: `{host}`"
        ));
    }
    let mut ips: Vec<String> = Vec::new();
    let ds = (h, 0u16)
        .to_socket_addrs()
        .map_err(|e| format!("không phân giải được `{host}`: {e}"))?;
    for a in ds {
        let s = a.ip().to_string();
        if !ips.contains(&s) {
            ips.push(s);
        }
    }
    if ips.is_empty() {
        return Err(format!("không phân giải được `{host}`"));
    }
    ips.sort_by(|a, b| {
        let a4 = a.parse::<IpAddr>().map(|ip| ip.is_ipv4()).unwrap_or(false);
        let b4 = b.parse::<IpAddr>().map(|ip| ip.is_ipv4()).unwrap_or(false);
        b4.cmp(&a4).then_with(|| a.cmp(b))
    });
    Ok(ips)
}

#[cfg(test)]
mod tests {
    use super::phan_giai_dns;

    #[test]
    fn dns_ip_literal_va_rong_sai() {
        assert_eq!(phan_giai_dns("127.0.0.1").unwrap(), vec!["127.0.0.1"]);
        assert_eq!(phan_giai_dns("::1").unwrap(), vec!["::1"]);
        assert_eq!(phan_giai_dns("[::1]").unwrap(), vec!["::1"]);
        assert!(phan_giai_dns("").is_err());
        assert!(phan_giai_dns("   ").is_err());
        assert!(phan_giai_dns("bad host").is_err());
        assert!(phan_giai_dns("localhost:80").is_err());
        assert!(phan_giai_dns("a\0b").is_err());
    }
}
