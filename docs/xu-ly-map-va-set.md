<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý `map` và `set` trong ViScript

## Mục tiêu

Tài liệu này mô tả ngữ nghĩa và cách sử dụng `map[K, V]` và `set[T]` trong ViScript: thứ tự chèn, mô hình copy-on-write (COW), truy cập an toàn, biến đổi dữ liệu và các trường hợp biên.

## Phạm vi

- Bao gồm thao tác cơ bản trên `map`/`set`, toán tử tập hợp, chuyển đổi qua `entries`/`from_entries`, và tương tác với JSON.
- Không trình bày chi tiết `list`; xem [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md).

## Điều kiện tiên quyết

- ViScript `v0.8.0`, module `std/map` (và các hàm lõi của `map`/`set`).
- Hiểu mô hình `Option`/`Result` và ngữ nghĩa COW.

## 1. Map cơ bản: literal, in, `len/keys/values`

- Literal `{"b": 2, "a": 1}` giữ **thứ tự chèn**, in ra đúng thứ tự đó.
- `m.len()`, `m.keys()`, `m.values()` trả `list` (không phải stream), cùng thứ tự chèn.
- `map.keys_sorted(m)` trả khoá đã sắp — dùng khi cần in ổn định A→Z.
- `m.entries()` trả `list[tuple[K, V]]` (cùng thứ tự chèn) để dùng `.map`/`.filter`/`.len`;
  `map.from_entries(pairs)` là **nghịch đảo**, khoá trùng **last-wins**, dựng một lần O(n)
  (nhanh hơn `m = m.insert(...)` lặp — mỗi vòng trả map mới).

```python
use std/map

fn main():
    let m = {"b": 2, "a": 1}
    print(m)
    print(m.len())
    print(m.keys())
    print(m.values())
    print(m.entries())
    print(map.from_entries([("x", 1), ("x", 2), ("y", 3)]))
    print(m.insert("c", 3))
    print(m)
    var n = {"a": 1}
    n["b"] = 2
    print(n)
```

Chú ý: `insert` **trả map mới**; muốn giữ kết quả phải gán lại (`m = m.insert(...)`) hoặc dùng
`var` + `m[k] = v` để sửa tại chỗ.

## 2. Đọc an toàn: `get`, `get_or`, `contains_key`

- `m["k"]` **trap `VS0503`** khi thiếu khoá — không trả `None`.
- `m.get("k")` trả `Option[V]`; `m.get_or("k", mặc_định)` trả giá trị trần.
- `m.contains_key("k")` trả `bool`.
- `map.remove(m, "k")` trả map mới **không có** khoá; gốc không đổi.

```python
use std/map

fn main():
    let m = {"a": 1}
    print(m["a"])
    print(m.get("a"))
    print(m.get("z"))
    print(m.get_or("z", 99))
    print(m.contains_key("a"))
    print(m.contains_key("z"))
    print(map.remove(m, "a"))
```

## 3. Thêm, sửa, xoá và COW

- `insert` là **upsert**: khoá mới thêm cuối, khoá cũ **giữ vị trí** và đổi giá trị.
- `remove` rồi `insert` lại ⇒ khoá xuống **cuối** (thứ tự chèn mới).
- Trên `var`, `m[k] = v` sửa tại chỗ; trên `let` là `VS0413`.
- `map.merge(a, b)` ghép nông: khoá trùng lấy giá trị từ `b`, giữ vị trí lần xuất hiện đầu.

```python
use std/map

fn main():
    let m = map.merge({"x": 1, "y": 2}, {"y": 9, "z": 3})
    print(m)
    print(map.keys_sorted(m))
    for (k, v) in m:
        print("{k}={v}")
```

## 4. Set: literal, `to_set`, thêm/xoá

- Literal `set{3, 1, 3, 2}` khử trùng, giữ **thứ tự xuất hiện đầu** ⇒ `set{3, 1, 2}`.
- `[1, 2, 2, 3].to_set()` cũng khử trùng; `.to_list()` quay lại list.
- `add`/`remove` là COW, trả set mới; `has(x)` kiểm phần tử; `len()` đếm.
- `==` so **nội dung**, không so thứ tự.

```python
fn main():
    let s = set{3, 1, 3, 2}
    print(s)
    print(s.len())
    print([1, 2, 2, 3].to_set().to_list())
    let s2 = s.add(4)
    print(s2)
    print(s.has(4))
    print(s2.has(4))
    print(s2.remove(3))
```

## 5. Toán tử set

| Phép | Method | Ý nghĩa |
|---|---|---|
| Hợp | `union` | phần tử thuộc một trong hai |
| Giao | `intersect` | thuộc cả hai |
| Hiệu | `diff` | thuộc `a`, không thuộc `b` |
| Hiệu đối xứng | `symmetric_diff` | thuộc đúng một bên |
| Tập con | `is_subset` | mọi phần tử của `a` nằm trong `b` |
| Tập cha | `is_superset` | ngược lại |

Tên đúng là **`intersect`/`diff`**, không phải `intersection`/`difference`/`contains` (những tên
kiểu Python/Java đó không tồn tại).

```python
fn main():
    let a = set{1, 2, 3}
    let b = set{3, 4}
    print(a.union(b))
    print(a.intersect(b))
    print(a.diff(b))
    print(a.symmetric_diff(b))
    print(set{2, 1}.is_subset(a))
    print(a == set{3, 2, 1})
```

## 6. Map lồng và JSON

- Map lồng được nếu **đồng kiểu** ở cùng một literal; trộn `map` và `list` trong cùng literal
  là `VS0412`.
- `json.encode(map)` cho JSON gọn; `json.decode` trả `Json`, bóc bằng `json.get_path` +
  `json.as_*`. Lưu ý `json.as_map` trả `map[str, Json]` — in ra `Num(1)`, phải bóc tiếp.

```python
use std/json

fn main():
    let cfg = {"server": {"port": 8080}}
    print(cfg["server"]["port"])
    match json.encode(cfg):
        Ok(s): print(s)
        Err(e): print(e.message)
    let v = match json.decode(r"""{"server":{"port":9090}}"""):
        Ok(x): x
        Err(e): panic(e.message)
    match json.get_path(v, "server.port"):
        Some(x): print(json.as_int(x) ?? 0)
        None: print("thieu")
```

## 7. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Đọc có thể thiếu khoá | `m.get(k)` / `m.get_or(k, mặc_định)` |
| Kiểm khoá | `m.contains_key(k)` |
| Thêm/sửa | `m.insert(k, v)` (COW) hoặc `var m[k] = v` |
| Xoá | `map.remove(m, k)` |
| Khoá/giá trị | `m.keys()` / `m.values()` / `map.keys_sorted(m)` |
| Duyệt cặp | `for (k, v) in m` hoặc `m.entries()` (list, dùng được `.map`/`.filter`) |
| Dựng map từ cặp | `map.from_entries(pairs)` — last-wins, O(n) |
| Ghép map | `map.merge(a, b)` |
| Set từ list | `xs.to_set()` |
| Hợp/giao/hiệu | `union` / `intersect` / `diff` |
| JSON hai chiều | `json.encode` + `json.decode`/`get_path` |

Bẫy thường gặp:

- **`m[k]` thiếu khoá là trap `VS0503`**, không phải `None` — dùng `get`/`get_or`.
- **`m.get(k, mặc_định)` kiểu Python là `VS0401`** — map chỉ `get(k)`; dùng `get_or(k, mặc_định)`.
- **`insert`/`remove`/`add` là COW** — quên gán lại là mất kết quả; `var m[k]=v` mới sửa tại chỗ.
- **In map/set theo thứ tự chèn** — muốn A→Z dùng `keys_sorted`/`to_list` rồi sort.
- **`for k in m` cho cặp `[k, v]`**, không phải khoá trần — viết `for (k, v) in m`.
- **Set không có** `intersection`/`difference`/`contains`/`clear` — dùng `intersect`/`diff`/`has`.
- **`keys()` là list**, không stream; đừng gọi `.take()` trên đó.
- **`==` map/set không xét thứ tự** dù in ra có thứ tự.
- **Map lồng phải đồng kiểu**; `json.as_map` trả `Json`, phải bóc bằng `as_int`/`as_str`.

## 8. Bảng tra hàm `std.map` (kèm method)

| Hàm / method | Việc | Ghi chú |
|---|---|---|
| `m[k]` | đọc khoá | thiếu khoá ⇒ **trap `VS0503`** |
| `m.len()` / `m.is_empty()` | số cặp / rỗng | |
| `m.get(k)` | đọc an toàn | `V?` |
| `m.get_or(k, d)` | đọc kèm mặc định | trả `V` trần |
| `m.contains_key(k)` | kiểm khoá | `bool` |
| `m.keys()` / `m.values()` | list khoá/giá trị | thứ tự chèn |
| `m.entries()` | list cặp `(k, v)` | method-only; dùng `.map`/`.filter` |
| `map.keys_sorted(m)` | khoá sắp tăng | khoá không so được ⇒ trap |
| `map.values_sorted(m)` | giá trị **theo thứ tự khoá** | khoá không so được ⇒ trap |
| `map.insert(m, k, v)` | upsert | COW; khoá cũ giữ vị trí |
| `map.remove(m, k)` | xoá khoá | COW; khoá đó rời khỏi map |
| `map.merge(a, b)` | ghép nông | trùng khoá ⇒ giá trị `b`, vị trí đầu |
| `map.filter(m, f)` | lọc theo cặp | `f(k, v) -> bool`; sai kiểu ⇒ trap |
| `map.invert(m)` | đảo khoá↔giá trị | giá trị trùng ⇒ khoá **cuối** thắng |
| `map.from_entries(pairs)` | dựng từ list cặp | last-wins, O(n) |

```python
use std/map

fn main():
    let diem = {"An": 9, "Bình": 4, "Chi": 7}
    print(map.filter(diem, (k, v) => v >= 5))
    print(map.invert({"x": 1, "y": 2}))
    print(map.values_sorted({"b": 2, "a": 1}))
    print(map.get_or(diem, "Dũng", 0))
    print(map.merge({"a": 1}, {"a": 2, "b": 3}))
```
