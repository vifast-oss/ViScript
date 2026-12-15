<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Biến đổi dãy nâng cao

Ngoài `map`/`filter`/`reduce`, `std.list` có nhóm hàm ghép đôi, chia lô, làm phẳng, nhóm, tìm
kiếm nhị phân và thống kê. Trang này chỉ phủ phần **nâng cao**; pipeline cơ bản và COW xem
[`xu-ly-danh-sach.md`](xu-ly-danh-sach.md), bảng chữ ký đầy đủ xem
[`thu-vien-chuan.md`](thu-vien-chuan.md) §4.2.

## 1. Ghép đôi: `zip` và `.enumerate()`

- `list.zip(a, b)` ghép từng cặp thành `list[list[T]]`, **dừng ở list ngắn hơn**; hai list phải
  cùng kiểu `T` (trộn `int`/`str` là `VS0412`).
- `xs.enumerate()` (method trên list) trả `[[0, x0], [1, x1], ...]`.
- **Không có** `list.enumerate(xs)` — gọi kiểu hàm là `VS0301`.

```python
use std/list

fn main():
    print(list.zip([1, 2, 3], [10, 20]))
    let xs = ["An", "Binh"]
    print(xs.enumerate())
```

## 2. Chia lô và cửa sổ

| Hàm | Kết quả | Phần dư |
|---|---|---|
| `list.chunk(xs, n)` | các lô `n` phần tử | **giữ** lô cuối |
| `list.chunks_exact(xs, n)` | các lô đúng `n` | **bỏ** |
| `list.windows(xs, n)` | cửa sổ trượt `n` | bỏ nếu list ngắn hơn `n` |

`n = 0` hoặc âm ⇒ trap `VS0501`; `windows` ngắn hơn `n` trả `[]`, không trap.

```python
use std/list

fn main():
    let xs = [1, 2, 3, 4, 5]
    print(list.chunk(xs, 2))
    print(list.chunks_exact(xs, 2))
    print(list.windows([1, 2, 3, 4], 3))
    print(list.windows([1, 2], 5))
```

## 3. Làm phẳng, khử trùng, đếm

- `list.flatten(xss)` làm phẳng **đúng một mức**; phần tử không phải list là `VS0412`.
- `list.unique(xs)` khử trùng, giữ **thứ tự xuất hiện đầu**.
- `list.dedup(xs)` chỉ bỏ trùng **liền kề** (giữ thứ tự); khác `unique` khi bản trùng không
  đứng cạnh nhau.
- `list.frequency(xs)` đếm số lần, trả map theo thứ tự xuất hiện.
- `list.concat(a, b)` nối hai list; `list.repeat(xs, n)` lặp cả list (`n = 0` ⇒ `[]`);
  `list.split_at(xs, i)` trả `[[đầu], [sau]]`, `i` ngoài miền là `VS0501`.

```python
use std/list

fn main():
    print(list.flatten([[[1], [2]], [[3]]]))
    print(list.unique([3, 1, 3, 2, 1]))
    print(list.dedup([1, 1, 2, 2, 1]))
    print(list.frequency(["b", "a", "b"]))
    print(list.concat([1, 2], [3]))
    print(list.repeat([1, 2], 2))
    print(list.split_at([1, 2, 3, 4], 2))
```

## 4. Nhóm, phân hoạch, tiền tố, cực trị

- `list.group_by(xs, f)` nhóm theo khoá; khoá **phải `str`** (khoá `int` bị chối tại `check` — `VS0412`).
- `list.partition(xs, f)` trả `[[đúng], [sai]]` — **list hai list**, không phải tuple.
- `take_while`/`drop_while` cắt theo điều kiện **liên tiếp từ đầu** (khác `filter`).
- `max_by`/`min_by` nhận hàm khoá **so sánh được** (`int`/`float`/`str`/`size`/`duration`/
  `percent`/`char`/`bytes`/`path`); bool/NaN trap `VS0501`.
- `sum_by` yêu cầu khoá `int`; khoá `str`/`float` bị chối tại `check` (`VS0412`).

```python
use std/list

fn main():
    print(list.group_by(["an", "bo", "an", "chi"], s => s))
    print(list.partition([1, 2, 3, 4, 5, 6], x => x % 2 == 0))
    print(list.take_while([1, 2, 9, 1], x => x < 5))
    print(list.drop_while([1, 2, 9, 1], x => x < 5))
    print(list.max_by(["a", "bb", "ccc"], s => s.len()))
    print(list.min_by(["a", "bb", "ccc"], s => s.len()))
    print(list.max_by([1.5, 3.5, 2.5], x => x))
    print(list.sum_by([10, 20, 30], x => x))
```

## 5. Sắp xếp và tìm nhị phân

- `list.sort(xs)` sắp tăng; `list.sort_by(xs, f)` theo khoá **`int`/`float`/`str`**;
  `sort_desc`/`sort_by_desc` giảm. Trộn kiểu khoá (int và float/str) hoặc NaN trap `VS0501`.
- `list.binary_search(xs, x)` trả `Option[int]`, **không tự kiểm tra đã sort**: list chưa sort
  có thể trả `None` dù phần tử có mặt — luôn sort trước.

```python
use std/list

fn main():
    let xs = list.sort([5, 1, 3, 7])
    print(xs)
    print(list.sort_by(["ccc", "a", "bb"], s => s.len()))
    print(list.binary_search(xs, 3))
    print(list.binary_search(xs, 4))
```

## 6. Thống kê (float)

- `mean`/`median`/`stdev` nhận **`list[float]`**, trả `float?`; list `int` là `VS0412`.
- List rỗng trả `None` (không chia 0); `median` tự sắp; `stdev` là độ lệch chuẩn **quần thể**
  (chia `N`, không phải `N-1`).

```python
use std/list

fn main():
    print(list.mean([1.0, 2.0, 3.0, 4.0]))
    print(list.median([4.0, 1.0, 3.0, 2.0]))
    print(list.stdev([2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]))
    let rong: list[float] = []
    print(list.mean(rong))
```

## 7. Lười (`stream`) và bảng chọn nhanh

`xs.stream()` cho chuỗi lười: `map/filter/take` dừng sớm, chỉ chạy khi `collect/count/first`.
Dùng stream khi chỉ cần vài phần tử đầu; dùng list eager khi sẽ tái sử dụng kết quả. Chi tiết
xem [`xu-ly-hieu-nang.md`](xu-ly-hieu-nang.md) §6 và [`phuong-thuc-loi.md`](phuong-thuc-loi.md).

| Nhu cầu | Dùng |
|---|---|
| Ghép cặp | `list.zip(a, b)` / `xs.enumerate()` |
| Chia lô giữ dư | `list.chunk(xs, n)` |
| Chia lô bỏ dư | `list.chunks_exact(xs, n)` |
| Cửa sổ trượt | `list.windows(xs, n)` |
| Phẳng một mức | `list.flatten(xss)` |
| Khử trùng giữ thứ tự | `list.unique(xs)` |
| Bỏ trùng liền kề | `list.dedup(xs)` |
| Đếm tần suất | `list.frequency(xs)` |
| Nhóm theo khoá `str` | `list.group_by(xs, f)` |
| Chia đúng/sai | `list.partition(xs, f)` |
| Cực trị theo khoá | `max_by`/`min_by`/`sum_by` |
| Tìm nhị phân | sort trước, rồi `list.binary_search` |
| Thống kê float | `mean`/`median`/`stdev` |

Bẫy thường gặp:

- **`zip` dừng ở list ngắn hơn** và đòi cùng kiểu `T`; trộn `int`/`str` là `VS0412`.
- **`enumerate` là method** `xs.enumerate()`, không phải `list.enumerate(xs)`.
- **`chunk` giữ dư, `chunks_exact` bỏ dư**; `n ≤ 0` trap `VS0501` ở cả ba hàm.
- **`flatten` chỉ một mức** — lồng sâu hơn phải gọi nhiều lần.
- **`group_by` khoá phải `str`**; khoá `int` trap runtime, không phải lỗi kiểu.
- **`binary_search` không kiểm thứ tự** — list chưa sort có thể trả `None` dù có phần tử.
- **`mean/median/stdev` cần `list[float]`**, list `int` là `VS0412`; rỗng trả `None`.
- **`partition` trả list hai list**, không phải tuple; đừng bóc bằng `(a, b)`.
- **`max_by`/`min_by`/`sort_by` nhận khoá so sánh được** (`int`/`float`/`str`/…); trộn kiểu
  khoá hoặc NaN trap `VS0501`.
- **Lambda điều kiện trả sai kiểu** (`partition/find/any/all/count/take_while/drop_while`)
  bị chối tại `check` (`VS0412`), không đợi trap.
- **Khoá `sort_by`/`min_by`/`max_by` sai kiểu** (`bool`, `list`…) bị chối tại `check`.
- **`sum_by` khoá phải `int`** dù tài liệu API cũ ghi `int|str`; khoá `str`/`float` bị chối tại `check`.
