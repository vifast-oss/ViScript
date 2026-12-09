// SPDX-License-Identifier: MIT OR Apache-2.0
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone)]
struct Rec {
    key: i64,
    val: i64,
}

fn main() {
    let n: i64 = 2000;
    let t0 = Instant::now();
    let mut xs: Vec<Rec> = Vec::new();
    let mut x: i64 = 1;
    let mut i: i64 = 0;
    while i < n {
        x = (x * 48271) % 2_147_483_647;
        let key = x % 100_000;
        let val = (x / 100_000) % 1000;
        xs.push(Rec { key, val });
        i += 1;
    }
    xs.sort_by_key(|r| r.key);
    let xs = black_box(xs);
    let us = t0.elapsed().as_micros();
    println!("sort_records");
    println!("{}", black_box(n));
    let mut j: usize = 0;
    while j < 5 {
        let r = &xs[j];
        println!("{}:{}", r.key, r.val);
        j += 1;
    }
    j = (n as usize) - 5;
    while j < (n as usize) {
        let r = &xs[j];
        println!("{}:{}", r.key, r.val);
        j += 1;
    }
    eprintln!("# time: {} us", us);
}
