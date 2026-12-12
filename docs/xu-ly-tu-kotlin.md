<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ Kotlin sang ViScript

Bảng dịch và bẫy cho người quen Kotlin. Khác biệt lớn nhất: **không `!!`, không `copy`,
không extension function**; null là `Option` tường minh, lỗi là `Result`/trap, bất đồng bộ
là `async`/`spawn`/`await`. Trang chi tiết: [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md),
[`xu-ly-trait.md`](xu-ly-trait.md), [`xu-ly-loi.md`](xu-ly-loi.md),
[`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md), [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md),
[`xu-ly-map-va-set.md`](xu-ly-map-va-set.md).

## 1. Bảng dịch nhanh

| Kotlin | ViScript |
|---|---|
| `val`/`var`; `fun f(): T` | `let`/`var`; `fn f() -> T` |
| `data class`/`class` | `type` + `impl Ten:` (`self`); không kế thừa, `==` theo giá trị |
| `interface`/`sealed class` | `trait` + `impl Trait for K:` (`dyn Trait`); `enum` |
| `List`/`Map`/`Set` | `list[T]`/`map`/`set[T]`; `[..]`, `{"a": 1}`, `set{..}` |
| `when` | `match` vét cạn (`VS0402` nếu thiếu), thêm `_` |
| `T?`/`?.`/`?:`/`!!` | `T?` (Option)/`?.`/`??`; **không có `!!`** |
| exception/`try` | `Result[T, E]` + `?`/`match`; `panic` = trap, không bắt |
| `object`/companion | biến/hàm module; hàm liên kết `Ten.goc()` |
| `suspend`/coroutine | `async fn` + `spawn f(…)`/`await`; gọi `async` chưa chạy |
| `map`/`filter`/`flatMap`/`mapNotNull` | method `.map`/`.filter`/`.flat_map` (trả `list`)/`.filter_map` (trả `Option`) |
| lambda `{ it * 2 }` | `x => x * 2` (không có `it` ngầm) |
| `for`/`while` | `for x in xs`, `0..n`/`0..=n`, `while` |
| `"$x"`, `"${f()}"` | `"{x}"`, `"{f()}"` |
| `String`/`Int`/`Double`/`Boolean`/`Unit` | `str`/`int`/`float`/`bool`/`()` |

## 2. Biến, hàm, vòng lặp

- `val` → `let` (không gán lại), `var` gán lại; gán `let` là `VS0413`.
- Không `it` ngầm: lambda luôn đặt tên tham số (`x => x * 2`).
- `7 / 2 = 3.5` (float), `7 // 2 = 3`; `Double`/`Long` gộp thành `float`/`int`.

```python
fn main():
    let ten = "An"
    let n: int = 7
    var tong = 0
    for i in 0..=3:
        tong += i
    var k = 0
    while k < 2:
        k += 1
    print("ten={ten} tong={tong} k={k}")
    print(n / 2, n // 2, 7.0 / 2.0)
```

## 3. `data class`/`interface` → `type`/`impl`/`trait`

- Không có `copy`: dựng bản mới `Diem(x: 3, y: d.y)`; `.copy()` là `VS0403`.
- `impl Hien for Diem:` cài giao diện; gán `dyn Hien` để đa hình.
- Không extension function: viết hàm tự do `fn mo_ta(d: Diem)` hoặc method trong `impl`.

```python
type Diem:
    x: int
    y: int

trait Hien:
    fn mo_ta(self) -> str

impl Hien for Diem:
    fn mo_ta(self) -> str:
        "({self.x},{self.y})"

fn main():
    let d = Diem(x: 1, y: 2)
    let e = Diem(x: 3, y: d.y)
    let h: dyn Hien = d
    print(d == e, h.mo_ta(), e.x)
```

## 4. Collection và COW

- `listOf` không bất biến kiểu Kotlin: `list` là COW — `xs.push(4)` trả bản mới, `xs` nguyên;
  chỉ `var xs` mới sửa tại chỗ.
- `map`/`set` là giá trị; `m.get(k)` trả `Option`, `m.get_or(k, d)` trả mặc định.
- `set{1, 1, 2}` giữ thứ tự chèn và bỏ trùng.

```python
enum Trang:
    Mo
    Dong
    Loi(int)

fn ten(t: Trang) -> str:
    match t:
        Mo: "mở"
        Dong: "đóng"
        Loi(n): "lỗi {n}"

fn main():
    let xs = [1, 2, 3]
    let ys = xs.push(4)
    let m = {"a": 1}
    print(xs, ys, m.get("a") ?? 0, set{1, 1, 2}, ten(Trang.Mo), ten(Loi(7)))
```

## 5. `when` → `match`

`match` phải **vét cạn** (thiếu nhánh là `VS0402`); mặc định dùng `_`. Variant enum rỗng
dựng `Trang.Mo`, pattern viết trần `Mo`.

```python
enum Mau:
    Do
    Xanh(int)

fn ten(m: Mau) -> str:
    match m:
        Do: "đỏ"
        Xanh(n): "xanh {n}"

fn main():
    for m in [Mau.Do, Xanh(7)]:
        print(ten(m))
    match 2:
        1: print("một")
        _: print("khác")
```

## 6. Nullable, `Result`, lambda

- `T?` là `Option`; `?.`/`??` **chỉ** `Option`; `!!` không có — dùng `match` + `panic`
  hoặc `??` với mặc định.
- `Result` thay exception; `?` lan truyền `Err`; trap không bắt bằng `match`.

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
        None: panic("!! trên None")

fn main():
    print(tim(1)?.ten ?? "không có", tim(9)?.ten ?? "không có")
    print(nua(6), nua(-1))
    print(bat_buoc(tim(1)))
```

## 7. Coroutine và bẫy

- `suspend fun` → `async fn`; `launch`/`async` → `spawn f(…)`; `await` là điểm chờ.
- Gọi hàm `async` mà chưa `spawn`/`await` thì thân chưa chạy.
- `Unit` → `()`; hàm không trả gì viết `-> ()` hoặc bỏ `->`.
- `!!` không có (`panic`/trap); `when` thiếu nhánh `VS0402`; `copy()` `VS0403`;
  extension function không có; `Int`/`Double` là `int`/`float` (không có `Long` riêng).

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
