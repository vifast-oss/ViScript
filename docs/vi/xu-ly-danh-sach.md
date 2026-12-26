<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý danh sách, ánh xạ và tập hợp

Tài liệu này trình bày một cách có hệ thống các thao tác xử lý `list`, `map` và `set` trong ViScript phiên bản 0.44.0. Nội dung tập trung vào mô hình ngữ nghĩa của kiểu dữ liệu, các phép biến đổi phổ biến, cũng như các trường hợp biên cần lưu ý khi lập trình.

## Mục tiêu

Tài liệu hướng đến ba mục tiêu chính:

- Làm rõ mô hình dữ liệu và ngữ nghĩa thực thi của `list`, `map`, `set` trong ViScript.
- Cung cấp các mẫu thao tác phổ biến (biến đổi, lọc, cắt, ghép, nhóm, tổng hợp) theo cách sử dụng đúng với ngữ nghĩa ngôn ngữ.
- Chỉ ra các trường hợp biên, điều kiện gây lỗi thực thi (trap) hoặc bị từ chối ở pha kiểm tra tĩnh, nhằm giảm sai sót khi vận dụng API.

## Phạm vi

Tài liệu bao gồm các API thuộc `std/list`, `std/map` và các phương thức (method) của `set` có trong ngôn ngữ ở phiên bản 0.44.0. Các ví dụ sử dụng cú pháp ViScript và mô-đun chuẩn `std/*`.

Các chủ đề sau không được triển khai chi tiết tại đây và được dẫn chiếu đến tài liệu chuyên biệt:

- Vòng lặp `for`/`while`, biểu thức khoảng (`range`) và cơ chế ảnh chụp (snapshot) khi duyệt: xem [Xử lý vòng lặp](xu-ly-vong-lap.md).
- Các thao tác nâng cao trên ánh xạ và tập hợp: xem [Xử lý map và set](xu-ly-map-va-set.md).
- Biến đổi dãy nâng cao (ghép cặp, chia khối, nhóm theo khóa, tìm kiếm nhị phân, thống kê): xem [Xử lý biến đổi dãy](xu-ly-bien-doi-day.md).

Lưu ý phạm vi: `set` chỉ được thao tác thông qua phương thức; không tồn tại mô-đun `std/set`.

## Mô hình dữ liệu và ngữ nghĩa

### Tính bất biến và cơ chế sao chép khi ghi (COW)

`list`, `map` và `set` trong ViScript tuân theo mô hình bất biến theo kiểu sao chép khi ghi (copy-on-write, COW). Phần lớn các phép biến đổi trả về một giá trị mới và không làm thay đổi giá trị gốc.

Hệ quả trực tiếp:

- Các phương thức/hàm như `.map`, `.filter`, `.flat_map`, `.filter_map`, `.each`, `sort`, `insert`, `remove_at` tạo ra giá trị mới. Giá trị gốc giữ nguyên.
- Với biến khai báo bằng `let`, việc gọi phép biến đổi mà không gán lại kết quả sẽ làm mất giá trị mới (phép gọi không có tác dụng lên biến gốc).
- Với biến khai báo bằng `var`, dạng gọi `xs.push(v)` có thể cập nhật tại chỗ trên biến đó (kết quả trả về có thể bỏ qua). Đây là trường hợp đặc thù cần phân biệt với các phép biến đổi trả giá trị mới nói chung.

```python
use std/list

fn main():
    let xs = [1, 2, 3]
    let ys = xs.push(4)
    print(ys)
    print(xs)
```

Ví dụ trên cho thấy `xs` không đổi sau khi tạo `ys`.

### Đánh giá tức thì của pipeline

Các phép biến đổi `.map`, `.filter`, `.flat_map`, `.filter_map`, `.each` được đánh giá tức thì (eager) và trả về danh sách mới. Cụ thể:

- `.flat_map` yêu cầu hàm đối số trả về `list` và nối phẳng kết quả ở một mức.
- `.filter_map` yêu cầu hàm đối số trả về `Option`; phần tử cho kết quả `None` bị loại bỏ, phần tử cho `Some(v)` được lấy giá trị `v`.
- `list.reduce(xs, init, f)` thực hiện gộp trái (left fold). Nếu danh sách rỗng, kết quả là `init`; kết quả phải cùng kiểu với `init`.

```python
use std/list

fn main():
    print([1, 2, 3, 4].map(x => x * x))
    print([1, 2, 3, 4].map(x => x * x).filter(x => x > 5))
    print([1, 2, 3].flat_map(x => [x, -x]))
    print([1, 2, 3, 4].filter_map(x => if x % 2 == 0: Some(x * 10) else: None))
    print(list.reduce([1, 2, 3, 4], 0, (a, x) => a + x))
```

### Ảnh chụp khi duyệt

Vòng lặp `for` duyệt trên một ảnh chụp (snapshot) được xác định tại thời điểm bắt đầu vòng lặp. Do đó, việc thay đổi danh sách trong thân vòng lặp không làm thay đổi trình tự phần tử đang được duyệt.

### Thứ tự và khóa trong ánh xạ

`map` bảo toàn thứ tự chèn (insertion order) và không tự sắp xếp theo khóa. Các phép như `insert` (cập nhật hoặc chèn mới), `remove`, `merge`, `filter`, `invert` trả về ánh xạ mới; chương trình cần gán lại kết quả nếu muốn sử dụng giá trị cập nhật. Khi cập nhật một khóa đã tồn tại bằng `insert`, khóa đó giữ nguyên vị trí ban đầu.

Một số quy tắc liên quan:

- `keys_sorted` sắp xếp theo khóa.
- `values_sorted` lấy giá trị theo thứ tự khóa.
- `invert` đảo khóa/giá trị; nếu nhiều khóa cho cùng một giá trị, khóa xuất hiện sau sẽ thắng.

### Tập hợp và giá trị `NaN`

`set` được tạo bằng `.to_set()` và thao tác bằng phương thức như `add`, `remove`, `has`, `union`, `intersect`, `diff`, `symmetric_diff`, `is_subset`, `is_superset`, `to_list`. Mọi phép biến đổi trả về tập hợp mới và bảo toàn thứ tự chèn.

Do `NaN` không bằng chính nó theo ngữ nghĩa so sánh, các phép như `has(NaN)` hoặc quan hệ tập hợp có thể cho kết quả khác với trực giác thông thường.

```python
fn main():
    let s = [1, 2, 2, 3].to_set()
    print(s.len())
    print(s.has(2))
    print(s.union([3, 4].to_set()).to_list())
    print(s.diff([2].to_set()).to_list())
```

## Thao tác phổ biến

### Truy cập phần tử và xử lý thiếu dữ liệu

Truy cập bằng chỉ số `xs[i]` gây trap `VS0503` khi chỉ số âm hoặc vượt biên. Ngược lại, `xs.get(i)` trả về `Option`, phù hợp khi dữ liệu có thể thiếu; `first` và `last` cũng trả về `Option`.

Cần phân biệt với cú pháp của một số ngôn ngữ khác: `xs.get(i, mặc_định)` không phải cú pháp hợp lệ trong ViScript và bị từ chối với mã `VS0401`; cách viết tương đương là `xs.get(i) ?? mặc_định`.

```python
use std/list

fn main():
    print([10, 20, 30].get(9))
    let rong: list[int] = []
    print(list.first(rong))
    print(list.insert([1, 2], 2, 9))
```

### Cắt, ghép và chia dãy

`list.slice(xs, start, end)` cắt nửa mở trên đoạn `[start, end)`. Chỉ số âm được tính từ cuối danh sách; vùng chỉ số được kẹp (clamp) vào `0..=len`, do đó phép cắt này không gây trap.

Cú pháp cắt lát cung cấp cách viết ngắn gọn với cùng quy tắc biên: `xs[a..b]`, `xs[..b]`, `xs[a..]`, `xs[a..=b]` (bao gồm `b`), `xs[..]` (toàn bộ danh sách). Riêng các dạng có cận trên bao gồm (`[..=b]`, `[a..=b]`), nếu cận trên nhỏ hơn `-len` thì kết quả là danh sách rỗng; nếu `b = -len` thì phần tử đầu được bao gồm. Cú pháp này áp dụng cho `list`, `str` (theo đơn vị vô hướng UTF-8) và `bytes`. `map` không hỗ trợ cắt lát (cần truy cập theo khóa). Biểu thức `xs[i]` vẫn giữ ngữ nghĩa truy cập chỉ số (âm hoặc ngoài biên gây trap `VS0503`); phép gán vào lát (`xs[0..1] = ...`) và truy cập chỉ số trên chuỗi (`s[i]`) bị từ chối ở pha kiểm tra tĩnh với mã `VS0412`.

Các hàm `take`, `drop`, `take_last`, `drop_last`, `split_at`, `insert`, `remove_at` áp dụng kiểm tra miền nghiêm ngặt và gây trap `VS0501` khi tham số nằm ngoài miền hợp lệ (kể cả `n < 0`).

Các phép chia/ghép khác:

- `chunk(n)` và `windows(n)` yêu cầu `n > 0`; nếu không thỏa điều kiện sẽ gây trap.
- `chunks_exact` bỏ phần dư ở cuối.
- `zip` dừng tại danh sách ngắn hơn.
- `partition` trả về `[các phần tử thỏa điều kiện, các phần tử không thỏa điều kiện]`.

```python
use std/list

fn main():
    print(list.partition([1, 2, 3, 4], n => n % 2 == 0))
    print(list.zip([1, 2], [10, 20, 30]))
    print(list.slice([10, 20, 30, 40], -2, 99))
    print([10, 20, 30, 40][1..3])
    print([10, 20, 30, 40][-2..])
    print("aốb😀c"[1..=2])
    print(list.insert([1, 2], 2, 9))
```

### Biến đổi ánh xạ

Các thao tác trên `map` trong `std/map` trả về ánh xạ mới. Để duy trì trạng thái cập nhật, chương trình cần gán lại kết quả.

```python
use std/map

fn main():
    print(map.insert({"a": 1, "b": 2}, "a", 9))
    print(map.get({"a": 1}, "a"))
    print(map.keys_sorted({"b": 1, "a": 2}))
    print(map.values_sorted({"b": 1, "a": 2}))
    print(map.invert({"x": 1, "y": 1}))
```

### Bảng chọn nhanh theo nhu cầu

| Nhu cầu | Phép/API gợi ý |
|---|---|
| Biến đổi hoặc lọc | `.map`, `.filter` (eager), `list.reduce` |
| Sắp xếp | `list.sort`, `list.sort_desc`, `list.sort_by` (hàm khóa) |
| Nhóm hoặc đếm | `list.group_by` (khóa `str`), `list.frequency` |
| Cắt an toàn | cú pháp cắt lát, `list.slice` (clamp), `.get`/`first`/`last` (`Option`) |
| Cắt với kiểm tra miền nghiêm ngặt | `take`, `drop`, `split_at` (trap khi ngoài miền) |
| Thao tác ánh xạ | `map.insert/get/get_or/merge/filter/invert/keys_sorted/values_sorted` |
| Thao tác tập hợp | `.to_set()` và các phương thức của `set` |

## Sắp xếp, nhóm và tổng hợp

### Sắp xếp

`list.sort` và `list.sort_desc` là các phép sắp xếp ổn định và trả về danh sách mới. Nếu gặp phần tử không so sánh được (hoặc `NaN`), chương trình bị trap.

`list.sort_by(xs, khóa)` nhận một hàm khóa có dạng `fn(T) -> int|str`, không phải hàm so sánh hai phần tử. Trong một lần gọi, kiểu khóa phải nhất quán (không trộn `int` và `str`); vi phạm gây trap. Với lambda nhiều nhánh, cần chú thích kiểu để bộ kiểm tra suy luận chính xác.

```python
use std/list

fn main():
    print(list.sort([3, 1, 2]))
    print(list.sort_by(["bb", "a", "ccc"], (s: str) => len(s)))
```

### Nhóm và đếm tần suất

- `list.group_by(xs, f)` trả về `map[str, list[T]]`. Khóa bắt buộc có kiểu `str`; nếu không đúng kiểu, chương trình bị từ chối ở pha kiểm tra với mã `VS0412`. Thứ tự nhóm bảo toàn theo lần xuất hiện đầu tiên của khóa.
- `list.frequency(xs)` trả về `map[T, int]` với khóa có thể thuộc kiểu bất kỳ; thứ tự cũng bảo toàn theo lần xuất hiện đầu tiên.

```python
use std/list

fn main():
    print(list.group_by(["an", "bo", "an"], s => s))
    print(list.frequency(["a", "b", "a"]))
    print(list.min_max([3, 1, 4]))
```

### Tổng hợp và thống kê

`list.min_max(xs)` trả về `Some((min, max))` theo cùng quan hệ thứ tự với `sort`. Với danh sách rỗng, kết quả là `None`; nếu gặp phần tử không so sánh được (bao gồm `NaN`), chương trình bị trap tương tự `min`/`max`.

Các hàm thống kê có quy ước biên riêng: `mean`, `median`, `stdev` trên danh sách rỗng trả về `None`; `sum`/`product`/`sum_by` gây trap `VS0507` khi tràn số nguyên.

### Bảng tra nhanh các hàm `std/list`

Mọi hàm dưới đây là hàm thuần (pure): trả về danh sách mới và không làm thay đổi đối số đầu vào. Đối số đầu tiên là `list[T]`. Cách gọi phương thức tương đương có dạng `xs.ten(...)`. Các phương thức lõi `.map`, `.filter`, `.flat_map`, `.filter_map`, `.each` không nằm trong bảng này.

| Hàm | Chức năng | Ghi chú |
|---|---|---|
| `all(xs, f)` | Kiểm tra mọi phần tử thỏa `f` | Danh sách rỗng cho kết quả `true` |
| `any(xs, f)` | Kiểm tra tồn tại phần tử thỏa `f` | Danh sách rỗng cho kết quả `false` |
| `binary_search(xs, x)` | Tìm chỉ số của `x` trên danh sách đã sắp tăng | Trả `int?`; không kiểm tra tính đã sắp xếp |
| `chunk(xs, n)` | Chia danh sách thành các khối kích thước `n` | Khối cuối có thể ngắn hơn; `n <= 0` gây trap |
| `chunks_exact(xs, n)` | Chia khối và bỏ phần dư | `n <= 0` gây trap |
| `concat(a, b)` | Nối hai danh sách | Hai danh sách phải cùng kiểu phần tử |
| `contains(xs, x)` | Kiểm tra sự tồn tại của phần tử bằng `x` | So sánh theo cấu trúc |
| `count(xs, f)` | Đếm số phần tử thỏa `f` |  |
| `dedup(xs)` | Loại bỏ phần tử trùng liền kề | Khác với `unique` |
| `drop(xs, n)` / `take(xs, n)` | Bỏ/lấy `n` phần tử đầu | Ngoài miền gây trap |
| `drop_last(xs, n)` / `take_last(xs, n)` | Bỏ/lấy `n` phần tử cuối | Ngoài miền gây trap |
| `drop_while(xs, f)` / `take_while(xs, f)` | Bỏ/lấy cho đến khi `f` sai |  |
| `find(xs, f)` | Tìm phần tử đầu tiên thỏa `f` | Trả `T?` |
| `first(xs)` / `last(xs)` | Lấy phần tử đầu/cuối | Trả `T?`; danh sách rỗng cho `None` |
| `flatten(xs)` | Nối phẳng một mức | Áp dụng cho `list[list[T]]` |
| `frequency(xs)` | Đếm tần suất giá trị | Trả `map[T, int]`, bảo toàn thứ tự xuất hiện đầu |
| `group_by(xs, f)` | Nhóm theo khóa | Khóa phải là `str`; sai kiểu bị từ chối (`VS0412`) |
| `index_of(xs, x)` / `last_index_of(xs, x)` | Tìm chỉ số đầu/cuối của `x` | Trả `int?` |
| `insert(xs, i, x)` | Chèn phần tử tại vị trí `i` | `i = len` là hợp lệ |
| `is_empty(xs)` | Kiểm tra danh sách rỗng |  |
| `max(xs)` / `min(xs)` | Lấy giá trị lớn/nhỏ nhất | Trả `T?`; rỗng cho `None`; `NaN` hoặc không so sánh được gây trap |
| `max_by(xs, f)` / `min_by(xs, f)` | Lấy phần tử lớn/nhỏ nhất theo khóa | Trả `T?`; khóa thuộc `int` hoặc `str` |
| `max_float`/`min_float`/`mean`/`median`/`stdev` | Thống kê trên `list[float]` | Danh sách rỗng cho `None` |
| `min_max(xs)` | Trả cặp `(min, max)` | Trả `tuple[T, T]?`; rỗng cho `None`; `NaN` gây trap |
| `partition(xs, f)` | Tách thành hai nhóm theo điều kiện | Trả `[thỏa, không thỏa]`, bảo toàn thứ tự |
| `position(xs, f)` | Tìm chỉ số phần tử đầu tiên thỏa `f` | Trả `int?` |
| `product(xs)` | Tính tích `list[int]` | Tràn số nguyên gây trap `VS0507` |
| `reduce(xs, init, f)` | Gộp trái | Danh sách rỗng cho `init` |
| `remove_at(xs, i)` | Loại bỏ phần tử tại `i` | Ngoài miền gây trap |
| `repeat(xs, n)` | Lặp toàn bộ danh sách `n` lần | `n <= 0` cho `[]` |
| `reverse(xs)` | Đảo thứ tự |  |
| `slice(xs, start, end)` | Cắt nửa mở `[start, end)` | Chỉ số âm tính từ cuối; clamp, không trap |
| `sort(xs)` / `sort_desc(xs)` | Sắp xếp tăng/giảm | Ổn định; phần tử không so sánh được gây trap |
| `sort_by(xs, f)` / `sort_by_desc(xs, f)` | Sắp xếp theo khóa | Khóa `int` hoặc `str`, không trộn kiểu |
| `split_at(xs, i)` | Tách tại vị trí `i` | Trả `[trước, sau]`; yêu cầu `0 <= i <= len` |
| `sum(xs)` / `sum_by(xs, f)` | Tính tổng số nguyên | Tràn số nguyên gây trap `VS0507` |
| `sum_float(xs)` | Tính tổng số thực | Danh sách rỗng cho `0.0` (theo ngữ nghĩa hàm) |
| `unique(xs)` | Loại bỏ mọi phần tử trùng, giữ lần đầu | Khác với `dedup` |
| `windows(xs, n)` | Tạo cửa sổ trượt kích thước `n` | `n <= 0` gây trap |
| `zip(a, b)` | Ghép cặp theo vị trí | Dừng ở danh sách ngắn hơn; mỗi cặp là danh sách 2 phần tử |

## Trường hợp biên và lưu ý hiệu năng

### Trường hợp biên thường gặp

- **Quên gán lại kết quả trên biến `let`**: các phép như `push`, `sort`, `insert` trả về danh sách mới; nếu không gán lại, kết quả bị bỏ qua. Với `var`, dạng `xs.push(v)` có thể cập nhật tại chỗ.
- **Khác biệt giữa `slice` và nhóm `take/drop/remove_at`**: `slice` kẹp chỉ số vào miền hợp lệ nên không trap; các hàm `take`/`drop`/`split_at`/`remove_at` trap khi tham số ngoài miền.
- **Truy cập chỉ số**: `xs[i]` trap khi chỉ số âm hoặc ngoài biên; `xs.get(i)` trả về `None` trong trường hợp tương ứng. Chỉ số âm không được hiểu là đếm từ cuối trong truy cập trực tiếp.
- **Cú pháp không hợp lệ**: `xs.get(i, mặc_định)` bị từ chối (`VS0401`); dùng `xs.get(i) ?? mặc_định`.
- **Hàm khóa của `sort_by`**: đây là hàm khóa, không phải comparator hai đối số. Khóa chỉ được phép là `int` hoặc `str` và không được trộn kiểu trong cùng một lần gọi.
- **Thứ tự của `map`**: ánh xạ giữ thứ tự chèn, không sắp xếp theo thứ tự từ điển. Khi cần thứ tự ổn định theo khóa, dùng `keys_sorted` hoặc `values_sorted`.
- **Ràng buộc khóa của `group_by`**: khóa phải là `str`; sai kiểu bị từ chối ở pha kiểm tra (`VS0412`). `frequency` chấp nhận khóa kiểu bất kỳ. Cả hai đều bảo toàn thứ tự xuất hiện đầu tiên.
- **Kiểu của hàm điều kiện/hàm khóa**: các API như `partition`, `find`, `any`, `all` yêu cầu hàm trả về `bool`; `sort_by`, `min_by`, `max_by` yêu cầu khóa so sánh được. Sai kiểu bị từ chối ở pha kiểm tra (`VS0412`).
- **Tràn số nguyên và tập rỗng**: `sum`/`product`/`sum_by` gây trap `VS0507` khi tràn `int`; `mean`/`median`/`stdev` trả `None` với danh sách rỗng; `min`/`max` trên danh sách rỗng hoặc khi gặp `NaN` gây trap.
- **Tiền điều kiện của `binary_search`**: hàm chỉ cho kết quả đúng trên danh sách đã sắp tăng; hàm không tự kiểm tra tiền điều kiện này.
- **`NaN` trong tập hợp**: do `NaN != NaN`, các phép `has` hoặc quan hệ tập con có thể cho kết quả không trực quan.

### Lưu ý về hiệu năng và chi phí

- Các phép biến đổi danh sách/ánh xạ/tập hợp theo mô hình COW tạo ra giá trị mới; do đó, chi phí bộ nhớ và thời gian tỷ lệ với kích thước cấu trúc dữ liệu được tạo ra.
- Các phép `.map`, `.filter`, `.flat_map`, `.filter_map` đánh giá tức thì (không phải đánh giá lười), nên một chuỗi pipeline sẽ tạo các danh sách trung gian tương ứng.
- `for` duyệt trên ảnh chụp tại thời điểm bắt đầu, giúp ngữ nghĩa vòng lặp ổn định nhưng cũng có nghĩa là các thay đổi trong vòng lặp không phản ánh vào trình tự đang duyệt.
- Khi cần kiểm tra sự tồn tại/đọc giá trị có thể thiếu, nên ưu tiên `get`/`first`/`last` (trả `Option`) để tránh trap không cần thiết.

## Tham chiếu

- [Xử lý vòng lặp](xu-ly-vong-lap.md) — vòng lặp, `range`, và ngữ nghĩa snapshot.
- [Xử lý map và set](xu-ly-map-va-set.md) — hướng dẫn chuyên sâu cho ánh xạ và tập hợp.
- [Xử lý biến đổi dãy](xu-ly-bien-doi-day.md) — các phép biến đổi dãy nâng cao.
- [Thư viện chuẩn](thu-vien-chuan.md) — tổng quan mô-đun chuẩn.
- [Tra cứu hàm và module](../../web/server/static/guide/reference.html) — tra cứu nhanh chữ ký hàm và mô-đun.
