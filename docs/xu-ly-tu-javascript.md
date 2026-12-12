<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ JavaScript/TypeScript sang ViScript

Bảng dịch và bẫy cho người quen JS/TS; không dạy lại từ đầu. Các trang chi tiết:
[`xu-ly-ham.md`](xu-ly-ham.md), [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md),
[`xu-ly-map-va-set.md`](xu-ly-map-va-set.md), [`xu-ly-loi.md`](xu-ly-loi.md),
[`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md), [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md).

## 1. Bảng dịch nhanh

| JS/TS | ViScript |
|---|---|
| `let`/`const` | `let` bất biến; `var` gán lại; `const` cấp tệp có kiểu |
| `===`/`!==` | `==`/`!=` (không có `===`) |
| `null`/`undefined` | `None` + kiểu `T?` |
| `` `${x}` `` | `"{x}"` |
| `x => x*2` | `x => x * 2`; `(x: int) => x * 2` |
| `arr.map/filter/reduce` | `xs.map/filter`; `list.reduce(xs, init, f)` |
| `arr.flatMap(f)` / lọc `null` | `xs.flat_map(f)` / `xs.filter_map(f)` (hàm trả `Option`) |
| `arr.push/sort/join` | `xs.push` (var tại chỗ), `list.sort`/`xs.sort()` trả list mới, `xs.join("-")` |
| `arr.includes/indexOf` | `xs.contains(x)` / `xs.index_of(x)` → `Option[int]` |
| `Object.keys(o)` | `m.keys()` (thứ tự chèn) |
| `JSON.parse/stringify` | `json.decode`/`json.encode` (trả `Result`) |
| `for (const x of xs)` | `for x in xs` |
| `for (let i=0; i<n; i++)` | `for i in 0..n` |
| `switch` | `match` (vét cạn) |
| `class A { }` | `type A:` + `impl A:` (không kế thừa) |
| `try/catch` | `Result` + `match`/`?`; `panic` là trap |
| `Promise/async/await` | `async fn` trả `Task[T]`; `await`/`spawn` |
| `?.` / `??` | chỉ dùng cho `Option` |
| `setTimeout` | `time.sleep_ms(n)` (đồng bộ, trong async trả `Err`) |

## 2. Biến, chuỗi, arrow

- Không có truthiness: `if [1]:` là `VS0412` — dùng `if not xs.is_empty():`.
- `const` phải ở cấp tệp và có kiểu; `let mut`/`===` là `VS0201`.
- Arrow nhiều tham số: `(a, b) => a + b`; lưu vào biến thường cần chú thích `(x: int) => …`.

```python
fn main():
    let ten = "An"
    var tuoi = 20
    tuoi += 1
    print("Xin chào, {ten}! tuoi={tuoi}")
    print(1 == 1, 1 != 2)
    let nhan_doi = (x: int) => x * 2
    print(nhan_doi(21))
    print([1, 2, 3].map(x => x * 2))
```

## 3. Array pipeline và vòng lặp

- `.map`/`.filter`/`.flat_map`/`.filter_map` **eager**, trả list mới; `list.reduce(xs, init, f)` fold trái.
- `push` trên `var` sửa tại chỗ; `sort` **luôn trả list mới** — phải `xs = xs.sort()` kể cả `var`.
- `for x in xs` và `0..n` (nửa mở); `for (i, x) in xs.enumerate()`.

```python
use std.list

fn main():
    let xs = [1, 2, 3, 4]
    print(xs.filter(x => x > 2).map(x => x * x))
    print(list.reduce(xs, 0, (a, x) => a + x))
    var ys = xs
    ys = ys.push(5)
    print(ys)
    print(list.sort([3, 1, 2]))
    print(["a", "b", "c"].join("-"))
    print(xs.contains(2), xs.contains(9))
    print(xs.index_of(3), xs.index_of(9))
```

## 4. Object → map/record, JSON

- Object **đồng kiểu** dùng map `{"b": 2, "a": 1}` (giữ thứ tự chèn).
- Object **hỗn hợp kiểu** (`{"ten": "An", "tuoi": 30}`) là `VS0412` — dùng `type` record hoặc
  `Json`.
- `m.get(k)` → `Option`; `m.get_or(k, mặc_định)`; `Object.keys` → `m.keys()`.
- `JSON` → `json.decode/encode` trả `Result`; `json.get_path` + `as_int/as_str` để bóc.

```python
use std.json

fn main():
    let m = {"b": 2, "a": 1}
    print(m.keys())
    print(m.get("a"), m.get("z"), m.get_or("z", 99))
    match json.encode(m):
        Ok(s): print(s)
        Err(e): print(e.message)
    let v = match json.decode(r"""{"b":2}"""):
        Ok(x): x
        Err(e): panic(e.message)
    match json.get_path(v, "b"):
        Some(x): print(json.as_int(x) ?? 0)
        None: print(0)
```

## 5. `class` → record, `switch` → `match`

- `type Nguoi:` + `impl Nguoi:`; `this` → `self`; không kế thừa/`extends` — dùng `dyn Trait`.
- `a with tuoi: 31` tạo bản sao đổi trường; gốc nguyên.
- `switch` → `match` vét cạn (cần `_`), không fallthrough.

```python
type Nguoi:
    ten: str
    tuoi: int

impl Nguoi:
    fn chao(self) -> str:
        "Chào {self.ten} {self.tuoi}"

fn main():
    let a = Nguoi(ten: "An", tuoi: 30)
    print(a.chao())
    let b: Nguoi = a with tuoi: 31
    print(b.tuoi, a.tuoi)
    match 1:
        1: print("một")
        _: print("khác")
    match 9:
        1: print("một")
        _: print("khác")
    for i in 0..3:
        print(i)
    for x in [10, 20]:
        print(x)
```

## 6. `Promise` → `Task`/`async`

- `async fn` trả `Task[T]`; gọi hàm async **không chạy thân** — phải `await` hoặc `spawn`.
- `spawn f(args)` chạy song song; `await` lấy kết quả. Không có `Promise`/`setTimeout`;
  `time.sleep_ms` là đồng bộ (trong frame async trả `Err`).
- Chi tiết `chan`/`select` xem [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md).

```python
async fn tang(x: int) -> int:
    x + 1

fn main():
    let t = tang(41)
    print("chưa chạy")
    let v = await t
    print(v)
    let a = spawn tang(19)
    let b = spawn tang(39)
    print(await a, await b)
```

## 7. Lỗi, `?.`/`??` và bẫy

- Không `try/catch`: trả `Result[T, E]`, dùng `?`, `match`, `else`; `panic` là trap.
- `?.`/`??` **chỉ** cho `Option`; trên `Result`/`int` là `VS0412`.
- `xs.get(i)` trả `Option`; `m[k]` thiếu khoá là trap `VS0503`.

```python
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x // 2)

type Nguoi:
    ten: str

fn tim(x: int) -> Nguoi?:
    if x == 1:
        Some(Nguoi(ten: "An"))
    else:
        None

fn main():
    match nua(-1):
        Ok(n): print(n)
        Err(e): print("lỗi: " + e)
    print(tim(1)?.ten ?? "không có")
    print(tim(9)?.ten ?? "không có")
    let xs = [1, 2]
    print(xs.get(9) ?? -1)
```

Bẫy thường gặp:

- **`===`/`const`** — ViScript dùng `==`; `const` cấp tệp có kiểu.
- **`null`/`undefined`** — dùng `None` + `T?`; không có truthiness.
- **`.sort()` không sửa tại chỗ** — luôn gán lại; khác `push` trên `var`.
- **Object hỗn hợp kiểu** — dùng record/`Json`, không nhồi vào map.
- **`Object.keys`** — `m.keys()` giữ thứ tự chèn; `for k in m` cho cặp `[k, v]`.
- **`JSON.*`** — `json.*` trả `Result`, phải `match`/`?`.
- **`try/catch`/`Promise`/`setTimeout`/`typeof`** — không có; dùng `Result`, `Task`, `sleep_ms`.
- **`?.`/`??` trên `Result`** — `VS0412`; chỉ dùng cho `Option`.
