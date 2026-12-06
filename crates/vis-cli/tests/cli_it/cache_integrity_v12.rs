// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-396a** (Sóng 85, Track v1.2) — `ADR-006 #114`: đối chiếu `source_hash` VBC1 khi nạp cache.

use std::path::{Path, PathBuf};
use std::process::Command;

fn goc() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tim_vbc(dir: &Path) -> Vec<PathBuf> {
    let mut ds = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return ds;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            ds.extend(tim_vbc(&p));
        } else if p.extension().and_then(|x| x.to_str()) == Some("vbc") {
            ds.push(p);
        }
    }
    ds
}

fn chay(cache: &Path, f: &Path, extra: &[&str]) -> (i32, Vec<u8>) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.current_dir(goc())
        .env("VIS_CACHE_DIR", cache)
        .arg("run")
        .arg("--no-strict-caps")
        .arg("--vm");
    for a in extra {
        c.arg(a);
    }
    c.arg(f);
    let o = c.output().expect("chạy vis");
    (o.status.code().unwrap_or(-1), o.stdout)
}

#[test]
fn cache_trao_vbc_khac_nguon_tu_bien_dich_lai() {
    let cache = std::env::temp_dir().join(format!("vis-cacheint-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).expect("tmp");
    let dir = cache.join("work");
    std::fs::create_dir_all(&dir).expect("work");
    let a = dir.join("a.vis");
    let b = dir.join("b.vis");
    std::fs::write(&a, "fn main():\n    print(\"A\")\n").expect("ghi");
    std::fs::write(&b, "fn main():\n    print(\"B\")\n").expect("ghi");

    // populate cache
    let (c1, _) = chay(&cache, &a, &[]);
    assert_eq!(c1, 0);
    let vbc_a: Vec<PathBuf> = tim_vbc(&cache);
    assert_eq!(vbc_a.len(), 1);
    let pa = vbc_a[0].clone();
    let (c2, _) = chay(&cache, &b, &[]);
    assert_eq!(c2, 0);
    let vbc_all: Vec<PathBuf> = tim_vbc(&cache);
    assert_eq!(vbc_all.len(), 2);
    let pb = vbc_all.iter().find(|p| **p != pa).cloned().expect("b vbc");

    // overwrite a's vbc with b's bytecode
    let bytes_b = std::fs::read(&pb).expect("read b");
    std::fs::write(&pa, &bytes_b).expect("overwrite");

    // run a.vis again ⇒ must print "A", not "B"
    let (c3, out3) = chay(&cache, &a, &[]);
    assert_eq!(c3, 0);
    assert_eq!(
        String::from_utf8_lossy(&out3),
        "A\n",
        "stdout: {}",
        String::from_utf8_lossy(&out3)
    );

    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn cache_nguon_hop_le_van_hit_sach() {
    let cache = std::env::temp_dir().join(format!("vis-cacheint2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).expect("tmp");
    let dir = cache.join("work");
    std::fs::create_dir_all(&dir).expect("work");
    let a = dir.join("a.vis");
    std::fs::write(&a, "fn main():\n    print(\"A\")\n").expect("ghi");

    let (c1, o1) = chay(&cache, &a, &[]);
    assert_eq!(c1, 0);
    assert_eq!(String::from_utf8_lossy(&o1), "A\n");
    let n1 = tim_vbc(&cache).len();
    assert_eq!(n1, 1);

    let (c2, o2) = chay(&cache, &a, &[]);
    assert_eq!(c2, 0);
    assert_eq!(String::from_utf8_lossy(&o2), "A\n");
    let n2 = tim_vbc(&cache).len();
    assert_eq!(n2, 1);

    let _ = std::fs::remove_dir_all(&cache);
}
