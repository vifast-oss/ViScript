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

/// **ST-514 lát 1 (VD-597)**: chương trình sai kiểu qua `dyn` bị frontend chối
/// `VS0412` ở **mọi** lượt chạy với cache đã bật — khoá giả định "frontend chạy
/// trước khi tra cache" (lát trait_methods thuần tyck, không bump PHIEN_BAN):
/// lượt đầu không sinh `.vbc`, lượt sau vẫn chối chứ không chạy từ cache.
#[test]
fn cache_sai_kieu_qua_dyn_van_choi_o_luot_sau() {
    let cache = std::env::temp_dir().join(format!("vis-cacheint3-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).expect("tmp");
    let dir = cache.join("work");
    std::fs::create_dir_all(&dir).expect("work");
    let a = dir.join("a.vis");
    std::fs::write(
        &a,
        "trait F:\n    fn lay(self, x: int) -> int\ntype HocSinh:\n    ten: str\nimpl F for HocSinh:\n    fn lay(self, x: int) -> int:\n        x\nfn qua(v: dyn F, s: str) -> int:\n    v.lay(s)\nfn main():\n    let h: HocSinh = HocSinh(ten: \"An\")\n    print(qua(h, \"x\"))\n",
    )
    .expect("ghi");

    for lan in 1..=2 {
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .current_dir(goc())
            .env("VIS_CACHE_DIR", &cache)
            .args(["run", "--no-strict-caps", "--vm"])
            .arg(&a)
            .output()
            .expect("chạy vis");
        let err =
            String::from_utf8_lossy(&o.stderr).to_string() + &String::from_utf8_lossy(&o.stdout);
        assert_eq!(
            o.status.code().unwrap_or(-1),
            2,
            "lượt {lan}: phải chối tĩnh exit 2, got: {err}"
        );
        assert!(err.contains("VS0412"), "lượt {lan}: cần VS0412, got: {err}");
    }
    assert!(
        tim_vbc(&cache).is_empty(),
        "chương trình bị chối ở frontend không được sinh bytecode cache"
    );
    let _ = std::fs::remove_dir_all(&cache);
}
