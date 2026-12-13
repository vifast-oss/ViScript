// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-593 (VD-658, nợ #235)** — `lower_fn`/`chuan_bi_impl` phải tra `sym` theo **chiều
//! trait**: hai `impl` cùng `(full Type, method)` nhưng khác trait không được dùng chung sym.
//! Chương trình như vậy vẫn bị `VS0302` chối ở CLI (luật VD-600 Q-F); test này khoá tầng HIR
//! để lỗi tiềm ẩn không quay lại khi ai đó đọc HIR/bỏ qua chẩn đoán.

use vis_hir::HItem;
use vis_syntax::{lex, parse, Mode};
use vis_types::{lower, HirOutput};

fn ha(src: &str) -> HirOutput {
    let p = parse(src, Mode::Script);
    assert!(
        p.diagnostics.is_empty(),
        "nguồn phải parse sạch: {:?}",
        p.diagnostics
            .iter()
            .map(|d| d.code_str())
            .collect::<Vec<_>>()
    );
    lower(&p.cst, &lex(src, Mode::Script))
}

/// `(trait, sym)` của mọi phương thức `impl` trong HIR.
fn sym_impl(h: &HirOutput) -> Vec<(Option<String>, u32)> {
    let mut ra = Vec::new();
    for it in &h.hir.items {
        if let HItem::Impl(i) = it {
            for m in &i.methods {
                ra.push((i.trait_name.clone(), m.sym));
            }
        }
    }
    ra
}

/// Hai trait khác nhau, cùng `type P`, cùng tên method ⇒ hai sym khác nhau.
#[test]
fn hai_trait_cung_kieu_khac_sym() {
    let h = ha(r#"trait A:
    fn m(self) -> int
trait B:
    fn m(self) -> int
type P:
    v: int
impl A for P:
    fn m(self) -> int: 1
impl B for P:
    fn m(self) -> int: 2
"#);
    let syms = sym_impl(&h);
    assert_eq!(syms.len(), 2, "phải có 2 method impl: {syms:?}");
    assert_eq!(syms[0].0.as_deref(), Some("A"));
    assert_eq!(syms[1].0.as_deref(), Some("B"));
    assert_ne!(
        syms[0].1, syms[1].1,
        "hai trait cùng (P, m) không được dùng chung sym: {syms:?}"
    );
    assert!(
        h.codes().contains(&"VS0302"),
        "luật cấm trùng tên vẫn phải báo VS0302: {:?}",
        h.codes()
    );
}

/// Cùng `impl Trait for Hop[T]` nhưng khác trait ⇒ vẫn tách sym (ca latent #235).
#[test]
fn hai_trait_cung_generic_khac_sym() {
    let h = ha(r#"type Hop[T]:
    v: T
trait A:
    fn m(self) -> int
trait B:
    fn m(self) -> int
impl A for Hop[T]:
    fn m(self) -> int: 1
impl B for Hop[T]:
    fn m(self) -> int: 2
"#);
    let syms = sym_impl(&h);
    assert_eq!(syms.len(), 2, "phải có 2 method impl: {syms:?}");
    assert_ne!(
        syms[0].1, syms[1].1,
        "hai trait cùng (Hop[T], m) không được dùng chung sym: {syms:?}"
    );
    assert!(
        h.codes().contains(&"VS0302"),
        "luật cấm trùng tên vẫn phải báo VS0302: {:?}",
        h.codes()
    );
}

/// Đường sạch: một trait duy nhất vẫn hạ 0 chẩn đoán và sym khớp method.
#[test]
fn mot_trait_duong_sach() {
    let h = ha(r#"trait A:
    fn m(self) -> int
type P:
    v: int
impl A for P:
    fn m(self) -> int: 1
fn main():
    print(P(v: 1).m())
"#);
    assert!(
        h.is_clean(),
        "đường sạch không được có chẩn đoán: {:?}",
        h.codes()
    );
    let syms = sym_impl(&h);
    assert_eq!(syms.len(), 1);
    assert_eq!(syms[0].0.as_deref(), Some("A"));
}

/// **ST-807 (đóng #235)**: `impl Hop[T]` + `impl Hop[int]` cùng tên phương thức vẫn có
/// hai `sym` riêng nhờ bảng `Span -> sym` O(1) (không còn fallback `.find()` theo `ten_kieu`).
#[test]
fn st807_hop_t_va_hop_int_khac_sym() {
    let h = ha(r#"type Hop[T]:
    v: T
impl Hop[T]:
    fn m(self) -> int: 1
impl Hop[int]:
    fn m(self) -> int: 2
"#);
    let syms = sym_impl(&h);
    assert_eq!(syms.len(), 2, "phải có 2 method impl: {syms:?}");
    assert_ne!(
        syms[0].1, syms[1].1,
        "impl Hop[T] và impl Hop[int] không được dùng chung sym: {syms:?}"
    );
}

/// **ST-807 (đóng #235)**: hai `impl P:` trùng tên trong cùng tệp vẫn tách `sym` ở tầng HIR.
#[test]
fn st807_hai_impl_trung_inherent_khac_sym() {
    let h = ha(r#"type P:
    v: int
impl P:
    fn m(self) -> int: 1
impl P:
    fn m(self) -> int: 2
"#);
    let syms = sym_impl(&h);
    assert_eq!(syms.len(), 2, "phải có 2 method impl: {syms:?}");
    assert_ne!(
        syms[0].1, syms[1].1,
        "hai impl P trùng tên không được dùng chung sym: {syms:?}"
    );
    assert!(
        h.codes().contains(&"VS0302"),
        "trùng tên vẫn phải báo VS0302: {:?}",
        h.codes()
    );
}
