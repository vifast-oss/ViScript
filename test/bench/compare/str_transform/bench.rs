// SPDX-License-Identifier: MIT OR Apache-2.0
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let base = "  Xin chào,  thế giới!  Tiếng Việt có dấu: ă â đ ê ô ơ ư.  ";
    let rounds: i64 = 2000;
    let t0 = Instant::now();
    let mut checksum: i64 = 0;
    let mut last_len: i64 = 0;
    let mut i: i64 = 0;
    while i < rounds {
        let t = base.trim();
        let parts: Vec<&str> = t.split(' ').collect();
        let joined = parts.join("-");
        let replaced = joined.replace("ế", "e");
        let replaced2 = replaced.replace("ă", "a");
        let cc = replaced2.chars().count() as i64;
        checksum += cc;
        last_len = joined.chars().count() as i64;
        i += 1;
    }
    let checksum = black_box(checksum);
    let last_len = black_box(last_len);
    let us = t0.elapsed().as_micros();
    println!("str_transform");
    println!("{}", black_box(rounds));
    println!("{}", last_len);
    println!("{}", checksum);
    eprintln!("# time: {} us", us);
}
