<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ Python sang ViScript

Trang này là **bảng dịch và bẫy** cho người đã biết Python; không dạy lại từ đầu. Các trang
chi tiết: [`xu-ly-ham.md`](xu-ly-ham.md), [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md),
[`xu-ly-map-va-set.md`](xu-ly-map-va-set.md), [`xu-ly-loi.md`](xu-ly-loi.md),
[`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md), [`xu-ly-vong-lap.md`](xu-ly-vong-lap.md).

## 1. Bảng dịch nhanh

| Python | ViScript |
|---|---|
| `print(f"{x}")` | `print("{x}")`; nhiều đối số cách một khoảng |
| `None/True/False` | `None/true/false` (hoa là `VS0301`) |
| `len(x)` | `len(x)` hoặc `x.len()` |
| `def f(a, b):` | `fn f(a: int, b: int) -> int:` (bắt buộc kiểu) |
| `lambda x: x*2` | `x => x * 2`; `(x: int) => x * 2` |
| `class A:` + kế thừa | `type A:` + `impl A:`; **không kế thừa** |
| `try/except` | `Result` + `?`/`match`; `panic` là trap |
| `import math` | `use std/math` |
| `[x*x for x in xs]` | `xs.map(x => x * x)` |
| `[y for x in xs for y in f(x)]` | `xs.flat_map(x => f(x))` |
| `[v for v in map(f, xs) if v is not None]` | `xs.filter_map(x => f(x))` |
| `range(n)` | `0..n` (nửa mở); `0..=n` bao gồm |
| `d.get(k, 0)` | `m.get_or(k, 0)`; `m.get(k)` → `Option` |
| `sorted(xs)` | `list.sort(xs)` / `xs.sort()` |
| `xs.append(v)` | `xs.push(v)`; `let` phải gán lại |
| `"-".join(xs)` | `xs.join("-")` (**không** có `list.join`) |
| `x in xs` / `x not in xs` | Dùng thẳng `in`/`not in` (list/set/map/str/range — ST-821) |
| `x is None` | `==` hoặc `match`/`??` cho `Option` |
| `7 / 2`, `7 // 2` | `7.0 / 2.0` = `3.5`; `7 // 2` = `3` (tròn xuống) |
| `with open(...)` | `use std/fs` + `fs.read` (cần `cap[Dir]`) |

## 2. Biến, kiểu, in

- `let` không gán lại; `var` gán lại được. Kiểu suy từ giá trị, có thể chú thích `let x: int = 1`.
- Nội suy chuỗi dùng `{biến}`; `print` **không** có `sep=`/`end=`.
- `None` phải có kiểu `T?` khi khai rỗng (`let co: int? = None`).

```python
fn main():
    let ten = "An"
    var tuoi = 20
    tuoi += 1
    let co: int? = None
    print("Xin chào, {ten}! tuoi={tuoi}")
    print(co, true, false)
```

## 3. List, map, set

- `list.sort` trả list mới; `var xs.push` sửa tại chỗ, `let` phải gán lại.
- Map giữ **thứ tự chèn**; `m.get(k)` trả `Option`, `m.get_or(k, mặc_định)` trả giá trị trần.
- Set viết `set{3, 1, 3, 2}` hoặc `[..].to_set()`; khử trùng giữ thứ tự.

```python
use std/list

fn main():
    print(list.sort([3, 1, 2]))
    let m = {"a": 1}
    print(m.get_or("z", 99), m.get("z"))
    print(set{3, 1, 3, 2})
    var ys = [1]
    ys.push(2)
    print(ys)
```

## 4. Chuỗi

- `strip` → `trim`; `startswith/endswith` → `starts_with/ends_with`.
- `"-".join(xs)` trong Python đổi thành **method trên list**: `xs.join("-")`. Không có
  `list.join(xs, sep)`.
- `replace`/`find`/`split` giữ tên; `replace` không nhận count (dùng `str.replace_n`),
  `split` không nhận maxsplit (dùng `str.splitn`).

```python
use std/str

fn main():
    print(str.trim("  ViScript  "))
    print("Vis".upper(), "VIS".lower())
    print("a,b,c".split(","))
    print(["a", "b"].join("-"))
    print("baNaNa".replace("Na", "X"))
    print("ViScript".find("Sc"))
```

## 5. Điều kiện, vòng lặp

- **Truthiness không có**: `if xs:` là `VS0412` — viết `if not xs.is_empty():`.
- `range` không tồn tại: `for i in 0..3` (0,1,2) hoặc `0..=3`.
- `enumerate` là method `xs.enumerate()`; `zip` trả `list[list[T]]`, **không** destructure
  `for (a, b) in zip(...)` — duyệt `for p in ...` rồi `p[0]`/`p[1]`.

```python
use std/list

fn main():
    for i in 0..3:
        print(i)
    for (i, x) in ["a", "b"].enumerate():
        print("{i}:{x}")
    print(list.zip([1, 2, 3], [10, 20]))
    var n = 0
    while n < 2:
        n += 1
    print("n={n}")
```

## 6. Hàm, lambda, record thay class

- `fn` bắt buộc kiểu tham số; bỏ `->` nghĩa là trả `()`.
- Lambda `x => expr` / `(x: int) => expr` thay `lambda`.
- Không có `class`/kế thừa: dùng `type` + `impl`, method nhận `self`; đa hình dùng `dyn Trait`.

```python
type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

fn cong(a: int, b: int) -> int:
    a + b

fn main():
    print(cong(2, 3), Diem(x: 1, y: 2).tong())
    print([1, 2].map(x => x * 10))
```

## 7. Lỗi và comprehension

- Không có `try/except`: trả `Result[T, E]`, lan truyền bằng `?`, xử lý bằng `match`/`else`.
- `panic` là **trap** (không bắt được); lỗi dữ liệu nên trả `Err`.
- Comprehension thay bằng `map`/`filter`/`flat_map`/`filter_map`; `//` chia nguyên tròn xuống (**chỉ `int`**; float dùng
  `math.floor(a / b)`), `/` luôn `float`.

```python
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x // 2)

fn main():
    print([1, 2, 3, 4].filter(x => x > 2).map(x => x * x))
    match nua(-1):
        Ok(n): print(n)
        Err(e): print("lỗi: " + e)
    match nua(6):
        Ok(n): print("ok {n}")
        Err(e): print(e)
```

## 8. Bẫy hay gặp

- **`True/False/None` viết hoa** — ViScript dùng `true/false/None`.
- **`if xs:` không chạy** — dùng `not xs.is_empty()`.
- **`0..n` không gồm `n`**; `0..=n` mới gồm.
- **`/` luôn float**, `//` mới chia nguyên — `7/2` là `3.5`; `//`/`%` **chỉ cho `int`**.
- **`append`/`insert`/`strip`** — dùng `push`/`insert`/`trim`; `let` + `push` phải gán lại.
- **`d.get(k, d)`** — dùng `get_or`; `get` chỉ 1 đối số.
- **`"-".join(xs)`** — đổi thành `xs.join("-")`.
- **`for (a, b) in zip(...)`** — zip trả list lồng, không destructure; lấy `p[0]/p[1]`.
- **`x in xs`/`x is None`** — không có; dùng `contains`/`has`/`==`/`match`.
- **`print` không có `sep/end`**; muốn nối chuỗi thì tự ghép.
