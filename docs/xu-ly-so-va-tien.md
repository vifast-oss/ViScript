<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý số và tiền thực hành

`int` là số nguyên 64-bit (tràn ⇒ **trap** `VS0507`), `float` là IEEE-754, `percent` là tỉ lệ
lưu dạng `float` (`50pct` = 0.5). Trang này chốt cách chọn kiểu cho tiền, làm tròn, chia dư,
phần trăm, parse chuỗi và các bẫy `NaN`/tràn.

## 1. Chọn kiểu: tiền dùng `int`

- **Tiền** nên lưu `int` theo đơn vị nhỏ (đồng/xu) để tránh sai số nhị phân; chỉ đổi sang
  `float` khi hiển thị và làm tròn tường minh.
- `float` cho đo lường/thống kê; `percent` cho tỉ lệ (`10pct`, `50pct`).
- `/` **luôn** trả `float` (kể cả `int / int`); `//` là chia lấy nguyên, `%` là dư.

```python
fn main():
    let tong = 100000
    let nguoi = 3
    print(tong // nguoi)
    print(tong % nguoi)
    print(tong // nguoi + 1)
    print(10pct * 99999)
```

## 2. Làm tròn: `math.round` khác `str.to_fixed`

- `math.round(f)` trả `float`, làm tròn **nửa ra xa 0** (`2.5 → 3`, `-2.5 → -3`).
- `str.to_fixed(f, n)` trả `Result[str, Error]`, `n ∈ 0..=17`, luôn dùng dấu **chấm**, làm
  tròn **nửa-chẵn** với ca đúng `.5`; còn `2.675` thực tế nhỏ hơn `2.675` trong nhị phân nên
  ra `"2.67"` (không phải `2.68`).
- Muốn chuỗi tiền theo kiểu Việt Nam, thay `.` bằng `,` sau `to_fixed`.

```python
use std.math
use std.str

fn main():
    print(math.round(2.5))
    print(math.round(-2.5))
    for (x, n) in [(2.5, 0), (3.5, 0), (2.675, 2), (12.3456, 2)]:
        match str.to_fixed(x, n):
            Ok(s): print(s)
            Err(e): print(e.message)
```

## 3. Phần trăm và cắt cụt

`50pct` lưu 0.5; cộng/so sánh được với `float` (`50pct == 0.5`), in ra dạng `30pct`.
`percent * int` **cắt cụt** phần lẻ, không làm tròn: `10pct * 99999 = 9999`. Với tiền, hãy
tính bằng `int` rồi làm tròn theo quy tắc của bạn.

```python
fn main():
    print(200000 - 10pct * 200000)
    print(50pct == 0.5)
    print(50pct < 60pct)
    print(10pct + 20pct)
    print(50pct * 200)
```

## 4. `math.*`: float và bản `*_int`

`math` có 44 hàm: lượng giác/hyperbolic/log, `sqrt/pow/exp`, `floor/ceil/trunc/round`,
`min/max/clamp` (float) và `min_int/max_int/clamp_int`, `gcd/lcm/is_prime`,
`is_finite/is_inf/is_nan`, hằng `pi()/e()`. Hàm float trả `float`; `sqrt(-1)` là `NaN`,
`pow(10.0, 400.0)` là `inf` (không trap).

```python
use std.math

fn main():
    print(math.is_prime(97))
    print(math.is_prime(1))
    print(math.gcd(12, 18))
    print(math.lcm(4, 6))
    print(math.clamp_int(130, 0, 120))
    print(math.sqrt(9.0))
    print(math.pow(2.0, 10.0))
```

## 5. Thống kê: `list.mean`, `list.stdev`

`list.mean`/`stdev` nhận `list[float]` và trả `Option[float]`; `stdev` là **độ lệch chuẩn
dân số** (chia `n`, không phải `n-1`). Khoảng tin cậy 95% xấp xỉ `mean ± 1.96·stdev/√n`.

```python
use std.list
use std.math
use std.str

fn main():
    let xs = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]
    let m = list.mean(xs) ?? 0.0
    let sd = list.stdev(xs) ?? 0.0
    let bien = 1.96 * sd / math.sqrt(8.0)
    match str.to_fixed(m - bien, 4):
        Ok(s): print(s)
        Err(e): print(e.message)
    match str.to_fixed(m + bien, 4):
        Ok(s): print(s)
        Err(e): print(e.message)
```

## 6. Parse chuỗi số

`str.parse_int` chặt: nhận dấu `+`, **không** nhận khoảng trắng hay dấu phẩy, tràn ⇒ `None`.
`str.parse_float` chối `"inf"`/`"1e400"` (non-finite) và `"1,5"`; bản `_or` trả mặc định.
Dữ liệu người dùng thường có khoảng trắng/dấu phẩy — `trim` và thay dấu trước khi parse.

```python
use std.str

fn main():
    print(str.parse_int("+42"))
    print(str.parse_int("9223372036854775808"))
    print(str.parse_float("1e3"))
    print(str.parse_float("inf"))
    print(str.parse_float("1,5"))
    print(str.parse_int_or("x", 0))
    print(str.parse_int(str.trim("  42  ")))
```

## 7. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Tiền | `int` đơn vị nhỏ + làm tròn tường minh |
| Chia nguyên/dư | `//`, `%` |
| Làm tròn số học | `math.round/floor/ceil/trunc` (float) |
| Chuỗi thập phân cố định | `str.to_fixed(f, n)` |
| Tỉ lệ | `percent` (`10pct`) |
| Nguyên tố/gcd/lcm | `math.is_prime/gcd/lcm` |
| Trung bình/độ lệch | `list.mean`/`list.stdev` (trả `Option`) |

Bẫy thường gặp:

- **`0.1 + 0.2 = 0.30000000000000004`** — đừng so float bằng `==`; dùng epsilon hoặc `int`.
- **`math.round` ≠ `str.to_fixed`** ở đúng nửa (`2.5` vs `2.675`); chọn theo quy tắc kế toán.
- **`percent * int` cắt cụt** — VAT/chiết khấu phải xử lý phần lẻ tường minh.
- **`int` tràn trap `VS0507`** (`+`, `**`, `lcm`, `abs_int(i64::MIN)`); literal tràn là
  `VS0104`; `float` tràn thành `inf`/`NaN` không trap.
- **`int / 0` trap `VS0502`**, còn `float / 0.0` thành `inf`/`NaN`.
- **`NaN == NaN` là `false`**; dùng `math.is_nan`/`is_finite`, và cẩn thận `min/max` với `NaN`.
- **`//`/`%` với số âm**: `-7 // 2 = -4`, `-7 % 2 = 1`, `7 % -2 = -1`.
- **`1.5 % 2.0` bị `VS0414`** — `%` chỉ cho `int`; dùng `math` cho float.
