<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ Rust sang ViScript

Bảng dịch và bẫy cho người quen Rust. Điểm khác lớn nhất: **không có borrow checker/lifetime/
move**, gán là **copy-on-write**, và không có `unsafe`/macro. Các trang chi tiết:
[`xu-ly-ham.md`](xu-ly-ham.md), [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md),
[`xu-ly-trait.md`](xu-ly-trait.md), [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md),
[`xu-ly-generic.md`](xu-ly-generic.md).

## 1. Bảng dịch nhanh

| Rust | ViScript |
|---|---|
| `let mut x` | `var x` (không còn `mut`) |
| `&x`, `*x`, `.clone()` | **không có**; gán là COW |
| `struct` + `impl` | `type` + `impl Ten:` |
| `enum` + `match` | `enum` + `match` vét cạn |
| `Option<T>` / `Result<T, E>` | `T?` / `Result[T, E]` |
| `?` | `?` (cùng cơ chế) |
| `if let` / `while let` | **có** |
| `Vec<T>` / `HashMap` / `HashSet` | `list[T]` / `map` / `set{…}` |
| `String` / `&str` | gộp `str` |
| `.map/.filter/.flat_map/.filter_map` | `.map/.filter/.flat_map/.filter_map`; `collect` chỉ qua `.stream()` |
| `println!` | `print("{x}")` |
| `trait` / `dyn Trait` | `trait` / `dyn Trait` |
| `#[derive(...)]` | `derives Show/Eq/Json` (chỉ 3) |
| `async fn` / `await` | `async fn` trả `Task[T]` / `await` |
| `std::` | `use std/<module>` hoặc `from std/<module> use ...` |
| `mod` + `pub` | tệp riêng + `use ./lib` (`lib.fn()`) hoặc `from ./lib use fn` + `pub fn` |
| `unsafe` / lifetime / macro | **không có** |

## 2. Biến, chuỗi, copy-on-write

- `let` bất biến, `var` gán lại; `let mut`, `mut x`, `&mut` đều là `VS0201`.
- Gán list/map/str là **COW**: sửa bản sao không đụng gốc; truyền list vào hàm vẫn dùng tiếp.
- `String`/`&str` → `str`; `Vec[int]`/`String` là `VS0303` (dùng `list[int]`/`str`).

```python
use std/list

fn main():
    var xs = [1, 2, 3]
    xs.push(4)
    print(xs)
    print([1, 2, 3, 4].filter(x => x > 2).map(x => x * x))
    print([1, 2, 3, 4].filter(x => x > 1))
    let m = {"b": 2, "a": 1}
    print(m.get_or("z", 99), m.insert("c", 3))
    print(set{3, 1, 2})
```

## 3. `struct`/`enum`/`impl`/`derives`

- `type Diem:` + `impl Diem:`; method nhận `self` (không `&self`).
- Enum payload `Xanh(7)`; variant rỗng dựng `Mau.Do`, pattern viết trần `Do`.
- `derives Show/Eq/Json`; `#[derive(...)]` bị **bỏ qua lặng lẽ** — đừng chép từ Rust.

```python
type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

fn main():
    let d = Diem(x: 1, y: 2)
    print(d.tong(), d, d.tong())
```

## 4. `Option`/`Result`/`?`, `match`, `if let`

- `T?` thay `Option<T>`; `Result[T, E]` giữ nguyên; `?` lan truyền cùng loại.
- `match` vét cạn; thiếu nhánh là `VS0402`.
- `if let Some(v) = x:` và `while let` chạy thật.

```python
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x // 2)

fn tang(x: int) -> Result[int, str]:
    let v = nua(x)?
    Ok(v + 1)

fn main():
    print(tang(6))
    print(tang(-1))
    let co: int? = Some(3)
    if let Some(v) = co:
        print("some {v}")
```

## 5. Collection và iterator

- `Vec<T>` → `list[T]`; `HashMap` → `map` (giữ **thứ tự chèn**); `HashSet` → `set{…}`
  (không có `use std/set`).
- `.map/.filter/.flat_map/.filter_map` trực tiếp trên list; `filter_map` nhận hàm trả `Option`; `.collect()` chỉ có trên `.stream()`.
- `push` trên `var` sửa tại chỗ; `sort` trả list mới (gán lại).

```python
enum Mau:
    Do
    Xanh(int)
    Vang

fn ten(m: Mau) -> str:
    match m:
        Do: "đỏ"
        Xanh(n): "xanh {n}"
        Vang: "vàng"

fn main():
    print(ten(Mau.Do), ten(Xanh(7)), ten(Mau.Vang))
```

## 6. Trait, generic, `dyn` và async

- `impl Trait for Kieu:`; `dyn Trait` chạy thật; bound `[T: Trait]` **đã enforce** tại điểm gọi (`ST-810`); upcast `T` cụ thể/bound → `dyn Trait` (`ST-872`).
- `async fn` trả `Task[T]`; quên `await` chỉ in `<tác vụ>`, không lỗi.
- Không có `async fn` trong trait.

```python
trait Hien:
    fn mo_ta(self) -> str

type HocSinh:
    ten: str

impl Hien for HocSinh:
    fn mo_ta(self) -> str:
        "An được 9 điểm"

type GiaoVien:
    mon: str

impl Hien for GiaoVien:
    fn mo_ta(self) -> str:
        "Lan dạy môn Toán"

fn main():
    let ds: list[dyn Hien] = [HocSinh(ten: "An"), GiaoVien(mon: "Toán")]
    for x in ds:
        print(x.mo_ta())
```

```python
async fn tang(x: int) -> int:
    x + 1

fn main():
    let t = tang(4)
    print(await t)
```

## 7. Module và bẫy

- Không có `mod` nội tuyến: module là **tệp riêng**, dùng `use ./lib` (`lib.fn()`) hoặc `from ./lib use fn` + `pub fn`; `as` đặt bí danh namespace.
- `forbid(unsafe_code)` toàn workspace; không có `unsafe`, lifetime, macro.
- `std.vec`/`std.set`/`std.task` không tồn tại (`VS0705`).

Bẫy thường gặp:

- **`let mut`/`mut x`/`&x`/`*x`/`.clone()`** — không có; dùng `var`, gán COW.
- **Lo `move`/borrow** — không cần; nhưng sửa bản sao không đụng gốc.
- **`String`/`Vec<T>`/`&str`** — `VS0303`/`VS0201`; dùng `str`/`list[T]`.
- **`#[derive(...)]`** — bị bỏ qua; dùng `derives Show/Eq/Json`.
- **`.collect()` trên list trần** — `VS0403`; dùng `.stream().collect()`.
- **Trait bound** đã kiểm tại điểm gọi (`VS0412`/`VS0403`), không còn chỉ parse; upcast `T` có bound sang `dyn Trait` dùng được.
- **Quên `await`** — chỉ in `<tác vụ>`; luôn `await`/`spawn`.
- **`match` thiếu nhánh** — `VS0402`; thêm `_` hoặc nhánh còn lại.
- **`println!`/macro** — `VS0201`; dùng `print`.
