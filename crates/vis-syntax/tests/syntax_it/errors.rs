// SPDX-License-Identifier: MIT OR Apache-2.0
//! Thu hồi theo câu lệnh (**VD-584**, thay hợp đồng “1 lỗi đầu” VD-35) — ngoài 3 ca `!ERR`
//! của golden biểu thức.
//!
//! Parser ghi chẩn đoán rồi đồng bộ tới cuối câu lệnh hỏng và parse tiếp (trần 20 chẩn
//! đoán), không panic, không rơi token; mã lấy từ sổ cú pháp `vis_diag::SYNTAX_CODES`
//! (`VS0201` chung, `VS0202` cho `50%`).

use vis_syntax::{parse, Mode};

fn diags(src: &str) -> Vec<(String, usize, String)> {
    let out = parse(src, Mode::Script);
    out.diagnostics
        .iter()
        .map(|d| (d.code_str().to_string(), d.span.start, d.message.clone()))
        .collect()
}

#[test]
fn moi_tep_loi_dung_mot_loi_dau() {
    // Nguồn hỏng do parser (lexer sạch): mỗi tệp đúng **1** chẩn đoán, không panic.
    let bad = [
        "let x =\n",             // thiếu vế phải
        "fn f(:\n    x\n",       // tham số hỏng
        "if :\n",                // thiếu điều kiện
        "1 +\n",                 // thiếu toán hạng
        "a .. b .. c",           // khoảng không kết hợp
        "1 < x < 10",            // so sánh không kết hợp
        "match s:\n    A(:\n",   // pattern hỏng
        "let m = {\"a\" 1}\n",   // map thiếu ':'
        "xs[0\n",                // thiếu ']'
        "f(1, --\n",             // tham số có tên thiếu tên
        "1 2\n",                 // thiếu NEWLINE sau câu lệnh (§A.2)
        "let x = 1 let y = 2\n", // thiếu NEWLINE giữa hai câu lệnh
        // **SỬA KÈM LÝ DO (ST-83, VD-109)**: `assert <expr>` là cú pháp **hợp lệ** (soft keyword đầu
        // câu lệnh) ⇒ ca cũ `assert xs == [...]` nay **0 lỗi**; thay bằng ca vẫn hỏng cú pháp: thiếu
        // xuống dòng giữa `assert` và toán hạng thứ hai.
        "assert 1 2\n",
    ];
    for src in bad {
        let d = diags(src);
        assert_eq!(
            d.len(),
            1,
            "nguồn {src:?} phải đúng **1** lỗi đầu, thật {}: {d:?}",
            d.len()
        );
        assert_eq!(d[0].0, "VS0201", "nguồn {src:?}: mã phải là VS0201");
        assert!(
            d[0].1 > 0,
            "nguồn {src:?}: lỗi phải tại chỗ vi phạm (không phải token đầu)"
        );
        // **VD-584**: thu hồi không được rơi token — CST vẫn lossless trên đường lỗi.
        let out = parse(src, Mode::Script);
        assert!(day_du_la(&out), "nguồn {src:?}: token bị rơi khỏi leaves()");
        assert_eq!(out.cst.render(&out.text), out.text, "nguồn {src:?}");
    }
}

#[test]
fn ba_ca_err_cua_golden_dung_ma_va_vi_tri() {
    // Hai ca không kết hợp: lỗi tại **toán tử thứ hai**, không phải đầu tệp.
    // (**VD-584**: kiểm chẩn đoán **đầu** — thu hồi có thể thêm chẩn đoán phụ sau đó.)
    for src in ["a .. b .. c", "1 < x < 10", "1 < x <= 10"] {
        let d = diags(src);
        assert!(!d.is_empty(), "{src:?}: phải có lỗi");
        assert_eq!(d[0].0, "VS0201");
        assert!(d[0].1 > 0, "{src:?}: lỗi không được báo ở token đầu");
    }
    // `50%`: VS0202 + gợi ý `50pct` (L3, golden #30) — kể cả trong đối số/so sánh (ST-794).
    for src in ["50%", "print(50%)", "[50%]", "if 50% > 0"] {
        let d = diags(src);
        assert!(!d.is_empty(), "{src:?}: phải có lỗi");
        assert_eq!(d[0].0, "VS0202", "{src:?}: {:?}", d[0]);
        assert!(
            d[0].2.contains("50pct"),
            "{src:?}: thông điệp phải gợi ý `50pct`: {:?}",
            d[0].2
        );
        assert!(d[0].1 > 0, "{src:?}: lỗi phải tại `%`, không phải đầu tệp");
    }
}

fn has_kind(n: &vis_syntax::Node, kind: vis_syntax::NodeKind) -> bool {
    n.kind == kind || n.children().any(|c| has_kind(c, kind))
}

/// **S186 lát 0 (parser recovery)**: mọi token sig (không chú thích/EOF) phải có mặt
/// đúng thứ tự trong `leaves()` — token bị rơi khi `Err` unwind sẽ lộ ở đây dù
/// `render` tự lấp gap vẫn khớp.
fn day_du_la(out: &vis_syntax::ParseOutput) -> bool {
    let toks = &out.cst.tokens;
    let loc = |k: &vis_syntax::Kind| {
        !matches!(
            k,
            vis_syntax::Kind::Comment | vis_syntax::Kind::DocComment | vis_syntax::Kind::Eof
        )
    };
    let mong: Vec<u32> = toks
        .iter()
        .enumerate()
        .filter(|(_, t)| loc(&t.kind))
        .map(|(i, _)| i as u32)
        .collect();
    let co: Vec<u32> = out
        .cst
        .leaves()
        .into_iter()
        .filter(|i| loc(&toks[*i as usize].kind))
        .collect();
    co == mong
}

fn tim_kind(n: &vis_syntax::Node, kind: vis_syntax::NodeKind) -> Option<&vis_syntax::Node> {
    if n.kind == kind {
        return Some(n);
    }
    n.children().find_map(|c| tim_kind(c, kind))
}

#[test]
fn tep_sach_khong_co_chan_doan() {
    for src in [
        "let x = 1\n",
        "fn f(a: int) -> int:\n    a + 1\n",
        "match s:\n    A: 1\n    B(x): x\n",
        "1 + 2 * 3",
        // Tệp **không có newline cuối** kết thúc trong khối: lexer sinh DEDENT ngầm ở EOF mà
        // không sinh NEWLINE trước nó (SPEC-lex §4.6) ⇒ parser phải chấp nhận (review vòng 2).
        "fn f():\n    1",
        "if x:\n    y",
        "match s:\n    A: 1",
        "type T:\n    a: int",
        "fn f():\n    if x: y",
    ] {
        assert!(
            diags(src).is_empty(),
            "nguồn {src:?} phải sạch chẩn đoán, thật {:?}",
            diags(src)
        );
    }
    // `self` là primary của A.3 ⇒ thân method phải parse được.
    for src in ["self.x\n", "self.f(1)\n", "self\n", "self.a.b = 1\n"] {
        let out = parse(src, Mode::Script);
        assert!(
            out.diagnostics.is_empty(),
            "nguồn {src:?} phải sạch chẩn đoán, thật {:?}",
            out.diagnostics
        );
    }
    let out = parse("self.f(1)\n", Mode::Script);
    assert!(
        has_kind(&out.cst.root, vis_syntax::NodeKind::Call),
        "`self.f(1)` phải có node Call"
    );
    assert!(
        has_kind(&out.cst.root, vis_syntax::NodeKind::Field),
        "`self.x` phải có node field"
    );
}

/// **S186 lát 0 (VD-584)**: hai lỗi trong thân hàm phải thu hồi tại chỗ — FnDecl + các
/// câu lệnh lành (let y, return) còn nguyên trong cây.
#[test]
fn hai_loi_trong_than_ham_thu_hoi() {
    let src = "fn main():\n    let x =\n    let y = 1\n    1 +\n    return y\n";
    let out = parse(src, Mode::Script);
    let d = diags(src);
    assert_eq!(d.len(), 2, "phải đúng 2 chẩn đoán: {d:?}");
    assert!(d.iter().all(|x| x.0 == "VS0201"), "cả hai VS0201: {d:?}");
    assert_eq!(d[0].1, 22, "lỗi 1 tại NEWLINE sau `let x =`: {d:?}");
    assert_eq!(d[1].1, 44, "lỗi 2 tại NEWLINE sau `1 +`: {d:?}");
    let f = tim_kind(&out.cst.root, vis_syntax::NodeKind::FnDecl)
        .expect("FnDecl phải còn trong cây sau thu hồi");
    assert!(
        has_kind(f, vis_syntax::NodeKind::LetStmt),
        "LetStmt (y) phải còn trong thân hàm"
    );
    assert!(
        has_kind(f, vis_syntax::NodeKind::ReturnStmt),
        "ReturnStmt phải còn trong thân hàm"
    );
    assert!(day_du_la(&out), "mọi token sig phải còn trong leaves()");
    assert_eq!(out.cst.render(&out.text), out.text);
}

/// **S186 review P1**: thụt lề sai cấp (INDENT thừa ở đầu tệp / trong khối) phải là
/// chẩn đoán, không bị nuốt lặng thành lá khi thu hồi.
#[test]
fn thut_le_sai_cap_phai_thanh_chan_doan() {
    for src in [
        "  let x = 1\n",
        "fn f():\n    let x = 1\n        let y = 2\n",
    ] {
        let out = parse(src, Mode::Script);
        let d = diags(src);
        assert!(
            d.iter().any(|x| x.0 == "VS0201"),
            "{src:?}: thụt lề sai cấp phải có VS0201: {d:?}"
        );
        assert!(day_du_la(&out), "{src:?}: token không được rơi");
        assert_eq!(out.cst.render(&out.text), out.text, "{src:?}");
    }
}

/// **S186 lát 0**: lỗi tại EOF phải dừng gọn (1 chẩn đoán, không treo) và không rơi token.
#[test]
fn loi_tai_eof_khong_lap_vo_han() {
    for (src, muon) in [("let x =", 7usize), ("fn f(:", 5usize)] {
        let out = parse(src, Mode::Script);
        let d = diags(src);
        assert_eq!(d.len(), 1, "{src:?}: đúng 1 chẩn đoán: {d:?}");
        assert_eq!(d[0].0, "VS0201", "{src:?}: {d:?}");
        assert_eq!(d[0].1, muon, "{src:?}: vị trí lỗi: {d:?}");
        assert!(
            day_du_la(&out),
            "{src:?}: token trước điểm lỗi không được rơi"
        );
        assert_eq!(out.cst.render(&out.text), out.text, "{src:?}");
    }
}

/// **S186 lát 0**: lỗi trong khối thụt lề không được ăn mất DEDENT — câu lệnh sau
/// khối ở cấp tệp vẫn parse thành LetStmt riêng.
#[test]
fn loi_trong_khoi_sau_dedent_nguyen_cau() {
    let src = "fn f():\n    ...\nlet z = 1\n";
    let out = parse(src, Mode::Script);
    let d = diags(src);
    assert_eq!(d.len(), 1, "đúng 1 chẩn đoán: {d:?}");
    assert_eq!(d[0].0, "VS0201", "{d:?}");
    assert_eq!(d[0].1, 12, "lỗi tại `..` đầu dòng 2: {d:?}");
    assert!(
        tim_kind(&out.cst.root, vis_syntax::NodeKind::FnDecl).is_some(),
        "FnDecl phải còn trong cây"
    );
    assert!(
        out.cst
            .root
            .children()
            .any(|c| c.kind == vis_syntax::NodeKind::LetStmt),
        "LetStmt (z) phải ở cấp tệp sau DEDENT"
    );
    assert!(day_du_la(&out), "mọi token sig phải còn trong leaves()");
    assert_eq!(out.cst.render(&out.text), out.text);
}

/// **S186 lát 0**: trần chẩn đoán — 25 lỗi độc lập bị chặn đúng ở 20 (raw-node + dừng).
#[test]
fn tran_chan_doan_dung_o_max() {
    let src = "1 +\n".repeat(25);
    let d = diags(&src);
    assert_eq!(d.len(), 20, "phải dừng đúng trần 20: {} chẩn đoán", d.len());
    assert!(d.iter().all(|x| x.0 == "VS0201"), "tất cả VS0201");
    let out = parse(&src, Mode::Script);
    assert!(
        day_du_la(&out),
        "token sau trần vẫn phải còn trong leaves() (raw)"
    );
    assert_eq!(out.cst.render(&out.text), out.text);
}

/// **Sóng 161 (VD-559)**, giữ kỳ vọng đo thật ở **VD-584** — hai dòng đều hỏng cuối dòng
/// (`$` lexer dòng 1, `@` dòng 2): đúng **2** chẩn đoán theo thứ tự nguồn. Token `$` bị
/// lexer loại khỏi luồng sig nên câu dòng 1 vẫn kết thúc ở NEWLINE sạch (không phát sinh
/// chẩn đoán parser tại `$` như dự đoán ban đầu của checklist); dòng 2 thiếu NEWLINE tại
/// `@` là chẩn đoán parser duy nhất. Không panic, không nuốt lỗi sau.
#[test]
fn hai_loi_doc_lap_giu_thu_tu_va_khong_panic() {
    let src = "let a = 1 $\nlet b = 2 @\n";
    let d = diags(src);
    assert_eq!(d.len(), 2, "phải đúng 2 chẩn đoán: {d:?}");
    assert_eq!(d[0].0, "VS0103", "lỗi 1 phải là lexer: {d:?}");
    assert_eq!(d[0].1, 10, "lỗi 1 tại `$` (byte 10): {d:?}");
    assert_eq!(
        d[1].0, "VS0201",
        "lỗi 2 phải là parser (thiếu NEWLINE dòng 2): {d:?}"
    );
    assert_eq!(d[1].1, 22, "lỗi 2 tại `@` (byte 22): {d:?}");
}

#[test]
fn gan_trong_dieu_kien_if_while_goi_y_so_sanh() {
    // **ST-604 (VD-670)**: `if/while/elif x = …` ⇒ `VS0201` + gợi ý `==`.
    let co_loi = [
        "if x = 5:\n    print(x)\n",
        "while x = 5:\n    print(x)\n",
        "if x:\n    print(1)\nelif y = 2:\n    print(2)\n",
    ];
    for src in co_loi {
        let ds = diags(src);
        assert!(
            ds.iter()
                .any(|(c, _, m)| c == "VS0201" && m.contains("so sánh dùng `==`")),
            "phải có gợi ý `==` cho {src:?}: {ds:?}"
        );
    }
    // `if let` và so sánh đúng không được mang gợi ý này.
    let sach = [
        "if let v = x:\n    print(v)\n",
        "if x == 5:\n    print(x)\n",
    ];
    for src in sach {
        let ds = diags(src);
        assert!(
            ds.iter().all(|(_, _, m)| !m.contains("so sánh dùng `==`")),
            "không được gợi ý sai cho {src:?}: {ds:?}"
        );
    }
}

/// **ST-794** — gợi ý Python-ism ở đầu câu: `import`/`from … import`/`def`/`class`.
#[test]
fn goi_y_python_import_def_class_from() {
    for (src, goi_y) in [
        ("import std.str\n", "use std.<module>"),
        ("from std.str import upper\n", "from … import …"),
        ("def f():\n    1\n", "`fn tên"),
        ("class A:\n    1\n", "`type`/`enum`"),
    ] {
        let d = diags(src);
        assert!(!d.is_empty(), "{src:?}: phải có lỗi");
        assert_eq!(d[0].0, "VS0201", "{src:?}: {:?}", d[0]);
        assert!(
            d[0].2.contains(goi_y),
            "{src:?}: cần gợi ý {goi_y:?}: {:?}",
            d[0].2
        );
    }
}
