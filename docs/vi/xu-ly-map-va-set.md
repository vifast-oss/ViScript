<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý `map` và `set` trong ViScript

## Mục tiêu

Tài liệu này trình bày một cách có hệ thống ngữ nghĩa và cách sử dụng hai cấu trúc dữ liệu tập hợp ánh xạ `map[K, V]` và tập hợp `set[T]` trong ViScript. Nội dung tập trung vào mô hình thứ tự chèn, mô hình sao chép khi ghi (copy-on-write, viết tắt là COW), các thao tác truy cập an toàn, các phép biến đổi dữ liệu, cũng như các trường hợp biên cần lưu ý khi lập trình.

## Phạm vi

- Tài liệu bao gồm: khởi tạo giá trị `map`/`set`, truy cập và cập nhật, các phép toán tập hợp, chuyển đổi qua `entries`/`from_entries`, và tương tác với mô-đun `std/json`.
- Tài liệu không trình bày chi tiết kiểu `list`; nội dung liên quan được trình bày tại [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md).
- Các ví dụ được viết cho ViScript `v0.24.0` và sử dụng các API có sẵn trong ngôn ngữ cùng mô-đun `std/map`, `std/json`.

## Ngữ nghĩa `map`/`set` và COW

### Thứ tự và đẳng thức

- `map` và `set` đều **bảo toàn thứ tự chèn**. Khi một phần tử mới được thêm vào, phần tử đó xuất hiện ở cuối; khi cập nhật một khóa đã tồn tại trong `map` bằng thao tác upsert, vị trí của khóa đó được giữ nguyên.
- Literal `set{...}` loại bỏ phần tử trùng lặp và chỉ giữ lần xuất hiện đầu tiên.
- Phép so sánh `==` trên `map`/`set` xét **nội dung**, không xét thứ tự. Do đó, hai giá trị có cùng phần tử nhưng khác thứ tự chèn vẫn có thể bằng nhau về ngữ nghĩa so sánh, dù biểu diễn khi in có thể khác nhau.

### Mô hình copy-on-write (COW)

- Các thao tác biến đổi theo kiểu hàm như `insert`, `remove`, `add` (đối với `set`) trả về **giá trị mới**. Giá trị gốc không bị thay đổi.
- Hệ quả thực hành: nếu không gán lại kết quả (ví dụ `m = m.insert(k, v)`), hiệu ứng cập nhật sẽ bị mất.
- Với biến ràng buộc `var`, cú pháp gán chỉ mục `m[k] = v` cập nhật tại chỗ đối với `map`. Với biến ràng buộc `let`, phép gán dạng này bị từ chối bởi trình kiểm tra (mã chẩn đoán `VS0413`).

### Truy cập khóa và lỗi thường gặp

- Truy cập `m[k]` khi khóa `k` không tồn tại sẽ phát sinh lỗi chạy `VS0503` (trap), không trả về `None`.
- Để đọc an toàn, nên dùng `m.get(k)` (trả `Option[V]`) hoặc `m.get_or(k, mặc_định)` (trả `V`).
- Khi cần kiểm tra sự tồn tại của khóa, dùng `m.contains_key(k)`.

## Thao tác `map`

### Khởi tạo, kích thước và duyệt

Literal `map` giữ thứ tự chèn. Các phương thức `len()`, `keys()`, `values()` và `entries()` trả về `list` (không phải stream), trong đó `entries()` trả `list` gồm các cặp `(k, v)`.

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

Ghi chú:
- `m.insert(k, v)` trả về `map` mới; giá trị `m` ban đầu không đổi.
- `m[k] = v` chỉ hợp lệ khi `m` là biến `var`.

### Đọc an toàn và kiểm tra khóa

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

Quy ước cần nhớ:
- `m.get(k)` trả `Some(v)` hoặc `None`.
- `m.get_or(k, d)` trả giá trị mặc định `d` khi thiếu khóa.
- `map.remove(m, k)` trả `map` mới không còn khóa `k`; `m` không đổi.
- Gọi `m.get(k, d)` theo phong cách của một số ngôn ngữ khác là không phù hợp với API của ViScript và sẽ bị từ chối (ví dụ `VS0401`).

### Cập nhật, xóa, hợp nhất và lọc

- `insert` là thao tác upsert: khóa mới được thêm vào cuối; khóa đã tồn tại được cập nhật giá trị nhưng giữ vị trí.
- Xóa rồi chèn lại cùng một khóa sẽ làm khóa đó xuất hiện ở cuối theo thứ tự chèn mới.
- `map.merge(a, b)` hợp nhất nông: nếu khóa trùng, giá trị của `b` thắng; vị trí lấy theo lần xuất hiện đầu tiên.
- `map.filter(m, f)` lọc theo cặp `(k, v)` và giữ thứ tự chèn; hàm `f` phải trả `bool`.
- `map.invert(m)` đảo khóa và giá trị; nếu có giá trị trùng nhau, khóa xuất hiện sau sẽ thắng theo quy tắc cập nhật.

```python
use std/map

fn main():
    let m = map.merge({"x": 1, "y": 2}, {"y": 9, "z": 3})
    print(m)
    print(map.keys_sorted(m))
    for (k, v) in m:
        print("{k}={v}")
```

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

Ghi chú về sắp xếp:
- `map.keys_sorted(m)` trả danh sách khóa đã sắp xếp tăng.
- `map.values_sorted(m)` trả danh sách giá trị theo thứ tự khóa đã sắp xếp.
- Nếu khóa không so sánh được (ví dụ `NaN` hoặc kiểu chưa có thứ tự), thao tác sắp xếp khóa sẽ phát sinh lỗi chạy.

### Bảng tra nhanh các thao tác `map`

| Thao tác | Ý nghĩa | Ghi chú |
|---|---|---|
| `m[k]` | Đọc giá trị theo khóa | Thiếu khóa ⇒ trap `VS0503` |
| `m.len()` / `m.is_empty()` | Số cặp / kiểm tra rỗng | Phương thức của `map` |
| `m.get(k)` | Đọc an toàn | Trả `Option[V]` |
| `m.get_or(k, d)` | Đọc với giá trị mặc định | Trả `V` |
| `m.contains_key(k)` | Kiểm tra khóa tồn tại | Trả `bool` |
| `m.keys()` / `m.values()` | Lấy danh sách khóa/giá trị | Giữ thứ tự chèn |
| `m.entries()` | Lấy danh sách cặp `(k, v)` | Phù hợp cho duyệt/lọc biến đổi |
| `map.keys_sorted(m)` | Lấy khóa đã sắp xếp | Khóa không so được ⇒ lỗi chạy |
| `map.values_sorted(m)` | Lấy giá trị theo thứ tự khóa | Khóa không so được ⇒ lỗi chạy |
| `map.insert(m, k, v)` / `m.insert(k, v)` | Thêm hoặc cập nhật (upsert) | COW; khóa cũ giữ vị trí |
| `map.remove(m, k)` | Xóa khóa | COW |
| `map.merge(a, b)` | Hợp nhất nông | Khóa trùng lấy giá trị từ `b` |
| `map.filter(m, f)` | Lọc theo `(k, v)` | `f(k, v) -> bool` |
| `map.invert(m)` | Đảo khóa ↔ giá trị | Giá trị trùng: khóa sau thắng |
| `map.from_entries(pairs)` | Dựng `map` từ danh sách cặp | Last-wins, dựng một lần |

## Thao tác `set` và toán tử

### Khởi tạo và biến đổi cơ bản

Literal `set` khử trùng và giữ thứ tự xuất hiện đầu tiên. Có thể tạo `set` từ `list` bằng `to_set()`, và chuyển ngược bằng `to_list()`.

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

Ghi chú:
- `add` và `remove` là thao tác COW: trả về `set` mới.
- `has(x)` kiểm tra sự thuộc về của phần tử.
- Kết quả in của `set` phản ánh thứ tự chèn.

### Các phép toán tập hợp

Các phương thức tập hợp nhận một `set` khác làm đối số.

| Phép toán | Phương thức | Ý nghĩa |
|---|---|---|
| Hợp | `union(other)` | Phần tử thuộc một trong hai tập |
| Giao | `intersect(other)` | Phần tử thuộc cả hai tập |
| Hiệu | `diff(other)` | Phần tử thuộc tập hiện tại nhưng không thuộc `other` |
| Hiệu đối xứng | `symmetric_diff(other)` | Phần tử thuộc đúng một trong hai tập |
| Tập con | `is_subset(other)` | Mọi phần tử của tập hiện tại đều thuộc `other` |
| Tập cha | `is_superset(other)` | Tập hiện tại chứa mọi phần tử của `other` |

Tên phương thức đúng trong ViScript là `intersect` và `diff`. Các tên như `intersection`, `difference` hay `contains` không phải là API của `set`.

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

## Chuyển đổi, JSON và trường hợp biên

### Duyệt cặp và dựng `map` từ danh sách cặp

`m.entries()` trả danh sách cặp `(k, v)` theo thứ tự chèn, thuận tiện cho các phép biến đổi theo phong cách hàm. `map.from_entries(pairs)` thực hiện phép dựng ngược: nhận danh sách cặp và tạo `map`; khi gặp khóa trùng, giá trị xuất hiện sau sẽ thắng (last-wins).

```python
use std/map

fn main():
    let m = {"b": 2, "a": 1}
    for (k, v) in m:
        print("{k}={v}")
    print(m.entries())
    print(map.from_entries(m.entries()))
```

### `map` lồng nhau và tương tác với JSON

- `map` có thể lồng nhau khi các giá trị cùng một literal tuân thủ ràng buộc kiểu nhất quán. Việc trộn `map` và `list` trong cùng một literal theo cách không tương thích kiểu sẽ bị từ chối (ví dụ `VS0412`).
- `json.encode` mã hóa giá trị `map` thành chuỗi JSON. `json.decode` trả về `Json`; để truy xuất dữ liệu, cần dùng `json.get_path` và các hàm bóc kiểu như `json.as_int`, `json.as_str`, `json.as_map`.
- Cần lưu ý: `json.as_map` trả về `map[str, Json]`, tức các giá trị bên trong vẫn ở dạng `Json` và cần được bóc tiếp trước khi sử dụng như kiểu nguyên thủy.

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

### Các trường hợp biên và khuyến nghị thực hành

| Tình huống | Khuyến nghị |
|---|---|
| Đọc khóa có thể vắng mặt | Dùng `m.get(k)` hoặc `m.get_or(k, d)`; không dùng `m[k]` |
| Cần kiểm tra sự tồn tại của khóa | Dùng `m.contains_key(k)` |
| Cần cập nhật nhưng giữ giá trị gốc | Dùng `m.insert(k, v)` hoặc `map.insert(m, k, v)` rồi gán lại |
| Cần cập nhật tại chỗ | Dùng biến `var` và cú pháp `m[k] = v` |
| Cần xóa phần tử | Dùng `map.remove(m, k)` rồi gán lại nếu cần giữ kết quả |
| Cần duyệt cặp khóa-giá trị | Dùng `for (k, v) in m` hoặc `m.entries()` |
| Cần biểu diễn ổn định theo khóa | Dùng `map.keys_sorted(m)` (và chú ý điều kiện khóa so sánh được) |
| Cần loại bỏ trùng trong danh sách | Dùng `xs.to_set()` (hoặc chuyển tiếp sang `to_list()` nếu cần `list`) |

Các điểm cần đặc biệt lưu ý:

- `m[k]` khi thiếu khóa gây trap `VS0503`, không trả `None`.
- `insert`/`remove`/`add` là COW; nếu quên gán lại kết quả, chương trình sẽ không phản ánh thay đổi mong muốn.
- Thứ tự in của `map`/`set` là thứ tự chèn; nếu cần thứ tự từ điển, phải sắp xếp tường minh.
- Cú pháp `for k in m` không cho khóa đơn lẻ; mỗi bước lặp cung cấp cặp `(k, v)`.
- `set` không cung cấp các tên phương thức như `intersection`, `difference`, `contains`; cần dùng `intersect`, `diff`, `has`.
- `m.keys()` trả `list`, không phải stream; vì vậy không nên gọi các thao tác đặc thù của stream trực tiếp trên kết quả này nếu không chuyển đổi phù hợp.
- Khi làm việc với JSON đã giải mã, giá trị nằm trong `Json` và cần được bóc kiểu tường minh trước khi dùng.

## Tham chiếu

- Tài liệu xử lý danh sách: [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md).
- Mô-đun chuẩn liên quan: `std/map`, `std/json`.
- Các ví dụ trong tài liệu này ưu tiên dùng API chuẩn của ViScript (`std/*`) và cú pháp lõi của ngôn ngữ ở phiên bản `v0.24.0`.
