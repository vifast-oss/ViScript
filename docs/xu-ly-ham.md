<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý hàm và closure thực hành

Hàm trong ViScript là **giá trị hạng nhất**: truyền vào `map/filter/reduce`, trả về từ hàm,
ghép bằng pipe `|>`. Trang này chốt khai báo, mặc định/named/variadic, đệ quy/generic, ba dạng
lambda, capture theo giá trị, HOF và các bẫy thường gặp.

## 1. `fn` đặt tên

- Tham số **bắt buộc có kiểu**; `-> K` là kiểu trả, bỏ `->` nghĩa là trả `()`.
- `pub fn` chỉ cần khi xuất khẩu module khác; không có `fn` đặt tên **lồng** trong thân hàm —
  dùng lambda.
- Gọi hàm là `f(a, b)`; hàm generic gọi `f[int](x)` (hoặc để suy).

```python
fn cong(a: int, b: int) -> int:
    a + b

fn main():
    print(cong(1, 2))
```

## 2. Mặc định, named và variadic

- Tham số mặc định: `--b: int = 10`; gọi `cong(1)` hoặc `cong(1, --b: 5)`.
- Named phải đứng **sau** đối số vị trí; sai tên là `VS0401`.
- `...rest: int` nhận phần còn lại thành `list[int]` (rỗng được).
- Mặc định được **đánh giá lúc gọi**, không phải lúc khai báo.

```python
fn cong(a: int, --b: int = 10) -> int:
    a + b

fn tong(a: int, ...rest: int) -> int:
    var s = a
    for x in rest:
        s = s + x
    s

fn main():
    print(cong(1), cong(1, --b: 5), tong(1, 2, 3), tong(1))
```

## 3. Đệ quy và generic

Đệ quy cần điểm dừng (không có sẽ trap `VS0501` quá sâu). Generic khai `fn id[T](x: T) -> T`;
gọi tường minh `id[int](41)` — lưu ý ViScript **không ép** đối số theo tham số kiểu tường minh,
nên đừng dựa vào `f[int]` để chặn sai kiểu.

```python
fn fact(n: int) -> int:
    let r = if n <= 1: 1 else: n * fact(n - 1)
    r

fn id[T](x: T) -> T:
    x

fn main():
    print(fact(5), id[int](41), id(41))
```

## 4. Lambda: ba dạng

- `x => expr` — một tham số.
- `(a, b) => expr` — nhiều tham số.
- `fn(x): suite` — thân nhiều câu lệnh.
- Có thể chú thích: `(x: int) => expr`, `(x: int) -> int => expr`.

Lambda lưu vào biến rồi truyền/trả thường cần chú thích kiểu; khi truyền trực tiếp cho HOF
(`map`, `filter`, `sort_by`) kiểu đích giúp suy — không cần.

```python
fn main():
    let nhan_doi = (x: int) => x * 2
    let cong = (a: int, b: int) => a + b
    print(nhan_doi(3), cong(2, 5))
```

## 5. Capture theo giá trị

Closure bắt biến **theo giá trị tại lúc tạo**; sửa `var` sau đó không đổi kết quả. Muốn thấy
giá trị mới, tạo closure mới hoặc truyền tham số.

```python
var he_so: int = 3
let nhan = (x: int) => x * he_so
he_so = 10

fn main():
    print(nhan(2))
```

## 6. Hàm bậc cao

Tên hàm đặt tên dùng làm giá trị được (`xs.map(inc)`); hàm `std.*`/method đã gắn **không**.
`list.reduce(xs, init, f)` fold trái; `sort_by` nhận hàm khoá.

```python
use std.list

fn la_chan(x: int) -> bool:
    x % 2 == 0

fn inc(x: int) -> int:
    x + 1

fn main():
    let xs = [1, 2, 3, 4]
    print(xs.map(inc), xs.filter(la_chan))
    print(list.reduce(xs, 0, (a, x) => a + x))
    print(list.sort_by([3, 1, 2], x => x))
```

## 7. Pipe `|>` và hàm trả về

Pipe đưa vế trái vào vế phải theo ba dạng (**`ST-817`**):

- `x |> f` — hàm **một đối số** (`21 |> double`).
- `x |> f(a, b)` — lời gọi: chèn `x` vào **đối số đầu** (`10 |> cong3(2, 3)` ≡ `cong3(10, 2, 3)`).
- `x |> f(a, _, b)` — đúng **một** placeholder `_`: chèn `x` vào vị trí đó (`3 |> tru(_, 10)`).
  Nhiều hơn một `_`, hoặc `_` trong `--tên`, là `VS0401` tĩnh.

Đánh giá theo **thứ tự đối số sau khi chèn** (hệt lời gọi viết thẳng), và phí lời gọi cũng
tính như gọi thẳng. `x |> f()` ≡ `f(x)` (chèn vào đối số đầu); sai arity mới là `VS0401`. Kể cả pipe trần vào hàm **0 đối số** (`3 |> z` với `z()`)
đều là `VS0401` tĩnh (“cần hàm một đối số, hàm này nhận 0”), không phải trap lúc chạy. Pipe
vào method ghi được (`7 |> xs.push(_)` ≡ `xs.push(7)`). Hàm trả closure: khai kiểu trả
`fn(int) -> int`.

> **Giới hạn `ST-817`**: vế phải của `|>` phải là **lời gọi trần** (hoặc tên hàm). Viết
> `x |> f(a) + 1` **không** có nghĩa `(x |> f(a)) + 1`; thêm ngoặc:
> `(x |> f(a)) + 1` (hoặc `x |> (y => f(y, a) + 1)`).

```python
fn double(x: int) -> int:
    x * 2

fn main():
    let xs = [1, 2, 3, 4]
    print(xs.filter(n => n % 2 == 0) |> ((ys: list[int]) => ys.map(n => n * 10)))
    print(21 |> double)
```

```python
fn make(n: int) -> fn(int) -> int:
    (x) => x + n

fn main():
    print(make(10)(5), make(100)(1))
```

## 8. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Hàm thường | `fn ten(a: int) -> K:` |
| Tham số tuỳ chọn | `--b: int = 10` |
| Nhiều đối số cuối | `...rest: int` |
| Hàm ngắn | `x => expr` / `(a,b) => expr` |
| Nhiều câu lệnh | `fn(x): …` |
| Ghép pipeline | `x |> f`, `x |> f(a, b)`, `x |> f(a, _, b)` |
| Trả hàm | `-> fn(int) -> int` |

Bẫy thường gặp:

- **Không có `fn` lồng trong thân hàm** — dùng lambda (chú thích kiểu khi cần).
- **Named sau positional**; `--b` vẫn có thể bị điền theo vị trí nếu còn đối số thường.
- **Mặc định đánh giá lúc gọi**, không phải snapshot lúc khai báo.
- **Generic `f[int](x)` không ép kiểu** — `id[int]("a")` vẫn chạy; muốn chặn phải kiểm thân hàm.
- **Closure bắt theo giá trị lúc tạo** — sửa `var` sau đó không ảnh hưởng.
- **Pipe vào lời gọi** — chèn vế trái vào đầu/`_`; `x |> f()` ≡ `f(x)`. Vế phải phải là lời gọi trần — thêm ngoặc nếu có toán tử.
- **Đệ quy không điểm dừng** trap `VS0501` (quá sâu); trùng tên tham số là `VS0302`.
- **`async fn` trả `Task[T]`** và không dùng làm giá trị — xem
  [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md).
