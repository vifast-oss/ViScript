// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1432 (0.15-2E/VD-1028)** — guard chống SSRF/DNS rebinding theo tùy chọn.
//!
//! Bật bằng `VIS_SSRF_GUARD=1` (giá trị khác rỗng/`0`/`false`/`no`/`off` cũng bật):
//! - chặn mọi địa chỉ loopback/private/link-local/unspecified/multicast/CGNAT/tài liệu,
//!   kể cả IPv4-mapped IPv6 (`::ffff:127.0.0.1`);
//! - kiểm **sau khi phân giải** và trả đúng danh sách `SocketAddr` đã duyệt để caller nối trực
//!   tiếp tới địa chỉ đó (DNS pinning; SNI/hostname vẫn giữ nguyên ở tầng TLS);
//! - nếu một tên phân giải ra **bất kỳ** địa chỉ bị chặn nào thì từ chối cả tập (chống rebinding).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Đọc giá trị env `VIS_SSRF_GUARD`; rỗng/`0`/`false`/`no`/`off` (không phân biệt hoa thường) ⇒ tắt.
pub(crate) fn bat_tu_gia_tri(v: Option<&str>) -> bool {
    match v {
        None => false,
        Some(s) => !matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "" | "0" | "false" | "no" | "off"
        ),
    }
}

/// Guard có đang bật không (đọc env mỗi lần gọi; mặc định tắt để tương thích test loopback).
pub(crate) fn bat_guard() -> bool {
    bat_tu_gia_tri(std::env::var("VIS_SSRF_GUARD").ok().as_deref())
}

fn chan_ipv4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || (o[0] == 0)
        || (o[0] == 100 && (64..=127).contains(&o[1]))
        || (o[0] == 198 && (o[1] == 18 || o[1] == 19))
        || o[0] >= 240
}

fn chan_ipv6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return chan_ipv4(v4);
    }
    let s = ip.segments();
    ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_multicast()
        || (s[0] & 0xfe00) == 0xfc00
        || (s[0] & 0xffc0) == 0xfe80
        || (s[0] == 0x2001 && s[1] == 0x0db8)
        || (s[0] == 0x0064 && s[1] == 0xff9b)
}

/// `true` nếu IP nội bộ/đặc biệt phải chặn khi guard bật.
pub(crate) fn ip_bi_chan(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => chan_ipv4(v4),
        IpAddr::V6(v6) => chan_ipv6(v6),
    }
}

/// Kiểm kết quả DNS (danh sách chuỗi IP) khi guard bật; `resolve` công khai cũng fail-closed.
pub(crate) fn loc_dns(ds: Vec<String>, host: &str, bat: bool) -> Result<Vec<String>, String> {
    if bat {
        for s in &ds {
            if let Ok(ip) = s.parse::<IpAddr>() {
                if ip_bi_chan(ip) {
                    return Err(format!(
                        "SSRF guard (VIS_SSRF_GUARD): từ chối DNS `{host}` trả địa chỉ nội bộ/bị chặn `{s}`"
                    ));
                }
            }
        }
    }
    Ok(ds)
}

/// Kiểm danh sách địa chỉ đã phân giải; trả lại nguyên danh sách để caller **ghim** kết nối.
#[cfg(feature = "tls")]
pub(crate) fn loc_dia_chi(
    ds: Vec<std::net::SocketAddr>,
    dia_chi: &str,
    bat: bool,
) -> Result<Vec<std::net::SocketAddr>, String> {
    if !bat {
        return Ok(ds);
    }
    if let Some(a) = ds.iter().find(|a| ip_bi_chan(a.ip())) {
        return Err(format!(
            "SSRF guard (VIS_SSRF_GUARD): từ chối kết nối tới địa chỉ nội bộ/bị chặn `{}` của `{dia_chi}`",
            a.ip()
        ));
    }
    Ok(ds)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "tls")]
    use std::net::SocketAddr;

    #[test]
    fn phan_loai_ip_noi_bo_va_public() {
        let blocked = [
            "127.0.0.1",
            "127.255.255.254",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "0.0.0.0",
            "100.64.0.1",
            "224.0.0.1",
            "255.255.255.255",
            "::1",
            "::",
            "fc00::1",
            "fd12:3456::1",
            "fe80::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.5",
            "::ffff:169.254.169.254",
        ];
        for s in blocked {
            let ip: IpAddr = s.parse().expect("ip");
            assert!(ip_bi_chan(ip), "phải chặn {s}");
        }
        for s in [
            "8.8.8.8",
            "1.1.1.1",
            "93.184.216.34",
            "2606:4700:4700::1111",
        ] {
            let ip: IpAddr = s.parse().expect("ip");
            assert!(!ip_bi_chan(ip), "không được chặn {s}");
        }
    }

    #[test]
    #[cfg(feature = "tls")]
    fn loc_dia_chi_tu_choi_ca_tap_khi_co_mot_ip_noi_bo() {
        let ds: Vec<SocketAddr> = vec![
            "93.184.216.34:443".parse().unwrap(),
            "127.0.0.1:443".parse().unwrap(),
        ];
        assert!(loc_dia_chi(ds.clone(), "example.com:443", false).is_ok());
        let e = loc_dia_chi(ds, "example.com:443", true).unwrap_err();
        assert!(e.contains("SSRF guard") && e.contains("127.0.0.1"), "{e}");
        let public: Vec<SocketAddr> = vec!["93.184.216.34:443".parse().unwrap()];
        assert_eq!(
            loc_dia_chi(public.clone(), "example.com:443", true).unwrap(),
            public
        );
    }

    #[test]
    fn loc_dns_chan_ip_noi_bo_va_cho_ip_public() {
        let ds = vec!["93.184.216.34".into(), "10.0.0.7".into()];
        assert!(loc_dns(ds.clone(), "example.com", false).is_ok());
        let e = loc_dns(ds, "example.com", true).unwrap_err();
        assert!(e.contains("SSRF guard") && e.contains("10.0.0.7"), "{e}");
        let ok = vec!["93.184.216.34".into(), "2606:4700:4700::1111".into()];
        assert_eq!(loc_dns(ok.clone(), "example.com", true).unwrap(), ok);
    }

    #[test]
    fn bat_tu_gia_tri_dung() {
        for off in [None, Some(""), Some("0"), Some("false"), Some(" OFF ")] {
            assert!(!bat_tu_gia_tri(off), "{off:?} phải tắt");
        }
        for on in [
            Some("1"),
            Some("true"),
            Some("on"),
            Some("yes"),
            Some("bat"),
        ] {
            assert!(bat_tu_gia_tri(on), "{on:?} phải bật");
        }
    }
}
