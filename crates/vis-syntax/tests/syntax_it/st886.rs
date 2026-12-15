// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-886** — nguồn lồng sâu/chuỗi toán tử dài trả `VS0201`, không abort tràn stack.

use vis_syntax::{parse, Mode};

fn parse_stack_lon(src: String) -> vis_syntax::ParseOutput {
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(move || parse(&src, Mode::Script))
        .expect("spawn thread stack lớn")
        .join()
        .expect("parse không được panic/abort")
}

fn check_sau(src: String, tu_khoa: &str) {
    let out = parse_stack_lon(src.clone());
    assert!(
        out.diagnostics
            .iter()
            .any(|d| d.code.short == "VS0201" && d.message.contains(tu_khoa)),
        "phải có VS0201 chứa {tu_khoa:?}; thật: {:?}",
        out.diagnostics
            .iter()
            .map(|d| (d.code.short, d.line, d.col, d.message.clone()))
            .collect::<Vec<_>>()
    );
    assert_eq!(out.cst.render(&out.text), out.text, "CST vẫn lossless");
}

#[test]
fn sau_ngoac_don_vi_va_toan_tu_lap_khong_abort() {
    let cases = vec![
        (
            format!(
                "fn main():\n    print({}1{})\n",
                "(".repeat(300),
                ")".repeat(300)
            ),
            "quá sâu",
        ),
        (
            format!(
                "fn main():\n    let x = {}1{}\n",
                "[".repeat(300),
                "]".repeat(300)
            ),
            "quá sâu",
        ),
        (
            format!("fn main():\n    print({}1)\n", "-".repeat(300)),
            "quá sâu",
        ),
        (
            format!("fn main():\n    print({}true)\n", "not ".repeat(300)),
            "quá sâu",
        ),
        (
            format!("fn main():\n    print({}1)\n", "none ?? ".repeat(300)),
            "quá sâu",
        ),
        (
            format!(
                "fn main():\n    print({}1{})\n",
                "f(".repeat(300),
                ")".repeat(300)
            ),
            "quá sâu",
        ),
        (
            format!(
                "fn main():\n    match Some(1):\n        {}x{ }: print(1)\n",
                "Some(".repeat(300),
                ")".repeat(300)
            ),
            "quá sâu",
        ),
        (
            format!("let x: {}int{} = 1\n", "ref[".repeat(300), "]".repeat(300)),
            "quá sâu",
        ),
    ];
    for (src, tk) in cases {
        check_sau(src, tk);
    }
}

#[test]
fn chuoi_toan_tu_dai_bi_chan_con_ngan_van_qua() {
    let dai = format!("fn main():\n    print({})\n", vec!["1"; 5000].join(" + "));
    check_sau(dai, "quá dài");
    let ngan = format!("fn main():\n    print({})\n", vec!["1"; 100].join(" + "));
    let out = parse_stack_lon(ngan);
    assert!(
        out.diagnostics.is_empty(),
        "chuỗi 100 số hạng hợp lệ: {:?}",
        out.diagnostics
            .iter()
            .map(|d| (d.code.short, d.message.clone()))
            .collect::<Vec<_>>()
    );
    // Postfix dài cũng bị chặn bằng chiều cao cây.
    let postfix = format!("fn main():\n    print(x{})\n", ".a".repeat(500));
    check_sau(postfix, "quá dài");
}
