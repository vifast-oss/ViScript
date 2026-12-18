// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1300 (VD-952, 0.12-5)** — method sugar trên giá trị `path` (R5c tới `std/path.*`):
//! `p.basename()/dirname()/ext()/stem()/normalize()/is_absolute()/is_relative()/join/...`
//! parity interp↔VM, kiểm tĩnh `PathLike` cho đối số phụ, giữ `show()` và method `str` cũ.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st1300-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn ghi_tep(tag: &str, src: &str) -> (PathBuf, PathBuf) {
    let d = tam(tag);
    let p = d.join(format!("{tag}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp tạm");
    (d, p)
}

fn chay_tep(p: &Path, extra: &[&str]) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run")
        .arg("--no-strict-caps")
        .arg("--no-cache")
        .args(extra)
        .arg(p);
    let o = c.output().expect("chạy vis run");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn chay_ca_hai(tag: &str, src: &str) -> [(i32, String, String); 2] {
    let (d, p) = ghi_tep(tag, src);
    let a = chay_tep(&p, &["--interp"]);
    let b = chay_tep(&p, &[]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(
        a.0, b.0,
        "{tag}: exit interp↔VM lệch\ninterp={a:?}\nvm={b:?}"
    );
    assert_eq!(a.1, b.1, "{tag}: stdout interp↔VM lệch");
    assert_eq!(a.2, b.2, "{tag}: stderr interp↔VM lệch");
    [a, b]
}

fn chay_duoc(tag: &str, src: &str, muon: &str) {
    let [a, b] = chay_ca_hai(tag, src);
    for (name, o) in [("interp", &a), ("vm", &b)] {
        assert_eq!(o.0, 0, "{name}: {:?}", o.2);
        assert_eq!(o.1, muon, "{name}: stdout sai\nstderr: {}", o.2);
    }
}

fn tu_choi(tag: &str, src: &str, ma: &str, can: &str) {
    let (d, p) = ghi_tep(tag, src);
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let cot = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert_ne!(o.status.code().unwrap_or(-1), 0, "{tag}: phải đỏ\n{cot}");
    assert!(cot.contains(ma), "{tag}: thiếu mã `{ma}`\n{cot}");
    assert!(cot.contains(can), "{tag}: thiếu `{can}`\n{cot}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn path_method_sugar_parity_hai_engine() {
    chay_duoc(
        "phuong-thuc-path",
        r#"use std/path

fn main():
    let p = p"a/b/c.txt"
    print(p.basename())
    print(p.dirname())
    print(p.ext())
    print(p.stem())
    print(p.is_absolute())
    print(p.is_relative())
    print(p.normalize())
    print(p.join("d"))
    print(p.relative(p"a/b/e"))
    print(p.strip_prefix(p"a"))
    print(p.with_extension("md"))
    print(p.with_file_name("x"))
    print(p.with_stem("y"))
    print(p.ancestors())
    print(p.components())
    print(p.show())
    print(path("x/y.txt").basename())
    let s = "a//b/../c"
    print(s.normalize())
    print(path.join(path("/a/"), p"b"))
"#,
        "c.txt\na/b\ntxt\nc\nfalse\ntrue\na/b/c.txt\na/b/c.txt/d\n../e\nSome(b/c.txt)\na/b/c.md\na/b/x\na/b/y.txt\n[a/b/c.txt, a/b, a, ]\n[a, b, c.txt]\na/b/c.txt\ny.txt\na/c\n/a/b\n",
    );
}

#[test]
fn path_method_sai_kieu_va_arity_dung_ma() {
    tu_choi(
        "join-int",
        "use std/path\nfn main():\n    let p = p\"a\"\n    print(p.join(1))\n",
        "VS0412",
        "str | path",
    );
    tu_choi(
        "with-ext-path",
        "use std/path\nfn main():\n    let p = p\"a/b.txt\"\n    print(p.with_extension(p\"md\"))\n",
        "VS0412",
        "cần `str`",
    );
    tu_choi(
        "basename-int",
        "use std/path\nfn main():\n    print(path.basename(1))\n",
        "VS0412",
        "str | path",
    );
    tu_choi(
        "path-nope",
        "use std/path\nfn main():\n    let p = p\"a\"\n    print(p.khong_co())\n",
        "VS0403",
        "không có trường",
    );
}
