// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — tách địa chỉ/loopback/timeout socket tách cơ cấu từ `net.rs`.
use super::*;
pub(super) fn tach_dia_chi(dia_chi: &str) -> Result<(&str, u16), String> {
    let (host, cong) = if let Some(rest) = dia_chi.strip_prefix('[') {
        let (h, sau) = rest
            .split_once(']')
            .ok_or_else(|| format!("địa chỉ IPv6 `{dia_chi}` thiếu `]`"))?;
        let c = sau
            .strip_prefix(':')
            .ok_or_else(|| format!("địa chỉ `{dia_chi}` phải có dạng `host:port`"))?;
        (h, c)
    } else {
        let (h, c) = dia_chi
            .rsplit_once(':')
            .ok_or_else(|| format!("địa chỉ `{dia_chi}` phải có dạng `host:port`"))?;
        if h.contains(':') {
            return Err(format!("địa chỉ IPv6 `{dia_chi}` phải bọc `[IPv6]:port`"));
        }
        (h, c)
    };
    if host.is_empty() {
        return Err(format!("địa chỉ `{dia_chi}` thiếu host"));
    }
    let cong = cong
        .parse::<u16>()
        .map_err(|_| format!("cổng `{cong}` không hợp lệ (0..65535)"))?;
    Ok((host, cong))
}

/// **Nghe mọi địa chỉ** (VD-867): `listen`/`http.serve` được bind `0.0.0.0`, `[::]`, IP LAN hoặc
/// hostname phân giải được; `connect` vẫn dùng [`chi_loopback`] nên `http://` ra ngoài không mở.
/// Trả **mọi** địa chỉ để caller thử lần lượt; ưu tiên IPv4 để `localhost` không chờ `::1`.
pub(super) fn dia_chi_nghe(dia_chi: &str) -> Result<Vec<SocketAddr>, String> {
    // `tach_dia_chi` kiểm host rỗng/cổng/IPv6 thiếu `]` trước khi phân giải.
    let _ = tach_dia_chi(dia_chi)?;
    let mut ds: Vec<SocketAddr> = dia_chi
        .to_socket_addrs()
        .map_err(|e| format!("địa chỉ `{dia_chi}` không phân giải được: {e}"))?
        .collect();
    ds.sort_by_key(|a| !a.is_ipv4());
    ds.dedup();
    if ds.is_empty() {
        return Err(format!("địa chỉ `{dia_chi}` không có kết quả phân giải"));
    }
    Ok(ds)
}

/// **Chỉ loopback** (VD-100/105 (4)): host phải là `localhost`/`127.0.0.0/8`/`::1`, và **tất cả**
/// địa chỉ phân giải được cũng phải loopback. Trả **mọi** địa chỉ để caller thử lần lượt (Windows
/// thường trả `::1` trước `127.0.0.1` cho `localhost`). Dùng cho **client**; server dùng
/// [`dia_chi_nghe`] (VD-867).
pub(super) fn chi_loopback(dia_chi: &str) -> Result<Vec<SocketAddr>, String> {
    if super::ssrf::bat_guard() {
        return Err(format!(
            "SSRF guard (VIS_SSRF_GUARD): từ chối kết nối loopback tới `{dia_chi}`"
        ));
    }
    let (host, cong) = tach_dia_chi(dia_chi)?;
    let ten_loopback = host.eq_ignore_ascii_case("localhost")
        || host
            .parse::<IpAddr>()
            .map(|ip| ip.is_loopback())
            .unwrap_or(false);
    if !ten_loopback {
        return Err(format!(
            "chỉ cho phép địa chỉ loopback (`127.0.0.0/8`, `::1`, `localhost`), được `{host}`"
        ));
    }
    let mut ds: Vec<SocketAddr> = dia_chi
        .to_socket_addrs()
        .map_err(|e| format!("địa chỉ `{dia_chi}` không phân giải được: {e}"))?
        .filter(|a| a.ip().is_loopback())
        .collect();
    // Windows có thể trả `::1` trước/không trả 127 cho `localhost`; vẫn phải nối được server
    // bind `127.0.0.1` (ca release blocker). Chỉ thêm địa chỉ loopback.
    if host.eq_ignore_ascii_case("localhost") {
        let v4 = SocketAddr::from(([127, 0, 0, 1], cong));
        if !ds.contains(&v4) {
            ds.push(v4);
        }
    }
    // Ưu tiên IPv4 để Windows/`localhost` không phải chờ `::1` bị từ chối trước.
    ds.sort_by_key(|a| !a.is_ipv4());
    if ds.is_empty() {
        return Err(format!(
            "địa chỉ `{dia_chi}` không có kết quả phân giải loopback"
        ));
    }
    Ok(ds)
}

/// **Cả** `WouldBlock` (macOS) **và** `TimedOut` là **hết giờ** (VD-100 (4)).
pub(super) fn la_het_gio(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
    )
}

/// **ST-1044** — ghi trọn `du` trong một hạn monotonic duy nhất (không reset theo tiến độ);
/// mỗi vòng đặt lại timeout ghi bằng phần còn lại. Peer ngừng đọc ⇒ lỗi hết giờ, không treo.
pub(super) fn ghi_co_han(
    s: &mut Kenh,
    tay: &str,
    du: &[u8],
    timeout_ms: u64,
) -> Result<(), String> {
    let la_tls = s.la_tls();
    let han = Instant::now() + Duration::from_millis(timeout_ms.max(1));
    let con = || {
        han.checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| format!("quá thời gian ghi tới `{tay}` sau {timeout_ms} ms"))
    };
    let dinh_loi = |e: std::io::Error| {
        if la_tls {
            format!("lỗi TLS khi ghi tới `{tay}`: {e}")
        } else {
            format!("lỗi ghi tới `{tay}`: {e}")
        }
    };
    let mut off = 0;
    while off < du.len() {
        let con_d = con()?;
        s.set_write_timeout(Some(con_d))
            .map_err(|e| format!("không đặt được timeout ghi cho `{tay}`: {e}"))?;
        if la_tls {
            // `StreamOwned` có thể đọc sự kiện TLS khi đường ghi bị chặn: cùng hạn để không treo.
            s.set_read_timeout(Some(con_d))
                .map_err(|e| format!("không đặt được timeout đọc cho `{tay}`: {e}"))?;
        }
        match s.write(&du[off..]) {
            Ok(0) => {
                return Err(dinh_loi(std::io::Error::from(
                    std::io::ErrorKind::WriteZero,
                )))
            }
            Ok(n) => off += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) if la_het_gio(&e) => {
                return Err(format!("quá thời gian ghi tới `{tay}` sau {timeout_ms} ms"))
            }
            Err(e) => return Err(dinh_loi(e)),
        }
    }
    let con_d = con()?;
    s.set_write_timeout(Some(con_d))
        .map_err(|e| format!("không đặt được timeout ghi cho `{tay}`: {e}"))?;
    if la_tls {
        s.set_read_timeout(Some(con_d))
            .map_err(|e| format!("không đặt được timeout đọc cho `{tay}`: {e}"))?;
    }
    s.flush().map_err(|e| {
        if la_het_gio(&e) {
            format!("quá thời gian ghi tới `{tay}` sau {timeout_ms} ms")
        } else {
            dinh_loi(e)
        }
    })
}

/// **ST-65**: `accept` trên listener; `timeout_ms = 0` ⇒ **chặn** tới khi có kết nối; ngược lại
/// poll **non-blocking** mỗi 5 ms tới hạn (macOS trả `WouldBlock` — cùng logic ST-63).
pub(super) fn accept_tren(l: &TcpListener, timeout_ms: u64) -> Result<TcpStream, String> {
    if timeout_ms == 0 {
        let _ = l.set_nonblocking(false);
        let (s, _) = l.accept().map_err(|e| format!("lỗi `accept`: {e}"))?;
        let _ = s.set_nonblocking(false);
        return Ok(s);
    }
    let han = Instant::now() + Duration::from_millis(timeout_ms);
    l.set_nonblocking(true)
        .map_err(|e| format!("lỗi đặt non-blocking cho listener: {e}"))?;
    loop {
        match l.accept() {
            Ok((s, _)) => {
                let _ = l.set_nonblocking(false);
                let _ = s.set_nonblocking(false);
                return Ok(s);
            }
            Err(e) if la_het_gio(&e) => {
                if Instant::now() >= han {
                    let _ = l.set_nonblocking(false);
                    return Err(format!("quá thời gian chờ kết nối sau {timeout_ms} ms"));
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => {
                let _ = l.set_nonblocking(false);
                return Err(format!("lỗi `accept`: {e}"));
            }
        }
    }
}
