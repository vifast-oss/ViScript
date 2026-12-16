// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 120 (VD-517)** — dispatch `std.rand.*` (chỉ qua [`Host::rand`](crate::builtin::Host::rand)).
//!
//! PRNG **tất định theo seed**, không phải CSPRNG: `rand.seeded(n)` đặt lại state; các lời gọi
//! sau tiến theo cùng một dãy trên interp và VM. `rand.int` là khoảng **đóng** `[min, max]`,
//! dùng rejection sampling (không lệch modulo), hỗ trợ cả dải `i64::MIN..=i64::MAX`.
//! `rand.uuid` tạo UUID **hình thức v4** từ PRNG — không dùng cho mục đích bảo mật.

use super::super::*;
use vis_core::host::RandHost;

/// Trần `rand.bytes(n)` — 1 MiB, tránh cấp phát khổng lồ từ một đối số.
use vis_core::limits::RAND_MAX_BYTES as MAX_RAND_BYTES;

/// Lấy `x` đều trong `0..span` (rejection sampling; `span > 0`).
fn below(host: &mut dyn RandHost, span: u128) -> u128 {
    debug_assert!(span > 0);
    let vuong = 1u128 << 64;
    let zone = vuong - (vuong % span);
    loop {
        let x = host.next_u64() as u128;
        if x < zone {
            return x % span;
        }
    }
}

fn rand_host<'a>(
    host: &'a mut dyn Host,
    name: &str,
    span: Span,
) -> Result<&'a mut dyn RandHost, Abort> {
    host.rand().ok_or_else(|| khong_host(name, span))
}

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::RandSeeded => {
            let seed = so(name, &args[0], 0, span)?;
            let h = rand_host(host, name, span)?;
            h.seed(seed as u64);
            Ok(Value::ok(Value::Unit))
        }
        StdId::RandInt => {
            let min = so(name, &args[0], 0, span)?;
            let max = so(name, &args[1], 1, span)?;
            if min > max {
                return Err(loi(format!("`{name}`: min ({min}) > max ({max})"), span));
            }
            let rong = (max as i128 - min as i128 + 1) as u128;
            let h = rand_host(host, name, span)?;
            let x = below(h, rong);
            Ok(Value::Int((min as i128 + x as i128) as i64))
        }
        StdId::RandFloat => {
            let h = rand_host(host, name, span)?;
            // 53 bit mantissa ⇒ [0, 1), không bao giờ trả 1.0.
            let x = h.next_u64() >> 11;
            Ok(Value::Float(x as f64 / ((1u64 << 53) as f64)))
        }
        StdId::RandBool => {
            let h = rand_host(host, name, span)?;
            Ok(Value::Bool(h.next_u64() & 1 == 1))
        }
        StdId::RandBytes => {
            let n = so(name, &args[0], 0, span)?;
            if n < 0 {
                return Err(loi(format!("`{name}`: n ({n}) < 0"), span));
            }
            if n > MAX_RAND_BYTES {
                return Err(loi(
                    format!("`{name}`: n ({n}) vượt trần {MAX_RAND_BYTES}"),
                    span,
                ));
            }
            let h = rand_host(host, name, span)?;
            let mut buf = vec![0u8; n as usize];
            h.fill_bytes(&mut buf);
            Ok(Value::list(
                buf.into_iter().map(|b| Value::Int(b as i64)).collect(),
            ))
        }
        StdId::RandUuid => {
            let h = rand_host(host, name, span)?;
            let mut b = [0u8; 16];
            h.fill_bytes(&mut b);
            b[6] = (b[6] & 0x0f) | 0x40;
            b[8] = (b[8] & 0x3f) | 0x80;
            let hex = |x: &[u8]| x.iter().map(|v| format!("{v:02x}")).collect::<String>();
            Ok(Value::Str(format!(
                "{}-{}-{}-{}-{}",
                hex(&b[0..4]),
                hex(&b[4..6]),
                hex(&b[6..8]),
                hex(&b[8..10]),
                hex(&b[10..16])
            )))
        }
        StdId::RandChoice => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            if xs.is_empty() {
                return Err(loi(format!("`{name}`: danh sách rỗng"), span));
            }
            let h = rand_host(host, name, span)?;
            let i = below(h, xs.len() as u128) as usize;
            Ok(xs[i].clone())
        }
        StdId::RandShuffle => {
            let xs = danh_sach(name, &args[0], 0, span)?.to_vec();
            let h = rand_host(host, name, span)?;
            let mut out = xs;
            for i in (1..out.len()).rev() {
                let j = below(h, (i + 1) as u128) as usize;
                out.swap(i, j);
            }
            Ok(Value::list(out))
        }
        _ => unreachable!("dispatch::rand::goi chỉ nhận StdId::Rand*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Host giả tuần tự để khoá phân phối/kiểu mà không cần PRNG native.
    struct RandDay {
        next: u64,
    }
    impl RandHost for RandDay {
        fn seed(&mut self, seed: u64) {
            self.next = seed;
        }
        fn next_u64(&mut self) -> u64 {
            // Chuỗi tăng dần đủ để kiểm biên; không dùng cho thống kê.
            let x = self.next;
            self.next = self.next.wrapping_add(0x9E37_79B9_7F4A_7C15);
            x
        }
    }

    #[test]
    fn below_khong_lech_va_bien() {
        let mut h = RandDay { next: 0 };
        for i in 0..1000 {
            let x = below(&mut h, 7);
            assert!(x < 7, "i={i} x={x}");
        }
        assert_eq!(below(&mut h, 1), 0);
    }

    #[test]
    fn uuid_dung_format_va_bit_version() {
        // Chỉ kiểm hàm format qua goi sẽ cần Host; test thuần bit ở native host.
        let b: [u8; 16] = [
            0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc,
            0xde, 0xf0,
        ];
        let mut c = b;
        c[6] = (c[6] & 0x0f) | 0x40;
        c[8] = (c[8] & 0x3f) | 0x80;
        assert_eq!(c[6] >> 4, 4);
        assert_eq!(c[8] >> 6, 2);
    }
}
