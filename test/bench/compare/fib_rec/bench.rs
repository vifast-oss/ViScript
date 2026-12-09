// SPDX-License-Identifier: MIT OR Apache-2.0
use std::hint::black_box;
use std::time::Instant;

fn fib(n: i64) -> i64 {
    if n < 2 {
        return n;
    }
    fib(n - 1) + fib(n - 2)
}

fn main() {
    let n: i64 = 28;
    let t0 = Instant::now();
    let r = fib(black_box(n));
    let us = t0.elapsed().as_micros();
    println!("fib_rec");
    println!("{}", n);
    println!("{}", black_box(r));
    eprintln!("# time: {} us", us);
}
