<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý danh sách, map và set thực hành

`list`/`map`/`set` trong ViScript là **bất biến kiểu COW**: hầu hết phép biến đổi trả **giá trị
mới** và không sửa bản gốc. Trang này chốt pipeline, sắp xếp, nhóm/đếm, biên `slice` vs
`take/drop`, thứ tự chèn của `map` và bẫy `NaN`/tràn. `set` chỉ có method, không có `std.set`.

Vòng lặp `for`/`while`, range và bẫy snapshot: [`xu-ly-vong-lap.md`](xu-ly-vong-lap.md).
Map/set chuyên sâu: [`xu-ly-map-va-set.md`](xu-ly-map-va-set.md). Biến đổi dãy nâng cao
(zip, chunk, group_by, binary_search, thống kê): [`xu-ly-bien-doi-day.md`](xu-ly-bien-doi-day.md).

## 1. Bất biến và pipeline

- `.map`/`.filter`/`.flat_map`/`.filter_map`/`.each` chạy **eager**, trả list mới; `.flat_map` yêu cầu hàm trả
  `list` (nối phẳng một mức); `.filter_map` yêu cầu hàm trả `Option` (bỏ `None`, lấy `Some`); `list.reduce(xs, init, f)` fold trái,
  list rỗng trả `init`, kết quả phải cùng kiểu `init`.
- `.push`, `sort`, `insert`, `remove_at`… trả **giá trị mới**. Trên `var`, `xs.push(v)` sửa
  tại chỗ (bỏ kết quả được); trên `let`, phải gán lại, bỏ kết quả là vô nghĩa.
- `for` duyệt **snapshot** lúc bắt đầu; sửa list trong vòng lặp không đổi vòng đang chạy.

```python
use std/list

fn main():
    print([1, 2, 3, 4].map(x => x * x))
    print([1, 2, 3, 4].map(x => x * x).filter(x => x > 5))
    print([1, 2, 3].flat_map(x => [x, -x]))
    print([1, 2, 3, 4].filter_map(x => if x % 2 == 0: Some(x * 10) else: None))
    print(list.reduce([1, 2, 3, 4], 0, (a, x) => a + x))
    let xs = [1, 2, 3]
    let ys = xs.push(4)
    print(ys)
    print(xs)
```

## 2. Sắp xếp và nhóm

- `list.sort`/`sort_desc` **ổn định**, trả list mới; phần tử không so được (hoặc `NaN`) ⇒ trap.
- `list.sort_by(xs, khoá)` nhận **hàm khoá** `fn(T) -> int|str`, không phải comparator; một
  kiểu khoá cho cả lần gọi, trộn `int`/`str` ⇒ trap. Lambda nhiều ca cần chú thích kiểu.
- `list.group_by(xs, f)` trả `map[str, list[T]]`, khoá **bắt buộc `str`**, giữ thứ tự xuất
  hiện đầu. `list.frequency` trả `map[T, int]` (khoá bất kỳ).
- `list.min_max(xs)` trả `Some((min, max))` theo cùng thứ tự `sort`; rỗng ⇒ `None`, phần tử
  không so được (NaN) ⇒ trap như `min`/`max`.

```python
use std/list

fn main():
    print(list.sort([3, 1, 2]))
    print(list.sort_by(["bb", "a", "ccc"], (s: str) => len(s)))
    print(list.group_by(["an", "bo", "an"], s => s))
    print(list.frequency(["a", "b", "a"]))
    print(list.min_max([3, 1, 4]))
```

## 3. Cắt, ghép, chia lô

- `list.slice(xs, start, end)` nửa mở `[start, end)`, chỉ số âm tính từ cuối, **clamp** vào
  `0..=len` — không trap.
- **Cú pháp cắt lát** (`ST-822`): `xs[a..b]`, `xs[..b]`, `xs[a..]`, `xs[a..=b]` (bao gồm `b`),
  `xs[..]` (toàn bộ); riêng `[..=b]`/`[a..=b]` với cận trên `< -len` trả **rỗng**,
  `b = -len` gồm phần tử đầu (`ST-822b`)
  cùng quy tắc biên như `slice`; chạy cho `list`, `str` (theo scalar UTF-8) và `bytes`. Map
  **không** cắt lát được (dùng khoá); `xs[i]` giữ nguyên nghĩa (âm/ngoài biên trap `VS0503`);
  gán vào lát (`xs[0..1] = …`) và `s[i]` trên chuỗi bị chối tĩnh `VS0412`.
- `take`/`drop`/`take_last`/`drop_last`/`split_at`/`insert`/`remove_at` **trap `VS0501`** khi
  ngoài miền (kể cả `n < 0`).
- `chunk(n)`/`windows(n)` cần `n > 0` (nếu không trap); `chunks_exact` bỏ phần dư;
  `zip` dừng ở list ngắn hơn; `partition` trả `[đúng, sai]`.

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

## 4. `get`, `first`, biên an toàn

`xs[i]` với chỉ số âm/ngoài biên là **trap `VS0503`**; `xs.get(i)` trả `Option`, `first`/`last`
cũng trả `Option` — dùng khi dữ liệu có thể rỗng/thiếu.

```python
use std/list

fn main():
    print([10, 20, 30].get(9))
    let rong: list[int] = []
    print(list.first(rong))
    print(list.insert([1, 2], 2, 9))
```

## 5. Map: thứ tự chèn và COW

`map` giữ **thứ tự chèn** (không tự sắp). `insert` upsert (khoá cũ giữ vị trí), `remove`/`merge`/
`filter`/`invert` trả map mới — phải gán lại. `keys_sorted` sắp theo khoá; `values_sorted` lấy
**giá trị theo thứ tự khoá**; `invert` với giá trị trùng thì **khoá cuối thắng**.

```python
use std/map

fn main():
    print(map.insert({"a": 1, "b": 2}, "a", 9))
    print(map.get({"a": 1}, "a"))
    print(map.keys_sorted({"b": 1, "a": 2}))
    print(map.values_sorted({"b": 1, "a": 2}))
    print(map.invert({"x": 1, "y": 1}))
```

## 6. Set bằng method

Không có `std.set`; dùng `.to_set()` rồi method `add/remove/has/union/intersect/diff/
symmetric_diff/is_subset/is_superset/to_list`. Mọi phép trả set mới, giữ thứ tự chèn; `NaN`
không bằng chính nó nên `has(NaN)`/`is_subset` dễ bất ngờ.

```python
fn main():
    let s = [1, 2, 2, 3].to_set()
    print(s.len())
    print(s.has(2))
    print(s.union([3, 4].to_set()).to_list())
    print(s.diff([2].to_set()).to_list())
```

## 7. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Biến đổi/lọc | `.map`/`.filter` (eager), `list.reduce` |
| Sắp xếp | `list.sort`/`sort_desc`, `list.sort_by` (hàm khoá) |
| Nhóm/đếm | `list.group_by` (khoá `str`), `list.frequency` |
| Cắt an toàn | `xs[a..b]`, `list.slice` (clamp), `.get`/`first`/`last` (Option) |
| Cắt nghiêm | `take`/`drop`/`split_at` (trap ngoài miền) |
| Map | `map.insert/get/get_or/merge/filter/invert/keys_sorted/values_sorted` |
| Set | `.to_set()` + method |

Bẫy thường gặp:

- **Với `let`, `.push`/`sort`/`insert` trả list mới, không sửa biến** — quên gán lại là mất kết quả; `var` mới sửa tại chỗ.
- **`slice` clamp, còn `take`/`drop`/`remove_at` trap** — chọn đúng API theo dữ liệu.
- **`xs[i]` trap ngoài biên**, `xs.get(i)` trả `None`; chỉ số âm là trap, không đếm từ cuối.
- **`xs.get(i, mặc_định)` kiểu Python là `VS0401`** — dùng `xs.get(i) ?? mặc_định`.
- **`sort_by` là hàm khoá**, không phải comparator; khoá chỉ `int`/`str`, không trộn.
- **`map` in theo thứ tự chèn** (không ABC); muốn ổn định theo khoá dùng `keys_sorted`.
- **`group_by` khoá phải `str`** (sai ⇒ `VS0412` tại `check`), `frequency` khoá bất kỳ; cả hai giữ thứ tự xuất hiện đầu.
- **Hàm điều kiện/ khoá sai kiểu** bị chối tại `check` (`VS0412`): `partition/find/any/all/...`
  cần lambda trả `bool`; `sort_by`/`min_by`/`max_by` cần khoá so sánh được.
- **`sum`/`product`/`sum_by` tràn `int` ⇒ `VS0507`**; `mean/median/stdev` rỗng trả `None`;
  `min/max` rỗng hoặc gặp `NaN` trap.
- **`binary_search` chỉ đúng trên list đã sắp tăng** và không kiểm thứ tự hộ bạn.
- **Set chứa `NaN`**: `NaN != NaN` nên `has`/`is_subset` có thể lệch trực giác.

## 8. Bảng tra 54 hàm `std.list` (kèm method cùng chức năng)

Mọi hàm dưới đây **thuần** (trả list mới, không sửa đầu vào) và nhận `list[T]` ở đối số đầu.
Method tương đương viết `xs.ten(…)`; `.map`/`.filter`/`.flat_map`/`.filter_map`/`.each` là
method lõi (không nằm trong `API-STD`).

| Hàm | Việc | Ghi chú |
|---|---|---|
| `all(xs, f)` | mọi phần tử thoả `f` | list rỗng ⇒ `true` |
| `any(xs, f)` | có phần tử thoả `f` | list rỗng ⇒ `false` |
| `binary_search(xs, x)` | chỉ số của `x` trên list **đã sắp tăng** | `int?`; không kiểm thứ tự hộ |
| `chunk(xs, n)` | chia lô `n` | lô cuối ngắn; `n ≤ 0` trap |
| `chunks_exact(xs, n)` | chia lô, bỏ phần dư | `n ≤ 0` trap |
| `concat(a, b)` | nối hai list | cùng kiểu phần tử |
| `contains(xs, x)` | có phần tử bằng `x` | so cấu trúc |
| `count(xs, f)` | đếm phần tử thoả `f` | |
| `dedup(xs)` | bỏ trùng **liền kề** | khác `unique` |
| `drop(xs, n)` / `take(xs, n)` | bỏ/lấy `n` đầu | ngoài miền ⇒ trap |
| `drop_last(xs, n)` / `take_last(xs, n)` | bỏ/lấy `n` cuối | ngoài miền ⇒ trap |
| `drop_while(xs, f)` / `take_while(xs, f)` | bỏ/lấy đến khi `f` sai | |
| `find(xs, f)` | phần tử đầu thoả `f` | `T?` |
| `first(xs)` / `last(xs)` | phần tử đầu/cuối | `T?`, rỗng ⇒ `None` |
| `flatten(xs)` | nối phẳng **một** mức | `list[list[T]]` |
| `frequency(xs)` | đếm số lần từng giá trị | `map[T, int]`, giữ thứ tự xuất hiện |
| `group_by(xs, f)` | nhóm theo khoá | khoá **`str`**; sai ⇒ `VS0412` |
| `index_of(xs, x)` / `last_index_of(xs, x)` | chỉ số đầu/cuối | `int?` |
| `insert(xs, i, x)` | chèn tại `i` | `i = len` hợp lệ |
| `is_empty(xs)` | list rỗng | |
| `max(xs)` / `min(xs)` | lớn/nhỏ nhất | `T?`; rỗng ⇒ `None`; NaN/không so được ⇒ trap |
| `max_by(xs, f)` / `min_by(xs, f)` | theo khoá | `T?`; khoá `int`/`str` |
| `max_float`/`min_float`/`mean`/`median`/`stdev` | thống kê `list[float]` | rỗng ⇒ `None` (riêng `max_float`/`min_float` cũng `None`) |
| `min_max(xs)` | `(min, max)` | `tuple[T, T]?`, rỗng ⇒ `None`, NaN ⇒ trap |
| `partition(xs, f)` | `[thoả, không thoả]` | giữ thứ tự |
| `position(xs, f)` | chỉ số phần tử đầu thoả | `int?` |
| `product(xs)` | tích `list[int]` | tràn ⇒ `VS0507` |
| `reduce(xs, init, f)` | fold trái | list rỗng ⇒ `init` |
| `remove_at(xs, i)` | bỏ phần tử tại `i` | ngoài miền ⇒ trap |
| `repeat(xs, n)` | lặp cả list `n` lần | `n ≤ 0` ⇒ `[]` |
| `reverse(xs)` | đảo thứ tự | |
| `slice(xs, start, end)` | cắt nửa mở `[start, end)` | âm từ cuối, **clamp**, không trap |
| `sort(xs)` / `sort_desc(xs)` | sắp tăng/giảm | ổn định; phần tử không so được ⇒ trap |
| `sort_by(xs, f)` / `sort_by_desc(xs, f)` | sắp theo khoá | khoá `int`/`str`, không trộn |
| `split_at(xs, i)` | `[trước, sau]` | `0 ≤ i ≤ len` |
| `sum(xs)` / `sum_by(xs, f)` | tổng `int` | tràn ⇒ `VS0507` |
| `sum_float(xs)` | tổng `float` | rỗng ⇒ `0` |
| `unique(xs)` | bỏ mọi bản trùng, giữ lần đầu | khác `dedup` |
| `windows(xs, n)` | cửa sổ trượt `n` | `n ≤ 0` trap |
| `zip(a, b)` | ghép cặp theo vị trí | dừng ở list ngắn hơn; cặp là list 2 phần tử |

Chọn nhanh: **cắt an toàn** dùng `slice`; **cắt nghiêm** dùng `take`/`drop`/`split_at`;
**đọc có thể thiếu** dùng `first`/`last`/`find`/`get`; **sắp xếp** dùng `sort`/`sort_by`;
**nhóm/đếm** dùng `group_by`/`frequency`; **thống kê** dùng `mean`/`median`/`stdev`/`min_max`.
