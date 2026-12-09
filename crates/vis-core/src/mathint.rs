// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 147 (VD-545)** — số học nguyên thuần Rust: `gcd`, `lcm`, `is_prime`.
//!
//! - `gcd` dùng `unsigned_abs` nên nhận cả `i64::MIN`; kết quả vượt `i64` (chỉ xảy ra khi một
//!   vế là `i64::MIN`) ⇒ `Err`.
//! - `lcm(0, x) = 0`; tràn `i64` ⇒ `Err` (không wrap).
//! - `is_prime` là **Miller–Rabin tất định** với 12 cơ số nguyên tố đầu (đúng cho mọi `u64`),
//!   nhân mod bằng `u128` — không `unsafe`, không dependency, không xác suất.

fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Ước chung lớn nhất của `|a|`, `|b|`; `gcd(0, 0) = 0`.
pub fn gcd(a: i64, b: i64) -> Result<i64, String> {
    let g = gcd_u64(a.unsigned_abs(), b.unsigned_abs());
    i64::try_from(g).map_err(|_| format!("`math.gcd`: kết quả {g} vượt miền i64"))
}

/// Bội chung nhỏ nhất không âm; `lcm(0, x) = 0`; tràn `i64` ⇒ `Err`.
pub fn lcm(a: i64, b: i64) -> Result<i64, String> {
    let aa = u128::from(a.unsigned_abs());
    let bb = u128::from(b.unsigned_abs());
    if aa == 0 || bb == 0 {
        return Ok(0);
    }
    let g = u128::from(gcd_u64(a.unsigned_abs(), b.unsigned_abs()));
    let l = (aa / g) * bb;
    if l > i64::MAX as u128 {
        return Err(format!("`math.lcm`: tràn i64 ({aa} × {bb} ÷ {g})"));
    }
    Ok(l as i64)
}

fn pow_mod(mut a: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    a %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = ((u128::from(r) * u128::from(a)) % u128::from(m)) as u64;
        }
        a = ((u128::from(a) * u128::from(a)) % u128::from(m)) as u64;
        e >>= 1;
    }
    r
}

/// `true` ⇔ `n` là số nguyên tố. Âm/0/1 ⇒ `false`.
pub fn is_prime(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    let n = n as u64;
    const CO_SO: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    for p in CO_SO {
        if n.is_multiple_of(p) {
            return n == p;
        }
    }
    let mut d = n - 1;
    let mut s = 0u32;
    while d.is_multiple_of(2) {
        d /= 2;
        s += 1;
    }
    'co_so: for a in CO_SO {
        let mut x = pow_mod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = ((u128::from(x) * u128::from(x)) % u128::from(n)) as u64;
            if x == n - 1 {
                continue 'co_so;
            }
        }
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gcd_co_ban_va_dau() {
        assert_eq!(gcd(12, 18), Ok(6));
        assert_eq!(gcd(-12, 18), Ok(6));
        assert_eq!(gcd(0, 0), Ok(0));
        assert_eq!(gcd(0, 7), Ok(7));
        assert_eq!(gcd(17, 5), Ok(1));
        assert_eq!(gcd(i64::MAX, 1), Ok(1));
    }

    #[test]
    fn gcd_i64_min_tra_err() {
        assert!(gcd(i64::MIN, 0).is_err());
    }

    #[test]
    fn lcm_co_ban_va_tran() {
        assert_eq!(lcm(4, 6), Ok(12));
        assert_eq!(lcm(-4, 6), Ok(12));
        assert_eq!(lcm(0, 5), Ok(0));
        assert_eq!(lcm(21, 6), Ok(42));
        assert!(lcm(i64::MAX, 2).is_err());
    }

    #[test]
    fn is_prime_nho_va_bien() {
        for n in [2, 3, 5, 7, 11, 13, 97, 7919, 104729] {
            assert!(is_prime(n), "{n} phải nguyên tố");
        }
        for n in [
            i64::MIN,
            -7,
            -2,
            0,
            1,
            4,
            9,
            21,
            561,
            1105,
            1000000007 * 1000000009, // hợp số lớn, không phải bình phương
        ] {
            assert!(!is_prime(n), "{n} phải hợp số/không nguyên tố");
        }
    }

    #[test]
    fn is_prime_so_lon_va_pseudoprime() {
        // 2^61-1 (Mersenne nguyên tố) và 2^31-1.
        assert!(is_prime(2305843009213693951));
        assert!(is_prime(2147483647));
        // Hợp số giả nguyên tố mạnh với nhiều cơ số nhỏ.
        for n in [341550071728321, 3215031751, 3825123056546413051] {
            assert!(!is_prime(n), "{n} phải hợp số");
        }
    }
}
