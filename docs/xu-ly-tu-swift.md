<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ Swift sang ViScript

Bảng dịch và bẫy cho người quen Swift/iOS. Khác biệt lớn nhất: **không class kế thừa, không
`defer`, không `guard`, không force-unwrap `!`**; `struct`/`class` gộp thành `type` giá trị,
`protocol` là `trait`, lỗi là `Result`/trap. Trang chi tiết:
[`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md), [`xu-ly-trait.md`](xu-ly-trait.md),
[`xu-ly-loi.md`](xu-ly-loi.md), [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md),
[`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md).

## 1. Bảng dịch nhanh

| Swift | ViScript |
|---|---|
| `let`/`var` | `let`/`var` (cùng nghĩa; không `mut`) |
| `func f(_ x: Int) -> Int` | `fn f(x: int) -> int` |
| `struct`/`class` | `type` + `impl`; **giá trị**, không kế thừa |
| `protocol` / `extension` | `trait` + `impl`; extension không có — hàm tự do |
| `enum` associated values | `enum` + `match` (vét cạn) |
| `Optional<T>`/`T?`/`!` | `T?` (Option); **không** force-unwrap |
| `if let Some(v) = o` | `if let Some(v) = o:` (hỗ trợ pattern) |
| `Array`/`Dictionary`/`Set` | `list[T]`/`map[K,V]`/`set[T]` (COW) |
| `map`/`filter`/`flatMap` | `.map`/`.filter`/`.flat_map`; **không** có `compactMap` |
| `String`/`Int`/`Double`/`Bool`/`Void` | `str`/`int`/`float`/`bool`/`()` |
| `throws`/`try`/`try?` | `Result[T, E]` + `?`/`match`; `try!` → `panic` |
| `async`/`await`/`Task` | `async fn`/`spawn`/`await` |
| `guard let` / `defer` | **không có** — dùng `if let`/`match` + return sớm |
| `switch` | `match` vét cạn (`VS0402` nếu thiếu) |
| `"\(x)"` | `"{x}"` |
| `s.count` / `s.utf8.count` | `s.len()` (scalar) / `str.byte_len(s)` (byte) |
| `7 / 2` (Int) | `7 / 2` ra `float`; `7 // 2` mới là `3` |
| `nil` | `None` |

## 2. Biến, hàm, vòng lặp

- `let`/`var` giữ nguyên nghĩa Swift; không có `++`/`--`, viết `x += 1`.
- `for i in 0..<n` → `for i in 0..n`; `0...n` → `0..=n`.
- `Int` chia `Int` của Swift ra `Int`; ViScript `/` **luôn** ra `float`, chia nguyên dùng `//`.

```python
fn main():
    let ten = "An"
    var tong = 0
    for i in 0..=3:
        tong += i
    var k = 0
    while k < 2:
        k += 1
    print("ten={ten} tong={tong} k={k}")
    print(7 / 2, 7 // 2, 7 % 2)
```

## 3. `struct`/`protocol` → `type`/`trait`

- `struct` và `class` đều thành `type`; gán/biến đổi theo **giá trị**, `==` so cấu trúc.
- Không kế thừa class; chia sẻ hành vi bằng `trait` + hàm tự do (thay `extension`).
- `protocol` → `trait`; đa hình qua `dyn Trait`.

```python
trait MoTa:
    fn mo_ta(self) -> str

type Diem:
    x: int
    y: int

impl MoTa for Diem:
    fn mo_ta(self) -> str:
        "({self.x},{self.y})"

fn dich(d: Diem, dx: int, dy: int) -> Diem:
    Diem(x: d.x + dx, y: d.y + dy)

fn main():
    let d = Diem(x: 1, y: 2)
    let e = dich(d, 1, 1)
    let m: dyn MoTa = e
    print(d.mo_ta(), m.mo_ta())
```

## 4. `enum` có associated value và `switch`

- `enum` Swift có associated value viết như biến thể mang dữ liệu; `match` **vét cạn**.
- Pattern biến thể rỗng viết trần (`Mo`), có dữ liệu viết `Loi(m)`.

```python
enum Kq:
    Ok(int)
    Loi(str)

fn mo_ta(k: Kq) -> str:
    match k:
        Ok(n): "ok {n}"
        Loi(m): "lỗi {m}"

fn main():
    for k in [Kq.Ok(3), Kq.Loi("hỏng")]:
        print(mo_ta(k))
```

## 5. Collection, closure và `flatMap`

- `Array` → `list` là **COW**: `xs.push(4)` trả bản mới; chỉ `var xs` mới sửa tại chỗ.
- `Dictionary` giữ **thứ tự chèn**; `m.keys()`/`m.values()` trả list.
- `flatMap` của Swift (nối mảng) → `.flat_map`; **không có `compactMap`** — lọc `None` bằng
  `.filter` + `match`/`??` tùy bài toán.

```python
use std.list

fn main():
    let xs = [1, 2, 3]
    print(xs.map(x => x * 2).filter(x => x > 2))
    print(xs.flat_map(x => [x, -x]))
    let m = {"a": 1, "b": 2}
    print(m.keys(), m.values())
```

## 6. Optional, `if let`, `Result`

- `T?` là `Option`; `?.`/`??` chỉ áp dụng `Option`. Không `!`; muốn chắc chắn có thì `match`
  + `panic`.
- `if let Some(v) = o:` chạy nhánh khi có giá trị; `else:` xử lý `None`.
- `throws`/`try` → `Result`; `?` lan truyền `Err`; `try!` tương đương `panic`/trap (không bắt).

```python
type User:
    ten: str

fn tim(x: int) -> User?:
    if x == 1: Some(User(ten: "An")) else: None

fn nua(x: int) -> Result[int, str]:
    if x < 0: Err("âm") else: Ok(x // 2)

fn main():
    let a: User? = tim(1)
    if let Some(u) = a:
        print(u.ten)
    else:
        print("không")
    print(tim(9)?.ten ?? "không")
    print(nua(6), nua(-1))
```

## 7. Async và bẫy

- `async`/`await`/`Task` → `async fn` + `spawn f(…)` + `await`; gọi hàm `async` mà chưa
  `spawn`/`await` thì thân chưa chạy.
- Bẫy thường gặp: không class kế thừa; không `defer`/`guard`/`!`; `s.count` là scalar chứ
  không phải byte; `String` không đánh chỉ số `s[i]` — dùng `s.char_at(i)`/`s.slice`;
  `List` COW quên gán lại; `Double` không có `Decimal` (dùng `int` đơn vị nhỏ để tính tiền);
  `switch` phải vét cạn.

```python
async fn tang(x: int) -> int:
    x + 1

fn main():
    let xs = [1, 2, 3, 4]
    print(xs.map(x => x * 2).filter(x => x > 4))
    let a = spawn tang(19)
    let b = spawn tang(39)
    print(await a, await b)
```
