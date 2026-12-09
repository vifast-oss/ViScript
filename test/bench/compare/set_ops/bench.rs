// SPDX-License-Identifier: MIT OR Apache-2.0
use std::collections::HashSet;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let n: i64 = 1000;
    let t0 = Instant::now();
    let mut a: HashSet<i64> = HashSet::new();
    let mut i: i64 = 0;
    while i < n {
        a.insert(i);
        i += 1;
    }
    let mut b: HashSet<i64> = HashSet::new();
    i = 500;
    while i < 1500 {
        b.insert(i);
        i += 1;
    }
    let mut has_count: i64 = 0;
    i = 0;
    while i < 2000 {
        if a.contains(&i) {
            has_count += 1;
        }
        i += 1;
    }
    let u: HashSet<i64> = a.union(&b).copied().collect();
    let inter: HashSet<i64> = a.intersection(&b).copied().collect();
    let d: HashSet<i64> = a.difference(&b).copied().collect();
    let checksum = has_count + (u.len() as i64) * 1_000_000 + (inter.len() as i64) * 1000 + (d.len() as i64);
    let checksum = black_box(checksum);
    let us = t0.elapsed().as_micros();
    println!("set_ops");
    println!("{}", black_box(n));
    println!("{}", black_box(has_count));
    println!("{}", u.len());
    println!("{}", inter.len());
    println!("{}", d.len());
    println!("{}", checksum);
    eprintln!("# time: {} us", us);
}
