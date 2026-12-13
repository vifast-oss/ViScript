// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-12 — test ĐỎ TRƯỚC (D2-05)** của kiểm kiểu VS0 (`crates/vis-types/src/tyck`).
//!
//! # Quy ước (để review được)
//!
//! Mỗi ca là **một chương trình nhỏ, tự chứa** (khai đủ `fn`/`let`/`type`/`enum`) + kỳ vọng ghi
//! ngay **trên** ca:
//!
//! ```text
//! // kỳ vọng: ok(int)      ⇒ hạ + kiểm **0 chẩn đoán**, `value_type()` in ra đúng `int`
//! // kỳ vọng: !VS0412      ⇒ **đúng một** chẩn đoán mang mã `VS0412`
//! ```
//!
//! `ok(<kiểu>)` in theo `TypeTable::show` (bản ghi/enum ra **tên**, còn lại theo `Type::name`:
//! `int`, `int?`, `list[int]`, `map[str, int]`, `Result[int, str]`, `()`, `{error}`).
//! `value_type()` = kiểu của **biểu thức cấp tệp cuối** (không có ⇒ `()`).
//!
//! Ca nào cố ý dùng tên **giá trị** tự do thì ghi lý do trong comment (VD-45: Permissive).

use vis_hir::TypeTable;
use vis_syntax::{lex, parse, Mode};
use vis_types::{check, lower, CheckOutput};

/// Hạ + kiểm một nguồn; ca phải **parse sạch** và **hạ sạch** (chẩn đoán chỉ được đến từ tyck).
fn run(src: &str) -> (CheckOutput, TypeTable) {
    let p = parse(src, Mode::Script);
    assert!(
        p.diagnostics.is_empty(),
        "ca phải parse sạch: {:?}\nnguồn: {src}",
        p.diagnostics
            .iter()
            .map(|d| d.code_str())
            .collect::<Vec<_>>()
    );
    let h = lower(&p.cst, &lex(src, Mode::Script));
    assert!(
        h.is_clean(),
        "ca phải **hạ** sạch (chẩn đoán hạ: {:?})\nnguồn: {src}",
        h.codes()
    );
    let out = check(&h.hir, &h.symbols, &h.types);
    (out, h.types)
}

/// So một ca; trả `None` nếu đúng, `Some(mô tả)` nếu sai.
fn so_ca(src: &str, want: &str) -> Option<String> {
    let (out, table) = run(src);
    let got = if out.is_clean() {
        format!("ok({})", table.show(&out.value_type()))
    } else {
        format!("!{}", out.codes().join(","))
    };
    if got == want {
        // `ok(())` không được "xanh" nhờ **không kiểm gì** (khung rỗng của pha đỏ).
        if out.types_of_expr.is_empty() {
            return Some(format!(
                "nguồn: {src}\n   muốn: {want}\n   được: {got}\n   nhưng **chưa kiểm biểu thức nào**"
            ));
        }
        return None;
    }
    let diag: Vec<String> = out
        .diags
        .iter()
        .map(|d| format!("{} {}:{} {}", d.code.short, d.line, d.col, d.message))
        .collect();
    Some(format!(
        "nguồn: {src}\n   muốn: {want}\n   được: {got}\n   chẩn đoán: {diag:?}"
    ))
}

fn kiem_nhom(ten: &str, cases: &[(&str, &str)]) {
    let mut sai = Vec::new();
    for (src, want) in cases {
        if let Some(m) = so_ca(src, want) {
            sai.push(m);
        }
    }
    assert!(
        sai.is_empty(),
        "{ten}: {}/{} ca sai\n{}",
        sai.len(),
        cases.len(),
        sai.join("\n---\n")
    );
}

// ---------------------------------------------------------------------------
// 1) Literal + chú thích kiểu (10 ca)
// ---------------------------------------------------------------------------

const LITERAL: &[(&str, &str)] = &[
    // kỳ vọng: ok(int)
    ("1", "ok(int)"),
    // kỳ vọng: ok(float)
    ("1.5", "ok(float)"),
    // kỳ vọng: ok(str)
    ("\"a\"", "ok(str)"),
    // kỳ vọng: ok(bool)
    ("true", "ok(bool)"),
    // kỳ vọng: ok(size)
    ("5mb", "ok(size)"),
    // kỳ vọng: ok(duration)
    ("250ms", "ok(duration)"),
    // kỳ vọng: ok(percent)
    ("50pct", "ok(percent)"),
    // kỳ vọng: ok(bytes)
    ("b\"a\"", "ok(bytes)"),
    // kỳ vọng: ok(path)
    ("p\"./x\"", "ok(path)"),
    // kỳ vọng: ok(char)
    ("'a'", "ok(char)"),
];

// ---------------------------------------------------------------------------
// 2) Số học theo đơn vị (22 ca) — VD-43 #2
// ---------------------------------------------------------------------------

const SO_HOC: &[(&str, &str)] = &[
    // kỳ vọng: ok(int)
    ("1 + 2", "ok(int)"),
    // kỳ vọng: ok(float)
    ("1.5 + 2.5", "ok(float)"),
    // kỳ vọng: ok(size)
    ("5mb + 5mb", "ok(size)"),
    // kỳ vọng: ok(size)
    ("5mb - 1kb", "ok(size)"),
    // kỳ vọng: ok(duration)
    ("250ms + 1s", "ok(duration)"),
    // kỳ vọng: ok(percent)
    ("50pct + 10pct", "ok(percent)"),
    // kỳ vọng: !VS0414 — trộn hai đơn vị (R9: toán tử ⇒ VS0414)
    ("5mb + 1s", "!VS0414"),
    // kỳ vọng: !VS0414 — trộn int với đơn vị
    ("1 + 5mb", "!VS0414"),
    // kỳ vọng: ok(size)
    ("5mb * 2", "ok(size)"),
    // kỳ vọng: ok(size)
    ("2 * 5mb", "ok(size)"),
    // kỳ vọng: ok(size)
    ("5mb / 2", "ok(size)"),
    // kỳ vọng: ok(size)
    ("5mb * 50pct", "ok(size)"),
    // kỳ vọng: ok(size)
    ("50pct * 5mb", "ok(size)"),
    // kỳ vọng: ok(duration)
    ("250ms * 2", "ok(duration)"),
    // kỳ vọng: ok(float) — size / size
    ("5mb / 5mb", "ok(float)"),
    // kỳ vọng: ok(float) — duration / duration
    ("250ms / 250ms", "ok(float)"),
    // kỳ vọng: ok(int) — chia 0 là **runtime**, không phải lỗi kiểu
    // **R7 (VD-178)**: `/` luôn `float`.
    ("1 / 0", "ok(float)"),
    // kỳ vọng: ok(int)
    ("2 ** 3", "ok(int)"),
    // kỳ vọng: ok(int) — mũ âm là runtime
    ("2 ** -1", "ok(int)"),
    // kỳ vọng: !VS0414
    ("5mb ** 2", "!VS0414"),
    // kỳ vọng: ok(str) — **R6b (VD-178)**: `str + str` **nối** (trước: `VS0412`/`VS0414`)
    ("\"a\" + \"b\"", "ok(str)"),
    // kỳ vọng: ok(int)
    ("1 % 2", "ok(int)"),
    // kỳ vọng: ok(size)
    ("5mb % 2", "ok(size)"),
    // kỳ vọng: !VS0414
    ("50pct % 2", "!VS0414"),
    // kỳ vọng: ok(float) — literal int ở vị trí float (§3.5)
    ("1.5 + 1", "ok(float)"),
];

// ---------------------------------------------------------------------------
// 3) So sánh + logic + `??` (16 ca) — VD-43 #3/#4
// ---------------------------------------------------------------------------

const SO_SANH_LOGIC: &[(&str, &str)] = &[
    // kỳ vọng: ok(bool)
    ("1 == 2", "ok(bool)"),
    // kỳ vọng: ok(bool)
    ("1 < 2", "ok(bool)"),
    // kỳ vọng: ok(bool) — so sánh số: int với float được (tỉ lệ)
    ("1 == 1.5", "ok(bool)"),
    // kỳ vọng: !VS0412 — khác đơn vị
    ("5mb < 1s", "!VS0412"),
    // kỳ vọng: ok(bool)
    ("\"a\" < \"b\"", "ok(bool)"),
    // kỳ vọng: !VS0412 — không so chuỗi với số
    ("1 == \"a\"", "!VS0412"),
    // kỳ vọng: ok(bool)
    ("true == false", "ok(bool)"),
    // kỳ vọng: ok(bool)
    ("true and false", "ok(bool)"),
    // kỳ vọng: !VS0412
    ("1 and true", "!VS0412"),
    // kỳ vọng: ok(bool)
    ("not true", "ok(bool)"),
    // kỳ vọng: !VS0412
    ("not 1", "!VS0412"),
    // kỳ vọng: !VS0412
    ("1 or 2", "!VS0412"),
    // kỳ vọng: ok(bool)
    ("true or false and true", "ok(bool)"),
    // kỳ vọng: ok(int)
    ("let x: int? = 5\nx ?? 0", "ok(int)"),
    // kỳ vọng: !VS0412 — vế phải khác kiểu đã bỏ Option
    ("let x: int? = 5\nx ?? \"a\"", "!VS0412"),
    // kỳ vọng: !VS0412 — `??` cần vế trái là `T?`
    ("let x: int = 5\nx ?? 0", "!VS0412"),
];

// ---------------------------------------------------------------------------
// 4) Kiến trúc: list/map/record/enum/`T?`/trường (17 ca) — VD-43 #1/#6
// ---------------------------------------------------------------------------

const KIEN_TRUC: &[(&str, &str)] = &[
    // kỳ vọng: ok(list[int])
    ("[1, 2]", "ok(list[int])"),
    // kỳ vọng: !VS0412 — phần tử khác kiểu
    ("[1, \"a\"]", "!VS0412"),
    // kỳ vọng: ok(map[str, int])
    ("{\"a\": 1}", "ok(map[str, int])"),
    // kỳ vọng: !VS0412
    ("{\"a\": 1, \"b\": \"x\"}", "!VS0412"),
    // kỳ vọng: ok(list[int]) — `[]` lấy kiểu từ chú thích
    ("let x: list[int] = []\nx", "ok(list[int])"),
    // kỳ vọng: ok(User) — bản ghi ẩn danh so khớp **cấu trúc** với `type User`
    (
        "type User:\n    name: str\n    age: int\nlet u: User = {name: \"An\", age: 20}\nu",
        "ok(User)",
    ),
    // kỳ vọng: !VS0412 — trường sai kiểu
    (
        "type User:\n    name: str\nlet u: User = {name: 1}\nu",
        "!VS0412",
    ),
    // **ST-818**: `with` cập nhật trường **không tồn tại** dùng cùng mã truy cập trường
    // (`VS0405`), không còn `VS0403` của ctor.
    (
        "type User:\n    name: str\nlet u: User = {name: \"An\"}\nu with age: 1",
        "!VS0405",
    ),
    // kỳ vọng: !VS0412 — `with` sai kiểu trường
    (
        "type User:\n    name: str\nlet u: User = {name: \"An\"}\nu with name: 1",
        "!VS0412",
    ),
    // kỳ vọng: ok(Shape) — enum literal có đối số
    (
        "enum Shape:\n    Circle(r: float)\n    Empty\nShape.Circle(1.0)",
        "ok(Shape)",
    ),
    // kỳ vọng: !VS0412 — đối số biến thể sai kiểu
    (
        "enum Shape:\n    Circle(r: float)\nShape.Circle(\"a\")",
        "!VS0412",
    ),
    // kỳ vọng: !VS0401 — sai số đối số biến thể
    (
        "enum Shape:\n    Circle(r: float)\nShape.Circle(1.0, 2.0)",
        "!VS0401",
    ),
    // kỳ vọng: ok(Shape) — biến thể không đối số
    (
        "enum Shape:\n    Circle(r: float)\n    Empty\nlet s: Shape = Shape.Empty\ns",
        "ok(Shape)",
    ),
    // kỳ vọng: ok(str) — truy cập trường
    (
        "type User:\n    name: str\nlet u: User = {name: \"A\"}\nu.name",
        "ok(str)",
    ),
    // **SỬA KÈM LÝ DO (ST-50, Agent 0: VS0605 sai sổ — trường là lỗi kiểu)**: truy cập trường
    // không có trên **bản ghi** ⇒ **`VS0405`** (một mã duy nhất); trước là `VS0403`.
    (
        "type User:\n    name: str\nlet u: User = {name: \"A\"}\nu.age",
        "!VS0405",
    ),
    // kỳ vọng: !VS0412 — `.` trên `T?` phải dùng `?.`
    ("let x: int? = 5\nx.foo", "!VS0412"),
    // kỳ vọng: !VS0303 — tên **kiểu** không tồn tại (R9: tách khỏi VS0301 tên giá trị)
    ("let x: Unknown = 1\nx", "!VS0303"),
];

// ---------------------------------------------------------------------------
// 5) Hàm: số đối số, kiểu đối số, `?`, tham số mặc định, lambda (20 ca)
// ---------------------------------------------------------------------------

const HAM: &[(&str, &str)] = &[
    // kỳ vọng: ok(int)
    ("fn f(a: int) -> int:\n    a\nf(1)", "ok(int)"),
    // kỳ vọng: !VS0412
    ("fn f(a: int) -> int:\n    a\nf(\"a\")", "!VS0412"),
    // kỳ vọng: !VS0401 — thiếu đối số
    ("fn f(a: int, b: int) -> int:\n    a\nf(1)", "!VS0401"),
    // kỳ vọng: !VS0401 — thừa đối số
    ("fn f(a: int) -> int:\n    a\nf(1, 2)", "!VS0401"),
    // kỳ vọng: !VS0412 — `return` sai kiểu
    ("fn f(a: int) -> int:\n    \"a\"\nf(1)", "!VS0412"),
    // kỳ vọng: !VS0412
    ("fn f() -> str:\n    1\nf()", "!VS0412"),
    // kỳ vọng: ok(int) — tham số có tên `--b`
    ("fn g(a: int, --b: int = 1) -> int:\n    a\ng(1, --b: 2)", "ok(int)"),
    // kỳ vọng: !VS0412 — đối số có tên sai kiểu
    (
        "fn g(a: int, --b: int = 1) -> int:\n    a\ng(1, --b: \"x\")",
        "!VS0412",
    ),
    // kỳ vọng: !VS0401 — thiếu tham số bắt buộc
    ("fn g(a: int, --b: int = 1) -> int:\n    a\ng()", "!VS0401"),
    // kỳ vọng: !VS0401 — lambda **một** đối số, gọi **hai** đối số
    ("let f = (x) => x\nf(1, 2)", "!VS0401"),
    // kỳ vọng: ok({chua-suy}) — parser VS0 **chưa** nhận kiểu cho tham số lambda (`(x: int) =>` ⇒
    // `VS0201`), nên tham số là `{chua-suy}` (ST-11 + ST-515e Unknown) và kiểu gọi cũng vậy; suy kiểu lambda
    // hai chiều thuộc ST-14. Ca này khoá **hành vi hiện tại**, ghi ở JOURNAL.
    ("let f = (x) => x\nf(1)", "ok({chua-suy})"),
    // kỳ vọng: ok(int) — truyền hàm làm đối số
    (
        "fn apply(f: fn(int) -> int, x: int) -> int:\n    f(x)\nfn inc(y: int) -> int:\n    y + 1\napply(inc, 1)",
        "ok(int)",
    ),
    // kỳ vọng: !VS0412 — đối số hàm sai kiểu
    (
        "fn apply(f: fn(int) -> int, x: int) -> int:\n    f(x)\napply(1, 1)",
        "!VS0412",
    ),
    // kỳ vọng: ok(int?) — tự nâng `T → T?` ở **trả về**
    ("fn f(x: int) -> int?:\n    x\nf(1)", "ok(int?)"),
    // kỳ vọng: !VS0412 — `?` trên kiểu không phải `T?`
    ("fn f(x: int) -> int:\n    x?\nf(1)", "!VS0412"),
    // kỳ vọng: !VS0412 — **SỬA KỲ VỌNG CŨ KÈM LÝ DO (ST-12b, Agent 0 cho phép)**: `?` trên `T?`
    // chỉ dùng được khi hàm trả `U?` (§4.4); ca này từng khoá **hành vi sai** (`ok(int)`).
    ("fn f(x: int?) -> int:\n    x?\nf(5)", "!VS0412"),
    // kỳ vọng: !VS0412 — `?` cho `int` nhưng hàm trả `str`
    ("fn f(x: int?) -> str:\n    x?\nf(5)", "!VS0412"),
    // kỳ vọng: ok(int?) — gọi hàm trả `T?`
    ("fn f(x: int?) -> int?:\n    x\nf(5)", "ok(int?)"),
    // kỳ vọng: ok(int) — tham số mặc định dùng được
    ("fn f(a: int = 1) -> int:\n    a\nf()", "ok(int)"),
    // kỳ vọng: !VS0412 — giá trị mặc định sai kiểu
    ("fn f(a: int = \"x\") -> int:\n    a\nf()", "!VS0412"),
];

#[test]
fn literal_va_chu_thich_kieu() {
    kiem_nhom("literal", LITERAL);
}

#[test]
fn so_hoc_theo_don_vi() {
    kiem_nhom("số học", SO_HOC);
}

#[test]
fn so_sanh_logic_va_coalesce() {
    kiem_nhom("so sánh/logic", SO_SANH_LOGIC);
}

#[test]
fn kien_truc_list_map_record_enum() {
    kiem_nhom("kiến trúc", KIEN_TRUC);
}

#[test]
fn ham_doi_so_va_optional() {
    kiem_nhom("hàm", HAM);
}

#[test]
fn const_chu_trinh_bi_bat_tinh_voi_vs0304() {
    // **ST-315d (VD-291 §3.4)** — chu trình `const` hai chiều và tự tham chiếu bị bắt tĩnh.
    let (out, _) = run("const A: int = B\nconst B: int = A\nfn main():\n    print(A)\n");
    assert_eq!(
        out.codes(),
        vec!["VS0304", "VS0304"],
        "mỗi const trong chu trình phải một chẩn đoán VS0304"
    );
    let (tu, _) = run("const A: int = A\nfn main():\n    print(A)\n");
    assert_eq!(
        tu.codes(),
        vec!["VS0304"],
        "tự tham chiếu cũng là chu trình"
    );
    // Chu trình đi qua thân `if` (không chỉ biểu thức trực tiếp).
    let (ifc, _) =
        run("const A: int = if true: B else: 0\nconst B: int = A\nfn main():\n    print(A)\n");
    assert_eq!(ifc.codes(), vec!["VS0304", "VS0304"], "chu trình qua `if`");
    // Hình kim cương `A→B,C; B,C→D` không phải chu trình.
    let (diamond, _) = run(
        "const D: int = 1\nconst B: int = D\nconst C: int = D\nconst A: int = B + C\nfn main():\n    print(A)\n",
    );
    assert!(
        diamond.is_clean(),
        "kim cương không được báo: {:?}",
        diamond.codes()
    );
    // SCC ba đỉnh (A→B,C; B→A; C→B): **cả 3** đều nằm trong chu trình, không chỉ A/B.
    let (scc, _) =
        run("const A: int = B + C\nconst B: int = A\nconst C: int = B\nfn main():\n    print(A)\n");
    assert_eq!(
        scc.codes(),
        vec!["VS0304", "VS0304", "VS0304"],
        "SCC phải báo đủ 3 const"
    );
    // Hai chu trình rời nhau ⇒ 4 chẩn đoán, không nuốt chu trình thứ hai.
    let (hai, _) = run(
        "const A: int = B\nconst B: int = A\nconst C: int = D\nconst D: int = C\nfn main():\n    print(A + C)\n",
    );
    assert_eq!(
        hai.codes(),
        vec!["VS0304", "VS0304", "VS0304", "VS0304"],
        "hai chu trình rời phải báo đủ 4"
    );
    // Không báo nhầm chuỗi phụ thuộc hợp lệ.
    let (ok, _) = run("const A: int = 1\nconst B: int = A + 1\nfn main():\n    print(B)\n");
    assert!(
        ok.is_clean(),
        "chuỗi hợp lệ không được báo: {:?}",
        ok.codes()
    );
}

#[test]
fn const_scc_lon_chi_mot_chan_doan_co_tran() {
    // **ST-315d review F2** — SCC > 8 hằng chỉ một chẩn đoán, message có trần tên.
    let n = 20usize;
    let mut src = String::new();
    for i in 0..n {
        src.push_str(&format!("const A{i:02}: int = A{:02} + 1\n", (i + 1) % n));
    }
    src.push_str("fn main():\n    print(A00)\n");
    let (out, _) = run(&src);
    assert_eq!(out.codes(), vec!["VS0304"], "SCC lớn chỉ một chẩn đoán");
    assert!(
        out.diags[0].message.len() < 300,
        "message phải có trần, thật {} byte: {}",
        out.diags[0].message.len(),
        out.diags[0].message
    );
}

#[test]
fn const_hai_scc_roi_chan_doan_theo_thu_tu_nguon() {
    // **ST-315d review F8** — hai SCC rời xen kẽ (A↔C ở dòng 1/3, B↔D ở dòng 2/4);
    // chẩn đoán phải theo **span nguồn** A, B, C, D — không theo thứ tự hoàn tất SCC.
    let (out, _) = run(
        "const A: int = C\nconst B: int = D\nconst C: int = A\nconst D: int = B\nfn main():\n    print(A + B)\n",
    );
    assert_eq!(out.diags.len(), 4, "hai SCC rời phải 4 chẩn đoán");
    let spans: Vec<usize> = out.diags.iter().map(|d| d.span.start).collect();
    let mut sap = spans.clone();
    sap.sort_unstable();
    assert_eq!(spans, sap, "chẩn đoán phải tăng theo span nguồn: {spans:?}");
    assert_eq!(out.codes(), vec!["VS0304", "VS0304", "VS0304", "VS0304"]);
}

/// Tổng số ca phải ≥ 80 (tiêu chí ST-12) — giảm là đỏ.
#[test]
fn du_80_ca() {
    let n = LITERAL.len() + SO_HOC.len() + SO_SANH_LOGIC.len() + KIEN_TRUC.len() + HAM.len();
    assert!(n >= 80, "bảng ca phải ≥ 80, thật {n}");
}

#[test]
fn goi_y_map_dung_index_thay_vi_truong() {
    // **ST-604 (VD-670)**: `.a` trên `map[str, int]` ⇒ `VS0403` + gợi ý `["a"]`.
    let src = "fn main():\n    let m = {\"a\": 1}\n    print(m.a)\n";
    let (out, _) = run(src);
    let msgs: Vec<&str> = out.diags.iter().map(|d| d.message.as_str()).collect();
    assert!(
        msgs.iter()
            .any(|m| m.contains("không có trường `a`") && m.contains("[\"a\"]")),
        "phải có gợi ý map: {msgs:?}"
    );
    // Không gợi ý bừa cho `list[int]`.
    let src2 = "fn main():\n    let xs = [1]\n    print(xs.a)\n";
    let (out2, _) = run(src2);
    assert!(
        out2.diags.iter().all(|d| !d.message.contains("[\"a\"]")),
        "list không được gợi ý index: {:?}",
        out2.diags.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
}
