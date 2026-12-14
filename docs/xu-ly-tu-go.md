<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ Go sang ViScript

Bảng dịch và bẫy cho người quen Go. Khác biệt lớn nhất: **không có `defer`, `nil`, `:=` hay
khối `{}`**, không goroutine ẩn — tác vụ là `spawn`/`await`, lỗi là `Result`/`Option` chứ
không phải cặp `(T, error)`. Trang chi tiết: [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md),
[`xu-ly-trait.md`](xu-ly-trait.md), [`xu-ly-loi.md`](xu-ly-loi.md),
[`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md), [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md),
[`xu-ly-map-va-set.md`](xu-ly-map-va-set.md).

## 1. Bảng dịch nhanh

| Go | ViScript |
|---|---|
| `package` + `import` | tệp = module; `use ./lib` (gọi `lib.fn()`), `from ./lib use fn` (gọi trần), `use std.<module>` |
| `func f()` | `fn f()`; method trong `impl Ten:` |
| `:=` / `var` | `let` / `var` (gán lại `let` ⇒ `VS0413`) |
| `struct` + receiver | `type S:` + `impl S:` (`self`) |
| `interface` | `trait` + `impl Trait for K:`; đa hình `dyn Trait` |
| `[]T` / `map[K]V` | `list[T]` / `map` `{"a": 1}`; `set{1, 2}` |
| `for` ba dạng | `for i in 0..n`/`0..=n`, `for x in xs`, `for (k, v) in m` |
| `switch` | `match` vét cạn; enum rỗng dựng `Mau.Do`, pattern trần `Do` |
| `err != nil` | `Result[T, str]` + `?`/`match`; sai bất biến = trap (101) |
| `nil` | `None` + `T?` (không có `nil` cho list/map) |
| goroutine / `WaitGroup` | `spawn` + `await`; kênh `chan[T](n)` |
| `defer` | **không có**; đóng tường minh hoặc helper |
| `fmt.Println` | `print(a, b)`, nội suy `"{x}"` |
| `int` / `float64` | `int` i64 / `float`; `/` luôn float, `//` chia nguyên |

## 2. Module, biến, vòng lặp

- `use ./lib` ràng **namespace mặc định** — gọi `lib.gap(...)` (gọi trần `gap(...)` là `VS0301`); muốn gọi trần thì `from ./lib use gap`. `as` đặt bí danh (`use ./lib as l` ⇒ `l.gap()`).
- Không có `:=`; `let` bất biến, `var` gán lại. Không có khối `{}` trần để giới hạn scope.
- `for` ba dạng; `range` hai biến không tồn tại — viết `for (k, v) in m`.

```python
fn main():
    var tong = 0
    for i in 0..=2:
        tong += i
    for x in [10, 20]:
        tong += x
    let m = {"a": 1, "b": 2}
    for (k, v) in m:
        print("{k}={v}")
    print(tong, m.get("z"), m.get_or("z", 99))
```

## 3. `struct`/`interface` → `type`/`impl`/`trait`

- Không nhúng/kế thừa; tái dùng bằng `trait` hoặc bao một trường.
- `impl Hien for Diem:` cài giao diện; gán cho `dyn Hien` để đa hình.
- `&T`/con trỏ không có; gán là COW, truyền giá trị.

```python
trait Hien:
    fn mo_ta(self) -> str

type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

impl Hien for Diem:
    fn mo_ta(self) -> str:
        "tổng {self.tong()}"

fn main():
    let d: dyn Hien = Diem(x: 1, y: 2)
    print(d.mo_ta())
```

## 4. `error`/`nil` → `Result`/`Option`

- `(T, error)` thay bằng `Result[T, E]`; `?` lan truyền `Err`, `match`/`else` xử lý.
- `nil` không tồn tại: vắng mặt dùng `None`/`T?`; list rỗng là `[]`, không phải `nil`.
- Lỗi lập trình (bất biến) dùng `panic`/trap — **không** bắt bằng `match`.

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
    print(tang(6), tang(-1))
    let khong: int? = None
    print(khong ?? -1)
```

## 5. `switch` và số

- `match` phải **vét cạn**; nhánh mặc định `_`; `match` là biểu thức, dùng được trong `let`.
- `7 / 2 = 3.5` (float), `7 // 2 = 3`; `int` tràn trap `VS0507`, không wrap.

```python
enum Mau:
    Do
    Xanh(int)

fn ten(m: Mau) -> str:
    match m:
        Do: "đỏ"
        Xanh(n): "xanh {n}"

fn main():
    let rong: list[int] = []
    print(ten(Mau.Do), 7 / 2, 7 // 2, rong.len())
```

## 6. Goroutine, kênh, `defer`

- `spawn` nhận **lời gọi** hàm/method `async` hoặc closure/lambda inline (`spawn f(…)`, `spawn (fn…)(…)`); `await` là điểm chờ (thay `WaitGroup`). Không `await` thì kết quả không được quan sát.
- `chan[T](n)` có sức chứa; `send`/`recv`/`close` là method; quên `close` có thể deadlock
  `VS0505`; không có `select` — dùng `select_recv*`/`select_send*` khi cần.
- `defer` không có: đóng tệp/DB tường minh, hoặc gom vào hàm dọn dẹp.

```python
async fn viec(x: int) -> int:
    x * 2

fn main():
    let c = chan[int](2)
    c.send(10)
    c.send(20)
    c.close()
    let t = spawn viec(21)
    var tong = 0
    while true:
        match c.recv():
            Some(v): tong += v
            None: break
    print(tong, await t)
```

## 7. Bẫy Go hay gặp

- **Không `defer`/khối `{}`** — đều `VS0201`; dọn tường minh, IO qua `match fs.*`.
- **`nil` ≠ `[]`** — `nil` là `VS0301`; list rỗng hợp lệ, vắng mặt dùng `None`.
- **`err != nil` → `?`** — chỉ `Result`/`Option` mới dùng `?`; trap không bắt bằng `match`.
- **Map thiếu khoá** — `m["z"]` trap `VS0503` exit 101; dùng `get`/`get_or`.
- **`for k, v := range m`** — không tồn tại (`VS0201`); viết `for (k, v) in m`. `for e in m`
  cho cặp `[k, v]`, nhưng `e[0]` trên cặp là `VS0412` — dùng bóc mẫu `(k, v)`.
- **Không `WaitGroup`** — `await` từng task; quên `close` kênh ⇒ deadlock `VS0505`;
  gửi vào kênh đã `close` ⇒ `VS0504`; `chan(0)` là rendezvous (gửi chặn tới khi có `recv`).
- **`spawn f` thiếu `()`** — phải là lời gọi `spawn f(…)`; quên `await` thì task vẫn chạy nhưng
  không ai đọc kết quả.
- **`:=`** — `VS0201`, đổi thành `let`; gán lại `let` là `VS0413`.
- **Chia số** — `7 / 2` là `3.5`; tràn `int` trap `VS0507`; `int(float)` cắt về 0.
- **Module** — `use ./lib` gọi `lib.gap("Go")`; gọi trần `gap("Go")` là `VS0301` (hoặc `from ./lib use gap`).
