// SPDX-License-Identifier: MIT OR Apache-2.0
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let modu: i64 = 1_000_000_007;
    let n: i64 = 200_000;
    let t0 = Instant::now();
    let mut a: i64 = 0;
    let mut b: i64 = 1;
    let mut checksum: i64 = 0;
    let mut i: i64 = 0;
    while i < n {
        let t = (a + b) % modu;
        a = b;
        b = t;
        if i % 10_000 == 0 {
            checksum = (checksum + a) % modu;
        }
        i += 1;
    }
    let a = black_box(a);
    let checksum = black_box(checksum);
    let us = t0.elapsed().as_micros();
    println!("fib_iter");
    println!("{}", black_box(n));
    println!("{}", a);
    println!("{}", checksum);
    eprintln!("# time: {} us", us);
}
