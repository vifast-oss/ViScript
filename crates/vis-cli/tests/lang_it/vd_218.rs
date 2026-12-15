// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-217 / VD-218** (A0 2026-11-18) — tên dựng sẵn nội bộ `$value:<tên>` **không lộ** ở
//! bất kỳ bề mặt nào người dùng nhìn thấy (thông báo lỗi, stack trace, output hàm, hover,
//! disassemble). `print`/lỗi phải trả cùng một chuỗi ở interp và VM.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static DEM: AtomicU32 = AtomicU32::new(0);

fn tam(tag: &str) -> PathBuf {
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-vd218-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

fn chay(tag: &str, src: &str, args: &[&str]) -> (i32, String, String) {
    let d = tam(tag);
    let p = d.join(format!("{tag}.vis"));
    std::fs::write(
        &p,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi tệp tạm");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.arg("run").arg("--no-strict-caps").arg("--no-cache");
    c.args(args);
    c.arg(&p);
    let o = c.output().expect("chạy vis run");
    let r = (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

#[test]
fn builtin_len_as_value_khong_lo_prefix() {
    // Lỗi danh số gọi builtin-as-value: thông báo chỉ in tên trần, không in `$value:`.
    // (ViScript đòi kiểu tham số hàm — `f: fn(int, int) -> int`. Hai engine chạy **cùng tệp**
    // nên đường dẫn trong thông báo giống nhau byte-đối-byte.)
    let d = tam("arity_shared");
    let p = d.join("arity.vis");
    std::fs::write(&p, "# SPDX-License-Identifier: MIT OR Apache-2.0\nfn h(f: fn(int, int) -> int) -> int:\n    f(1, 2)\nfn main():\n    print(h(Some))\n").expect("ghi tệp tạm");
    let chay_mot = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.arg("run").arg("--no-strict-caps").arg("--no-cache");
        c.args(args);
        c.arg(&p);
        let o = c.output().expect("chạy vis run");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let a = chay_mot(&["--interp"]);
    let b = chay_mot(&[]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(
        a.1, b.1,
        "lỗi phải giống nhau giữa hai đường: {a:?} / {b:?}"
    );
    assert_eq!(a.2, b.2, "stderr phải giống nhau");
    assert!(
        !a.2.contains("$value"),
        "stderr không được lộ `$value:`: {}",
        a.2
    );
    assert_ne!(a.0, 0, "phải lỗi");
}

#[test]
fn in_gia_tri_some_o_ca_hai_duong() {
    let src = "fn main():\n    let f = Some\n    let g = Ok\n    print(f)\n    print(g)\n";
    let a = chay("print", src, &["--interp"]);
    let b = chay("print-vm", src, &[]);
    assert_eq!(a.1, b.1, "stdout phải giống nhau");
    assert!(a.1.contains("<builtin Some>"), "interp: {a:?}");
    assert_eq!(a.1, "<builtin Some>\n<builtin Ok>\n");
}

#[test]
fn disassemble_khong_lo_prefix() {
    let src = "fn main():\n    let f = Some\n    print(f)\n";
    let (_, out, err) = chay("dump", src, &["--dump-bytecode"]);
    assert_eq!(out, "<builtin Some>\n", "stdout: {out}");
    assert!(
        !err.contains("$value"),
        "disassemble không được lộ `$value:`: {err}"
    );
    assert!(
        err.contains("<builtin Some>"),
        "disassemble in builtin: {err}"
    );
}

/// **ST-888** — thành viên `std.*` dùng như **giá trị** (namespace, từ-import, frame async)
/// chạy đúng ở cả hai engine, in payload ngắn; thành viên lạ/tham số tên bị chặn tĩnh.
#[test]
fn std_thanh_vien_nhu_gia_tri_va_chan_tinh() {
    let src = r#"use std/http
use std/bytes
from std/bytes use len as blen

async fn f11() -> int:
    print(blen)
    print(bytes.len(b"abcd"))
    return 0

fn main():
    let g = http.get
    print(g)
    let f = bytes.len
    print(f)
    print(f(b"abc"))
    let h = blen
    print(h)
    print(h(b"abcd"))
    print(bytes.len(b"xy"))
    print(await f11())
"#;
    let want = "<builtin http.get>\n<builtin bytes.len>\n3\n<builtin bytes.len>\n4\n2\n<builtin bytes.len>\n4\n0\n";
    let (ci, oi, ei) = chay("stdval-vm", src, &[]);
    let (cp, op, ep) = chay("stdval-interp", src, &["--interp"]);
    assert_eq!(ci, 0, "vm stderr: {ei}");
    assert_eq!(cp, 0, "interp stderr: {ep}");
    assert_eq!(oi, want, "vm stdout");
    assert_eq!(op, want, "interp stdout");
    assert!(
        ei.is_empty() && ep.is_empty(),
        "stderr phải rỗng: {ei:?} / {ep:?}"
    );
    let (_, _, de) = chay(
        "stdval-dump",
        "use std/bytes\nfn main():\n    let f = bytes.len\n    print(f)\n",
        &["--dump-bytecode"],
    );
    assert!(!de.contains("$value"), "dump lộ `$value`: {de}");
    assert!(
        de.contains("<builtin bytes.len>"),
        "dump thiếu builtin: {de}"
    );

    for (tag, bad, ma) in [
        (
            "stdval-bad",
            "use std/bytes\nfn main():\n    let g = bytes.nope\n    print(g)\n",
            "VS0301",
        ),
        (
            "stdval-named",
            "use std/bytes\nfn main():\n    print(bytes.len(--x: b\"ab\"))\n",
            "VS0401",
        ),
    ] {
        let d = tam(tag);
        let p = d.join(format!("{tag}.vis"));
        std::fs::write(
            &p,
            format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{bad}"),
        )
        .expect("ghi tệp tạm");
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("check")
            .arg(&p)
            .output()
            .expect("chạy vis check");
        let so = String::from_utf8_lossy(&o.stdout);
        let se = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(1), "{tag} check phải đỏ: {so} {se}");
        assert!(
            so.contains(ma) || se.contains(ma),
            "{tag} thiếu `{ma}`: {so} {se}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
