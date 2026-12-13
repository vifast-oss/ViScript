// SPDX-License-Identifier: MIT OR Apache-2.0
//! Hồi quy từ fuzz — mỗi ca ở đây là một lỗi **có thật** đã bắt được, thu nhỏ lại.
//!
//! | Ca | Nguồn gốc | Triệu chứng |
//! |---|---|---|
//! | `R-01` | `vis-lex-fuzz --seed 7` ca 161 (2026-11-12) | dòng/cột sai sau newline **trong** chuỗi nhiều dòng hoặc trong nội suy |

use vis_syntax::lex::verify;
use vis_syntax::{lex, parse, Kind, Mode};

fn token_text<'a>(out: &'a vis_syntax::LexOutput, text: &str) -> &'a vis_syntax::Token {
    out.tokens
        .iter()
        .find(|t| t.text == text)
        .unwrap_or_else(|| panic!("không thấy token {text:?}"))
}

/// R-01: `bump_char` cũ không đếm dòng khi ký tự là `\n`, nên mọi token sau một newline nằm
/// trong `"""…"""` (hoặc trong `{expr}` của nội suy) bị lệch dòng/cột — và bất biến
/// [`verify::violations`] bắt được ngay.
#[test]
fn r01_dong_dem_sau_newline_trong_chuoi_va_noi_suy() {
    let src = "\"\"\"a\nb\"\"\"\nx\n";
    let out = lex(src, Mode::Script);
    assert_eq!(verify::violations(&out), Vec::<String>::new());
    assert_eq!(out.tokens[0].kind, Kind::MultiStr);
    let x = token_text(&out, "x");
    assert_eq!((x.line, x.col), (3, 1), "token sau chuỗi nhiều dòng");

    let src = "\"{a\nb}\"\ny\n";
    let out = lex(src, Mode::Script);
    assert_eq!(verify::violations(&out), Vec::<String>::new());
    let y = token_text(&out, "y");
    assert_eq!((y.line, y.col), (3, 1), "token sau nội suy có newline");
}

/// **ST-783 (R-02)** — record pattern `{ name: n, .. }` (SPEC.md §3.4) từng bị `VS0201` vì
/// `parse_pattern` ăn **hai** dấu `:`; nguồn hợp lệ chỉ có một.
#[test]
fn r02_record_pattern_mot_hai_cham() {
    let src = "type P:\n    name: str\n    tuoi: int\n\nfn f(p: P) -> str:\n    match p:\n        { name: n, .. }: n\n\nfn main():\n    print(f(P(name: \"An\", tuoi: 3)))\n";
    let out = parse(src, Mode::Script);
    assert!(
        out.diagnostics.is_empty(),
        "record pattern phải parse sạch, thật: {:?}",
        out.diagnostics
            .iter()
            .map(|d| (d.code.short, d.line, d.col, d.message.clone()))
            .collect::<Vec<_>>()
    );
    // Đúng **một** dấu `:` vẫn là lỗi (không nới lỏng cú pháp).
    let hong = "type P:\n    name: str\n\nfn f(p: P) -> str:\n    match p:\n        { name:: n, .. }: n\n\nfn main():\n    print(f(P(name: \"An\")))\n";
    assert!(
        !parse(hong, Mode::Script).diagnostics.is_empty(),
        "`name:: n` phải bị từ chối"
    );
}

/// Cùng gốc lỗi nhưng qua chuỗi thô nhiều dòng `r"""…"""` (không escape, không nội suy).
#[test]
fn r01b_chuoi_tho_nhieu_dong() {
    let src = "r\"\"\"a\nb\"\"\"\nz\n";
    let out = lex(src, Mode::Script);
    assert_eq!(verify::violations(&out), Vec::<String>::new());
    assert_eq!(out.tokens[0].kind, Kind::RawMulti);
    assert_eq!(
        (token_text(&out, "z").line, token_text(&out, "z").col),
        (3, 1)
    );
}

/// **ST-822/ST-826** — sexp của range thiếu vế trong `[]` phải **phân biệt** `[..2]` với `[2..]`
/// (trước đây cả hai in `(.. 2)`).
#[test]
fn r03_sexp_range_thieu_ve_trong_index() {
    for (src, mong) in [
        ("xs[..2]\n", "(index xs (.. _ 2))"),
        ("xs[2..]\n", "(index xs (.. 2 _))"),
        ("xs[..]\n", "(index xs (.. _ _))"),
        ("xs[1..2]\n", "(index xs (.. 1 2))"),
        ("xs[1..=2]\n", "(index xs (..= 1 2))"),
    ] {
        let out = parse(src, Mode::Script);
        assert!(out.diagnostics.is_empty(), "{src:?}: {:?}", out.diagnostics);
        assert_eq!(out.cst.sexp_expr().as_deref(), Some(mong), "{src:?}");
    }
}
