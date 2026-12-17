// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-897** — trần tài nguyên cho ghép/thay chuỗi, bytes, list và panic stream range.

use std::path::PathBuf;
use std::process::Command;

fn chay_src(engine: &str, src: &str) -> (i32, String, String) {
    let d = super::TamDir::moi("vis-st897");
    let p: PathBuf = d.0.join("caps.vis");
    std::fs::write(&p, src).expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("run")
        .arg("--no-cache")
        .args(if engine == "--vm" { None } else { Some(engine) })
        .arg(&p)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

#[test]
fn st897_tran_phinh_chuoi_bytes_windows_va_range_max() {
    let cases: &[(&str, &str)] = &[
        (
            "join",
            "use std/str\nfn main():\n    let s = str.repeat(\"a\", 6000000)\n    print(str.join([s, s], \"\"))\n",
        ),
        (
            "join_method",
            "use std/str\nfn main():\n    let s = str.repeat(\"a\", 6000000)\n    let xs = [s, s]\n    print(xs.join(\"\"))\n",
        ),
        (
            "upper_method",
            "use std/str\nfn main():\n    let s = str.repeat(\"ǰ\", 4000000)\n    print(s.upper().len())\n",
        ),
        (
            "lower_method",
            "use std/str\nfn main():\n    let s = str.repeat(\"İ\", 4000000)\n    print(s.lower().len())\n",
        ),
        (
            "cong",
            "use std/str\nfn main():\n    let s = str.repeat(\"a\", 6000000)\n    print(s + s)\n",
        ),
        (
            "replace",
            "use std/str\nfn main():\n    let s = str.repeat(\"a\", 1200000)\n    print(str.replace(s, \"a\", \"aaaaaaaaaa\"))\n",
        ),
        (
            "replace_first",
            "use std/str\nfn main():\n    let s = str.repeat(\"a\", 6000000)\n    let den = str.repeat(\"b\", 6000000)\n    print(str.replace_first(s, \"a\", den))\n",
        ),
        (
            "replace_n",
            "use std/str\nfn main():\n    let s = str.repeat(\"a\", 6000000)\n    let den = str.repeat(\"b\", 6000000)\n    print(str.replace_n(s, \"a\", den, 2))\n",
        ),
        (
            "bytes_concat",
            "use std/str\nuse std/bytes\nfn main():\n    let b = bytes.from_str(str.repeat(\"a\", 6000000))\n    print(bytes.len(bytes.concat(b, b)))\n",
        ),
        (
            "windows",
            "use std/list\nfn main():\n    let xs = list.repeat([0], 7000)\n    print(list.windows(xs, 3000).len())\n",
        ),
    ];
    for (ten, src) in cases {
        for engine in ["--vm", "--interp"] {
            let (code, out, err) = chay_src(engine, src);
            assert_eq!(
                code, 101,
                "{ten}/{engine}: phải trap VS0501; out={out:?} err={err:?}"
            );
            assert!(
                err.contains("VS0501") && err.contains("quá lớn"),
                "{ten}/{engine}: thiếu thông điệp quá lớn: {err}"
            );
            assert!(out.is_empty(), "{ten}/{engine}: không được in: {out:?}");
        }
    }
    // Biên an toàn: thao tác nhỏ vẫn chạy đúng ở cả hai engine.
    let src = "use std/list\nuse std/str\nfn main():\n    print(list.windows([1, 2, 3], 2))\n    print(str.join([\"a\", \"b\"], \"-\"))\n    print(\"x\" + \"y\")\n";
    let (c0, o0, e0) = chay_src("--vm", src);
    let (c1, o1, e1) = chay_src("--interp", src);
    assert_eq!(
        (c0, o0.as_str(), e0.as_str()),
        (0, "[[1, 2], [2, 3]]\na-b\nxy\n", "")
    );
    assert_eq!(
        (c1, o1.as_str(), e1.as_str()),
        (0, o0.as_str(), e0.as_str()),
        "parity hai engine"
    );
    // Stream range chạm i64::MAX: trả 1 phần tử rồi kết thúc, không panic Rust.
    let src =
        "fn main():\n    print(stream(9223372036854775807..=9223372036854775807).collect())\n";
    for engine in ["--vm", "--interp"] {
        let (code, out, err) = chay_src(engine, src);
        assert_eq!(code, 0, "range max {engine}: {err}");
        assert_eq!(out.trim(), "[9223372036854775807]", "{engine}: {out:?}");
    }
    // `stream.count` không treo vô hạn trên dải khổng lồ: chặn ở trần 10^7 phần tử.
    let src = "fn main():\n    print(stream(0..=10000000).count())\n";
    for engine in ["--vm", "--interp"] {
        let (code, _out, err) = chay_src(engine, src);
        assert_eq!(code, 101, "count cap {engine}: {err}");
        assert!(err.contains("VS0501") && err.contains("vượt quá"), "{err}");
    }
}
