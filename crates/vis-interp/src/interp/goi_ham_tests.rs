// SPDX-License-Identifier: MIT OR Apache-2.0
//! Test đơn vị của mô-đun gọi hàm interp (`goi_ham`) — tách khỏi `goi_ham.rs`
//! (`ST-1664`/`v0.77.0`) để giữ trần 1.000 dòng/tệp nguồn.
use super::*;

fn ha(src: &str) -> vis_types::HirOutput {
    let src = format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}");
    let lex = vis_syntax::lex(&src, vis_syntax::Mode::Script);
    let out = vis_syntax::parse(&src, vis_syntax::Mode::Script);
    vis_types::lower(&out.cst, &lex)
}

/// `sym` của tham số đầu (`a`) của hàm tên `h` — ô bị rò nếu restore bị bỏ qua.
fn sym_a(h: &vis_types::HirOutput) -> u32 {
    h.hir
        .items
        .iter()
        .find_map(|it| match it {
            HItem::Fn(f) if f.name == "h" => f.params.iter().find(|p| p.name == "a").map(|p| p.sym),
            _ => None,
        })
        .expect("hàm h(a, …)")
}

fn co_o(it: &Interp<'_>, sym: u32) -> bool {
    it.env.borrow().contains_key(&sym)
}

/// **#214 / trap sớm**: default `1 / 0` ⇒ `Abort::Trap` ngay trong vòng gán tham số,
/// trước vòng restore. Tham số đã ghi (`a=7`) không được lọt lại env module.
#[test]
fn st323d_khong_ro_tham_so_khi_trap_default() {
    let h = ha(
        "fn h(a: int, --n: float = 1 / 0) -> float:\n    1.0\n\nfn main() -> float:\n    h(7)\n",
    );
    let a = sym_a(&h);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    assert!(!co_o(&it, a), "trước chạy: ô tham số chưa có");
    assert!(
        matches!(it.run_program(&[]), Err(Abort::Trap(_))),
        "default `1 / 0` phải trap VS0502"
    );
    assert!(
        !co_o(&it, a),
        "#214: ô `a` của h vẫn còn trong env module sau trap sớm"
    );
}

/// **#214 / `Ret` sớm**: `None?` trong default ⇒ `Abort::Ret(None)` thoát hàm tên trước
/// vòng restore; closure bắt `Ret` và trả `None` như thường, nhưng env module phải sạch.
#[test]
fn st323d_khong_ro_tham_so_khi_ret_default() {
    let h = ha("fn boom() -> int?:\n    None\n\nfn h(a: int, --n: int = boom()?) -> int:\n    a\n\nfn main():\n    let f = fn() -> int: h(7)\n    print(f())\n");
    let a = sym_a(&h);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    assert!(!co_o(&it, a), "trước chạy: ô tham số chưa có");
    assert!(
        it.run_program(&[]).is_ok(),
        "`?` trong default trả sớm `None`, không trap"
    );
    assert_eq!(it.take_stdout(), "None\n");
    assert!(
        !co_o(&it, a),
        "#214: ô `a` của h vẫn còn trong env module sau `Ret` sớm"
    );
}
/// **ST-1625 (v0.64.0)**: đường nhanh `recv.len()` (không đối số) phải trả đúng độ dài
/// cho str Unicode (đếm scalar), bytes, list, map; kiểu khác giữ đường cũ.
#[test]
fn st1625_len_nhanh_giu_ngu_nghia() {
    let h = ha("fn main():\n    let s = \"héllo\"\n    print(s.len())\n    let ascii = \"abc\"\n    print(ascii.len())\n    let b: bytes = b\"abc\"\n    print(b.len())\n    let xs = [1, 2, 3]\n    print(xs.len())\n    let m: map[str, int] = {\"a\": 1, \"b\": 2}\n    print(m.len())\n");
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình len");
    assert_eq!(it.take_stdout(), "5\n3\n3\n3\n2\n");
}
/// **ST-1628 (v0.65.0)**: đường nhanh `map.get(k)`/`map.has(k)` một đối số giữ đúng
/// `Some`/`None` và `true`/`false`, kể cả khoá thiếu.
#[test]
fn st1628_map_get_has_nhanh() {
    let h = ha("fn main():\n    let m: map[str, int] = {\"a\": 1}\n    print(m.get(\"a\") ?? 0)\n    print(m.get(\"z\") ?? 0)\n    print(m.has(\"a\"))\n    print(m.has(\"z\"))\n");
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình map.get/has");
    assert_eq!(it.take_stdout(), "1\n0\ntrue\nfalse\n");
}
/// **ST-1634 (v0.67.0)**: đường nhanh `recv.is_empty()` không đối số giữ đúng kết quả
/// cho str/list/map/set (rỗng và không rỗng).
#[test]
fn st1634_is_empty_nhanh() {
    let h = ha("fn main():\n    let s = \"\"\n    print(s.is_empty())\n    let xs: list[int] = []\n    print(xs.is_empty())\n    let m: map[str, int] = {}\n    print(m.is_empty())\n    let st: set[int] = set{}\n    print(st.is_empty())\n");
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình is_empty");
    assert_eq!(it.take_stdout(), "true\ntrue\ntrue\ntrue\n");
}
/// **ST-1637 (v0.68.0)**: đường nhanh `set.has(k)` một đối số giữ đúng `true`/`false`
/// cho khoá có và không có trong tập.
#[test]
fn st1637_set_has_nhanh() {
    let h =
        ha("fn main():\n    let st = set{1, 2, 3}\n    print(st.has(2))\n    print(st.has(9))\n");
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình set.has");
    assert_eq!(it.take_stdout(), "true\nfalse\n");
}
/// **ST-1682 (v0.83.0)**: đường nhanh `bytes.index_of`/`count`/`find_ignore_ascii_case`/
/// `count_ignore_ascii_case` giữ đúng semantics (needle rỗng, không chồng lấn, không khớp).
#[test]
fn st1682_bytes_idx_nhanh() {
    let h = ha(r#"fn main():
    match b"ababa".index_of(b"ba"):
        Some(v): print(v)
        None: print("none")
    match b"ababa".index_of(b"zz"):
        Some(v): print(v)
        None: print("none")
    match b"".index_of(b""):
        Some(v): print(v)
        None: print("none")
    print(b"aaaa".count(b"aa"))
    print(b"abc".count(b""))
    print(b"abc".count(b"zz"))
    match b"abc".find_ignore_ascii_case(b"BC"):
        Some(v): print(v)
        None: print("none")
    match b"abc".find_ignore_ascii_case(b""):
        Some(v): print(v)
        None: print("none")
    match b"abc".find_ignore_ascii_case(b"ZZ"):
        Some(v): print(v)
        None: print("none")
    print(b"aAaA".count_ignore_ascii_case(b"aa"))
    print(b"abc".count_ignore_ascii_case(b""))
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình bytes index_of/count");
    assert_eq!(it.take_stdout(), "1\nnone\n0\n2\n4\n0\n1\n0\nnone\n2\n4\n");
}
/// **ST-1679 (v0.82.0)**: đường nhanh `bytes.starts_with`/`ends_with`/`contains` và ba
/// biến thể `*_ignore_ascii_case` một đối số giữ đúng kết quả (kể cả needle rỗng).
#[test]
fn st1679_bytes_pred_nhanh() {
    let h = ha(r#"fn main():
    print(b"hello".starts_with(b"he"))
    print(b"hello".starts_with(b"lo"))
    print(b"hello".ends_with(b"lo"))
    print(b"hello".contains(b"ell"))
    print(b"hello".contains(b""))
    print(b"hello".starts_with_ignore_ascii_case(b"HE"))
    print(b"hello".ends_with_ignore_ascii_case(b"LO"))
    print(b"hello".contains_ignore_ascii_case(b"ELL"))
    print(b"hello".contains_ignore_ascii_case(b"xyz"))
    print(b"hello".contains_ignore_ascii_case(b""))
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình bytes starts_with/ends_with/contains");
    assert_eq!(
        it.take_stdout(),
        "true\nfalse\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\nfalse\ntrue\n"
    );
}
/// **ST-1676 (v0.81.0)**: đường nhanh `str.parse_int`/`parse_float`/`parse_bool` không
/// đối số giữ đúng `i64`/`f64` hữu hạn/`true,false` và trả `None` cho sai/tràn.
#[test]
fn st1676_str_parse_nhanh() {
    let h = ha(r#"fn main():
    match "42".parse_int():
        Some(v): print(v)
        None: print("none")
    match "-7".parse_int():
        Some(v): print(v)
        None: print("none")
    match " 42".parse_int():
        Some(v): print(v)
        None: print("none")
    match "9223372036854775808".parse_int():
        Some(v): print(v)
        None: print("none")
    match "3.5".parse_float():
        Some(v): print(v)
        None: print("none")
    match "1e400".parse_float():
        Some(v): print(v)
        None: print("none")
    match "inf".parse_float():
        Some(v): print(v)
        None: print("none")
    match "true".parse_bool():
        Some(v): print(v)
        None: print("none")
    match "false".parse_bool():
        Some(v): print(v)
        None: print("none")
    match "True".parse_bool():
        Some(v): print(v)
        None: print("none")
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình str.parse_int/parse_float/parse_bool");
    assert_eq!(
        it.take_stdout(),
        "42\n-7\nnone\nnone\n3.5\nnone\nnone\ntrue\nfalse\nnone\n"
    );
}
/// **ST-1673 (v0.80.0)**: đường nhanh `str.byte_len`/`char_count`/`reverse` không đối số
/// trả đúng độ dài byte UTF-8, số scalar Unicode, đảo scalar và chuỗi rỗng.
#[test]
fn st1673_str_meta_nhanh() {
    let h = ha(r#"fn main():
    print("héllo".byte_len())
    print("héllo".char_count())
    print("héllo".reverse())
    print("".byte_len())
    print("".char_count())
    print("".reverse())
    print("a😀b".char_count())
    print("a😀b".reverse())
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình str.byte_len/char_count/reverse");
    assert_eq!(it.take_stdout(), "6\n5\nolléh\n0\n0\n\n3\nb😀a\n");
}
/// **ST-1670 (v0.79.0)**: đường nhanh `str.upper`/`str.lower` không đối số trả đúng
/// `str::to_uppercase`/`to_lowercase` (Unicode, mở rộng `ß` → `SS`) và rỗng.
#[test]
fn st1670_str_case_nhanh() {
    let h = ha(r#"fn main():
    print("abc".upper())
    print("ABC".lower())
    print("ß".upper())
    print("đ".upper())
    print("".upper())
    print("".lower())
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình str.upper/lower");
    assert_eq!(it.take_stdout(), "ABC\nabc\nSS\nĐ\n\n\n");
}
/// **ST-1667 (v0.78.0)**: đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số
/// trả đúng theo `str::trim*` (khoảng trắng Unicode, toàn khoảng trắng ⇒ rỗng, không cắt
/// thì giữ nguyên chuỗi).
#[test]
fn st1667_str_trim_nhanh() {
    let h = ha(r#"fn main():
    print("  abc  ".trim())
    print("  abc  ".trim_start())
    print("  abc  ".trim_end())
    print("\u{00A0}abc \t".trim())
    print("   ".trim())
    print("".trim())
    print("abc".trim())
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình str.trim");
    assert_eq!(it.take_stdout(), "abc\nabc  \n  abc\nabc\n\n\nabc\n");
}
/// **ST-1661 (v0.76.0)**: đường nhanh `str.is_ascii()` trả đúng true/false cho ASCII,
/// non-ASCII và chuỗi rỗng (`""` ⇒ true).
#[test]
fn st1661_str_is_ascii_nhanh() {
    let h = ha(r#"fn main():
    print("abc".is_ascii())
    print("héllo".is_ascii())
    print("".is_ascii())
    print("123 ".is_ascii())
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình str.is_ascii");
    assert_eq!(it.take_stdout(), "true\nfalse\ntrue\ntrue\n");
}
/// **ST-1664 (v0.77.0)**: đường nhanh họ vị từ `str` không đối số — giữ đúng hợp đồng
/// `is_ascii_*` (rỗng ⇒ false, ASCII/non-ASCII/whitespace), `is_alphabetic` Unicode và
/// `is_blank` (rỗng ⇒ true, khoảng trắng Unicode).
#[test]
fn st1664_str_pred_nhanh() {
    let h = ha(r#"fn main():
    print("12345".is_ascii_digit())
    print("12a".is_ascii_digit())
    print("".is_ascii_digit())
    print("abcXYZ".is_ascii_alphabetic())
    print("đ".is_ascii_alphabetic())
    print("abc123".is_ascii_alphanumeric())
    print("abc-123".is_ascii_alphanumeric())
    print(" \t\n".is_ascii_whitespace())
    print("\u{00A0}".is_ascii_whitespace())
    print("Việt".is_alphabetic())
    print("abc123".is_alphabetic())
    print("".is_alphabetic())
    print("".is_blank())
    print(" \t".is_blank())
    print("a b".is_blank())
    print("\u{00A0}".is_blank())
    print("\u{000B}".is_blank())
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình vị từ str không đối số");
    assert_eq!(
            it.take_stdout(),
            "true\nfalse\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\nfalse\ntrue\nfalse\nfalse\ntrue\ntrue\nfalse\ntrue\ntrue\n"
        );
}
/// **ST-1658 (v0.75.0)**: đường nhanh `str.starts_with`/`ends_with` trả đúng true/false
/// kể cả Unicode, chuỗi rỗng và tiền tố/hậu tố dài hơn chuỗi gốc.
#[test]
fn st1658_str_starts_ends_nhanh() {
    let h = ha(r#"fn main():
    let s = "héllo"
    print(s.starts_with("hél"))
    print(s.starts_with("llo"))
    print(s.ends_with("llo"))
    print(s.ends_with("hé"))
    print("".starts_with(""))
    print("a".ends_with(""))
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình starts_with/ends_with");
    assert_eq!(it.take_stdout(), "true\nfalse\ntrue\nfalse\ntrue\ntrue\n");
}
/// **ST-1655 (v0.74.0)**: đường nhanh `str.contains(sub)` trả đúng true/false kể cả Unicode.
#[test]
fn st1655_str_contains_nhanh() {
    let h = ha("fn main():\n    let s = \"héllo\"\n    print(s.contains(\"éll\"))\n    print(s.contains(\"xyz\"))\n    print(\"\".contains(\"\"))\n");
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình str.contains");
    assert_eq!(it.take_stdout(), "true\nfalse\ntrue\n");
}
/// **ST-1652 (v0.73.0)**: đường nhanh `std/map.insert`/`std/map.remove` giữ đúng CoW alias,    /// **ST-1649 (v0.72.0)**: đường nhanh `set.add(v)`/`set.remove(v)` giữ đúng CoW alias và
/// ghi tại chỗ qua `a = a.add(3)`/`a = a.remove(2)`, kể cả trả về set mới khi không gán.
#[test]
fn st1649_set_add_remove_nhanh() {
    let h = ha("fn main():\n    var a = set{1, 2}\n    let ban_sao = a\n    a = a.add(3)\n    print(a.len(), ban_sao.len())\n    a = a.remove(2)\n    print(a.len(), a.has(2))\n    let b = a.add(9)\n    print(a.len(), b.len())\n    let c = a.add(8)\n    print(a.len(), c.len())\n");
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình set.add/remove");
    assert_eq!(it.take_stdout(), "3 2\n2 false\n2 3\n2 3\n");
}
/// **ST-1646 (v0.71.0)**: đường nhanh `list.push(v)` giữ đúng ngữ nghĩa CoW + writeback
/// `var` độc lập (`xs.push(v)`) và không ghi ngược khi dùng như biểu thức.
#[test]
fn st1646_list_push_nhanh() {
    let h = ha("fn main():\n    var xs: list[int] = [1, 2]\n    let y = xs\n    xs.push(3)\n    print(xs.len())\n    print(y.len())\n    let a = [4]\n    let b = a.push(5)\n    print(a.len())\n    print(b.len())\n");
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình list.push");
    assert_eq!(it.take_stdout(), "3\n2\n1\n2\n");
}
/// **ST-1643 (v0.70.0)**: pool `Vec` tạm trong `call_hfn_than` không làm rò biến cục bộ
/// qua nhiều lời gọi (kể cả đệ quy) và giữ đúng tổng kết quả.
#[test]
fn st1643_pool_goi_ham_don_bien_cuc_bo() {
    let h = ha("fn f(n: int) -> int:\n    let rieng = n\n    if n <= 0:\n        0\n    else:\n        rieng + f(n - 1)\n\nfn main():\n    var t = 0\n    var i = 0\n    while i < 100:\n        t += f(i % 10)\n        i += 1\n    print(t)\n");
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình gọi hàm");
    assert_eq!(it.take_stdout(), "1650\n");
    assert!(
        !it.env
            .borrow()
            .keys()
            .any(|&k| it.symbols.name_of(k) == Some("rieng")),
        "biến cục bộ `rieng` không được rò trong env sau khi gọi hàm"
    );
}
/// **ST-1640 (v0.69.0)**: đường nhanh `set.union/intersect/diff` một đối số giữ đúng
/// kết quả và thứ tự/độ dài như đường chuẩn; sai kiểu đối số rơi đường cũ giữ trap.
#[test]
fn st1640_set_ops_nhanh() {
    let h = ha("fn main():\n    let a = set{1, 2, 3, 4}\n    let b = set{3, 4, 5, 6}\n    print(a.union(b).len())\n    print(a.intersect(b).len())\n    print(a.diff(b).len())\n");
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình set ops");
    assert_eq!(it.take_stdout(), "6\n2\n2\n");
}
/// **ST-1685 (v0.84.0)**: đường nhanh `list.contains`/`index_of`/`last_index_of`,
/// `map.contains_key`, `bytes.get` trả đúng semantics (trùng lặp, rỗng, ngoài dải, âm).
#[test]
fn st1685_list_map_lookup_nhanh() {
    let h = ha(r#"fn main():
    let xs: list[int] = [1, 2, 3, 2]
    print(xs.contains(2), xs.contains(9))
    match xs.index_of(2):
        Some(v): print(v)
        None: print(-1)
    match xs.last_index_of(2):
        Some(v): print(v)
        None: print(-1)
    let rong: list[int] = []
    print(rong.contains(1))
    match rong.index_of(1):
        Some(v): print(v)
        None: print(-1)
    let m: map[str, int] = {"a": 1, "b": 2}
    print(m.contains_key("a"), m.contains_key("z"), m.contains_key("a") == m.has("a"))
    let b: bytes = b"abc"
    match b.get(1):
        Some(v): print(v)
        None: print(-1)
    match b.get(5):
        Some(v): print(v)
        None: print(-1)
    match b.get(-1):
        Some(v): print(v)
        None: print(-1)
    let bon: bytes = b""
    match bon.get(0):
        Some(v): print(v)
        None: print(-1)
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình tra cứu list/map/bytes");
    assert_eq!(
        it.take_stdout(),
        "true false\n1\n3\nfalse\n-1\ntrue false true\n98\n-1\n-1\n-1\n"
    );
}
/// **ST-1688 (v0.85.0)**: đường nhanh `str.find`/`rfind`/`count` (vị trí scalar Unicode,
/// needle rỗng đúng Rust) và `str.strip_prefix`/`strip_suffix`.
#[test]
fn st1688_str_find_nhanh() {
    let h = ha(r#"fn main():
    let s = "đ😀x😀"
    match s.find("x"):
        Some(v): print(v)
        None: print(-1)
    match s.rfind("😀"):
        Some(v): print(v)
        None: print(-1)
    print(s.count("😀"))
    print("abcabc".count("abc"))
    print("abc".count(""))
    match "".find(""):
        Some(v): print(v)
        None: print(-1)
    match "".rfind(""):
        Some(v): print(v)
        None: print(-1)
    match "banana".strip_prefix("ban"):
        Some(v): print(v)
        None: print("none")
    match "banana".strip_suffix("ana"):
        Some(v): print(v)
        None: print("none")
    match "banana".strip_prefix("x"):
        Some(v): print(v)
        None: print("none")
    match "abc".strip_suffix(""):
        Some(v): print(v)
        None: print("none")
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình str find/strip");
    assert_eq!(
        it.take_stdout(),
        "2\n3\n2\n2\n4\n0\n0\nana\nban\nnone\nabc\n"
    );
}
/// **ST-1691 (v0.86.0)**: đường nhanh `str.remove_prefix`/`remove_suffix`/`split_once`/
/// `rsplit_once`/`matches` (khớp/không khớp, rỗng, Unicode, không chồng lấn).
#[test]
fn st1691_str_split_nhanh() {
    let h = ha(r#"fn main():
    let s = "a,b,c,d"
    print(s.remove_prefix("a,"))
    print(s.remove_suffix(",d"))
    print("abc".remove_prefix("x"))
    print("abc".remove_suffix("y"))
    match s.split_once(","):
        Some(p): print(p[0], p[1])
        None: print("none")
    match s.rsplit_once(","):
        Some(p): print(p[0], p[1])
        None: print("none")
    match "abc".split_once("x"):
        Some(p): print(p[0], p[1])
        None: print("none")
    let m = "abab".matches("ab")
    print(m.len(), m[0], m[1])
    print("abc".matches("").len())
    match "".split_once(""):
        Some(p): print(p[0].byte_len(), p[1].byte_len())
        None: print("none")
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình str split/remove/matches");
    assert_eq!(
        it.take_stdout(),
        "b,c,d\na,b,c\nabc\nabc\na b,c,d\na,b,c d\nnone\n2 ab ab\n4\n0 0\n"
    );
}
/// **ST-1694 (v0.87.0)**: đường nhanh `str.split`/`trim*_matches`/`lines`/`split_whitespace`
/// — sep rỗng tách scalar, trim theo tập scalar, CRLF và khoảng trắng Unicode.
#[test]
fn st1694_str_split_trim_matches_nhanh() {
    let h = ha(r#"fn main():
    let s = "a,b,c"
    let p = s.split(",")
    print(p.len(), p[0], p[1], p[2])
    let q = "ab".split("")
    print(q.len(), q[0], q[1])
    let r = "".split(",")
    print(r.len(), r[0].byte_len())
    print("abbaHELLOabba".trim_matches("ab"))
    print("--x--".trim_matches("-"))
    print("xyx".trim_matches("xy").byte_len())
    print("abc".trim_matches("").byte_len())
    print("-a-b-".trim_start_matches("-"))
    print("-a-b-".trim_end_matches("-"))
    let ls = "a\r\nb\nc\n".lines()
    print(ls.len(), ls[0], ls[1], ls[2])
    let ws = "  a\tb  c ".split_whitespace()
    print(ws.len(), ws[0], ws[1], ws[2])
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình str split/trim_matches/lines");
    assert_eq!(
        it.take_stdout(),
        "3 a b c\n2 a b\n1 0\nHELLO\nx\n0\n3\na-b-\n-a-b\n3 a b c\n3 a b c\n"
    );
}
/// **ST-1697 (v0.88.0)**: đường nhanh không đối số `map.keys`/`map.values`,
/// `list.reverse`, `bytes.hex`/`bytes.list`/`bytes.reverse` — thứ tự, CoW, rỗng.
#[test]
fn st1697_coll_nhanh() {
    let h = ha(r#"fn main():
    let m: map[str, int] = {"a": 1, "b": 2}
    let ks = m.keys()
    print(ks.len(), ks[0], ks[1])
    let vs = m.values()
    print(vs.len(), vs[0], vs[1])
    let xs: list[int] = [1, 2, 3]
    let rs = xs.reverse()
    print(rs.len(), rs[0], rs[1], rs[2], xs[0])
    let b: bytes = b"abc"
    print(b.hex(), b.hex().byte_len())
    let bl = b.list()
    print(bl.len(), bl[0], bl[1], bl[2])
    let rb = b.reverse()
    match rb.get(0):
        Some(v): print(v)
        None: print(-1)
    print(rb.len())
    let em: map[str, int] = {}
    print(em.keys().len(), em.values().len())
    let eb: bytes = b""
    print(eb.hex().byte_len(), eb.list().len(), eb.reverse().len())
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình coll no-arg");
    assert_eq!(
        it.take_stdout(),
        "2 a b\n2 1 2\n3 3 2 1 1\n616263 6\n3 97 98 99\n99\n3\n0 0\n0 0 0\n"
    );
}
/// **ST-1700 (v0.89.0)**: đường nhanh `str.replace`/`replace_first`/`replace_last` —
/// thay tất cả/đầu/cuối, không khớp, `from` rỗng (Rust), xoá `to` rỗng, Unicode.
#[test]
fn st1700_str_replace_nhanh() {
    let h = ha(r#"fn main():
    print("banana".replace("na", "X"))
    print("banana".replace_first("na", "X"))
    print("banana".replace_last("na", "X"))
    print("abc".replace("z", "X"))
    print("abc".replace("", "-"))
    print("abc".replace_first("", "-"))
    print("abc".replace_last("", "-"))
    print("aaa".replace("aa", "b"))
    print("đ😀x😀".replace("😀", "Z"))
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[]).expect("chạy chương trình str replace");
    assert_eq!(
        it.take_stdout(),
        "baXX\nbaXna\nbanaX\nabc\n-a-b-c-\n-abc\nabc-\nba\nđZxZ\n"
    );
}
/// **ST-1703 (v0.90.0)**: đường nhanh `bytes.eq_ignore_ascii_case`/`strip_prefix`/
/// `strip_suffix`/`remove_prefix`/`remove_suffix`/`to_ascii_lowercase`/`to_ascii_uppercase`.
#[test]
fn st1703_bytes_affix_nhanh() {
    let h = ha(r#"fn main():
    let b: bytes = b"AbCdEf"
    print(b.eq_ignore_ascii_case(b"abcdef"), b.eq_ignore_ascii_case(b"abcde"))
    match b.strip_prefix(b"Ab"):
        Some(v): print(v.hex())
        None: print("none")
    match b.strip_suffix(b"Ef"):
        Some(v): print(v.hex())
        None: print("none")
    match b.strip_prefix(b"zz"):
        Some(v): print(v.hex())
        None: print("none")
    print(b.remove_prefix(b"Ab").hex())
    print(b.remove_suffix(b"Ef").hex())
    print(b.remove_prefix(b"zz").hex())
    print(b.to_ascii_lowercase().hex())
    print(b.to_ascii_uppercase().hex())
    print(b.hex())
"#);
    let mut it = Interp::new(&h.hir, &h.symbols, &h.types);
    it.run_program(&[])
        .expect("chạy chương trình bytes affix/ascii");
    assert_eq!(
        it.take_stdout(),
        "true false\n43644566\n41624364\nnone\n43644566\n41624364\n416243644566\n616263646566\n414243444546\n416243644566\n"
    );
}
