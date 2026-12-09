// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 120 (VD-517)** — `RandHost` native: Xoshiro256** + seed từ thời gian/pid/bộ đếm.
//!
//! **KHÔNG phải CSPRNG** — không dùng cho mật khẩu/token bảo mật. Mục tiêu là PRNG tất định,
//! nhanh, 0 dep; `rand.seeded(n)` cho phép tái lập chuỗi cho test/sim.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use vis_core::host::RandHost;

/// Bộ đếm tĩnh để hai instance tạo cùng thời điểm vẫn khác seed.
static DEM: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

/// Host ngẫu nhiên native (Xoshiro256**).
#[derive(Debug)]
pub struct RandHostNative {
    state: [u64; 4],
}

impl Default for RandHostNative {
    fn default() -> Self {
        Self::new()
    }
}

impl RandHostNative {
    /// Tạo host với seed hỗn hợp thời gian + pid + bộ đếm (không phải CSPRNG).
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let seed =
            nanos ^ ((std::process::id() as u64) << 32) ^ DEM.fetch_add(1, Ordering::Relaxed);
        let mut h = Self { state: [0; 4] };
        h.seed(seed);
        h
    }
}

/// SplitMix64 — mở rộng một seed thành 4 word trạng thái.
fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl RandHost for RandHostNative {
    fn seed(&mut self, seed: u64) {
        let mut z = seed;
        for s in &mut self.state {
            *s = splitmix64(&mut z);
        }
        if self.state == [0; 4] {
            self.state = [1, 0, 0, 0];
        }
    }

    fn next_u64(&mut self) -> u64 {
        // Xoshiro256**
        let kq = self.state[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.state[1] << 17;
        self.state[2] ^= self.state[0];
        self.state[3] ^= self.state[1];
        self.state[1] ^= self.state[2];
        self.state[0] ^= self.state[3];
        self.state[2] ^= t;
        self.state[3] = self.state[3].rotate_left(45);
        kq
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_tat_dinh_va_khac_seed() {
        let mut a = RandHostNative::new();
        let mut b = RandHostNative::new();
        a.seed(42);
        b.seed(42);
        let da: Vec<u64> = (0..8).map(|_| a.next_u64()).collect();
        let db: Vec<u64> = (0..8).map(|_| b.next_u64()).collect();
        assert_eq!(da, db, "cùng seed phải cùng dãy");
        assert!(da.windows(2).any(|w| w[0] != w[1]), "dãy không được hằng");

        let mut c = RandHostNative::new();
        c.seed(43);
        let dc: Vec<u64> = (0..8).map(|_| c.next_u64()).collect();
        assert_ne!(da, dc, "seed khác phải khác dãy");
    }

    #[test]
    fn fill_bytes_dung_do_dai() {
        let mut h = RandHostNative::new();
        h.seed(7);
        let mut buf = [0u8; 19];
        h.fill_bytes(&mut buf);
        assert_eq!(buf.len(), 19);
        assert!(buf.iter().any(|&b| b != 0), "buffer toàn 0 là bất thường");
    }
}
