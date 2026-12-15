// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bất biến cấu trúc của lexer trên một **corpus cố định** — bản chạy trong `gate --fast`.
//!
//! Fuzz 10 phút của ST-04 (`src/bin/vis_lex_fuzz.rs`) kiểm đúng bộ bất biến này trên đầu vào
//! sinh ngẫu nhiên; ở đây chạy bản ngắn, tất định, để cổng bắt được hồi quy ngay.

use unicode_normalization::UnicodeNormalization;
use vis_syntax::lex::verify;
use vis_syntax::{lex, parse, Cst, Elem, Kind, LexOutput, Mode, Node, NodeKind, Span, Token};

/// Đoạn mã đại diện cho từng vùng của SPEC-lex (§2 số, §3 chuỗi, §4 thụt lề, §5 nhập nhằng, §6 lệnh).
const CORPUS: &[&str] = &[
    "",
    "42",
    "1_000_000 0xff 0b101 0b 5kb 5kib 5mib 2h30m 250ms 1d 50pct 12.5pct",
    "1. 1..2 0..=10 1.2..3.4 1e-9 1_ 1__0 9223372036854775808",
    "\"a\\nb\" r\"C:\\raw\" \"a{x:>8}b\" \"{{\" \"{x\"",
    "\"\"\"a\\nb\"\"\" r\"\"\"thô {x}\"\"\" b\"\\x00\\x01\" b\"ố\" p\"./a.txt\"",
    "'a' 'ố' 'ab' '' '",
    "set{1,2} set {1} x??y x?.y f()? a|b a|>b 2**3 x |> f",
    "# c",
    "## doc\nfn f():\n    ## tài liệu trong khối\n    x = 1\n",
    "if x:\n    y\n  z",
    "if x:\n\ty\n",
    "if x:\n    if y:\n        z\n    w\nv",
    "if x:\n    a\n\n# cột 0 vẫn trong khối\n    b\n",
    "(1 +\n 2)\n[1,\n 2]\n{1,\n 2}",
    "x\n|> f\n|> g\ny",
    "x\n\n   |> f",
    "ys = xs\n    .filter(x => x > 0)\n    .map(x => x * 2)\n",
    "xs\n?.len()",
    "xs?\n.len()",
    "xs\n# c\n    .map(f)",
    "xs\n\n    .map(f)",
    "xs\n..b\n",
    "xs\n.[0]\n",
    "use\n    ./util\n",
    "ls\n./script\n",
    "let số_lượng = 1\n",
    "fn tính_tổng(a: int) -> int:\n    return a\n",
    "`~!@#$^&*()[]{}<>?:;,.\\/|=-",
    "ls -5",
    "ls -la --",
    "ls -- -x",
    "echo \"a b\" 'c d'",
    "$HOME $env.PATH $x.y.z",
    "a;b a & a > b a<b",
    "https://x/y#frag",
    "^git",
    "| grep x",
    "a | ^git status",
    "echo\ttiêu",
    "\t\t",
    "\r\n",
    "a\r\nb\r\n",
    "a\rb",
    "é\u{301}",
    "😀",
    "\u{feff}let x = 1",
    "let\u{0}x",
    "x = \"chưa đóng",
    "x = \"{chưa đóng",
    "x = r\"thô {không nội suy}\"",
    "set{set{1}}",
    "0x 0b 0xg 5k 5ki",
    "-9223372036854775808",
    "i64.min",
];

fn check(src: &str, mode: Mode) -> LexOutput {
    let out = lex(src, mode);
    let bad = verify::violations(&out);
    assert!(
        bad.is_empty(),
        "bất biến sai ở mode={mode:?} nguồn={src:?}:\n  {}",
        bad.join("\n  ")
    );
    // Tất định: lex hai lần phải giống hệt (SPEC-lex §0.2).
    let again = lex(src, mode);
    assert_eq!(out, again, "lex không tất định với {src:?}");
    out
}

#[test]
fn corpus_giu_bat_bien_o_ca_hai_che_do() {
    for src in CORPUS {
        for mode in [Mode::Script, Mode::Command] {
            check(src, mode);
        }
    }
}

#[test]
fn nfc_va_nfd_cho_cung_ket_qua_tren_corpus() {
    for src in CORPUS {
        let nfd: String = src.nfd().collect();
        for mode in [Mode::Script, Mode::Command] {
            assert_eq!(
                lex(src, mode),
                lex(&nfd, mode),
                "NFC/NFD lệch ở mode={mode:?} nguồn={src:?}"
            );
        }
    }
}

#[test]
fn moi_ma_loi_tu_vung_deu_phat_duoc() {
    // Mỗi mã VS0101..VS0110 phải có ít nhất một nguồn kích hoạt được (không mã chết).
    let sources: [(Mode, &str, &str); 10] = [
        (Mode::Script, "\"chưa đóng", "VS0101"),
        (Mode::Script, "\"a\\qb\"", "VS0102"),
        (Mode::Script, "`", "VS0103"),
        (Mode::Script, "1_", "VS0104"),
        (Mode::Script, "'ab'", "VS0105"),
        (Mode::Script, "b\"ố\"", "VS0106"),
        (Mode::Script, "x\t= 1", "VS0107"),
        (Mode::Script, "\"{x\"", "VS0108"),
        (Mode::Script, "if x:\n    y\n  z", "VS0109"),
        (Mode::Command, "a^b", "VS0110"),
    ];
    for (mode, src, want) in sources {
        let out = check(src, mode);
        let got: Vec<&str> = out.diagnostics.iter().map(|d| d.code_str()).collect();
        assert!(
            got.contains(&want),
            "nguồn {src:?} không phát {want} (có {got:?})"
        );
    }
}

#[test]
fn span_phu_kin_vung_khong_trong() {
    // Mọi byte nội dung phải nằm trong span của đúng một token (trừ khoảng trắng đã bỏ).
    let src = "let x = 1\nfn f():\n    return x\n";
    let out = lex(src, Mode::Script);
    let mut covered = vec![false; out.text.len()];
    for t in &out.tokens {
        for slot in covered.iter_mut().take(t.span.end).skip(t.span.start) {
            *slot = true;
        }
    }
    for (i, c) in out.text.char_indices() {
        if c.is_whitespace() {
            continue;
        }
        assert!(covered[i], "ký tự {c:?} tại {i} không thuộc token nào");
    }
    assert!(out.tokens.iter().any(|t| t.kind == Kind::Indent));
    assert!(out.tokens.iter().any(|t| t.kind == Kind::Dedent));
}

// ===== ST-923: attach_comments một lượt khớp oracle cũ =====

fn oracle_deepest(node: &mut Node, span: Span) -> &mut Node {
    let child = node.elems.iter().position(|e| match e {
        Elem::Node(n) => n.span.start <= span.start && span.end <= n.span.end,
        Elem::Token(_) => false,
    });
    match child {
        Some(i) => match &mut node.elems[i] {
            Elem::Node(n) => oracle_deepest(n, span),
            Elem::Token(_) => unreachable!(),
        },
        None => node,
    }
}

fn oracle_insert(node: &mut Node, idx: u32, span: Span, toks: &[Token]) {
    let pos = node
        .elems
        .iter()
        .position(|e| match e {
            Elem::Token(i) => toks[*i as usize].span.start > span.start,
            Elem::Node(n) => n.span.start > span.start,
        })
        .unwrap_or(node.elems.len());
    node.elems.insert(pos, Elem::Token(idx));
}

fn oracle_attach(cst: &mut Cst) {
    let comments: Vec<u32> = cst
        .tokens
        .iter()
        .enumerate()
        .filter(|(_, t)| matches!(t.kind, Kind::Comment | Kind::DocComment))
        .map(|(i, _)| i as u32)
        .collect();
    let existing: std::collections::HashSet<u32> = cst.leaves().into_iter().collect();
    let Cst { root, tokens, .. } = cst;
    for idx in comments {
        if existing.contains(&idx) {
            continue;
        }
        let span = tokens[idx as usize].span;
        let node = oracle_deepest(root, span);
        oracle_insert(node, idx, span, tokens);
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn gen_node(rng: &mut Rng, depth: usize, ntok: usize) -> Node {
    let start = (rng.next() % 30) as usize;
    let end = start + (rng.next() % 30) as usize;
    let mut elems = Vec::new();
    let n = (rng.next() % 4) as usize;
    for _ in 0..n {
        if depth > 0 && rng.next().is_multiple_of(3) {
            elems.push(Elem::Node(Box::new(gen_node(rng, depth - 1, ntok))));
        } else {
            elems.push(Elem::Token((rng.next() as usize % ntok) as u32));
        }
    }
    Node::new(NodeKind::Program, Span::new(start, end), elems)
}

/// **ST-942 (F1)** — cây laminar theo cấu trúc: khoảng chỉ-số ident chia đoạn liên tiếp
/// đệ quy ⇒ sibling rời nhau, start phần tử không giảm, span hợp lệ (điều kiện đường
/// nhanh `cay_hop_le` đạt theo cấu trúc). Comment xen timeline nhưng không nằm trong cây.
fn gen_laminar(rng: &mut Rng, depth: usize) -> (Node, Vec<Token>) {
    let n_ident = 6 + (rng.next() as usize % 9);
    let mut toks: Vec<Token> = Vec::new();
    let mut idents: Vec<u32> = Vec::new();
    let mut cur = (rng.next() % 4) as usize;
    for _ in 0..n_ident {
        if rng.next().is_multiple_of(3) {
            let w = 1 + (rng.next() as usize % 3);
            toks.push(Token::new(Kind::Comment, "", Span::new(cur, cur + w), 1, 1));
            cur += w + (rng.next() as usize % 3);
        }
        let w = 1 + (rng.next() as usize % 4);
        idents.push(toks.len() as u32);
        toks.push(Token::new(Kind::Ident, "", Span::new(cur, cur + w), 1, 1));
        cur += w + (rng.next() as usize % 3);
    }
    if rng.next().is_multiple_of(2) {
        let w = 1 + (rng.next() as usize % 3);
        toks.push(Token::new(Kind::Comment, "", Span::new(cur, cur + w), 1, 1));
    }
    fn build(
        rng: &mut Rng,
        toks: &[Token],
        idents: &[u32],
        a: usize,
        b: usize,
        depth: usize,
    ) -> Node {
        let start = toks[idents[a] as usize].span.start;
        let end = toks[idents[b - 1] as usize].span.end;
        let mut elems = Vec::new();
        let mut i = a;
        while i < b {
            if depth > 0 && b - i >= 3 && rng.next().is_multiple_of(3) {
                let take = 1 + (rng.next() as usize % ((b - i) / 2).max(1));
                elems.push(Elem::Node(Box::new(build(
                    rng,
                    toks,
                    idents,
                    i,
                    i + take,
                    depth - 1,
                ))));
                i += take;
            } else {
                elems.push(Elem::Token(idents[i]));
                i += 1;
            }
        }
        Node::new(NodeKind::Program, Span::new(start, end), elems)
    }
    let root = build(rng, &toks, &idents, 0, idents.len(), depth);
    (root, toks)
}

#[test]
fn st923_attach_laminar_khop_oracle() {
    let mut rng = Rng(0x0f1e_2d3c_4b5a_6978);
    for ca in 0..800 {
        let (root, tokens) = gen_laminar(&mut rng, 3);
        let mut got = Cst::new(root.clone(), tokens.clone());
        got.attach_comments();
        let mut want = Cst::new(root, tokens);
        oracle_attach(&mut want);
        assert_eq!(got.root, want.root, "lệch oracle laminar ở ca {ca}");
        let starts: Vec<usize> = got
            .leaves()
            .iter()
            .map(|i| got.tokens[*i as usize].span.start)
            .collect();
        assert!(
            starts.windows(2).all(|w| w[0] <= w[1]),
            "lá phải theo thứ tự start ở ca {ca}: {starts:?}"
        );
        let truoc = got.clone();
        got.attach_comments();
        assert_eq!(got, truoc, "không idempotent ở ca {ca}");
    }
}

#[test]
fn st923_bon_ca_bien_duong_nhanh() {
    let tok = |k: Kind, s: usize, e: usize| Token::new(k, "", Span::new(s, e), 1, 1);

    // 1) Comment trùng start với token: đứng sau token cùng start, trước node kế.
    let toks = vec![
        tok(Kind::Ident, 10, 11),
        tok(Kind::Comment, 10, 12),
        tok(Kind::Ident, 35, 36),
    ];
    let b = Node::new(NodeKind::Suite, Span::new(30, 40), vec![Elem::Token(2)]);
    let root = Node::new(
        NodeKind::Program,
        Span::new(0, 50),
        vec![Elem::Token(0), Elem::Node(Box::new(b))],
    );
    let mut c = Cst::new(root, toks);
    c.attach_comments();
    assert_eq!(c.leaves(), vec![0, 1, 2]);

    // 2) Straddle-phải tại đúng biên trái của con: gắn ở cha sau con.
    let toks = vec![
        tok(Kind::Ident, 35, 36),
        tok(Kind::Comment, 30, 45),
        tok(Kind::Ident, 55, 56),
    ];
    let b = Node::new(NodeKind::Suite, Span::new(30, 40), vec![Elem::Token(0)]);
    let cnode = Node::new(NodeKind::Suite, Span::new(50, 60), vec![Elem::Token(2)]);
    let root = Node::new(
        NodeKind::Program,
        Span::new(0, 100),
        vec![Elem::Node(Box::new(b)), Elem::Node(Box::new(cnode))],
    );
    let mut c2 = Cst::new(root, toks);
    c2.attach_comments();
    assert_eq!(c2.leaves(), vec![0, 1, 2]);

    // 3) Straddle tầng cháu: vẫn gắn trong A giữa A1 và A2, không văng lên root.
    let toks = vec![
        tok(Kind::Ident, 5, 6),
        tok(Kind::Comment, 15, 25),
        tok(Kind::Ident, 25, 26),
    ];
    let a1 = Node::new(NodeKind::Suite, Span::new(0, 20), vec![Elem::Token(0)]);
    let a2 = Node::new(NodeKind::Suite, Span::new(20, 40), vec![Elem::Token(2)]);
    let a = Node::new(
        NodeKind::Suite,
        Span::new(0, 40),
        vec![Elem::Node(Box::new(a1)), Elem::Node(Box::new(a2))],
    );
    let root = Node::new(
        NodeKind::Program,
        Span::new(0, 40),
        vec![Elem::Node(Box::new(a))],
    );
    let mut c3 = Cst::new(root, toks);
    c3.attach_comments();
    assert_eq!(c3.leaves(), vec![0, 1, 2]);

    // 4) Comment ngoài span root: trước phần tử đầu và nối cuối tại root.
    let toks = vec![
        tok(Kind::Comment, 0, 5),
        tok(Kind::Ident, 12, 13),
        tok(Kind::Comment, 25, 30),
    ];
    let root = Node::new(NodeKind::Program, Span::new(10, 20), vec![Elem::Token(1)]);
    let mut c4 = Cst::new(root, toks);
    c4.attach_comments();
    assert_eq!(c4.leaves(), vec![0, 1, 2]);
}

#[test]
fn st923_attach_mot_luot_khop_oracle_ngau_nhien() {
    let mut rng = Rng(0x1234_5678_9abc_def0);
    for ca in 0..1200 {
        let mut tokens = Vec::new();
        for i in 0..6 {
            let start = (rng.next() % 40) as usize;
            let width = (rng.next() % 5) as usize;
            let kind = if i < 3 { Kind::Comment } else { Kind::Ident };
            tokens.push(Token::new(kind, "", Span::new(start, start + width), 1, 1));
        }
        let root = gen_node(&mut rng, 2, tokens.len());
        let mut got = Cst::new(root.clone(), tokens.clone());
        got.attach_comments();
        let mut want = Cst::new(root, tokens);
        oracle_attach(&mut want);
        assert_eq!(got.root, want.root, "lệch oracle ở ca {ca}");
        let truoc = got.clone();
        got.attach_comments();
        assert_eq!(got, truoc, "không idempotent ở ca {ca}");
    }
}

#[test]
fn st923_straddle_zero_width_va_du_phong() {
    let tok = |k: Kind, s: usize, e: usize| Token::new(k, "", Span::new(s, e), 1, 1);
    // Straddle phải: c1 [15,25] ở cha, c2 [16,17] vẫn vào con A.
    let toks = vec![
        tok(Kind::Ident, 10, 11),
        tok(Kind::Ident, 16, 17),
        tok(Kind::Comment, 15, 25),
        tok(Kind::Ident, 30, 31),
        tok(Kind::Comment, 16, 17),
    ];
    let a = Node::new(
        NodeKind::Suite,
        Span::new(10, 20),
        vec![Elem::Token(0), Elem::Token(1)],
    );
    let b = Node::new(NodeKind::Suite, Span::new(30, 40), vec![Elem::Token(3)]);
    let root = Node::new(
        NodeKind::Program,
        Span::new(0, 50),
        vec![Elem::Node(Box::new(a)), Elem::Node(Box::new(b))],
    );
    let mut cst = Cst::new(root, toks);
    cst.attach_comments();
    assert_eq!(cst.leaves(), vec![0, 1, 4, 2, 3]);

    // Zero-width tại biên chung: một chú thích [3,3] thuộc con trước A.
    let two = |cs: Vec<(Kind, usize, usize)>| {
        let toks = vec![
            tok(Kind::Ident, 0, 1),
            tok(Kind::Ident, 4, 5),
            tok(cs[0].0, cs[0].1, cs[0].2),
        ];
        let a = Node::new(NodeKind::Suite, Span::new(0, 3), vec![Elem::Token(0)]);
        let b = Node::new(NodeKind::Suite, Span::new(3, 11), vec![Elem::Token(1)]);
        let root = Node::new(
            NodeKind::Program,
            Span::new(0, 11),
            vec![Elem::Node(Box::new(a)), Elem::Node(Box::new(b))],
        );
        let mut c = Cst::new(root, toks);
        c.attach_comments();
        c.leaves()
    };
    assert_eq!(two(vec![(Kind::Comment, 3, 3)]), vec![0, 2, 1]);
    assert_eq!(two(vec![(Kind::Comment, 3, 8)]), vec![0, 2, 1]);

    // Hai chú thích cùng start: phải rơi dự phòng oracle (A nhận [3,3], B nhận [3,8]).
    let toks = vec![
        tok(Kind::Ident, 0, 1),
        tok(Kind::Ident, 4, 5),
        tok(Kind::Comment, 3, 8),
        tok(Kind::Comment, 3, 3),
    ];
    let a = Node::new(NodeKind::Suite, Span::new(0, 3), vec![Elem::Token(0)]);
    let b = Node::new(NodeKind::Suite, Span::new(3, 11), vec![Elem::Token(1)]);
    let root = Node::new(
        NodeKind::Program,
        Span::new(0, 11),
        vec![Elem::Node(Box::new(a)), Elem::Node(Box::new(b))],
    );
    let mut cst = Cst::new(root, toks);
    cst.attach_comments();
    assert_eq!(cst.leaves(), vec![0, 3, 2, 1]);
}

#[test]
fn st923_khong_laminar_va_idempotent_parse() {
    let tok = |k: Kind, s: usize, e: usize| Token::new(k, "", Span::new(s, e), 1, 1);
    let toks = vec![
        tok(Kind::Ident, 5, 6),
        tok(Kind::Ident, 25, 26),
        tok(Kind::Comment, 12, 15),
    ];
    let a = Node::new(NodeKind::Suite, Span::new(0, 20), vec![Elem::Token(0)]);
    let b = Node::new(NodeKind::Suite, Span::new(10, 30), vec![Elem::Token(1)]);
    let root = Node::new(
        NodeKind::Program,
        Span::new(0, 30),
        vec![Elem::Node(Box::new(a)), Elem::Node(Box::new(b))],
    );
    let mut cst = Cst::new(root, toks);
    cst.attach_comments();
    assert_eq!(cst.leaves(), vec![0, 2, 1], "con đầu tiên chứa trọn thắng");

    for (src, mode) in [
        (
            "# đầu\nlet x = 1 # đuôi\nfn f():\n    ## doc\n    x\n",
            Mode::Script,
        ),
        ("echo hi # c\nls -la # đuôi\n", Mode::Command),
    ] {
        let out = parse(src, mode);
        assert_eq!(out.cst.render(&out.text), out.text, "lossless: {src:?}");
        let mut got = out.cst.clone();
        got.attach_comments();
        assert_eq!(got, out.cst, "attach lặp phải idempotent: {src:?}");
        let so_comment = out
            .cst
            .tokens
            .iter()
            .filter(|t| matches!(t.kind, Kind::Comment | Kind::DocComment))
            .count();
        let leaves = out.cst.leaves();
        let tap: std::collections::HashSet<u32> = leaves.iter().copied().collect();
        let co_comment = leaves
            .iter()
            .filter(|i| {
                matches!(
                    out.cst.tokens[**i as usize].kind,
                    Kind::Comment | Kind::DocComment
                )
            })
            .count();
        assert_eq!(co_comment, so_comment, "đủ chú thích: {src:?}");
        assert_eq!(tap.len(), leaves.len(), "không lá trùng: {src:?}");
    }
}

#[test]
fn st923_attach_quy_mo_20k_dong() {
    let mut src = String::with_capacity(20_000 * 24);
    for i in 0..20_000 {
        src.push_str(&format!("let x{i} = {i} # c{i}\n"));
    }
    let mut out = parse(&src, Mode::Script);
    assert_eq!(out.cst.render(&out.text), out.text);
    let so_comment = out
        .cst
        .tokens
        .iter()
        .filter(|t| t.kind == Kind::Comment)
        .count();
    assert_eq!(so_comment, 20_000);
    let leaves = out.cst.leaves();
    let tap: std::collections::HashSet<u32> = leaves.iter().copied().collect();
    assert_eq!(tap.len(), leaves.len());
    out.cst.attach_comments();
    assert_eq!(out.cst.render(&src), src);
    let leaves2 = out.cst.leaves();
    let tap2: std::collections::HashSet<u32> = leaves2.iter().copied().collect();
    assert_eq!(tap2.len(), leaves2.len());
}
