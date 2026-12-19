// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1379 (ADR-039, 0.13-5b)** — UDP + DNS thật trên host native, loopback không Internet.

use std::net::{IpAddr, UdpSocket};
use std::time::{Duration, Instant};

use vis_core::host::NetHost;
use vis_host_native::net::Net;

#[test]
fn udp_loopback_gui_nhan_timeout_truncate_zero() {
    let mut n = Net::moi(false);
    let a = n.udp_bind("127.0.0.1:0").expect("bind a");
    let b = n.udp_bind("127.0.0.1:0").expect("bind b");
    assert!(a.starts_with('U') && b.starts_with('U'), "{a} {b}");
    assert_ne!(a, b, "mỗi bind phải có handle riêng");
    let aa = n.udp_local_addr(&a).expect("local a");
    let bb = n.udp_local_addr(&b).expect("local b");
    assert!(aa.starts_with("127.0.0.1:"), "{aa}");
    assert!(bb.starts_with("127.0.0.1:"), "{bb}");
    assert_ne!(aa, bb, "cổng ephemeral phải khác nhau");

    // Gửi/nhận chuẩn + `from` đúng địa chỉ nguồn A.
    assert_eq!(n.udp_send_to(&a, &bb, b"xin chao").expect("send"), 8);
    let (data, from) = n.udp_recv_from(&b, 64, 1_000).expect("recv");
    assert_eq!(data, b"xin chao");
    assert_eq!(from, aa);

    // Datagram rỗng (0 byte) vẫn là một gói hợp lệ, không phải EOF.
    assert_eq!(n.udp_send_to(&a, &bb, b"").expect("send rỗng"), 0);
    let (data, from) = n.udp_recv_from(&b, 16, 1_000).expect("recv rỗng");
    assert!(data.is_empty(), "phải nhận gói rỗng: {data:?}");
    assert_eq!(from, aa);

    // Cắt theo max_bytes (phần dư bị OS bỏ, đúng ngữ nghĩa UDP).
    n.udp_send_to(&a, &bb, b"abcdefghij").expect("send 10");
    let (data, _) = n.udp_recv_from(&b, 4, 1_000).expect("recv cắt");
    assert_eq!(data, b"abcd");

    // Timeout ngắn khi không có dữ liệu: Err rõ, không treo.
    let t0 = Instant::now();
    let e = n.udp_recv_from(&b, 16, 80).expect_err("phải hết giờ");
    assert!(e.contains("quá thời gian"), "{e}");
    let dt = t0.elapsed();
    assert!(dt >= Duration::from_millis(40), "trả quá sớm: {dt:?}");
    assert!(dt < Duration::from_secs(3), "treo quá lâu: {dt:?}");

    // Biên dữ liệu.
    assert!(n.udp_recv_from(&b, 0, 10).is_err());
    assert!(n.udp_recv_from(&b, 65_508, 10).is_err());
    let to = vec![0u8; 65_508];
    assert!(n.udp_send_to(&a, &bb, &to).is_err(), "vượt trần payload");

    // Handle lạ / địa chỉ sai: Err, không panic.
    assert!(n.udp_local_addr("U999").is_err());
    assert!(n.udp_send_to("U999", &bb, b"x").is_err());
    assert!(n.udp_recv_from("U999", 10, 10).is_err());
    assert!(n.udp_close("U999").is_err());
    assert!(n.udp_bind("").is_err());
    assert!(n.udp_bind("khong-hop-le").is_err());
    assert!(n.udp_send_to(&a, "khong-hop-le", b"x").is_err());

    // Cổng đã bận ⇒ Err rõ.
    let giu = UdpSocket::bind("127.0.0.1:0").expect("bind giữ cổng");
    let dia_chi = giu.local_addr().expect("addr").to_string();
    let e = n.udp_bind(&dia_chi).expect_err("cổng bận phải lỗi");
    assert!(e.contains("bận"), "{e}");

    // Đóng rồi dùng lại ⇒ Err.
    n.udp_close(&a).expect("đóng a");
    assert!(n.udp_local_addr(&a).is_err());
    assert!(n.udp_send_to(&a, &bb, b"x").is_err());
    assert!(n.udp_close(&a).is_err());
    // `net.close` hợp nhất cũng đóng được handle UDP `U<n>`.
    n.close(&b).expect("net.close đóng b");
    assert!(n.udp_local_addr(&b).is_err());
    assert!(n.udp_close(&b).is_err());
}

#[test]
fn resolve_ip_literal_va_localhost() {
    let mut n = Net::moi(false);
    assert_eq!(n.resolve("127.0.0.1").unwrap(), vec!["127.0.0.1"]);
    assert_eq!(n.resolve("::1").unwrap(), vec!["::1"]);
    assert_eq!(n.resolve("[::1]").unwrap(), vec!["::1"]);
    let lo = n
        .resolve("localhost")
        .expect("localhost phải phân giải được");
    assert!(!lo.is_empty(), "localhost rỗng");
    assert!(
        lo.iter().all(|s| s.parse::<IpAddr>().is_ok()),
        "chỉ trả IP: {lo:?}"
    );
    let mut duy_nhat = lo.clone();
    duy_nhat.sort();
    duy_nhat.dedup();
    assert_eq!(duy_nhat.len(), lo.len(), "phải lọc trùng: {lo:?}");
    if lo.iter().any(|s| s.parse::<IpAddr>().unwrap().is_ipv4()) {
        assert!(
            lo[0].parse::<IpAddr>().unwrap().is_ipv4(),
            "phải ưu tiên IPv4: {lo:?}"
        );
    }
    for xau in ["", "   ", "bad host", "localhost:80", "a\0b"] {
        assert!(n.resolve(xau).is_err(), "phải Err với {xau:?}");
    }
}

#[cfg(any(unix, windows))]
#[test]
fn async_net_udp_va_resolve() {
    use vis_host_native::async_net::AsyncNet;
    let mut n = AsyncNet::try_new(false).expect("try_new");
    let a = n.udp_bind("127.0.0.1:0").expect("bind a");
    let b = n.udp_bind("127.0.0.1:0").expect("bind b");
    let bb = n.udp_local_addr(&b).expect("local b");
    assert_eq!(n.udp_send_to(&a, &bb, b"async").expect("send"), 5);
    let (data, _) = n.udp_recv_from(&b, 16, 1_000).expect("recv");
    assert_eq!(data, b"async");
    n.udp_close(&a).expect("close a");
    assert!(n.udp_local_addr(&a).is_err());
    n.close(&b).expect("close b");
    assert!(n.udp_local_addr(&b).is_err());
    assert_eq!(n.resolve("127.0.0.1").unwrap(), vec!["127.0.0.1"]);
}
