<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ Java sang ViScript

Bảng dịch và bẫy cho người quen Java. Khác biệt lớn nhất: **không kế thừa lớp**, không
`Integer`/`int` hai hệ, không checked exception — lỗi dùng `Result`/`Option` hoặc trap.
Trang chi tiết: [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md),
[`xu-ly-trait.md`](xu-ly-trait.md), [`xu-ly-generic.md`](xu-ly-generic.md),
[`xu-ly-loi.md`](xu-ly-loi.md), [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md),
[`xu-ly-danh-sach.md`](xu-ly-danh-sach.md).

## 1. Bảng dịch nhanh

| Java | ViScript |
|---|---|
| `class` / `record` | `type` + `impl Ten:` (`self`); **không kế thừa** |
| `interface` | `trait` + `impl Trait for Kieu:`; đa hình `dyn Trait` |
| `public static void main(String[] args)` | `fn main(argv: list[str])`; args sau `--` |
| `String`/`int`/`double`/`boolean`/`null` | `str`/`int`/`float`/`bool`/`None` (+ `T?`) |
| `System.out.println` | `print(...)`, nội suy `"{x}"` |
| `List<T>`/`Map<K,V>`/`Set<T>` | `list[T]`, `{"a": 1}`, `set{1, 2}` |
| for cổ điển / for-each / `while` | `for i in 0..=n`, `for x in xs`, `while` |
| `switch` pattern | `match` trên `enum`, vét cạn, cần `_` |
| exception | `Result[T, E]` + `?`/`match`; `panic` = trap, không bắt bằng `match` |
| `Optional` | `T?`/`Some`/`None`; `?.`/`??` **chỉ** `Option` |
| `StringBuilder` | `var s = ""; s += x`; nhiều phần tử: `xs.join(sep)` |
| `<T extends X>` | `f[T]`; `[T: Trait]` đã enforce tại điểm gọi (`ST-810`), upcast `T` có bound → `dyn Trait` (`ST-872`) |
| lambda / stream / `CompletableFuture` | `x => ...`; `map/filter` eager; `async fn` + `spawn`/`await` |

## 2. `main`, kiểu nguyên thuỷ, vòng lặp

- `main` nhận `argv: list[str]`; không có tên chương trình ở `argv[0]`, tham số sau `--`.
- `len(xs)` vẫn chạy (builtin trần) nhưng **method** `xs.len()` là chuẩn; `7 / 2` là `3.5`
  (float), `7 // 2` mới là `3`.

```python
fn main(argv: list[str]):
    print("n={argv.len()}", argv)
    let khong: int? = None
    print(khong ?? -1, true, 7.0 / 2.0, 7 // 2, 7 / 2)
    var tong = 0
    for i in 0..=3:
        tong += i
    for x in [10, 20]:
        tong += x
    var n = 0
    while n < 2:
        n += 1
    print(tong, n)
```

## 3. `class`/`record`/`interface` → `type`/`impl`/`trait`

- `type Diem:` khai trường; `impl Diem:` thêm method, `self` không cần khai kiểu.
- Không có `extends`; tái dùng bằng `trait` hoặc bao một trường.
- So sánh `==` là **theo giá trị** (record/str/list), không phải theo tham chiếu.

```python
type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

trait Hien:
    fn mo_ta(self) -> str

impl Hien for Diem:
    fn mo_ta(self) -> str:
        "tổng {self.tong()}"

fn main():
    let d = Diem(x: 1, y: 2)
    print(d.tong(), d.mo_ta())
    print(d == Diem(x: 1, y: 2), "Java" == "Java", 1000 == 1000)
```

## 4. Collection, `StringBuilder`, `char`

- `map`/`set` là **giá trị**; `Map.get` trả `Option`, `get_or` trả mặc định.
- `list` là **COW**: `xs.push(3)` trả **bản mới**, bản cũ không đổi; chỉ khi `xs` khai `var`
  thì `xs.push(3)` mới sửa tại chỗ.
- Không có `char[]`; `'a'` là `char` và **khác** `str`. Lấy ký tự: `s.char_at(i)` → `str?`.

```python
fn main():
    var sb = ""
    for x in ["a", "b"]:
        sb += x
    print(sb, ["a", "b"].join("-"))
    let m = {"a": 1}
    print(m.get("a"), m.get("z"), m.get_or("z", 99))
    print("Java".char_at(1) ?? "?", "Java".char_at(9) ?? "?")
    let xs = [1, 2]
    let ys = xs.push(3)
    print(xs, ys, [1000] == [1000], set{3, 1, 3})
    print([1, 2, 3, 4].stream().filter(x => x % 2 == 0).collect())
```

## 5. `switch` → `match`

`match` phải **vét cạn** (thêm `_` khi cần); variant enum dựng `Mau.Do`, pattern viết trần
`Do`; variant có payload `Xanh(7)`.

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
    for m in [Mau.Do, Xanh(7), Mau.Vang]:
        print(ten(m))
    match 2:
        1: print("một")
        _: print("khác")
```

## 6. `Result`/`Option`, lambda/stream, async

- `Result` thay checked exception; `?` lan truyền `Err`; `Option` thay `Optional`.
- `?.` và `??` **chỉ** dùng cho `Option`; `Result` phải `match`/`else`.
- `spawn` nhận hàm/method `async` hoặc closure/lambda inline, `await` lấy giá trị; closure chỉ đọc capture (`VS0413`).

```python
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x // 2)

fn tang(x: int) -> Result[int, str]:
    let v = nua(x)?
    Ok(v + 1)

type User:
    ten: str

fn tim(x: int) -> User?:
    if x == 1: Some(User(ten: "An")) else: None

fn main():
    print(tang(6), tang(-1))
    print(tim(1)?.ten ?? "không có", tim(9)?.ten ?? "không có")
```

```python
async fn tang(x: int) -> int:
    x + 1

fn main():
    let t = tang(41)
    print("chưa chạy")
    let a = spawn tang(19)
    let b = spawn tang(39)
    print(await t, await a, await b)
```

## 7. Bẫy Java hay gặp

- **`equals` → `==` theo giá trị**: record/str/list/`1000` đều `true`; không có Integer-cache,
  không `equals`/`hashCode` phải viết.
- **`7 / 2` là `3.5`** (float), không phải `3`; chia nguyên dùng `7 // 2`.
- **`int[]` → `list[int]`**: `xs[i]` ngoài biên trap; `xs.get(i)` trả `Option`.
- **`char` ≠ `str`**: `'a'` không phải chuỗi một ký tự; `s[i]` bị chối, dùng `char_at`.
- **`null` → `None` + `T?`**: không truthiness (`if [1]:` là `VS0412`); `?.` chỉ `Option`.
- **Trap không bắt bằng `match`**: `panic`, `xs[9]`, `m["thiếu"]` thoát exit 101.
- **`Map.get` trả `Option`**, không trả `null`; `get_or` khi cần mặc định.
- **`let.push` trả list mới** (COW); muốn sửa tại chỗ phải `var`.
- **`[T: Trait]`** kiểm tại điểm gọi (`VS0412`/`VS0403`): gọi method của bound hợp lệ và upcast
  `T` có bound sang `dyn Trait` chạy sạch (`ST-872`; xem [`xu-ly-generic.md`](xu-ly-generic.md)).
