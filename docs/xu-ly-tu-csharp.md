<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ C# sang ViScript

Bảng dịch và bẫy cho người quen C#/.NET. Khác biệt lớn nhất: **không kế thừa lớp, không
property accessor, không exception**, null là `Option` tường minh, lỗi là `Result`/trap,
collection là COW. Trang chi tiết: [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md),
[`xu-ly-trait.md`](xu-ly-trait.md), [`xu-ly-loi.md`](xu-ly-loi.md),
[`xu-ly-danh-sach.md`](xu-ly-danh-sach.md), [`xu-ly-map-va-set.md`](xu-ly-map-va-set.md),
[`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md).

## 1. Bảng dịch nhanh

| C# | ViScript |
|---|---|
| `var x = 1;` / `int x` | `let x = 1`; gán lại phải `var x` |
| `string`/`int`/`double`/`bool`/`void` | `str`/`int`/`float`/`bool`/`()` |
| `record R(int X)` / `class` | `type R:` + `impl R:`; `==` theo giá trị |
| property `{ get; set; }` / field | trường record; **không** accessor, không `private` |
| `interface` / lớp trừu tượng | `trait` + `impl Trait for K:`; `dyn Trait` |
| `List<T>`/`Dictionary<K,V>`/`HashSet<T>` | `list[T]`/`map[K,V]`/`set[T]` |
| LINQ (`Select`/`Where`/`SelectMany`/`OrderBy`) | `.map`/`.filter`/`.flat_map`/`.sort_by` hoặc `list.*` |
| `foreach (var x in xs)` | `for x in xs`; dictionary `for (k, v) in m` |
| `x?.Y ?? z` | `x?.y ?? z` (chỉ `Option`) |
| `T?` + `!` | `T?` (Option); **không có** `!` — dùng `match`/`??` |
| `try`/`catch`/`finally` | `Result[T, E]` + `match`/`?`; `finally` không có |
| `async Task<T>`/`await` | `async fn` + `spawn f(…)`/`await` |
| `$"{x}"` | `"{x}"` |
| `switch` expression | `match` vét cạn (`VS0402` nếu thiếu) |
| `7 / 2` (int) | `7 / 2` ra `float`; `7 // 2` mới là `3` |
| `s.Length` | `s.len()` đếm **scalar**; byte là `str.byte_len(s)` |
| `null` | `None` |
| `using`/namespace | `use std/<module>` / module `pub` |

## 2. Biến, hàm, vòng lặp

- `var` của C# là suy kiểu; ViScript tách đôi: `let` **không gán lại**, `var` gán lại được.
- Không có `++`/`--`; viết `x += 1`.
- `foreach` → `for`; vòng số dùng `0..n` (nửa mở) hoặc `0..=n` (đóng).
- `7 / 2` của C# là `3`; ViScript `/` **luôn** ra `float`, muốn chia nguyên dùng `//`.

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

## 3. `class`/property → `type`/`impl`

- Record chỉ có **trường**; không `{ get; set; }`, không `private`/`static`, không kế thừa.
- `==` so **cấu trúc** (mọi trường), không phải tham chiếu.
- Không có `with`/`record copy`: dựng bản mới `Diem(x: b.x, y: 3)`.

```python
type Diem:
    x: int
    y: int

impl Diem:
    fn mo_ta(self) -> str:
        "({self.x},{self.y})"

fn main():
    let a = Diem(x: 1, y: 2)
    let b = Diem(x: 1, y: 2)
    let c = Diem(x: b.x, y: 3)
    print(a == b, a.mo_ta(), c.mo_ta())
```

## 4. `interface`/abstract → `trait`

- `interface` → `trait`; `class X : I` → `impl I for X:`.
- Không kế thừa lớp: chia sẻ hành vi bằng trait hoặc hàm tự do.
- Đa hình qua `dyn Trait`; gọi method trên `dyn` cần trait khai đúng chữ ký.

```python
trait Hinh:
    fn dien_tich(self) -> float

type Vuong:
    canh: float

impl Hinh for Vuong:
    fn dien_tich(self) -> float:
        self.canh * self.canh

fn main():
    let h: dyn Hinh = Vuong(canh: 2.0)
    print(h.dien_tich())
```

## 5. Collection và LINQ

- `List<T>` → `list[T]` là **COW**: `xs.push(4)` trả bản mới, `xs` cũ không đổi; chỉ `var xs`
  mới sửa tại chỗ.
- LINQ method ↔ ViScript: `Select`→`map`, `Where`→`filter`, `SelectMany`→`flat_map`, `OrderBy`→`sort_by`,
  `GroupBy`→`group_by`, `First`→`first()` (trả `Option`).
- Dictionary giữ **thứ tự chèn**; `foreach` viết `for (k, v) in m`.
- Không có LINQ query syntax (`from x in xs select …`).

```python
use std/list

type Nv:
    ten: str
    luong: int

fn main():
    let ds = [Nv(ten: "An", luong: 30), Nv(ten: "Bình", luong: 50), Nv(ten: "Chi", luong: 40)]
    let ten = ds.filter(n => n.luong >= 40).map(n => n.ten)
    let sap = list.sort_by(ds, n => n.luong)
    print(ten, sap.first()?.ten ?? "?")
    let m = {"a": 1, "b": 2}
    for (k, v) in m:
        print(k, v)
```

## 6. Nullable và exception → `Option`/`Result`

- `T?` của C# → `Option` (`Some`/`None`); `?.`/`??` **chỉ** áp dụng cho `Option`, không cho
  mọi tham chiếu. Không có `!`; muốn “chắc chắn có” thì `match` + `panic`.
- `try/catch` → `Result[T, E]`; `?` lan truyền `Err`, `match` xử lý. `panic` là **trap**,
  không bắt bằng `match` (giống exception không catch được).
- Không có `finally`; dọn tài nguyên bằng cấu trúc (host tự đóng) hoặc gọi tường minh.

```python
type User:
    ten: str

fn tim(x: int) -> User?:
    if x == 1: Some(User(ten: "An")) else: None

fn nua(x: int) -> Result[int, str]:
    if x < 0: Err("âm") else: Ok(x // 2)

fn bat_buoc(u: User?) -> str:
    match u:
        Some(v): v.ten
        None: panic("null!")

fn main():
    print(tim(1)?.ten ?? "không có", tim(9)?.ten ?? "không có")
    print(nua(6), nua(-1))
    print(bat_buoc(tim(1)))
```

## 7. Async và bẫy

- `async Task<T>` → `async fn`; `Task.Run`/`await` → `spawn f(…)` + `await`.
- Gọi hàm `async` mà **chưa** `spawn`/`await` thì thân chưa chạy — khác `async` C# được
  scheduler khởi động khi gặp `await`.
- Bẫy thường gặp: không kế thừa lớp; không property accessor; không `null`/`!`; `s.Length`
  là scalar chứ không phải byte; `List` COW quên gán lại; `decimal` không có (dùng `int`
  đơn vị nhỏ hoặc `float`, cẩn thận sai số); `switch` phải vét cạn; `using` → `use`.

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
