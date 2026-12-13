// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-28 — generic qua **binary**: (1) `check` và `run` phải **cùng kết luận**, (2) VM chạy `fn main`
//! **như interp** (bug phát hiện ở ST-28: VM bỏ qua `main`), (3) thông điệp mâu thuẫn kiểu có `T`.

use std::process::Command;

const S: &str = "# SPDX-License-Identifier: MIT OR Apache-2.0\n";

fn tam(ten: &str, body: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("vis-gen-{}-{}", ten, std::process::id()));
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    let p = d.join(format!("{ten}.vis"));
    std::fs::write(&p, format!("{S}{body}")).expect("ghi");
    p
}

fn chay(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy `vis`");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

const DUNG: &str =
    "fn cong[T](a: T, b: T) -> T:\n    a + b\n\nfn main() -> ():\n    print(cong(1, 2))\n";
const SAI: &str =
    "fn cong[T](a: T, b: T) -> T:\n    a + b\n\nfn main() -> ():\n    print(cong(1, \"a\"))\n";

#[test]
fn check_va_run_cung_ket_luan_hop_le() {
    let p = tam("dung", DUNG);
    let (c1, o1, e1) = chay(&["check", p.to_str().unwrap()]);
    let (c2, o2, e2) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_eq!(c1, 0, "check phải xanh: {o1} {e1}");
    assert_eq!(c2, 0, "run phải xanh: {o2} {e2}");
    assert_eq!(o2, "3\n");
}

#[test]
fn check_va_run_cung_ket_luan_mau_thuan() {
    let p = tam("sai", SAI);
    let (c1, o1, _e1) = chay(&["check", p.to_str().unwrap()]);
    let (c2, _o2, e2) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    assert_ne!(c1, 0, "check phải `not ok`: {o1}");
    assert_ne!(c2, 0, "run phải lỗi: {e2}");
    assert!(o1.contains("VS0412"), "check: {o1}");
    assert!(e2.contains("VS0412"), "run: {e2}");
    for m in ["T", "int", "str"] {
        assert!(e2.contains(m), "thông điệp phải nêu `{m}`: {e2}");
    }
}

#[test]
fn vm_chay_ham_main_nhu_interp() {
    // Bug phát hiện ở ST-28: codegen trỏ entry vào **thân cấp tệp**, bỏ qua `fn main`.
    let p = tam(
        "mainfn",
        "fn giu[T](x: T) -> T:\n    x\n\nfn main() -> ():\n    print(giu(42))\n",
    );
    let (ci, oi, ei) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (cv, ov, ev) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "42\n");
    assert_eq!(ov, oi, "VM phải chạy `main` **như interp**: {ev}");
}

#[test]
fn generic_hai_kieu_cung_chuong_trinh_hai_duong() {
    let p = tam(
        "haikieu",
        "fn giu[T](x: T) -> T:\n    x\n\nfn main() -> ():\n    print(giu(1))\n    print(giu(\"a\"))\n",
    );
    let (_, oi, _) = chay(&["run", "--no-strict-caps", p.to_str().unwrap()]);
    let (_, ov, _) = chay(&[
        "run",
        "--no-strict-caps",
        "--vm",
        "--no-cache",
        p.to_str().unwrap(),
    ]);
    assert_eq!(oi, "1\na\n");
    assert_eq!(ov, oi);
}

/// **ST-591 (VD-659, nợ #249)** — annot `let y: T` trong thân generic phải phân giải được
/// (trước đây `generic_scope` bị đóng trước thân ⇒ `VS0303` oan); interp ≡ VM.
#[test]
fn let_annot_t_trong_than_generic_parity() {
    let p = tam(
        "annot-t",
        "fn giu[T](x: T) -> T:\n    let y: T = x\n    return y\n\nfn main() -> ():\n    print(giu(42))\n    print(giu(\"hi\"))\n",
    );
    let path = p.to_str().unwrap();
    let (c1, o1, e1) = chay(&["check", path]);
    assert_eq!(c1, 0, "check phải xanh: {o1} {e1}");
    let (c2, o2, e2) = chay(&["run", "--no-cache", "--no-strict-caps", path]);
    assert_eq!(c2, 0, "interp phải chạy: {o2} {e2}");
    assert_eq!(o2, "42\nhi\n");
    let (c3, o3, e3) = chay(&["run", "--no-cache", "--no-strict-caps", "--vm", path]);
    assert_eq!(c3, 0, "vm phải chạy: {o3} {e3}");
    assert_eq!(o3, o2, "interp ≢ vm");
}

/// Mở scope **không** được nới lỏng kiểu: `let y: T = 1` vẫn `VS0412`.
#[test]
fn let_annot_t_sai_kieu_van_vs0412() {
    let p = tam(
        "annot-t-sai",
        "fn giu[T](x: T) -> T:\n    let y: T = 1\n    return y\n\nfn main() -> ():\n    print(giu(true))\n",
    );
    let path = p.to_str().unwrap();
    let (c, o, _e) = chay(&["check", path]);
    assert_ne!(c, 0, "phải bị chối tĩnh: {o}");
    assert!(o.contains("VS0412"), "cần VS0412: {o}");
    assert!(
        o.contains("`T`") && o.contains("`int`"),
        "cần nêu T/int: {o}"
    );
}

/// Annot chứa generic (`Hop[T]`) trong thân generic đọc trường được (không `VS0403`).
#[test]
fn let_annot_hopt_trong_than_generic() {
    let p = tam(
        "annot-hop",
        "type Hop[T]:\n    v: T\n\nfn idh[T](h: Hop[T]) -> T:\n    let hh: Hop[T] = h\n    return hh.v\n\nfn main():\n    print(idh(Hop(v: 5)))\n",
    );
    let path = p.to_str().unwrap();
    let (c, o, e) = chay(&["run", "--no-cache", "--no-strict-caps", path]);
    assert_eq!(c, 0, "phải chạy: {o} {e}");
    assert_eq!(o, "5\n");
}

/// Cùng quy tắc cho thân method của `impl Hop[T]`.
#[test]
fn let_annot_t_trong_method_generic() {
    let p = tam(
        "annot-method",
        "type Hop[T]:\n    v: T\n\nimpl Hop[T]:\n    fn lay(self) -> T:\n        let y: T = self.v\n        return y\n\nfn main():\n    print(Hop(v: 7).lay())\n",
    );
    let path = p.to_str().unwrap();
    let (c, o, e) = chay(&["run", "--no-cache", "--no-strict-caps", path]);
    assert_eq!(c, 0, "phải chạy: {o} {e}");
    assert_eq!(o, "7\n");
}

/// **ST-808 (đóng #249)**: `[T: Trait]`, đa ràng buộc `[T: A + B]`, và `[T: Show]` chạy đồng bộ
/// interp ≡ VM.
#[test]
fn st808_bound_custom_trait_va_multi_bound_parity() {
    let p = tam(
        "st808-multi",
        r#"trait Greet:
    fn greet(self) -> str

trait Tag:
    fn tag(self) -> int

type Cat:
    name: str
    id: int

impl Greet for Cat:
    fn greet(self) -> str:
        "meow " + self.name

impl Tag for Cat:
    fn tag(self) -> int:
        self.id

fn render[T: Greet + Tag](x: T) -> str:
    "{x.greet()}#{x.tag()}"

fn show_it[T: Show](x: T) -> str:
    x.show()

fn main():
    let c = Cat(name: "Mimi", id: 7)
    print(render(c))
    print(show_it(42))
"#,
    );
    let path = p.to_str().unwrap();
    let (c0, o0, e0) = chay(&["check", path]);
    assert_eq!(c0, 0, "check phải xanh: {o0} {e0}");
    let (ci, oi, ei) = chay(&["run", "--no-cache", "--no-strict-caps", path]);
    let (cv, ov, ev) = chay(&["run", "--no-cache", "--no-strict-caps", "--vm", path]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "meow Mimi#7\n42\n");
    assert_eq!(ov, oi, "interp ≢ vm");
}

/// **ST-808**: siêu-trait `[T: Sub]` gọi được phương thức `Base`, truyền tiếp sang `[U: Base]`,
/// và upcast trực tiếp sang `dyn Base` — đồng bộ interp ≡ VM.
#[test]
fn st808_bound_supertrait_va_upcast_dyn_va_truyen_tiep_parity() {
    let p = tam(
        "st808-super",
        r#"trait Base:
    fn base(self) -> str

trait Sub: Base:
    fn extra(self) -> str

type Item:
    v: str

impl Base for Item:
    fn base(self) -> str:
        "B:" + self.v

impl Sub for Item:
    fn extra(self) -> str:
        "E:" + self.v

fn take_dyn(b: dyn Base) -> str:
    b.base()

fn forward[U: Base](u: U) -> str:
    u.base()

fn run[T: Sub](x: T) -> str:
    "{x.base()}|{x.extra()}|{take_dyn(x)}|{forward(x)}"

fn main():
    print(run(Item(v: "ok")))
"#,
    );
    let path = p.to_str().unwrap();
    let (c0, o0, e0) = chay(&["check", path]);
    assert_eq!(c0, 0, "check phải xanh: {o0} {e0}");
    let (ci, oi, ei) = chay(&["run", "--no-cache", "--no-strict-caps", path]);
    let (cv, ov, ev) = chay(&["run", "--no-cache", "--no-strict-caps", "--vm", path]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "B:ok|E:ok|B:ok|B:ok\n");
    assert_eq!(ov, oi, "interp ≢ vm");
}

/// **ST-808**: `type Box[T: Greet]` truyền ràng buộc sang `impl Box[T]:` nên `self.val.greet()`
/// hợp lệ tĩnh và chạy đồng bộ interp ≡ VM.
#[test]
fn st808_bound_type_generic_va_impl_ke_thua_parity() {
    let p = tam(
        "st808-type-impl",
        r#"trait Greet:
    fn greet(self) -> str

type Dog:
    name: str

impl Greet for Dog:
    fn greet(self) -> str:
        "woof " + self.name

type Box[T: Greet]:
    val: T

impl Box[T]:
    fn say(self) -> str:
        self.val.greet()

fn main():
    let b = Box(val: Dog(name: "Rex"))
    print(b.say())
"#,
    );
    let path = p.to_str().unwrap();
    let (c0, o0, e0) = chay(&["check", path]);
    assert_eq!(c0, 0, "check phải xanh: {o0} {e0}");
    let (ci, oi, ei) = chay(&["run", "--no-cache", "--no-strict-caps", path]);
    let (cv, ov, ev) = chay(&["run", "--no-cache", "--no-strict-caps", "--vm", path]);
    assert_eq!(ci, 0, "interp: {ei}");
    assert_eq!(cv, 0, "vm: {ev}");
    assert_eq!(oi, "woof Rex\n");
    assert_eq!(ov, oi, "interp ≢ vm");
}

/// **ST-808**: vi phạm ràng buộc trait tại điểm gọi hàm, dựng `type Box[T: Trait]`, truyền
/// generic không ràng buộc, và `Eq` trên `float` đều bị chặn tĩnh bằng `VS0412`.
#[test]
fn st808_bound_khong_thoa_call_site_va_type_bi_vs0412() {
    // 1. Gọi hàm `[T: Greet]` với `int`
    let p1 = tam(
        "st808-neg-call",
        "trait Greet:\n    fn greet(self) -> str\n\nfn say[T: Greet](x: T) -> str:\n    x.greet()\n\nfn main():\n    print(say(42))\n",
    );
    let (c1, o1, _) = chay(&["check", p1.to_str().unwrap()]);
    assert_ne!(c1, 0, "gọi sai bound phải đỏ: {o1}");
    assert!(o1.contains("VS0412"), "cần VS0412: {o1}");

    // 2. Khởi tạo `type Box[T: Greet]` với `int` (không annot)
    let p2 = tam(
        "st808-neg-type",
        "trait Greet:\n    fn greet(self) -> str\n\ntype Box[T: Greet]:\n    val: T\n\nfn main():\n    let b = Box(val: 42)\n    print(b.val)\n",
    );
    let (c2, o2, _) = chay(&["check", p2.to_str().unwrap()]);
    assert_ne!(c2, 0, "dựng Box[int] sai bound phải đỏ: {o2}");
    assert!(o2.contains("VS0412"), "cần VS0412: {o2}");

    // 3. Truyền `U` không ràng buộc vào `fn say[T: Greet]`
    let p3 = tam(
        "st808-neg-unbounded",
        "trait Greet:\n    fn greet(self) -> str\n\nfn say[T: Greet](x: T) -> str:\n    x.greet()\n\nfn bad[U](x: U) -> str:\n    say(x)\n",
    );
    let (c3, o3, _) = chay(&["check", p3.to_str().unwrap()]);
    assert_ne!(c3, 0, "truyền U không bound vào T: Greet phải đỏ: {o3}");
    assert!(o3.contains("VS0412"), "cần VS0412: {o3}");

    // 4. `Eq`: `int` và `derives Eq` xanh; `float` đỏ `VS0412`
    let p4_ok = tam(
        "st808-eq-ok",
        "type P derives Eq:\n    x: int\n\nfn same_eq[T: Eq](a: T, b: T) -> bool:\n    a == b\n\nfn main():\n    print(same_eq(1, 1))\n    print(same_eq(P(x: 2), P(x: 2)))\n",
    );
    let (c4, o4, e4) = chay(&[
        "run",
        "--no-cache",
        "--no-strict-caps",
        p4_ok.to_str().unwrap(),
    ]);
    assert_eq!(c4, 0, "Eq hợp lệ phải xanh: {o4} {e4}");
    assert_eq!(o4, "true\ntrue\n");

    let p4_bad = tam(
        "st808-eq-float",
        "fn same_eq[T: Eq](a: T, b: T) -> bool:\n    a == b\n\nfn main():\n    print(same_eq(1.5, 1.5))\n",
    );
    let (c5, o5, _) = chay(&["check", p4_bad.to_str().unwrap()]);
    assert_ne!(c5, 0, "float không thoả Eq phải đỏ: {o5}");
    assert!(o5.contains("VS0412"), "cần VS0412: {o5}");
}

/// **ST-808**: gọi phương thức không thuộc bound (`VS0403`), sai arity (`VS0401`), và khai báo
/// ràng buộc với trait không tồn tại (`VS0303`).
#[test]
fn st808_bound_method_khong_thuoc_trait_va_trait_la() {
    let p1 = tam(
        "st808-no-method",
        "trait Greet:\n    fn greet(self) -> str\n\nfn f[T: Greet](x: T) -> str:\n    x.khong_co()\n",
    );
    let (c1, o1, _) = chay(&["check", p1.to_str().unwrap()]);
    assert_ne!(c1, 0, "method ngoài bound phải đỏ: {o1}");
    assert!(o1.contains("VS0403"), "cần VS0403: {o1}");

    let p2 = tam(
        "st808-bad-arity",
        "trait Greet:\n    fn greet(self) -> str\n\nfn f[T: Greet](x: T) -> str:\n    x.greet(123)\n",
    );
    let (c2, o2, _) = chay(&["check", p2.to_str().unwrap()]);
    assert_ne!(c2, 0, "sai arity trên method bound phải đỏ: {o2}");
    assert!(o2.contains("VS0401"), "cần VS0401: {o2}");

    let p3 = tam(
        "st808-unknown-trait",
        "fn f[T: TraitKhongTonTai](x: T) -> T:\n    x\n",
    );
    let (c3, o3, _) = chay(&["check", p3.to_str().unwrap()]);
    assert_ne!(c3, 0, "trait không tồn tại phải đỏ: {o3}");
    assert!(o3.contains("VS0303"), "cần VS0303: {o3}");
}

/// **ST-808**: `vis fmt` giữ nguyên cú pháp đa ràng buộc `[T: A + B, U: Show]` (lossless/idempotent).
#[test]
fn st808_fmt_roundtrip_multi_bound() {
    let src = "trait A:\n    fn a(self) -> int\n\ntrait B:\n    fn b(self) -> int\n\nfn f[T: A + B, U: Show](x: T, y: U) -> str:\n    \"{x.a() + x.b()}:{y.show()}\"\n";
    let p = tam("st808-fmt", src);
    let (c, o, e) = chay(&["fmt", "--check", p.to_str().unwrap()]);
    assert_eq!(c, 0, "vis fmt --check phải xanh cho [T: A + B]: {o} {e}");
}
