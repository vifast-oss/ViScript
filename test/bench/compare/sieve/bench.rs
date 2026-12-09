// SPDX-License-Identifier: MIT OR Apache-2.0
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let n: i64 = 30_000;
    let t0 = Instant::now();
    let mut is_prime: Vec<bool> = Vec::new();
    let mut i: i64 = 0;
    while i <= n {
        is_prime.push(true);
        i += 1;
    }
    is_prime[0] = false;
    is_prime[1] = false;
    let mut p: i64 = 2;
    while p * p <= n {
        if is_prime[p as usize] {
            let mut j = p * p;
            while j <= n {
                is_prime[j as usize] = false;
                j += p;
            }
        }
        p += 1;
    }
    let mut count: i64 = 0;
    let mut checksum: i64 = 0;
    i = 2;
    while i <= n {
        if is_prime[i as usize] {
            count += 1;
            checksum = (checksum + i) % 1_000_000_007;
        }
        i += 1;
    }
    let count = black_box(count);
    let checksum = black_box(checksum);
    let us = t0.elapsed().as_micros();
    println!("sieve");
    println!("{}", black_box(n));
    println!("{}", count);
    println!("{}", checksum);
    eprintln!("# time: {} us", us);
}
