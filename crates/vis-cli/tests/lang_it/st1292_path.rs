// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1292 (VD-950, 0.12-1)** — `path(str) -> path` tường minh và thống nhất kiểu `path`:
//! `path("a/b")`, `p"..."`, `path` dùng như giá trị, `p"a{b}"` có nội suy vẫn là `path`,
//! lỗi kiểu/arity đúng mã; parity interp ↔ VM và giữ `std/path` + `cap[Dir]`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st1292-{tag}-{}-{n}", std::process::id()));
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
    c.arg("run").arg("--no-strict-caps").arg("--no-cache");
    c.args(extra);
    c.arg(p);
    let o = c.output().expect("chạy vis run");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chạy interp + VM và đòi stdout/stderr/exit giống nhau **byte**.
fn chay_ca_hai(tag: &str, src: &str) -> [(i32, String, String); 2] {
    let (d, p) = ghi_tep(tag, src);
    let a = chay_tep(&p, &["--interp"]);
    let b = chay_tep(&p, &[]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(a.0, b.0, "{tag}: exit interp↔VM lệch");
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

fn check_src(tag: &str, src: &str) -> (i32, String, String) {
    let (d, p) = ghi_tep(tag, src);
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("check")
        .arg(&p)
        .output()
        .expect("chạy vis check");
    let _ = std::fs::remove_dir_all(&d);
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

/// Chương trình sai phải đỏ `vis check` với mã `ma`, và **cả hai** engine `vis run` từ chối
/// tĩnh (exit 2) cùng mã.
fn tu_choi(tag: &str, src: &str, ma: &str) {
    let (c, out, err) = check_src(tag, src);
    assert_ne!(
        c, 0,
        "{tag}: `vis check` phải đỏ\nstdout: {out}\nstderr: {err}"
    );
    assert!(
        out.contains(ma) || err.contains(ma),
        "{tag}: thiếu mã `{ma}`\nstdout: {out}\nstderr: {err}"
    );
    let (d, p) = ghi_tep(&format!("{tag}-run"), src);
    for (i, extra) in [&[][..], &["--interp"][..]].iter().enumerate() {
        let (code, so, se) = chay_tep(&p, extra);
        assert_eq!(
            code, 2,
            "{tag} engine={i}: phải từ chối tĩnh (exit 2), được {code}\nstdout: {so}\nstderr: {se}"
        );
        assert!(
            so.contains(ma) || se.contains(ma),
            "{tag} engine={i}: thiếu mã `{ma}`\nstdout: {so}\nstderr: {se}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn path_tu_chuoi_va_p_literal_hai_engine() {
    let sep = if cfg!(windows) { "\\" } else { "/" };
    let muon = format!("a/b\ntrue\ntrue\na/b\na/b\na{sep}b\n");
    chay_duoc(
        "path-co-ban",
        r#"use std/path
fn main():
    let s = "a/b"
    let p: path = path(s)
    let q = path("a/b")
    print(p)
    print(p == p"a/b")
    print(p == q)
    print(str(p))
    print(p.show())
    print(path.join("a", "b"))
"#,
        &muon,
    );
}

#[test]
fn path_literal_noi_suy_la_kieu_path() {
    chay_duoc(
        "path-noi-suy",
        r#"fn main():
    let ten = "bao"
    let p: path = p"thu-muc/{ten}.txt"
    print(p)
    print(p == path("thu-muc/bao.txt"))
    print(p == p"thu-muc/bao.txt")
"#,
        "thu-muc/bao.txt\ntrue\ntrue\n",
    );
    // Biến cục bộ trùng tên `path` không làm hỏng literal nội suy (vẫn gọi builtin `path`).
    chay_duoc(
        "path-noi-suy-che-ten",
        r#"fn main():
    let path = "bao"
    let p: path = p"thu-muc/{path}.txt"
    print(p)
"#,
        "thu-muc/bao.txt\n",
    );
    // Cùng cú pháp nhưng khai `str` phải bị từ chối tĩnh — nội suy `p"..."` vẫn là `path`.
    tu_choi(
        "path-noi-suy-str",
        r#"fn main():
    let ten = "bao"
    let x: str = p"thu-muc/{ten}.txt"
    print(x)
"#,
        "VS0412",
    );
}

#[test]
fn path_giu_show_va_derive_json_hai_engine() {
    chay_duoc(
        "path-json",
        r#"type B derives Json:
    p: path

fn main():
    let s = "a/b"
    let p: path = path(s)
    let x: B = {p: p}
    print(x)
    print(B.from_json(x.to_json()))
    print(x.p == p"a/b")
"#,
        "B(p: a/b)\nOk(B(p: a/b))\ntrue\n",
    );
}

#[test]
fn path_builtin_dung_nhu_gia_tri_hai_engine() {
    chay_duoc(
        "path-gia-tri",
        r#"fn main():
    let f = path
    print(f("a/b"))
    print(f)
    let xs = ["a", "b"]
    let ds = xs.map(path)
    print(ds == [p"a", p"b"])
"#,
        "a/b\n<builtin path>\ntrue\n",
    );
}

#[test]
fn path_sai_kieu_va_arity_dung_ma() {
    for (tag, src, ma) in [
        ("path-int", "fn main():\n    print(path(1))\n", "VS0412"),
        ("path-bool", "fn main():\n    print(path(true))\n", "VS0412"),
        (
            "path-path",
            "fn main():\n    print(path(p\"a\"))\n",
            "VS0412",
        ),
        ("path-thieu", "fn main():\n    print(path())\n", "VS0401"),
        (
            "path-thua",
            "fn main():\n    print(path(\"a\", \"b\"))\n",
            "VS0401",
        ),
        (
            "path-khong-chuyen-ngam",
            "fn main():\n    let p: path = \"a/b\"\n    print(p)\n",
            "VS0412",
        ),
        (
            "path-ket-qua-khong-phai-str",
            "fn main():\n    let s: str = path(\"a/b\")\n    print(s)\n",
            "VS0412",
        ),
    ] {
        tu_choi(tag, src, ma);
    }
}

#[test]
fn cap_dir_va_path_literal_giu_nguyen() {
    chay_duoc(
        "cap-path",
        r#"fn nhan(d: cap[Dir] @ p"./x" (write)) -> int:
    7

fn main():
    print(p"a/b")
    print(path("a/b"))
"#,
        "a/b\na/b\n",
    );
}

/// `cap[Dir] @ p"..."` vẫn kiểm tĩnh như trước; `path(...)` không thay thế cú pháp cap.
#[test]
fn cap_dir_literal_sai_kieu_van_bi_tu_choi() {
    tu_choi(
        "cap-str",
        "fn nhan(d: cap[Dir] @ \"./x\") -> int:\n    7\n",
        "VS0412",
    );
}
