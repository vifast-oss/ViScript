<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Biến đổi dãy và đường ống xử lý

## Mục tiêu

Tài liệu này trình bày mô hình biến đổi dãy trong ViScript, bao gồm các phép biến đổi tức thì trên `list` và mô hình đường ống lười (lazy pipeline) trên `stream`. Mục tiêu là giúp người đọc lựa chọn phép toán phù hợp với cấu trúc dữ liệu, tính chất của khóa so sánh và yêu cầu về chi phí tính toán.

## Phạm vi

Tài liệu tập trung vào nhóm hàm nâng cao của `std/list` và các thao tác cơ bản của `stream` được tạo từ danh sách. Phần trình bày giả định người đọc đã nắm cú pháp cơ bản, kiểu dữ liệu và cách dùng `map`/`filter`/`reduce` ở mức nhập môn.

Những nội dung sau chỉ được nhắc đến như điểm liên hệ, không triển khai chi tiết:

- các phép cơ bản của danh sách và tính chất COW;
- chữ ký đầy đủ của toàn bộ thư viện chuẩn;
- các nguồn `stream` gắn với I/O (dòng tệp, tiến trình, giải mã dòng) ngoài mức mô tả mô hình.

## Mô hình stream/pipeline

ViScript hỗ trợ hai cách tiếp cận đối với biến đổi dãy.

### 1. Biến đổi tức thì (eager) trên `list`

Mỗi phép toán của `std/list` nhận dữ liệu đầu vào và tạo kết quả mới ngay khi được gọi. Cách tiếp cận này phù hợp khi:

- cần tái sử dụng kết quả nhiều lần;
- cần toàn bộ tập kết quả;
- phép toán phụ thuộc vào thứ tự toàn cục (như sắp xếp, trung vị, tìm nhị phân).

### 2. Đường ống lười (lazy) trên `stream`

Phương thức `.stream()` trên `list` (và cũng có trên `set`) tạo ra một `stream` lười. Một đường ống `stream` gồm hai phần:

- **nguồn** (source): dãy phần tử chưa được vật chất hóa;
- **chuỗi phép toán**: các bước biến đổi trung gian và một bước thu gọn cuối.

Các phép trung gian không thực thi ngay; chúng chỉ ghép thêm thao tác vào đường ống. Việc tính toán chỉ diễn ra khi gọi một phép thu gọn (terminal operation).

Các phép trung gian được hỗ trợ:

- `map(f)`: ánh xạ từng phần tử;
- `filter(f)`: giữ phần tử thỏa điều kiện;
- `filter_map(f)`: ánh xạ và đồng thời lọc; hàm `f` phải trả `Option[T]` (`Some(...)` để giữ, `None` để bỏ);
- `take(n)`: lấy tối đa `n` phần tử đầu (`n` là `int >= 0`);
- `skip(n)`: bỏ `n` phần tử đầu (`n` là `int >= 0`).

Các phép thu gọn được hỗ trợ:

- `collect()`: thu toàn bộ phần tử còn lại thành `list`;
- `count()`: đếm số phần tử;
- `first()`: trả phần tử đầu tiên dưới dạng `Option[T]`.

Tính lười cho phép dừng sớm. Chẳng hạn, `take(2)` chỉ kéo đủ phần tử cần thiết; các phần tử phía sau không bị tính toán.

```python
use std/list

fn main():
    let s = [0, 1, 2, 3, 4, 5, 6].stream().filter_map(x => if x % 3 == 0: Some(x * 10) else: None)
    print(s.collect())

    # Lười: phần tử thứ 3 không được chạm tới vì đã đủ 2 phần tử.
    print([1, 2, 3].stream().filter_map(x => if x == 3: panic("không được chạy") else: Some(x)).take(2).collect())
```

## Các phép biến đổi và thu gọn

### 1. Ghép đôi và đánh chỉ số

- `list.zip(a, b)` ghép từng cặp phần tử thành `list[list[T]]`, dừng ở danh sách ngắn hơn; hai danh sách phải cùng kiểu phần tử.
- `xs.enumerate()` (phương thức trên list) trả danh sách `[[0, x0], [1, x1], ...]`.

Lưu ý: `enumerate` là phương thức của list (`xs.enumerate()`), không phải hàm `list.enumerate(xs)`.

```python
use std/list

fn main():
    print(list.zip([1, 2, 3], [10, 20]))
    let xs = ["An", "Binh"]
    print(xs.enumerate())
```

### 2. Chia lô và cửa sổ trượt

| Phép toán | Kết quả | Xử lý phần dư / biên |
|---|---|---|
| `list.chunk(xs, n)` | các lô có `n` phần tử | giữ lô cuối nếu còn dư |
| `list.chunks_exact(xs, n)` | các lô đúng `n` phần tử | bỏ phần dư |
| `list.windows(xs, n)` | cửa sổ trượt kích thước `n` | nếu danh sách ngắn hơn `n` thì trả `[]` |

Với `chunk` và `chunks_exact`, `n <= 0` là lỗi thời gian chạy. Với `windows`, `n <= 0` cũng là lỗi thời gian chạy; trường hợp danh sách ngắn hơn `n` cho kết quả rỗng.

```python
use std/list

fn main():
    let xs = [1, 2, 3, 4, 5]
    print(list.chunk(xs, 2))
    print(list.chunks_exact(xs, 2))
    print(list.windows([1, 2, 3, 4], 3))
    print(list.windows([1, 2], 5))
```

### 3. Làm phẳng, khử trùng, nối và cắt

- `list.flatten(xss)` làm phẳng đúng một mức; phần tử không phải list gây lỗi kiểu.
- `list.unique(xs)` khử trùng lặp và giữ thứ tự xuất hiện đầu tiên.
- `list.dedup(xs)` chỉ loại bỏ phần tử trùng liền kề.
- `list.frequency(xs)` đếm tần suất xuất hiện, trả `map` theo thứ tự xuất hiện đầu tiên.
- `list.concat(a, b)` nối hai danh sách.
- `list.repeat(xs, n)` lặp toàn bộ danh sách `n` lần (`n = 0` cho `[]`).
- `list.split_at(xs, i)` trả `[[đầu], [sau]]`; chỉ số ngoài miền là lỗi thời gian chạy.

```python
use std/list

fn main():
    print(list.flatten([[1, 2], [3]]))
    print(list.unique([3, 1, 3, 2, 1]))
    print(list.dedup([1, 1, 2, 2, 1]))
    print(list.frequency(["b", "a", "b"]))
    print(list.concat([1, 2], [3]))
    print(list.repeat([1, 2], 2))
    print(list.split_at([1, 2, 3, 4], 2))
```

### 4. Nhóm, phân hoạch và quét theo tiền tố

- `list.group_by(xs, f)` nhóm theo khóa; khóa phải có kiểu `str`.
- `list.partition(xs, f)` trả `[[thỏa], [không_thỏa]]` (một list gồm hai list).
- `list.take_while(xs, f)` lấy tiền tố liên tiếp thỏa điều kiện.
- `list.drop_while(xs, f)` bỏ tiền tố liên tiếp thỏa điều kiện.

`take_while` và `drop_while` khác `filter`: chúng dừng khi gặp phần tử đầu tiên không thỏa điều kiện.

```python
use std/list

fn main():
    print(list.group_by(["an", "bo", "an", "chi"], s => s))
    print(list.partition([1, 2, 3, 4, 5, 6], x => x % 2 == 0))
    print(list.take_while([1, 2, 9, 1], x => x < 5))
    print(list.drop_while([1, 2, 9, 1], x => x < 5))
```

### 5. Cực trị và tổng theo khóa

- `list.max_by(xs, f)` / `list.min_by(xs, f)` chọn phần tử theo khóa so sánh được.
- `list.sum_by(xs, f)` tính tổng theo khóa kiểu `int`.

Khóa của `max_by`/`min_by`/`sort_by` phải thuộc nhóm kiểu có thứ tự so sánh được (`int`, `float`, `str`, `size`, `duration`, `percent`, `char`, `bytes`, `path`). Khóa kiểu `bool`, danh sách, hoặc giá trị không so sánh hợp lệ (như `NaN` đối với ngữ cảnh so sánh số thực) bị chối hoặc gây lỗi theo quy tắc kiểm tra/thi hành của hàm tương ứng.

```python
use std/list

fn main():
    print(list.max_by(["a", "bb", "ccc"], s => s.len()))
    print(list.min_by(["a", "bb", "ccc"], s => s.len()))
    print(list.max_by([1.5, 3.5, 2.5], x => x))
    print(list.sum_by([10, 20, 30], x => x))
```

### 6. Sắp xếp và tìm kiếm nhị phân

- `list.sort(xs)` sắp tăng.
- `list.sort_by(xs, f)` sắp tăng theo khóa.
- `list.sort_desc(xs)` và `list.sort_by_desc(xs, f)` sắp giảm.
- `list.binary_search(xs, x)` trả `Option[int]`.

`binary_search` không kiểm tra trước rằng danh sách đã được sắp xếp. Vì vậy, cần sắp xếp trước khi tìm; nếu danh sách chưa có thứ tự phù hợp, kết quả có thể là `None` dù phần tử tồn tại.

```python
use std/list

fn main():
    let xs = list.sort([5, 1, 3, 7])
    print(xs)
    print(list.sort_by(["ccc", "a", "bb"], s => s.len()))
    print(list.binary_search(xs, 3))
    print(list.binary_search(xs, 4))
```

### 7. Thống kê trên `list[float]`

- `list.mean(xs)`, `list.median(xs)`, `list.stdev(xs)` nhận `list[float]` và trả `float?`.
- Danh sách rỗng cho `None` (không phát sinh chia cho 0).
- `median` tự sắp xếp dữ liệu khi tính.
- `stdev` là độ lệch chuẩn quần thể (chia cho `N`).

```python
use std/list

fn main():
    print(list.mean([1.0, 2.0, 3.0, 4.0]))
    print(list.median([4.0, 1.0, 3.0, 2.0]))
    print(list.stdev([2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]))
    let rong: list[float] = []
    print(list.mean(rong))
```

## Ví dụ thực hành

### Ví dụ 1: Lọc, biến đổi và thu gọn bằng stream

Khi chỉ cần một phần kết quả, đường ống lười giúp tránh tính toán dư thừa.

```python
use std/list

fn main():
    let ket_qua = [1, 2, 3, 4, 5, 6].stream().filter(x => x % 2 == 0).map(x => x * 10).take(2).collect()
    print(ket_qua)

    let dau_tien = [10, 20, 30].stream().skip(1).first()
    print(dau_tien)

    let dem = [1, 2, 3, 4].stream().filter(x => x > 2).count()
    print(dem)
```

### Ví dụ 2: Biến đổi danh sách tức thì cho dữ liệu có cấu trúc

Khi cần nhiều phép tổng hợp trên cùng dữ liệu, cách tiếp cận eager thường rõ ràng hơn.

```python
use std/list

fn main():
    let xs = [1, 2, 3, 4, 5, 6]
    let cap = list.partition(xs, x => x % 2 == 0)
    print(cap)

    let nhom = list.group_by(["an", "bo", "an", "chi"], s => s)
    print(nhom)

    let sap = list.sort([5, 1, 3, 7])
    print(list.binary_search(sap, 3))
```

### Ví dụ 3: Chuẩn bị dữ liệu số thực trước khi thống kê

Các hàm thống kê yêu cầu `list[float]`, do đó cần chuẩn hóa kiểu dữ liệu trước.

```python
use std/list

fn main():
    let xs = [1.0, 2.0, 3.0, 4.0]
    print(list.mean(xs))
    print(list.median(xs))
    print(list.stdev(xs))
```

## Trường hợp biên và giới hạn

- `zip` dừng ở danh sách ngắn hơn và yêu cầu hai danh sách cùng kiểu phần tử.
- `chunk`/`chunks_exact`/`windows` coi `n <= 0` là lỗi thời gian chạy; `windows` trả `[]` khi danh sách ngắn hơn `n`.
- `flatten` chỉ làm phẳng một mức.
- `unique` khử trùng toàn cục theo lần xuất hiện đầu; `dedup` chỉ khử trùng liền kề.
- `group_by` yêu cầu khóa kiểu `str`. `sum_by` yêu cầu khóa kiểu `int`. Các hàm này được kiểm tra kiểu tại thời điểm kiểm tra chương trình; khóa sai kiểu sẽ bị chối.
- `partition` trả list gồm hai list, không phải tuple.
- `binary_search` không xác minh tính đã sắp xếp của đầu vào; kết quả trên dữ liệu chưa sắp có thể gây hiểu nhầm.
- `mean`/`median`/`stdev` yêu cầu `list[float]`; danh sách rỗng trả `None`.
- Với `stream`, các phép trung gian là lười; không có phép thu gọn thì không có tiêu thụ dữ liệu.
- `collect` và `count` trên `stream` bị chặn khi số phần tử vượt giới hạn kích thước cho phép.
- `stream` đang bị tiêu thụ lồng nhau (reentry) sẽ bị chối tại thời gian chạy.
- Lambda truyền cho các hàm như `partition`, `filter`, `any`, `all`, `count`, `take_while`, `drop_while` phải trả `bool`; hàm `filter_map` của `stream` phải trả `Option[T]`.

## Tham chiếu

- [Xử lý danh sách](xu-ly-danh-sach.md)
- [Phương thức lõi](phuong-thuc-loi.md)
- [Xử lý hiệu năng](xu-ly-hieu-nang.md)
- [Thư viện chuẩn](thu-vien-chuan.md)
