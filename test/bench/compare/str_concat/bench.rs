// SPDX-License-Identifier: MIT OR Apache-2.0
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let n: i64 = 50_000;
    let t0 = Instant::now();
    let mut s = String::new();
    let mut i: i64 = 0;
    while i < n {
        s.push_str("a");
        i += 1;
    }
    let us = t0.elapsed().as_micros();
    black_box(&s);
    println!("str_concat");
    println!("{}", black_box(n));
    println!("{}", s.chars().count());
    eprintln!("# time: {} us", us);
}
