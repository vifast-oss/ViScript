<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý hiệu năng thực hành

Trang này là kinh nghiệm đo và các đường nhanh **có thật** trong VM ViScript, kèm bẫy O(n²).
Số đo bên dưới chỉ để so **thứ tự độ lớn** trên một máy (`ps`, i5-1235U, release, VM mặc định
`--no-cache`), không phải chuẩn tuyệt đối.

## 1. Đo đúng cách

- VM là mặc định (`--vm` đã gỡ ở `v0.7.0`); `--interp` chậm hơn nhiều lần — đừng so kết quả hai engine rồi kết luận
  về tốc độ.
- `--time` chỉ đo phần chạy (bỏ parse/cache/in); wall-clock còn khởi động + I/O.
- `--no-cache` khi so runtime; cache chỉ bớt parse, **không** bớt thời gian chạy.
- Chạy lặp ≥5 lần, lấy median; ghim CPU (`taskset -c 2`) nếu cần. Chênh <5% thường là nhiễu.

## 2. Nối chuỗi: fast-path của VM

VM có fast-op cho `s = s + t` (biến-biến), `s = s + "const"`, `s += …` khi đích trùng vế trái và
không có writeback: nó `push_str` tại chỗ thay vì cấp chuỗi mới. Vì vậy nối 1 MB trong vòng lặp
chỉ vài ms trên VM.

```python
fn main():
    var s = ""
    let t = "ab"
    for i in 0..20000:
        s = s + t
        s += "cd"
    print(s.len())
```

## 3. Bẫy O(n²): nội suy và `str(i)`

Các dạng sau **không** đi fast-path và cấp chuỗi mới mỗi lần, nên chi phí tăng bậc hai:

- `s = "{s}{t}"` (nội suy), `s = s + str(i)`, `s = t + s` (khác thứ tự).
- Nối qua hàm/capture (giá trị không còn là biến cục bộ đơn giản).
- Mọi dạng trên khi chạy `--interp`.

```python
fn main():
    var s = ""
    for i in 0..2000:
        s = s + str(i)
    print(s.len())
```

Với dữ liệu lớn, gom vào `list` rồi `str.join` là đường **portable** (chạy tốt trên cả hai
engine), dù trên VM fast-path nối chuỗi có thể còn nhanh hơn `join`.

```python
use std/str

fn main():
    var xs: list[str] = []
    for i in 0..5:
        xs.push(str(i))
    print(str.join(xs, ","))
```

## 4. List và COW

- `var xs; xs.push(v)` sửa **tại chỗ**; `let xs; xs.push(v)` trả list mới — bỏ kết quả là mất.
- `sort`/`insert`/`remove_at` trả list mới; list gốc không đổi (trừ method sửa trên `var`).
- Nhiều biến cùng trỏ một snapshot lớn rồi `push` lặp sẽ **clone** mỗi lần (COW) — chi phí
  O(n) mỗi thao tác; đừng làm trong vòng lặp lớn.

```python
use std/list

fn main():
    var ys = [5, 3, 1, 4]
    print(list.sort(ys))
    print(ys)
```

## 5. Map, sort, split: giá thật

- `map.insert` là COW: `m = map.insert(m, k, v)` trong vòng lặp 1e5 vẫn nhanh (~31 ms, VM tối ưu
  đúng dạng gán lại ô đích), nhưng nhớ **gán lại**; in map theo thứ tự chèn.
- Dựng map từ nhiều cặp: `map.from_entries(pairs)` một lần O(n), nhanh hơn dạng method
  `m = m.insert(...)` (COW mỗi vòng). Đo release 20.000 cặp (median 7 lần): **2 ms** so với **16 ms** (~8x).
- `list.sort` 1e5 `int` ~14 ms; `str.split` 1 MB ~14 ms (đã gồm dựng chuỗi gốc).
- Vòng `for 0..1e6` rỗng ~24 ms — đừng tối ưu vi mô dưới ngưỡng này.
- **Ca thật — reserve cho `str.split` (bị loại)**: benchmark `str_transform` (2000 vòng, ghim CPU,
  median 5 lần): baseline **2,999–3,026 ms**; cấp đúng số phần bằng `Vec::with_capacity(s.split(sep).count())`
  **2,881 ms** (−4,0%); cấp sẵn 16 chỗ **2,955 ms** (−1,5%); Python 1,35 ms. Dưới ngưỡng **≥5%** nên
  **không nhận** — với 9 chuỗi ngắn, chi phí cấp `String` cho từng phần lớn hơn realloc của `Vec`.
  Ghi lại kết quả âm để lần sau không thử lại mù.

```python
use std/map

fn main():
    var m = {}
    for i in 0..1000:
        m = map.insert(m, "k{i}", i)
    print(m.len())
    print(map.get(m, "k999"))
    let n = map.from_entries([("a", 1), ("b", 2), ("a", 3)])
    print(n)   # {"a": 3, "b": 2} — last-wins, O(n)
```

## 6. Lười (`stream`) vs eager (`map`/`filter`)

`list.map`/`filter` chạy hết và tạo list trung gian; `stream().map(...).take(k)` dừng sớm.
Dùng `stream` khi chỉ cần vài phần tử đầu; dùng eager khi sẽ dùng lại kết quả nhiều lần.

```python
fn main():
    var zs: list[int] = []
    for i in 0..1000:
        zs.push(i)
    print(zs.stream().map(x => x * x).take(3).collect())
```

## 7. Bảng số đo tham khảo & khi nào dừng

| Mẫu (release, VM mặc định `--no-cache`) | Thời gian |
|---|---|
| nối 1 MB: `s=s+t`, `s=s+const`, `s+=t`, `s+=const` | 2–3 ms |
| nội suy `s="{s}{t}"` 10k → 20k → 40k | 31 → 148 → ~800 ms (bậc hai) |
| `s=s+str(i)` 10k → 20k → 40k | 6 → 48 → 178 ms |
| gom list + `join("")` 1 MB | ~29 ms |
| `var push` 1e5 / `xs = xs.push` 1e5 | 3 / 4 ms |
| `map.insert` 1e5 | ~31 ms |
| `list.sort` 1e5 int | ~14 ms |
| `for 0..1e6` rỗng | ~24 ms |
| `str.split` 1 MB | ~14 ms |
| COW: 2000× `push` từ snapshot 1e5 chung | ~1,9 s (clone mỗi lần) |

Bẫy và lời khuyên:

- **Ưu tiên đổi engine/thuật toán trước vi-opt**: `--interp` chậm hơn nhiều lần; O(n²) thắng
  mọi micro-optimization.
- **Đừng dùng nội suy trong vòng lặp lớn** để gom chuỗi — dùng `s = s + t`, `s +=` hoặc list +
  `join`.
- **`let` + `push` trả list mới** — quên gán là mất; `var` mới sửa tại chỗ.
- **COW clone ngầm**: giữ snapshot lớn dùng chung rồi sửa lặp là bẫy bộ nhớ/thời gian.
- **Đo bằng `--time` + median**, đừng tin một lần chạy; cache làm wall đẹp nhưng runtime không đổi.
- **Tối ưu xong phải giữ stdout byte-y-hệt** và chạy `vis-diff`/test trước khi nhận là nhanh hơn.
