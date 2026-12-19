<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Sổ tay phương thức lõi

ViScript có **99 phương thức lõi** gắn với kiểu của giá trị nhận (`list`, `str`, `map`, `set`,
`stream`, `chan`, `Option`, `Result`, `Span`, `Error`). Đây là các phương thức **của ngôn ngữ**, khác với hàm
`std.*` (gọi đầy đủ `module.hàm(...)` sau `use std/<module>`). Ngoài ra nhiều hàm `std.*` có
đối số đầu cùng kiểu giá trị nhận cũng gọi được **dạng chấm** — sugar, **không cần** `use`
(ví dụ `xs.sort()`, `s.trim()`, `m.get_or("k", 0)`); danh sách chuẩn vẫn ở
[`thu-vien-chuan.md`](thu-vien-chuan.md). Cùng một tên có thể có ở nhiều kiểu
(`len`, `is_empty`, `first`…), tầng kiểm chọn theo kiểu thật của giá trị nhận.

> Máy đọc: `vis doc --std --methods [--module <receiver>] [--format md|json|html] [--search <từ khoá>] [--lang vi|en|ja|zh|ko]`
> sinh từ `builtin_method::METHODS` + `SHOW_UNIVERSAL` (99 phương thức: 98 hàng `METHODS` + `show` phổ quát). `--module <receiver>` lọc một
> nhóm receiver (không phân biệt hoa/thường; `*` là nhóm `show` phổ quát; receiver lạ ⇒ exit 2).
>
> **Cách đọc bảng:** cột **Chữ ký** ghi dạng chuẩn hoá (như `builtin_method` cho LSP), **không**
> có nghĩa là tồn tại hàm module cùng tên. Gọi dạng hàm `list.x(xs, …)` khi tên **chỉ-method**
> ⇒ `VS0301`; gọi dạng chấm `xs.x(…)` luôn đúng. Tên **chỉ-hàm** vẫn gọi được dạng chấm nhờ
> sugar R5c (`xs.sort()`, `s.trim()`, `m.get_or(…)`) mà **không** cần `use`. Chỉ khi bảng ghi
> “cả hai” mới gọi được `<module>.x(…)` sau `use std/<module>`.

> Các khối mã dùng thẻ ```` ```python ```` theo quy ước tô màu của repo; nội dung bên trong là **ViScript** và đã chạy thật.

Quy ước gọi: `giá_trị.phương_thức(đối_số...)`. `len(xs)` vẫn chạy được vì `len` là **builtin
trần** (không phải UFCS); phương thức thắng hàm trần cùng tên nếu cả hai cùng tồn tại. Đa số phương thức **không sửa** giá trị
nhận: `list.push`, `set.add`, `set.remove` trả **bản mới**, giá trị cũ giữ nguyên.

| Kiểu nhận | Số phương thức | Danh sách |
|---|---|---|
| `list[T]` | 19 | `len` `get` `first` `last` `push` `map` `flat_map` `filter_map` `filter` `enumerate` `any` `all` `find` `stream` `each` `is_empty` `sum` `join` `to_set` |
| `str` | 7 | `len` `upper` `lower` `is_empty` `chars` `contains` `split` |
| `map[K, V]` | 7 | `len` `get` `has` `is_empty` `keys` `values` `entries` |
| `set[T]` | 13 | `len` `is_empty` `has` `add` `remove` `union` `intersect` `diff` `symmetric_diff` `is_subset` `is_superset` `to_list` `stream` |
| `stream[T]` | 20 | `map` `filter_map` `filter` `take` `skip` `collect` `count` `first` `flat_map` `take_while` `drop_while` `enumerate` `chain` `zip` `fold` `any` `all` `find` `last` `nth` |
| `Chan[T]` | 5 | `send` `recv` `recv_timeout` `send_timeout` `close` |
| `Option[T]` | 10 | `is_some` `is_none` `unwrap_or` `unwrap_or_else` `map` `and_then` `filter` `ok_or` `expect` `unwrap` |
| `Result[T, E]` | 13 | `is_ok` `is_err` `ok` `err` `unwrap_or` `unwrap_or_else` `map` `map_err` `and_then` `context` `expect` `unwrap` `unwrap_err` |
| `Span` | 1 | `to_str` |
| `Error` | 1 | `show` |
| mọi giá trị | 1 | `show` |

> Ngoài bảng 99 phương thức trên, `x.cmp(y)` và `x.hash()` là phương thức phổ quát theo trait
> `Ord`/`Hash` (từ `derives` hoặc `impl` tay, hoặc ràng buộc generic `[T: Ord]`/`[T: Hash]`), không
> nằm trong `METHODS`. Xem mục 8b.

## 1. `list[T]`

- **Chỉ-method** (gọi `list.x(xs, …)` ⇒ `VS0301`): `len` `get` `push` `map` `flat_map` `filter_map` `filter`
  `enumerate` `each` `stream` `join` `to_set`.
- **Cả hai** (hàm thật + method): `first` `last` `any` `all` `find` `is_empty` `sum` —
  riêng hàm `list.sum` chỉ nhận `list[int] -> int`; method `xs.sum()` chạy với `list[float]`.
- **Chỉ-hàm**, gọi dạng chấm nhờ sugar R5c (không cần `use`): `sort` `concat` `slice`
  `sum_by` (`xs.sum_by(f)`; khoá chỉ `int`). Đối chiếu `agent/API-STD.txt`.

| Phương thức | Chữ ký | Ghi chú |
|---|---|---|
| `len` | `xs.len() -> int` (method) | số phần tử, O(1); **không** có `list.len(xs)` |
| `get` | `xs.get(int) -> T?` (method) | chỉ số 0-based; âm hoặc vượt cuối ⇒ `None`; **không** có `list.get(xs, i)` |
| `first` / `last` | `list.first(list[T]) -> T?` / `list.last(list[T]) -> T?` | cả hàm và method; rỗng ⇒ `None` |
| `push` | `xs.push(T) -> list[T]` (method) | trả **bản mới**; bản cũ không đổi |
| `map` | `xs.map(fn(T) -> U) -> list[U]` (method) | giữ thứ tự, cấp phát đúng `len`; **không** có `list.map(xs, f)` |
| `flat_map` | `xs.flat_map(fn(T) -> list[U]) -> list[U]` (method) | nối kết quả từng phần tử, giữ thứ tự; **không** có `list.flat_map(xs, f)` |
| `filter_map` | `xs.filter_map(fn(T) -> U?) -> list[U]` (method) | bỏ `None`, giữ payload `Some`; giữ thứ tự; **không** có `list.filter_map(xs, f)` |
| `filter` | `xs.filter(fn(T) -> bool) -> list[T]` (method) | giữ thứ tự; **không** có `list.filter(xs, f)` |
| `enumerate` | `xs.enumerate() -> list[tuple[int, T]]` (method) | in ra dạng `[[0, x], [1, y], …]` (tuple hiển thị như list); **không** có `list.enumerate(xs)` |
| `any` / `all` | `list.any(list[T], fn(T) -> bool) -> bool` | **dừng sớm**; rỗng: `any` ⇒ `false`, `all` ⇒ `true` |
| `find` | `list.find(list[T], fn(T) -> bool) -> T?` | phần tử **đầu tiên** thoả; không có ⇒ `None` |
| `stream` | `xs.stream() -> stream[T]` (method) | tạo luồng kéo lười; **không** có `list.stream(xs)` |
| `each` | `xs.each(fn(T) -> ()) -> ()` (method) | gọi hàm cho từng phần tử, bỏ kết quả; **không** có `list.each(xs, f)` |
| `is_empty` | `list.is_empty(list[T]) -> bool` | |
| `sum` | `xs.sum()` / `list.sum(list[int]) -> int` | method tổng quát (float được); hàm chỉ `list[int]`; rỗng ⇒ `0` |
| `join` | `xs.join(str) -> str` (method) | nối bằng `show()` từng phần tử; **không** có `list.join(xs, sep)` |
| `to_set` | `xs.to_set() -> set[T]` (method) | bỏ trùng theo cấu trúc; giữ một bản mỗi giá trị (bản xuất hiện đầu); **không** có `list.to_set(xs)` |

```python
fn main():
    let xs = [1, 2, 3]
    print(xs.len())                 # 3
    print(xs.get(1))                # Some(2)
    print(xs.get(-1))               # None
    print(xs.push(4))               # [1, 2, 3, 4]  (xs vẫn [1, 2, 3])
    print(xs.map(n => n * 2))       # [2, 4, 6]
    print(xs.filter(n => n > 1))    # [2, 3]
    print(xs.any(n => n == 2))      # true
    print(xs.all(n => n > 0))       # true
    print(xs.find(n => n > 1))      # Some(2)
    print(xs.find(n => n > 9))      # None
    print(xs.enumerate())           # [[0, 1], [1, 2], [2, 3]]
    print(xs.sum())                 # 6
    print(xs.join("-"))             # 1-2-3
    print([1, 2, 2, 3].to_set())    # set{1, 2, 3}
```

Hàm truyền vào `map/filter/any/all/find/each` là hàm **1 tham số**; hàm lọc phải trả `bool`.

## 2. `str`

- `len` **chỉ-method** (`str.len(s)` ⇒ `VS0301`); muốn đếm byte/scalar dùng `str.byte_len`/
  `str.char_count`. Sáu tên còn lại có **cả hàm** (`use std/str`).
- `str.join(xs, sep)` là **hàm** (chỉ `list[str]`); `xs.join(sep)` là method lõi của `list`,
  nối bằng `show()` nên chạy với mọi phần tử.

| Phương thức | Chữ ký | Ghi chú |
|---|---|---|
| `len` | `s.len() -> int` (method) | số **scalar Unicode**, không phải byte/grapheme; **không** có `str.len(s)` |
| `upper` / `lower` | `str.upper(str) -> str` | Unicode-aware |
| `is_empty` | `str.is_empty(str) -> bool` | |
| `chars` | `str.chars(str) -> list[str]` | mỗi scalar thành chuỗi 1 ký tự |
| `contains` | `str.contains(str, str) -> bool` | tìm chuỗi con |
| `split` | `str.split(str, str) -> list[str]` | tách theo dấu ngăn; dấu ngăn **rỗng** ⇒ trap `VS0501` |

```python
fn main():
    let s = "ViScript"
    print(s.len())              # 8
    print(s.upper())            # VISCRIPT
    print(s.lower())            # viscript
    print(s.chars())            # [V, i, S, c, r, i, p, t]
    print(s.contains("Script")) # true
    print(s.split("S"))         # [Vi, cript]
```

## 3. `map[K, V]`

- `len`/`has` **chỉ-method**; hàm tương ứng là `map.contains_key` (không phải `map.has`).
- `get`/`keys`/`values`/`is_empty` có **cả hàm**; sugar dạng chấm: `m.get_or(k, d)`,
  `m.contains_key(k)`, `m.merge(o)`, `m.remove(k)`, `m.insert(k, v)`, `m.keys_sorted()`.
- `entries` là **method-only** (không có `std/map.entries`): trả `list[tuple[K, V]]` theo
  **thứ tự chèn**, duyệt gọn bằng `for (k, v) in m.entries()`. Nghịch đảo là hàm
  `map.from_entries(pairs) -> map[K, V]` (tuple → map, **last-wins**, O(n)).

| Phương thức | Chữ ký | Ghi chú |
|---|---|---|
| `len` | `m.len() -> int` (method) | **không** có `map.len(m)` |
| `is_empty` | `map.is_empty(map[K, V]) -> bool` | cả hàm và method |
| `get` | `map.get(map[K, V], K) -> V?` | khoá so **cấu trúc**; thiếu ⇒ `None`; cả hàm và method |
| `has` | `m.has(K) -> bool` (method) | hàm thật là `map.contains_key(m, K)` |
| `keys` | `map.keys(map[K, V]) -> list[K]` | **thứ tự chèn** (cả hai engine); cả hàm và method |
| `values` | `map.values(map[K, V]) -> list[V]` | cùng thứ tự chèn với `keys`; cả hàm và method |
| `entries` | `m.entries() -> list[tuple[K, V]]` (method) | từng cặp `(k, v)` theo **thứ tự chèn**; `m` không đổi |

```python
fn main():
    let m = {"b": 2, "a": 1}
    print(m.len())          # 2
    print(m.get("b"))       # Some(2)
    print(m.get("z"))       # None
    print(m.has("a"))       # true
    print(m.keys())         # [b, a]
    print(m.values())       # [2, 1]
    print(m.entries())      # [[b, 2], [a, 1]]
    for (k, v) in m.entries():
        print(k, v)         # b 2 / a 1
```

## 4. `set[T]`

> **Mọi tên dưới đây chỉ-method**: không có module `std/set`, gọi `set.add(s, x)` là `VS0301`
> (dạng chấm `a.add(x)` mới đúng).

| Phương thức | Chữ ký | Ghi chú |
|---|---|---|
| `len` | `s.len() -> int` (method) | số phần tử |
| `is_empty` | `s.is_empty() -> bool` (method) | |
| `has` | `set.has(set[T], T) -> bool` | so cấu trúc |
| `add` / `remove` | `set.add(set[T], T) -> set[T]` | trả **bản mới** |
| `union` / `intersect` / `diff` | `set.<tên>(set[T], set[T]) -> set[T]` | hợp / giao / hiệu |
| `symmetric_diff` | `set.symmetric_diff(set[T], set[T]) -> set[T]` | hiệu đối xứng: `(A\B)` rồi `(B\A)` |
| `is_subset` / `is_superset` | `set.<tên>(set[T], set[T]) -> bool` | ngắn mạch; tập rỗng là con của mọi tập |
| `to_list` | `set.to_list(set[T]) -> list[T]` | giữ **thứ tự chèn** (như `map.keys`/`values`) |
| `stream` | `set.stream(set[T]) -> stream[T]` | |

```python
fn main():
    let a = set{1, 2, 3}
    let b = set{3, 4}
    print(a.len())              # 3
    print(a.has(2))             # true
    print(a.add(9))             # set{1, 2, 3, 9}
    print(a.remove(1))          # set{2, 3}
    print(a.union(b))           # set{1, 2, 3, 4}
    print(a.intersect(b))       # set{3}
    print(a.diff(b))            # set{1, 2}
    print(a.symmetric_diff(b))  # set{1, 2, 4}
    print(set{1, 2}.is_subset(a))   # true
    print(a.is_superset(set{1}))    # true
    print(a.to_list())          # [1, 2, 3]  (thứ tự chèn)
```

## 5. `stream[T]`

> **Mọi tên chỉ-method**; `stream.map(st, f)` lọt `check` nhưng chạy `VS0501` — không phải hàm.
> Luồng dựng bằng builtin `stream(xs)` (hoặc `list.stream()`/`set.stream()`).

Luồng **kéo lười** gồm **22 phương thức lõi**: 8 gốc + 12 adapter/tiêu thụ (`ST-1386`, từ `v0.13.0`) + 2 tiêu thụ lỗi (`try_collect`/`try_for_each`, `ST-1415`). `collect`/`count`/`first`/`fold`/`any`/`all`/`find`/`last`/`nth`/`try_collect`/`try_for_each` sẽ
**tiêu thụ** luồng; `take`/`skip`/`take_while`/`drop_while`/`flat_map`/`chain`/`zip` giữ tính lười.

| Phương thức | Chữ ký |
|---|---|
| `map` | `stream.map(stream[T], fn(T) -> U) -> stream[U]` |
| `filter_map` | `stream.filter_map(stream[T], fn(T) -> U?) -> stream[U]` |
| `filter` | `stream.filter(stream[T], fn(T) -> bool) -> stream[T]` |
| `take` / `skip` | `stream.take(stream[T], int) -> stream[T]` |
| `collect` | `stream.collect(stream[T]) -> list[T]` |
| `count` | `stream.count(stream[T]) -> int` |
| `first` | `stream.first(stream[T]) -> T?` (kéo **một** phần tử) |
| `flat_map` | `stream.flat_map(stream[T], fn(T) -> list[U]) -> stream[U]` (callback chỉ trả `list[U]`; chưa trả stream) |
| `take_while` | `stream.take_while(stream[T], fn(T) -> bool) -> stream[T]` (dừng ở phần tử đầu tiên predicate sai) |
| `drop_while` | `stream.drop_while(stream[T], fn(T) -> bool) -> stream[T]` (bỏ tiền tố predicate đúng) |
| `enumerate` | `stream.enumerate(stream[T]) -> stream[tuple[int, T]]` (cặp như `list.enumerate`, in `[[0, x], …]`) |
| `chain` | `stream.chain(stream[T], stream[T] \| list[T]) -> stream[T]` |
| `zip` | `stream.zip(stream[T], stream[T] \| list[T]) -> stream[tuple[T, T]]` |
| `fold` | `stream.fold(stream[T], U, fn(U, T) -> U) -> U` (fold trái rồi trả `U`) |
| `any` / `all` | `stream.any(stream[T], fn(T) -> bool) -> bool` / `stream.all(stream[T], fn(T) -> bool) -> bool` (dừng sớm) |
| `find` | `stream.find(stream[T], fn(T) -> bool) -> T?` (phần tử đầu tiên thoả, không có ⇒ `None`) |
| `last` | `stream.last(stream[T]) -> T?` (rỗng ⇒ `None`) |
| `nth` | `stream.nth(stream[T], int) -> T?` (0-based; âm/ngoài biên ⇒ `None`) |
| `try_collect` | `stream.try_collect(stream[Result[T, E]]) -> Result[list[T], E]` (gom các `Ok`; gặp `Err(e)` dừng ngay, trả `Err(e)` và đánh dấu stream cạn) |
| `try_for_each` | `stream.try_for_each(stream[Result[T, E]], fn(T) -> ()) -> Result[(), E]` (gọi callback trên từng `Ok`; gặp `Err` dừng, không gọi tiếp) |

```python
fn main():
    let xs = [1, 2, 3, 4]
    print(xs.stream().filter(n => n % 2 == 0).map(n => n * 10).collect())  # [20, 40]
    print(xs.stream().skip(2).collect())                                    # [3, 4]
    print(xs.stream().take(2).count())                                      # 2
    print(xs.stream().first())                                              # Some(1)
    print(xs.stream().flat_map(n => [n, n * 10]).collect())                 # [1, 10, 2, 20, 3, 30, 4, 40]
    print(xs.stream().take_while(n => n < 3).collect())                     # [1, 2]
    print(xs.stream().drop_while(n => n < 3).collect())                     # [3, 4]
    print(["a", "b"].stream().enumerate().collect())                        # [[0, a], [1, b]]
    print([1, 2].stream().chain([3, 4]).collect())                          # [1, 2, 3, 4]
    print([1, 2].stream().zip([10, 20]).collect())                          # [[1, 10], [2, 20]]
    print(xs.stream().fold(0, (acc, x) => acc + x))                         # 10
    print(xs.stream().any(x => x == 2))                                     # true
    print(xs.stream().all(x => x > 0))                                      # true
    print(xs.stream().find(x => x > 2))                                     # Some(3)
    print(xs.stream().last())                                               # Some(4)
    print(xs.stream().nth(1))                                               # Some(2)
    let xs_ok: list[Result[int, str]] = [Ok(1), Ok(2)]
    print(xs_ok.stream().try_collect())                                     # Ok([1, 2])
    let xs_loi: list[Result[int, str]] = [Ok(1), Err("boom"), Ok(3)]
    print(xs_loi.stream().try_collect())                                    # Err(boom)
```

**Giới hạn:** `flat_map` chỉ nhận callback trả `list[U]` (chưa trả stream); chưa có trait
`Iterator[T]`/`Iterable`, `.lazy()`, `for await`; `try_collect`/`try_for_each` dừng ở `Err` phần tử,
còn lỗi nguồn (I/O/parse) vẫn trap như cũ; `zip` ước lượng độ
dài khi nguồn là List/Set/Range (kể cả Map/Filter/…/Take/Skip/Chain/Zip) và kéo phía ngắn trước nên
không kéo thừa phía dài (`ST-1409`); nguồn không ước lượng được vẫn có thể kéo thừa một phần tử phía
dài. Tyck kiểm callback/arity/kiểu (`VS0412`/`VS0401`); parity interp ≡ VM.

## 6. `Chan[T]`

> **Mọi tên chỉ-method** trên giá trị `chan[T]`; không có `chan.send(c, x)`.

| Phương thức | Chữ ký | Ghi chú |
|---|---|---|
| `send` | `chan.send(Chan[T], T) -> ()` | |
| `recv` | `chan.recv(Chan[T]) -> T?` | kênh đã đóng & hết dữ liệu ⇒ `None` |
| `recv_timeout` | `chan.recv_timeout(Chan[T], int) -> T?` | `ms`, không âm; hết giờ ⇒ `None` |
| `send_timeout` | `chan.send_timeout(Chan[T], int, T) -> bool` | `ms`; gửi được ⇒ `true` |
| `close` | `chan.close(Chan[T]) -> ()` | |

```python
fn main():
    let c = chan[int](2)    # sức chứa 2 (0 = rendezvous)
    c.send(1)
    c.send(2)
    print(c.recv())         # Some(1)
    print(c.recv())         # Some(2)
    c.close()
    print(c.recv())         # None
```

> `recv_timeout`/`send_timeout` cần đường frame async; runtime đồng bộ hiện báo `VS0501`
> “cần đường frame test/async”. Trong chế độ đồng bộ, dùng `send`/`recv` hoặc `select_*`
> theo tài liệu đồng thời.

## 7. `Span`, `Error` và `show()`

| Phương thức | Chữ ký | Ghi chú |
|---|---|---|
| `Span.to_str` | `Span.to_str(Span) -> str` | `file:line:col` (dùng qua `e.span?.to_str()`) |
| `Error.show` | `Error.show(Error) -> str` | câu lỗi của `std.*` (`message`; vẫn có `e.kind`/`e.code` từ `ST-1417`) |
| `show` phổ quát | `*.show() -> str` | dạng hiển thị: `123` ⇒ `"123"`, chuỗi không thêm nháy, list `[1, 2]` |

```python
use std/json

fn main():
    match json.decode("[1,"):
        Ok(v):
            print(v)
        Err(e):
            print(e.show())     # JSON không hợp lệ ở byte 3: ...
```

`show()` cũng là cách `print` và nội suy chuỗi hiển thị giá trị.

## 8. `Option[T]` và `Result[T, E]` (ST-814/815)

| Phương thức | Kiểu nhận | Ghi chú |
|---|---|---|
| `is_some`, `is_none` | `Option[T]` | trả `bool` |
| `unwrap_or`, `unwrap_or_else` | `Option[T]` | giá trị mặc định / hàm sinh mặc định |
| `map`, `and_then`, `filter` | `Option[T]` | biến đổi/chuỗi hoá/lọc |
| `ok_or`, `expect`, `unwrap` | `Option[T]` | `ok_or` → `Result[T, E]`; `expect` trap `VS0501` khi `None`; `unwrap` trap `VS0501` như `expect` (ST-975) |
| `is_ok`, `is_err` | `Result[T, E]` | trả `bool` |
| `ok`, `err` | `Result[T, E]` | `Option[T]` / `Option[E]` |
| `unwrap_or`, `unwrap_or_else` | `Result[T, E]` | giá trị mặc định / hàm sinh mặc định |
| `map`, `map_err`, `and_then` | `Result[T, E]` | biến đổi nhánh thành công/lỗi |
| `context`, `expect`, `unwrap`, `unwrap_err` | `Result[T, E]` | thêm ngữ cảnh; nếu `Err` là bản ghi `Error` thì bản gốc được giữ trong `.source` (chuỗi lồng truy được, `ST-1411`), `.message` gộp `msg: gốc`, và từ `ST-1417` kế thừa `.kind`/`.code` của bản gốc (nguồn `str` ⇒ `kind="context"`, `code=""`); `expect`/`unwrap` trap `VS0501` khi `Err`; `unwrap_err` trả `E` hoặc trap `VS0501` khi `Ok` (ST-975) |

## 8b. `derives Default` / `Ord` / `Hash` (từ `v0.13.0`, `ST-1388`)

Ngoài `Eq`/`Show`/`Json`, `type`/`enum` cụ thể hoặc generic từ `v0.13.0` nhận thêm `derives Default, Ord, Hash`
(derive lạ vẫn bị từ chối). Đây là các **trait dựng sẵn** có thể `impl` tay; `impl` người dùng thắng derives.

- `Default`: gọi tĩnh `T.default()` hoặc `T.default[int]()` (generic theo instantiation concrete) dựng giá
  trị mặc định: `int` 0, `float` 0.0, `bool` false, `str` `""`, `bytes` `b""`, `path` `p""`, `char` `'\0'`,
  `size` 0b, `duration` 0ms, `percent` 0pct, `()`; `list`/`set`/`map` rỗng; `Option` `None`; `Result` ưu
  tiên `Ok(default T)` nếu không `Err(default E)`; record đủ trường; enum chọn **biến thể đầu tiên** khai
  báo dựng được; hỗ trợ lồng record/enum/container. Chối trường/biến thể fn/`cap`/`Chan`/`Task`/`ref`/
  `weak`/`stream`/`dyn Trait`, đệ quy vô hạn hoặc enum không dựng được ⇒ `VS0403` (`t0630` trường,
  `t0631` enum). **Chưa có** `#[default]`; trường là instantiation generic lồng chưa dò sâu.
- `Ord`: sinh `cmp(self, other) -> int` trả `-1/0/1` lexicographic theo thứ tự trường/variant khai báo;
  hỗ trợ lồng `list`/`set`/`map`/`Option`/`Result`/record/enum; `x.cmp(y)` gọi được phổ quát; ràng buộc
  generic `[T: Ord]`. Chối `float`/hàm/`cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait` ở mọi độ sâu
  ⇒ `VS0403` (`t0628`).
- `Hash`: sinh `hash(self) -> int` FNV-1a 64-bit, trả `int` 63-bit không âm, ổn định và `a == b ⇒ cùng
  hash`; set/map băm không phụ thuộc thứ tự chèn; `x.hash()` gọi được phổ quát; ràng buộc `[T: Hash]`.
  Chối `float`/hàm/kiểu không băm ổn định ⇒ `VS0403` (`t0629`).
- Gọi `cmp`/`hash` trên kiểu không `Ord`/`Hash` ⇒ `VS0412`. `t0627` là thông điệp `cap[Env] @` của
  `ST-1387`, không dùng cho derive.

```python
type Diem derives Default, Ord, Hash:
    x: int
    y: str

fn main():
    let d: Diem = Diem.default()
    print(d)                         # Diem(x: 0, y: )
    let a: Diem = {x: 1, y: "a"}
    let b: Diem = {x: 2, y: "a"}
    print(a.cmp(b))                  # -1
    print(a.hash() == a.hash())      # true
```

## 9. Nhắc nhanh **ngoài lõi**: `?.`, `??`, `?`

Ba dấu này là **toán tử/cú pháp**, không phải phương thức lõi; đặc tả đầy đủ ở
[`SPEC.md`](../SPEC.md) §4.4. Nhắc nhanh:

- `a?.b`: `a` là `None` ⇒ `None` (không trap); ngược lại là `Some(a.b)`.
- `x ?? y`: lấy `Some(v)` ⇒ `v`, `None` ⇒ `y`.
- `f()?`: trong hàm trả `Result`, lỗi ⇒ `return Err(...)` sớm; với `Option` cần hàm trả `Option`.

```python
use std/csv

type Diem:
    x: int

fn tim(xs: list[int], k: int) -> Diem?:
    for x in xs:
        if x == k:
            return Some(Diem(x: x * 10))
    return None

fn so_dong(s: str) -> Result[int, Error]:
    let rows = csv.parse(s)?
    return Ok(rows.len())

fn main():
    let xs = [1, 2, 3]
    print(tim(xs, 2)?.x ?? 0)
    print(tim(xs, 9)?.x ?? 0)
    match so_dong("a,b\n1,2"):
        Ok(n): print(n)
        Err(e): print(e.message)
```

## 10. Ghi chú

- Phương thức lõi **không** cần `use`; hàm `std.*` cần `use std/<module>`.
- Lambda viết trực tiếp trả sai kiểu (ví dụ `xs.filter(x => x + 1)`) bị **chối tĩnh**
  `VS0412` (`filter` cần hàm trả `bool`); callback truyền qua biến/giá trị hàm chỉ còn
  trap `VS0501` lúc chạy.
- `list.push`, `set.add`, `set.remove` không sửa tại chỗ — hãy gán lại: `xs = xs.push(4)`.
- `bytes` có method-sugar như `str`/`list` (R5c): `b.hex()`/`b.to_str()`/`b.slice(i, j)`/
  `b.len()` ≡ dạng module `bytes.hex(b)`…; xem [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md).
- Bảng chữ ký đầy đủ của hàm `std.*`: [`thu-vien-chuan.md`](thu-vien-chuan.md) và `agent/API-STD.txt`.
- Cú pháp ngôn ngữ và mã lỗi: [`SPEC.md`](../SPEC.md), [`../CHEAT-SHEET-ViScript.md`](../../CHEAT-SHEET-ViScript.md).
