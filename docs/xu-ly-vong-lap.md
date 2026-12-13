<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý vòng lặp thực hành

ViScript có `for` (duyệt range/list/map/set/str/stream), `while` và `loop`, kèm `break`/`continue`
— **không có nhãn** và **không có `for … else`**. Trang này chốt cú pháp, thứ tự duyệt, snapshot
và các bẫy hay gặp. Phần sửa list xem thêm [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md); `match`
xem [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md).

## 1. Range: `a..b` nửa mở, `a..=b` bao gồm

- `0..3` ⇒ `0, 1, 2` (**không** gồm `3`); `0..=3` ⇒ `0, 1, 2, 3`.
- Range giảm `3..0` là **rỗng**, không tự đảo; không có bước `a..b..c` (`VS0201`).
- Đầu/cuối phải `int`; `0.0..3.0` là `VS0414`.

```python
fn main():
    for i in 0..3:
        print(i)
    for i in 0..=3:
        print(i)
```

## 2. `for` trên list, map, set, str, stream

- List/str/set/stream duyệt theo thứ tự của chúng (set theo thứ tự chèn, stream lười).
- Map duyệt theo **thứ tự chèn**; muốn khoá + giá trị viết `for (k, v) in m`.
- `for e in map` cho **tuple** `[k, v]`, nhưng tuple không chỉ số hoá được (`e[0]` là `VS0412`).
- Biến vòng là `let`: gán lại là `VS0413`, dùng ngoài vòng là `VS0301`.
- `for i in 3` (không phải range/collection) là `VS0412`.

```python
fn main():
    for x in [10, 20, 30]:
        print(x)
    for (k, v) in {"b": 2, "a": 1}:
        print("{k}={v}")
```

## 3. `while`, `loop`, `break` và `continue`

- `while điều_kiện:` chạy khi điều kiện `bool`.
- `loop:` chạy mãi tới khi `break` (dùng khi điều kiện dừng nằm giữa thân).
- `break` thoát vòng gần nhất; `continue` nhảy sang lượt kế.
- Trong `while`, đặt `continue` **trước** lệnh cập nhật biến đếm là bẫy vòng lặp vô hạn.

```python
fn main():
    var i = 0
    while i < 6:
        i += 1
        if i == 2:
            continue
        if i == 4:
            break
        print(i)
```

## 4. Lồng nhau: không nhãn, dùng cờ

`break`/`continue` chỉ tác dụng lên vòng **trong cùng**. ViScript **không có nhãn**
(`break ngoai`/`scope ngoai:` là `VS0201`). Muốn thoát nhiều tầng, đặt cờ `var` rồi kiểm ở
tầng ngoài.

```python
fn main():
    var dung = false
    for i in 0..3:
        for j in 0..3:
            if j == 1:
                dung = true
                break
            print("{i},{j}")
        if dung:
            break
```

## 5. Sửa list trong `for`: duyệt snapshot

`for x in xs` chụp **snapshot** lúc bắt đầu. `xs.push(...)` trong thân không làm vòng chạy dài
thêm, nhưng thay đổi vẫn tích luỹ vào list gốc.

```python
fn main():
    var xs = [1, 2, 3]
    for x in xs:
        xs.push(99)
        print(x)
    print(xs)
```

## 6. Duyệt giảm hoặc bước nhảy: dùng `while`

Range không có bước và không tự đảo, nên đếm ngược/bước 2 viết bằng `while`.

```python
fn main():
    for i in 3..0:
        print(i)
    var i = 0
    while i < 6:
        print(i)
        i += 2
```

## 7. `if`/`match`/`return` trong vòng

- `if`/`elif`/`else` và `match` chạy bình thường trong thân vòng; `match` trên `int` cần `_`.
- `return` thoát **cả hàm** ngay lập tức (kể cả đang ở trong vòng).
- Trong `test fn`, `return` thoát test ngay và test vẫn xanh nếu chưa assert sai.
- Không có `for … else`; muốn biết “tìm thấy hay không”, dùng biến cờ.

| Nhu cầu | Viết |
|---|---|
| Đếm `0..n` | `for i in 0..n` |
| Đếm `0..=n` | `for i in 0..=n` |
| Duyệt list | `for x in xs` |
| Duyệt map | `for (k, v) in m` |
| Lặp tới điều kiện | `while đk:` |
| Thoát giữa thân | `loop:` + `break` |
| Thoát nhiều tầng | cờ `var` + `if cờ: break` |
| Bước nhảy/đếm ngược | `while` tự cập nhật |

Bẫy thường gặp:

- **`0..n` không gồm `n`** — đừng viết `<=` thừa; `0..=n` mới gồm.
- **Range giảm rỗng**, không có bước — dùng `while`.
- **`break` không có nhãn** — chỉ thoát vòng trong; dùng cờ cho nhiều tầng.
- **`continue` trước khi tăng biến** trong `while` ⇒ vòng vô hạn.
- **`for` duyệt snapshot** — sửa list trong vòng không đổi số lượt; thay đổi vẫn tích luỹ.
- **Map theo thứ tự chèn**, không sắp khoá; `e[0]` trên tuple là `VS0412` — dùng `(k, v)`.
- **Biến vòng là `let`** — gán lại `VS0413`; không dùng được ngoài vòng (`VS0301`).
- **Không có `for … else`**; cú pháp một dòng `if c: a; b` là `VS0201` — viết khối nhiều dòng.
- **`in`/`not in` có thật** (`ST-821`) cho `list`/`set`/`map`/`str`/`range`; riêng `is` kiểu
  Python vẫn không có — so `None` bằng `==` hoặc `match`/`??`. `not x in xs` đọc là
  `not (x in xs)`; không kết hợp chuỗi (`1 in xs in ys` ⇒ `VS0201`); mã lỗi theo phía sai:
  vế trái sai kiểu `VS0412`, vế phải `int` `VS0414`, range float `VS0416`.
