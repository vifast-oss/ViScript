// SPDX-License-Identifier: MIT OR Apache-2.0
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let n: i64 = 20000;
    let mut pairs: Vec<(String, i64)> = Vec::with_capacity(n as usize);
    let mut i: i64 = 0;
    while i < n {
        pairs.push((format!("k{}", i), i * 3));
        i += 1;
    }
    let t0 = Instant::now();
    let m: HashMap<String, i64> = pairs.into_iter().collect();
    let us = t0.elapsed().as_micros();
    let v = *m.get("k19999").unwrap_or(&-1);
    println!("map_build");
    println!("{}", black_box(n));
    println!("{}", black_box(m.len()));
    println!("{}", black_box(v));
    eprintln!("# time: {} us", us);
}
