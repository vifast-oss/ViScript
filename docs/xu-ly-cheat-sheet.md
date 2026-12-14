<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Cheat sheet thực hành (5 phút)

Trang này là **bản chạy được** của sổ tay cú pháp: bốn chương trình nhỏ phủ biến/kiểu, hàm,
vòng lặp, record/enum/`match`/`Result`, `cap` và `test`. Bảng đối chiếu đầy đủ Python ↔ Rust ↔
TS/JS nằm ở [`CHEAT-SHEET-ViScript.md`](../CHEAT-SHEET-ViScript.md); hướng dẫn nhập môn ở
[`getting-started.md`](getting-started.md).

## 1. Biến, kiểu, literal

- `let` bất biến, `var` gán lại, `const` **cấp tệp** và phải có kiểu.
- Literal: `5mb`, `250ms`, `50pct`, `b"\x41"`, `'ố'`; `not` thay `!`.
- `0..n` nửa mở; `if/elif/else` không cần ngoặc.

```python
const N: int = 10

fn main():
    let a = 1
    var b: int = 2
    b += 3
    let c: char = 'ố'
    print(a, b, N, 3.5, true, c, b"\x41")
    print(5mb, 250ms, 50pct, 7 / 2, 7 // 2, not false)
    print([1, 2], {"a": 1}, set{1, 2})
    if a > 0:
        print("dương")
    elif a == 0:
        print("không")
    else:
        print("âm")
    for i in 0..3:
        print(i)
```

## 2. Hàm, lambda, vòng lặp

- Tham số **bắt buộc kiểu**; `--b: int = 10` là mặc định/named; `...rest: int` là variadic.
- Generic `fn id[T](x: T) -> T`; gọi `id[int](41)` hoặc để suy.
- Lambda `x => …` / `(x: int) => …`; `while` + `break`/`continue`; `loop:` + `break`.

```python
fn cong(a: int, --b: int = 10) -> int:
    a + b

fn tong(a: int, ...rest: int) -> int:
    var s = a
    for x in rest:
        s = s + x
    s

fn id[T](x: T) -> T:
    x

fn main():
    print(cong(1), cong(1, --b: 5), tong(1, 2, 3))
    let nhan_doi = (x: int) => x * 2
    print(id[int](41), nhan_doi(3), [1, 2].map(nhan_doi))
    var i = 0
    while i < 3:
        i += 1
        if i == 2:
            continue
        print("w{i}")
    loop:
        break
    print("xong")
```

## 3. Record, enum, `match`, `Result`

- `type` + `impl` thay class; method nhận `self`, không có kế thừa.
- Enum `match` **vét cạn**; variant rỗng dựng bằng `TrangThai.Cho`, pattern viết trần `Cho`.
- `Result[T, E]` + `?`; `Option` dùng `??`/`match` (không dùng `??` cho `Result`).

```python
enum TrangThai:
    Cho
    Dat(diem: int)

type SanPham:
    ten: str
    gia: int
    so_luong: int = 1

impl SanPham:
    fn tong_tien(self) -> int:
        self.gia * self.so_luong

fn mo_ta(t: TrangThai) -> str:
    match t:
        Cho: "chờ"
        Dat(d): "đạt {d}"

fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x)

fn tinh(x: int) -> Result[int, str]:
    let v = nua(x)?
    Ok(v + 1)

fn main():
    let a = SanPham(ten: "Áo", gia: 120, so_luong: 3)
    print(a.tong_tien(), mo_ta(Dat(80)))
    match tinh(5):
        Ok(n): print("ok {n}")
        Err(e): print("lỗi {e}")
    let co: int? = None
    print(co ?? -1)
```

## 4. `use`, `cap`, `test`, `pub`

- `use std.str` / `use ./module` (gọi `module.fn()`); `from ./module use fn` gọi trần; `pub fn` chỉ cần khi xuất khẩu module.
- `cap[Dir]` khai **ở chữ ký `main`**; ghi cần `(write)`; truyền biến xuống hàm phụ.
- `test fn` đặt tệp riêng (không có `fn main`) và chạy bằng `vis test`.

```python
use std.str

fn main(goc: cap[Dir] @ p"." (write)):
    print(str.parse_int("42") ?? 0)
    print("có cap")
```

```python
test fn cong_dung():
    assert 1 + 1 == 2
```

## 5. Bảng một dòng & bẫy

| Cần | Viết |
|---|---|
| Biến | `let` bất biến · `var` gán lại · `const N: int` cấp tệp |
| Hàm | `fn f(a: int, --b: int = 2, ...rest: int) -> int:` |
| Lambda | `x => x*2` · `(x: int) => x*2` · `fn(x): …` |
| Vòng | `0..n` nửa mở · `0..=n` · `while` · `loop:`+`break` |
| Lỗi/vắng | `T?`+`??` · `Result[T,E]`+`?`/`match`/`else` |
| Module/quyền/test | `use std.str` · `use ./lib` (`lib.fn()`) · `from ./lib use fn` · `cap[Dir]` ở `main` · `test fn` tệp riêng |
| Chú thích | `#` · `##` cho `vis doc` · `pub fn/type/const` |

Bẫy đã kiểm:

- **`fn f(a)` thiếu kiểu** là `VS0201`; `const` trong thân là `VS0201`/`VS0204`.
- **`let` gán lại** là `VS0413`; dùng `var`.
- **`match` thiếu nhánh** là `VS0402`; guard không tính là phủ.
- **`x++`/`!true`** là `VS0201` — dùng `+=`/`not`.
- **`??` trên `Result`** là `VS0412` — `??` chỉ cho `Option`; `Result` dùng `match`/`else`.
- **Variant rỗng** dựng `TrangThai.Cho`, không viết `Cho` trần khi dựng.
- **`cap` trong thân hàm** là `VS0201` — khai ở `main`.
- **`main` + `test fn` cùng tệp**: `vis test` báo `VS0302`; tách tệp.
- **Biến tên `ok`** đụng constructor `Ok` (`VS0203`); đổi tên.
- **`'{c}'`** là `VS0105` — dùng `"{c}"`.
