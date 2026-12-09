// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 120 (VD-517)** — host **ngẫu nhiên** (`std.rand.*`). `vis-core` không biết OS:
//! host native giữ PRNG (Xoshiro256**), WASI/thiếu host ⇒ `None` ⇒ `VS0604`.
//!
//! Đây là PRNG **tất định theo seed**, KHÔNG phải CSPRNG: không dùng cho mật khẩu/token bảo mật.
//! State nằm trong host (một instance cho mỗi lần chạy), không global/thread-local.

pub trait RandHost {
    /// Đặt lại toàn bộ trạng thái PRNG từ `seed` (SplitMix64 mở rộng seed → 4×u64).
    fn seed(&mut self, seed: u64);

    /// Số `u64` tiếp theo (Xoshiro256**).
    fn next_u64(&mut self) -> u64;

    /// Điền `out` bằng byte lấy từ `next_u64()` (little-endian).
    fn fill_bytes(&mut self, out: &mut [u8]) {
        for khuc in out.chunks_mut(8) {
            let x = self.next_u64().to_le_bytes();
            khuc.copy_from_slice(&x[..khuc.len()]);
        }
    }
}
