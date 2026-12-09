// SPDX-License-Identifier: MIT OR Apache-2.0
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let n: i64 = 50_000;
    let take_n: usize = 3000;
    let t0 = Instant::now();
    let mut xs: Vec<i64> = Vec::new();
    let mut i: i64 = 0;
    while i < n {
        xs.push(i);
        i += 1;
    }
    let sum: i64 = xs
        .iter()
        .copied()
        .filter(|x| x % 3 == 0)
        .map(|x| x * x)
        .take(take_n)
        .fold(0i64, |acc, x| acc + x);
    let sum = black_box(sum);
    let us = t0.elapsed().as_micros();
    println!("stream_pipeline");
    println!("{}", black_box(n));
    println!("{}", black_box(take_n as i64));
    println!("{}", sum);
    eprintln!("# time: {} us", us);
}
