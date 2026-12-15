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
- `+ - *` và **so sánh** trộn `int`/`float` **được phép**, kết quả `float` (`1 + 1.0 == 2.0`);
  chỉ `//`/`%` đòi **cả hai** `int` (`1.5 % 2.0` ⇒ `VS0414`).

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
use std/math
use std/str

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
`pow(10.0, 400.0)` là `inf` (không trap). `abs/min/max/pow` **chỉ nhận `float`** —
`math.pow(2, 10)` là `VS0412` **kèm gợi ý**; luỹ thừa `int` dùng toán tử `2**10`.

```python
use std/math

fn main():
    print(math.is_prime(97))
    print(math.is_prime(1))
    print(math.gcd(12, 18))
    print(math.lcm(4, 6))
    print(math.clamp_int(130, 0, 120))
    print(math.sqrt(9.0))
    print(math.pow(2.0, 10.0))
```

**NaN/inf không có literal**: `1e999` là `VS0104` (tràn, không lặng lẽ thành `inf`); dùng hằng
`float.nan`/`float.inf`, hoặc sinh qua `math.sqrt(-1.0)`/`math.pow(10.0, 400.0)` (không trap).

## 5. Thống kê: `list.mean`, `list.stdev`

`list.mean`/`median`/`stdev`/`sum_float` nhận **`list[float]`** và trả `Option[float]`
(riêng `sum_float` trả `float`); `stdev` là **độ lệch chuẩn dân số** (chia `n`, không phải
`n-1`). `list[int]` bị `VS0412` kèm gợi ý — đổi bằng **method** `xs.map(x => float(x))` (không có
`list.map(xs, …)` — `VS0301`). Khoảng tin cậy 95% xấp xỉ `mean ± 1.96·stdev/√n`.

```python
use std/list
use std/math
use std/str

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
`str.parse_float` nhận `+1.5`, `.5`, `5.`, `1e-3`; chối `"inf"`/`"nan"`/`"1e400"` (non-finite),
`"1,5"`, khoảng trắng và chuỗi rỗng; bản `_or` trả mặc định. `float(str)`/`int(str)` là
`VS0412` — chuỗi phải qua `parse_*`.
Dữ liệu người dùng thường có khoảng trắng/dấu phẩy — `trim` và thay dấu trước khi parse.

```python
use std/str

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
- **`//`/`%` với số âm** (làm tròn xuống): `-7 // 2 = -4`, `-7 % 2 = 1`, `7 % -2 = -1`.
- **`1.5 % 2.0` bị `VS0414`** — `%`/`//` chỉ cho `int`; `check` gợi ý `math.floor(a / b)` (cho `//`)
  và `a - math.floor(a / b) * b` (cho `%`).
- **`int(float)` cắt về 0** (`2.9 → 2`, `-2.9 → -2`), khác `math.round` (nửa ra xa 0);
  `int(NaN/±inf/1e30)` trap `VS0507`.
- **`print` không phân biệt `int`/`float`**: `2.0` in `2`, `-0.0` in `-0`; `float` mất
  chính xác trên `2^53` (`float(9007199254740993)` thành `...992`).
- **`NaN`**: `NaN == NaN` là `false`, nhưng `NaN < 1.0` **trap `VS0501`**; `math.min/max(NaN, x)`
  trả `x`, `list.min_float` trả `None`, còn `list.min` trap.
- **`2**-1` trap `VS0501`** (mũ âm); `2**63` tràn `VS0507`.
- **`list.sum_by` khoá phải `int`**; khoá `float` bị chối tại `check` (`VS0412`) — dùng
  `list.sum_float(xs.map(x => f(x)))` hoặc `sum_by` với khoá `int`.

## 8. `size`: byte nguyên, chỉ làm tròn khi in

- `size` lưu **số byte nguyên** (`i64`), không lưu số thực. `kb` = 1000, `kib` = 1024
  (chỉ thang **literal**); hiển thị luôn theo thang thập phân `b kb mb gb tb`.
- Mọi phép `+ - * / %` trên `size` làm trên byte nguyên — **không làm tròn từng bước**.
  Chỉ lúc `print`/`show` mới in tối đa 2 chữ số lẻ (làm tròn nửa lên bằng số nguyên), nên
  cộng nhiều số hạng vẫn chính xác đến byte; sai số chỉ ở lần in cuối, không tích lũy.
- `1kib + 1kb = 2024b` in `2.02kb`; `1kb + 1kb = 2000b` in `2kb`. So sánh/`==` cũng trên
  byte gốc (`1kib == 1024b`). Trộn `size` với `int` là `VS0414`; tràn `i64` trap `VS0507`,
  chia 0 trap `VS0502`.

```python
fn main():
    let tong = 1kib + 1kb + 500b
    print(tong)                  # 2.52kb (2524 byte)
    print(tong == 2524b)         # true — so trên byte gốc
    let nho = 999b + 1b
    print(nho)                   # 1kb
    print(1kb * 1000 == 1mb)     # true — 1.000.000 byte chính xác
```

> Bẫy hiển thị: `999995b` in `1000kb` (không tự nhảy lên `1mb`); con số trên màn hình đã
> làm tròn, còn giá trị trong biến vẫn nguyên từng byte.

## 9. Bảng tra 44 hàm `std.math`

Hàm **float** nhận/trả `float` (dùng `2.0`, không dùng `2`), **không trap** với NaN/inf; bản
`*_int` nhận/trả `int`. Muốn luỹ thừa `int` dùng toán tử `2**10`, không dùng `math.pow`.

**Cơ bản / luỹ thừa / log:**

| Hàm | Nghĩa | Ghi chú |
|---|---|---|
| `abs(x)` | trị tuyệt đối | `abs(NaN)=NaN` |
| `sqrt(x)` | căn bậc hai | `x<0` ⇒ `NaN` |
| `cbrt(x)` | căn bậc ba | nhận số âm; `cbrt(-0.0)=-0.0` |
| `pow(x, y)` | `x^y` | chỉ float; `pow(10.0,400.0)=inf` |
| `exp(x)` / `exp2(x)` | `e^x` / `2^x` | `exp2(1024)=inf` |
| `ln(x)` / `log2(x)` / `log10(x)` | log tự nhiên / 2 / 10 | `x<0` ⇒ `NaN`, `x=0` ⇒ `-inf` |
| `hypot(x, y)` | `sqrt(x²+y²)` | chống tràn/underflow |

**Lượng giác / hyperbolic:**

| Hàm | Nghĩa | Ghi chú |
|---|---|---|
| `sin` `cos` `tan` | lượng giác | nhận radian |
| `asin` `acos` `atan` | ngược lượng giác | miền `[-1,1]`; ngoài miền ⇒ `NaN` |
| `atan2(y, x)` | góc theo góc phần tư | **y trước**, như C/Rust |
| `sinh` `cosh` `tanh` | hyperbolic | `tanh(±inf)=±1` |
| `asinh` `acosh` `atanh` | hyperbolic ngược | `acosh(x<1)=NaN`; `atanh(±1)=±inf` |

**Làm tròn / so sánh / kẹp:**

| Hàm | Nghĩa | Ghi chú |
|---|---|---|
| `floor(x)` / `ceil(x)` | sàn / trần | trả `float` |
| `trunc(x)` | bỏ phần lẻ về 0 | `trunc(-1.9)=-1.0` |
| `round(x)` | làm tròn | nửa ra **xa 0**: `2.5→3`, `-2.5→-3` |
| `min(x,y)` / `max(x,y)` | nhỏ/lớn hơn | float |
| `clamp(x, lo, hi)` | kẹp vào `[lo,hi]` | `lo>hi` ⇒ kẹp theo `lo` trước, không panic |
| `signum(x)` | dấu | giữ `±0.0`; `NaN→NaN` |

**Int / số học rời rạc:**

| Hàm | Nghĩa | Ghi chú |
|---|---|---|
| `abs_int(n)` | trị tuyệt đối | `i64::MIN` ⇒ trap `VS0501` |
| `min_int` / `max_int` | nhỏ/lớn hơn | int |
| `clamp_int(n, lo, hi)` | kẹp | cùng chính sách `clamp` |
| `signum_int(n)` | dấu | `-1/0/1` |
| `gcd(a,b)` / `lcm(a,b)` | ước/bội chung | không âm; `lcm(0,x)=0`; tràn ⇒ `VS0507` |
| `is_prime(n)` | nguyên tố | `n<2` ⇒ `false` |

**Hằng và kiểm IEEE:**

| Hàm | Nghĩa |
|---|---|
| `pi()` / `e()` | hằng số π / e |
| `is_nan(x)` | `x` là NaN |
| `is_inf(x)` | `x` là `±inf` |
| `is_finite(x)` | hữu hạn (không NaN/inf) |
