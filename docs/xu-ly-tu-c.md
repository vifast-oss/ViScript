<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ C/C++ sang ViScript

Bảng dịch và bẫy cho người quen C/C++. Khác biệt lớn nhất: **không con trỏ, không cấp phát
thủ công, không macro, không `++`/`--`**; giá trị là COW, lỗi là `Result`/`Option` hoặc trap.
Trang chi tiết: [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md),
[`xu-ly-generic.md`](xu-ly-generic.md), [`xu-ly-loi.md`](xu-ly-loi.md),
[`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md), [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md).

## 1. Bảng dịch nhanh

| C/C++ | ViScript |
|---|---|
| `#include` / `using` | `use std.bytes`, `use std.str`; `use ./lib` (`lib.fn()`), `from ./lib use fn` (tên trần) |
| `struct` / `class` + method | `type D:` + `impl D:` (`self`); **không kế thừa** |
| `enum` / `enum class` | `enum` payload `Xanh(int)`; dựng `Mau.Do`, pattern `Do` |
| con trỏ / `&` / `new` / `delete` / `malloc` | **không có**; COW, `list`, `bytes` |
| `char*` / `std::string` / `char` | `str` UTF-8; một ký tự vẫn là `str` 1 scalar |
| `int` / `double` / `bool` | `int` (i64) / `float` / `bool`; `/` float, `//` nguyên |
| `switch` | `match` vét cạn; thiếu nhánh ⇒ `VS0402` |
| exception / `nullptr` | `Result[T, E]` + `?`; `None` + `T?`; sai bất biến = trap |
| `template` | generic `f[T]`; bound `[T: Trait]` **chỉ parse, chưa enforce** |
| macro / `#define` | **không có** |
| `printf` | `print(x)` / nội suy `"{x}"` |
| `for (i=0; i<n; i++)` / `while` | `for i in 0..n`/`0..=n`, `for x in xs`, `while` |

## 2. Biến, vòng lặp, số

- Không `++`/`--`: dùng `x += 1`, `x -= 1`. Không khối `{}` trần; thân viết sau `:`.
- `7 / 2 = 3.5` (float); `7 // 2 = 3`; tràn `i64` trap `VS0507`, không wrap.
- `int`/`float` trộn trong `+ - *` và so sánh được; `//`/`%` chỉ cho `int`.

```python
fn main():
    var tong = 0
    for i in 0..=4:
        tong += i
    var n = 3
    while n > 0:
        n -= 1
    print(tong, n, 7 / 2, 7 // 2)
    print("xin chào {tong}")
```

## 3. `struct`/`class` → `type`/`impl`, không con trỏ

- Không `new`/`delete`: giá trị nằm trên stack khái niệm, gán là **COW** — sửa bản sao không
  đụng gốc.
- Không con trỏ/`&`/`*`; truyền bản ghi/list vào hàm vẫn dùng tiếp được.
- Method nhận `self` (không `&self`, `this`); không kế thừa — dùng `trait`/bao trường.

```python
type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

fn main():
    let d = Diem(x: 1, y: 2)
    var xs = [1, 2]
    var ys = xs
    ys.push(3)
    print(d.tong(), xs, ys)
```

## 4. `enum`/`switch` → `enum`/`match`

- Variant rỗng dựng `Mau.Do`, pattern viết trần `Do`; variant có payload `Xanh(7)`.
- `match` **vét cạn**: thiếu nhánh là `VS0402`; thêm `_` nếu muốn mặc định.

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

## 5. Exception, `nullptr` → `Result`/`Option`

- `Result[T, E]` thay mã lỗi/exception; `?` lan truyền `Err`; `match`/`else` xử lý.
- `nullptr` không có: vắng mặt dùng `None`/`T?`; `?.`/`??` **chỉ** `Option`.
- Lỗi lập trình (bất biến) là `panic`/trap — không bắt bằng `match`.

```python
fn chia(a: int, b: int) -> Result[int, str]:
    if b == 0:
        Err("chia 0")
    else:
        Ok(a // b)

fn main():
    print(chia(7, 2), chia(7, 0))
    let p: int? = None
    print(p ?? -1)
```

## 6. `malloc`/`char*`/`sizeof` → `list`/`bytes`/`str`

- Không `malloc`/`free`: `list[T]` và `bytes` tự quản lý; `list` COW.
- `sizeof` không có: `bytes.len(b)` cho số byte, `str.byte_len(s)` cho chuỗi, `s.len()` đếm
  scalar Unicode. Lưu ý `b.len()` **không** tồn tại (`VS0403`) — dùng hàm `bytes.len`.
- `char` không phải kiểu riêng: ký tự là `str` một scalar (`chars`, `char_at`).

```python
use std.bytes
use std.str

fn main():
    let s = "đx"
    let ba = b"AB"
    var xs = [1, 2]
    xs.push(3)
    print(s.len(), str.byte_len(s), str.chars(s))
    print(bytes.len(ba), ba)
    print(xs.len(), xs)
```

## 7. Generic, macro và bẫy

- `template` → generic `f[T]`; bound `[T: Trait]` **chỉ parse, chưa enforce** — gọi thiếu
  `impl` vẫn qua `check`/chạy, đừng dựa vào bound để bắt lỗi.
- Macro/`#define` không có: dùng `const`/hàm; tên macro còn sót là `VS0301`.
- `++`/`--` là `VS0201`; `nullptr`/`sizeof` là `VS0301`.
- Tràn `int` trap `VS0507` **lúc chạy**, `check` vẫn xanh — kiểm biên trước khi cộng.
- `switch` thiếu nhánh là `VS0402`; `char` ≠ `str`; không có `sizeof`/`memcpy`.
- `int(float)` cắt về 0; `float` in `2.0` thành `2`; `NaN` không bằng chính nó.
