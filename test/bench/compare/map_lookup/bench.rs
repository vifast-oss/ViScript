// SPDX-License-Identifier: MIT OR Apache-2.0
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let n: i64 = 1000;
    let lookups: i64 = 100_000;
    let t0 = Instant::now();
    let mut m: HashMap<String, i64> = HashMap::new();
    let mut j: i64 = 0;
    while j < n {
        m.insert(format!("k{}", j), j * 3);
        j += 1;
    }
    let mut x: i64 = 1;
    let mut sum: i64 = 0;
    let mut i: i64 = 0;
    while i < lookups {
        x = (x * 48271) % 2_147_483_647;
        let key = format!("k{}", x % n);
        sum += *m.get(&key).unwrap_or(&0);
        i += 1;
    }
    let sum = black_box(sum);
    let us = t0.elapsed().as_micros();
    println!("map_lookup");
    println!("{}", black_box(n));
    println!("{}", black_box(lookups));
    println!("{}", sum);
    eprintln!("# time: {} us", us);
}
