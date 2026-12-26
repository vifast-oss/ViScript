<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý hàm và closure trong ViScript

## Mục tiêu

Tài liệu này trình bày một cách có hệ thống cơ chế hàm trong ViScript, bao gồm khai báo hàm, quy ước truyền đối số, biểu thức lambda, closure, hàm bậc cao và toán tử pipe. Mục tiêu là giúp người đọc nắm được mô hình ngữ nghĩa cốt lõi để viết mã đúng, dễ kiểm chứng và phù hợp với phong cách của ngôn ngữ.

## Phạm vi

- Tài liệu áp dụng cho ViScript v0.56.0.
- Nội dung tập trung vào hàm người dùng định nghĩa, closure, hàm bậc cao và cú pháp ghép lời gọi bằng `|>`.
- Các ví dụ sử dụng cú pháp lõi và mô-đun chuẩn `std/list` khi cần minh họa.
- Tài liệu không đi sâu vào hàm bất đồng bộ; chỉ nêu liên hệ cần thiết ở phần giới hạn.

## Khai báo hàm và tham số

### 1. Khai báo `fn` có tên

Trong ViScript, hàm được khai báo bằng từ khóa `fn`. Mỗi tham số bắt buộc phải có chú thích kiểu. Kiểu trả về được ghi sau `->`; nếu bỏ qua, hàm được hiểu là trả về `()`.

Hàm có tên có thể được đánh dấu `pub fn` khi cần xuất khẩu cho mô-đun khác sử dụng. Cần lưu ý rằng ViScript không hỗ trợ khai báo `fn` có tên lồng bên trong thân hàm; khi cần hàm cục bộ, nên dùng biểu thức lambda.

Lời gọi hàm sử dụng cú pháp `f(a, b)`. Với hàm tổng quát (generic), có thể gọi tường minh dưới dạng `f[int](../x)` hoặc để trình biên dịch suy luận kiểu.

```python
fn cong(a: int, b: int) -> int:
    a + b

fn main():
    print(cong(1, 2))
```

### 2. Giá trị mặc định, đối số có tên và đối số biến thiên

ViScript hỗ trợ ba cơ chế truyền đối số thường gặp:

- **Tham số mặc định**: khai báo dạng `--b: int = 10`. Khi gọi, có thể viết `cong(1)` hoặc `cong(1, --b: 5)`.
- **Đối số có tên**: phải được đặt sau các đối số vị trí. Nếu tên không khớp, trình biên dịch báo lỗi `VS0401`.
- **Đối số biến thiên (variadic)**: khai báo dạng `...rest: int`. Phần đối số còn lại được gom thành `list[int]`; danh sách này có thể rỗng.

Một điểm ngữ nghĩa quan trọng là giá trị mặc định được **đánh giá tại thời điểm gọi hàm**, không phải tại thời điểm khai báo.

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

### 3. Đệ quy và hàm tổng quát

Hàm có thể gọi chính nó (đệ quy). Khi sử dụng đệ quy, cần có điều kiện dừng rõ ràng; nếu lời gọi lồng quá sâu, chương trình sẽ bị trap với mã `VS0501`.

Hàm tổng quát được khai báo bằng tham số kiểu, ví dụ `fn id[T](x: T) -> T`. Có thể gọi tường minh như `id[int](../41)`. Tuy nhiên, cần lưu ý rằng ViScript **không ép kiểu đối số** dựa trên tham số kiểu tường minh. Do đó, không nên dựa vào dạng `f[int](../...)` như một cơ chế chặn kiểu tại lời gọi.

```python
fn fact(n: int) -> int:
    let r = if n <= 1: 1 else: n * fact(n - 1)
    r

fn id[T](x: T) -> T:
    x

fn main():
    print(fact(5), id[int](41), id(41))
```

## Closure và hàm bậc cao

### 1. Ba dạng biểu thức lambda

ViScript coi hàm là giá trị hạng nhất. Bên cạnh hàm có tên, ngôn ngữ hỗ trợ biểu thức lambda ở ba dạng:

- `x => expr` — lambda một tham số, thân là một biểu thức.
- `(a, b) => expr` — lambda nhiều tham số.
- `fn(x): suite` — lambda có thân nhiều câu lệnh.

Lambda cũng có thể có chú thích kiểu, chẳng hạn `(x: int) => expr` hoặc `(x: int) -> int => expr`.

Khi lambda được gán vào biến rồi truyền đi hoặc trả về, việc chú thích kiểu thường cần thiết để trình biên dịch xác định kiểu hàm. Ngược lại, khi lambda được truyền trực tiếp vào hàm bậc cao như `map`, `filter` hoặc `sort_by`, kiểu đích của ngữ cảnh thường đủ để suy luận, nên có thể bỏ qua chú thích.

```python
fn main():
    let nhan_doi = (x: int) => x * 2
    let cong = (a: int, b: int) => a + b
    print(nhan_doi(3), cong(2, 5))
```

### 2. Closure và quy tắc bắt biến theo giá trị

Closure trong ViScript bắt biến tự do **theo giá trị tại thời điểm closure được tạo**. Vì vậy, việc gán lại một biến `var` sau thời điểm tạo closure không làm thay đổi kết quả của closure đã tồn tại. Nếu cần phản ánh giá trị mới, cách tiếp cận phù hợp là tạo closure mới hoặc truyền giá trị đó dưới dạng tham số.

```python
var he_so: int = 3
let nhan = (x: int) => x * he_so
he_so = 10

fn main():
    print(nhan(2))
```

Trong ví dụ trên, `nhan(2)` cho kết quả `6` vì `he_so` được chụp với giá trị `3` tại thời điểm tạo lambda.

### 3. Hàm bậc cao

Hàm bậc cao là hàm nhận hàm khác làm đối số hoặc trả về một hàm. Trong ViScript, tên của hàm có tên có thể được dùng như một giá trị, chẳng hạn truyền `inc` vào `xs.map(inc)`. Tuy nhiên, hàm thuộc `std.*` hoặc phương thức đã được gắn (bound method) không được dùng theo cách này như một giá trị hàm tự do.

Một số mẫu thường gặp với danh sách:

- `xs.map(inc)`: ánh xạ từng phần tử.
- `xs.filter(la_chan)`: lọc phần tử thỏa điều kiện.
- `list.reduce(xs, init, f)`: gộp danh sách theo phép fold trái.
- `list.sort_by(xs, key)`: sắp xếp theo khóa do hàm `key` sinh ra.

```python
use std/list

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
## Pipe/composition và quy ước sử dụng

Toán tử pipe `|>` cho phép viết chuỗi biến đổi theo hướng từ dữ liệu sang phép xử lý, giúp mã dễ đọc hơn trong các pipeline. Vế trái của `|>` được đưa vào vế phải theo ba dạng:

- `x |> f` — áp dụng cho hàm nhận đúng một đối số (ví dụ: `21 |> double`).
- `x |> f(a, b)` — chèn `x` vào vị trí đối số đầu tiên của lời gọi (ví dụ: `10 |> cong3(2, 3)` tương đương `cong3(10, 2, 3)`).
- `x |> f(a, _, b)` — chèn `x` vào đúng một vị trí placeholder `_` (ví dụ: `3 |> tru(_, 10)`).

Quy ước ngữ nghĩa cần chú ý:

- Chỉ được dùng **đúng một** placeholder `_`. Nếu có nhiều hơn một `_`, hoặc dùng `_` trong đối số có tên dạng `--ten`, trình biên dịch báo lỗi `VS0401`.
- Các đối số được đánh giá theo thứ tự sau khi đã chèn vế trái, tương tự lời gọi thông thường; chi phí lời gọi cũng tương đương lời gọi trực tiếp.
- `x |> f()` tương đương `f(x)` (chèn vào đối số đầu). Nếu số lượng đối số không phù hợp, lỗi được báo là `VS0401`.
- Kể cả trường hợp pipe trực tiếp vào hàm không nhận đối số (ví dụ `3 |> z` với `z()`), trình biên dịch cũng báo lỗi tĩnh `VS0401` ("cần hàm một đối số, hàm này nhận 0"), chứ không phải trap lúc chạy.
- Pipe có thể dùng với phương thức có khả năng ghi nhận (mutable method), ví dụ `7 |> xs.push(_)` tương đương `xs.push(7)`.

```python
fn double(x: int) -> int:
    x * 2

fn main():
    let xs = [1, 2, 3, 4]
    print(xs.filter(n => n % 2 == 0) |> ((ys: list[int]) => ys.map(n => n * 10)))
    print(21 |> double)
```

### Hàm trả về hàm

Hàm trong ViScript có thể trả về một closure. Khi đó, kiểu trả về cần được mô tả tường minh bằng kiểu hàm, ví dụ `fn(int) -> int`.

```python
fn make(n: int) -> fn(int) -> int:
    (x) => x + n

fn main():
    print(make(10)(5), make(100)(1))
```

## Trường hợp biên/giới hạn

Phần này tóm lược các giới hạn và tình huống dễ gây lỗi khi làm việc với hàm.

| Nhu cầu | Cú pháp gợi ý |
|---|---|
| Khai báo hàm thông thường | `fn ten(a: int) -> K:` |
| Tham số tùy chọn | `--b: int = 10` |
| Nhận nhiều đối số cuối | `...rest: int` |
| Lambda ngắn | `x => expr` / `(a, b) => expr` |
| Lambda nhiều câu lệnh | `fn(x): ...` |
| Ghép pipeline | `x |> f`, `x |> f(a, b)`, `x |> f(a, _, b)` |
| Trả về hàm | `-> fn(int) -> int` |

Các điểm cần đặc biệt lưu ý:

- **Không có hàm có tên lồng trong thân hàm**: hãy dùng lambda; khi cần, bổ sung chú thích kiểu cho lambda.
- **Đối số có tên phải đứng sau đối số vị trí**: tham số có mặc định dạng `--b` vẫn có thể được điền theo vị trí nếu vẫn còn vị trí đối số thường chưa được gán.
- **Giá trị mặc định được đánh giá lúc gọi**: không nên giả định mặc định được "chụp" tại thời điểm khai báo.
- **Tham số kiểu tường minh không ép kiểu đối số**: ví dụ `id[int](../"a")` vẫn có thể chạy; nếu cần ràng buộc, phải kiểm tra trong thân hàm.
- **Closure bắt biến theo giá trị tại thời điểm tạo**: gán lại biến `var` sau đó không làm thay đổi kết quả của closure đã tạo.
- **Giới hạn của pipe**: vế phải của `|>` phải là một lời gọi trần hoặc tên hàm. Biểu thức như `x |> f(a) + 1` không được hiểu là `(x |> f(a)) + 1`; trong trường hợp này cần thêm dấu ngoặc, ví dụ `(x |> f(a)) + 1` hoặc `x |> (y => f(y, a) + 1)`.
- **Đệ quy và trùng tên tham số**: đệ quy không có điểm dừng có thể gây trap `VS0501` (gọi quá sâu); trùng tên tham số bị báo lỗi `VS0302`.
- **Hàm bất đồng bộ**: `async fn` trả về `Task[T]` và không được dùng như một giá trị hàm thông thường; xem tài liệu về xử lý bất đồng bộ.

## Tham chiếu

- [Kiểu và match](xu-ly-kieu-va-match.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Xử lý bất đồng bộ](xu-ly-bat-dong-bo.md)
- [Xử lý danh sách](xu-ly-danh-sach.md)
- [Thư viện chuẩn](thu-vien-chuan.md)
