<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý số và tiền trong ViScript

## Mục tiêu

Tài liệu này trình bày một cách có hệ thống các quy ước về kiểu số, phép toán, làm tròn, chuyển đổi và xử lý trường hợp biên trong ViScript, với trọng tâm là các bài toán thực hành liên quan đến tiền tệ và dữ liệu số. Mục tiêu là giúp người đọc lựa chọn kiểu dữ liệu phù hợp, hiểu rõ ngữ nghĩa tính toán và tránh các sai lệch thường gặp.

## Phạm vi

Nội dung áp dụng cho ViScript phiên bản 0.34.0 và tập trung vào các thành phần sau:

- Các kiểu số cơ sở: `int`, `float`, `percent` và kiểu `size`.
- Các phép toán số học, so sánh và quy tắc làm tròn liên quan.
- Các hàm chuyển đổi và định dạng trong `std/str` cùng các hàm tính toán trong `std/math`, `std/list`.
- Các tình huống biên như tràn số, chia cho 0, `NaN`/`inf` và sai khác biểu diễn số thực.

Bảng tóm tắt lựa chọn nhanh:

| Nhu cầu | Cách tiếp cận khuyến nghị |
|---|---|
| Biểu diễn tiền | Dùng `int` theo đơn vị nhỏ nhất, chỉ định dạng khi hiển thị |
| Chia lấy nguyên / lấy dư | Dùng `//` và `%` |
| Làm tròn theo ngữ nghĩa số học | Dùng `math.round` / `floor` / `ceil` / `trunc` |
| Định dạng chuỗi thập phân cố định | Dùng `str.to_fixed(f, n)` |
| Biểu diễn tỉ lệ | Dùng `percent` (ví dụ `10pct`) |
| Ước số / bội số / kiểm tra nguyên tố | Dùng `math.gcd` / `math.lcm` / `math.is_prime` |
| Trung bình / độ lệch chuẩn | Dùng `list.mean` / `list.stdev` (trả `Option`) |

## Mô hình kiểu số và đơn vị

### Số nguyên, số thực và tỉ lệ phần trăm

- `int` là số nguyên có dấu 64-bit. Khi phép toán trên `int` vượt miền biểu diễn, chương trình phát sinh lỗi bẫy tràn (`VS0507`).
- `float` là số thực dấu phẩy động theo chuẩn IEEE-754.
- `percent` biểu diễn tỉ lệ và được lưu nội bộ dưới dạng `float` (ví dụ `50pct` tương ứng `0.5`). Giá trị `percent` có thể tham gia cộng/so sánh với `float` (chẳng hạn `50pct == 0.5`) và khi in ra giữ dạng phần trăm (ví dụ `30pct`).

### Khuyến nghị biểu diễn tiền

Đối với tiền tệ, nên dùng `int` theo đơn vị nhỏ nhất (đồng, xu) để tránh sai số nhị phân của `float`. Chỉ chuyển sang `float` tại bước hiển thị, và việc làm tròn phải được thực hiện một cách tường minh theo quy tắc nghiệp vụ.

```python
fn main():
    let tong = 100000
    let nguoi = 3
    print(tong // nguoi)
    print(tong % nguoi)
    print(tong // nguoi + 1)
    print(10pct * 99999)
```

### Kiểu `size` (kích thước theo byte)

- `size` lưu số byte nguyên (`i64`), không lưu phần thập phân.
- Hậu tố thang đo chỉ áp dụng cho literal: `kb` = 1000, `kib` = 1024. Khi hiển thị, giá trị luôn được quy về thang thập phân `b`, `kb`, `mb`, `gb`, `tb`.
- Các phép `+ - * / %` trên `size` được thực hiện trên số byte nguyên, do đó không phát sinh làm tròn theo từng bước. Việc làm tròn chỉ xảy ra khi in/hiển thị (tối đa 2 chữ số lẻ, làm tròn nửa lên bằng số nguyên). Vì vậy, tổng hợp nhiều số hạng vẫn chính xác đến từng byte; sai lệch (nếu có) chỉ xuất hiện ở lần hiển thị cuối.
- So sánh/đẳng thức trên `size` cũng dựa trên số byte gốc (ví dụ `1kib == 1024b`).
- Trộn `size` với `int` trong phép toán là lỗi kiểu (`VS0414`); tràn `i64` gây bẫy `VS0507`; chia cho 0 gây bẫy `VS0502`.

```python
fn main():
    let tong = 1kib + 1kb + 500b
    print(tong)                  # 2.52kb (2524 byte)
    print(tong == 2524b)         # true — so sánh trên byte gốc
    let nho = 999b + 1b
    print(nho)                   # 1kb
    print(1kb * 1000 == 1mb)     # true — 1.000.000 byte chính xác
```

Lưu ý về hiển thị: một giá trị như `999995b` có thể được in là `1000kb` (không tự chuyển đơn vị lên `1mb`); con số hiển thị đã được làm tròn, trong khi giá trị lưu trong biến vẫn là số byte nguyên chính xác.

## Phép toán và quy tắc làm tròn

### Phép chia, chia lấy nguyên và lấy dư

- Toán tử `/` luôn trả về `float`, kể cả khi cả hai toán hạng là `int`.
- Toán tử `//` là chia lấy nguyên; `%` là phép lấy dư.
- Các phép `+ - *` và phép so sánh cho phép trộn `int`/`float`, kết quả là `float` (ví dụ `1 + 1.0 == 2.0`).
- Riêng `//` và `%` yêu cầu cả hai toán hạng đều là `int`; ví dụ `1.5 % 2.0` là lỗi kiểu (`VS0414`).

Với số âm, `//` làm tròn xuống: `-7 // 2 = -4`, `-7 % 2 = 1`, `7 % -2 = -1`.

### Làm tròn số học và định dạng chuỗi

Hai cơ chế làm tròn thường gặp có ngữ nghĩa khác nhau:

- `math.round(f)` trả về `float` và làm tròn nửa ra xa 0 (`2.5 → 3.0`, `-2.5 → -3.0`).
- `str.to_fixed(f, n)` trả về `Result[str, Error]`, với `n` trong khoảng `0..=17`, luôn dùng dấu chấm thập phân. Hàm làm tròn theo cơ chế nửa-chẵn (half-to-even) trên các trường hợp `.5` chính xác; tuy nhiên do biểu diễn nhị phân của `f64`, một giá trị như `2.675` có thể được biểu diễn nhỏ hơn `2.675` và cho kết quả `"2.67"`.

Khi cần chuỗi tiền theo quy ước dùng dấu phẩy thập phân, có thể thay dấu `.` bằng `,` sau khi gọi `to_fixed`.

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

### Phần trăm và quy tắc cắt cụt

`percent` lưu tỉ lệ dưới dạng `0.5` cho `50pct`. Phép nhân `percent * int` cắt cụt phần lẻ (không làm tròn), ví dụ `10pct * 99999 = 9999`. Với bài toán tiền, nên tính trên `int` và áp dụng quy tắc làm tròn nghiệp vụ một cách tường minh.

```python
fn main():
    print(200000 - 10pct * 200000)
    print(50pct == 0.5)
    print(50pct < 60pct)
    print(10pct + 20pct)
    print(50pct * 200)
```

### Nhóm hàm số học trong `std/math` và thống kê trong `std/list`

`std/math` cung cấp 44 hàm, bao gồm các hàm lượng giác/hyperbolic/logarit, `sqrt`/`pow`/`exp`, nhóm làm tròn `floor`/`ceil`/`trunc`/`round`, nhóm so sánh/kẹp `min`/`max`/`clamp` (cho `float`) và `min_int`/`max_int`/`clamp_int`, cùng `gcd`/`lcm`/`is_prime`, các hàm kiểm tra `is_finite`/`is_inf`/`is_nan`, và hằng `pi()`/`e()`.

Một số quy ước quan trọng:

- Các hàm số thực nhận và trả `float`. Ví dụ `sqrt(-1.0)` cho `NaN`; `pow(10.0, 400.0)` cho `inf` (không gây bẫy).
- `abs`/`min`/`max`/`pow` trong `math` chỉ nhận `float`. Gọi `math.pow(2, 10)` là lỗi kiểu (`VS0412`); với lũy thừa số nguyên, dùng toán tử `2**10`.
- `NaN` và `inf` không có literal. Biểu thức như `1e999` là lỗi tràn literal (`VS0104`, không tự biến thành `inf`). Để biểu diễn các giá trị đặc biệt, dùng `float.nan`/`float.inf` hoặc sinh ra qua phép tính như `math.sqrt(-1.0)`/`math.pow(10.0, 400.0)`.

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

Đối với thống kê danh sách:

- `list.mean`/`list.median`/`list.stdev` nhận `list[float]` và trả `Option[float]`; `list.sum_float` trả `float`.
- `list.stdev` tính độ lệch chuẩn dân số (chia cho `n`, không phải `n-1`).
- `list[int]` không được chấp nhận trực tiếp cho các hàm trên (lỗi kiểu `VS0412`). Cần chuyển đổi bằng phương thức `xs.map(x => float(x))` (không có hàm tự do `list.map(xs, ...)`).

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

## Chuyển đổi, định dạng và phân tích chuỗi

### Phân tích chuỗi sang số

`std/str` cung cấp các hàm phân tích chuỗi số với quy tắc cú pháp chặt:

- `str.parse_int` chỉ nhận dạng số nguyên hợp lệ (cho phép dấu `+`), không chấp nhận khoảng trắng hay dấu phẩy phân tách hàng nghìn; khi tràn miền `int` kết quả là `None`.
- `str.parse_float` chấp nhận các dạng như `+1.5`, `.5`, `5.`, `1e-3`; nhưng từ chối các giá trị không hữu hạn như `"inf"`, `"nan"`, `"1e400"`, cũng như `"1,5"`, khoảng trắng và chuỗi rỗng. Biến thể `str.parse_float_or` trả giá trị mặc định khi phân tích thất bại.
- Biến thể `str.parse_int_or` cũng trả giá trị mặc định khi phân tích thất bại.
- Chuyển đổi trực tiếp `float(str)` hoặc `int(str)` là lỗi kiểu (`VS0412`); chuỗi cần được xử lý qua họ hàm `parse_*`.

Với dữ liệu do người dùng nhập, nên chuẩn hóa trước (ví dụ `trim` khoảng trắng, thay dấu phân tách thập phân phù hợp) rồi mới phân tích.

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

### Định dạng số thực

`str.to_fixed(f, n)` được dùng khi cần biểu diễn số thực với số chữ số thập phân cố định. Hàm trả `Result[str, Error]`:

- `n` phải nằm trong `0..=17`; ngoài miền này hàm trả lỗi dữ liệu (không gây bẫy).
- Dấu thập phân luôn là dấu chấm (`.`).
- Với các giá trị đặc biệt, biểu diễn chuỗi tuân theo định dạng của thời gian chạy (ví dụ `NaN`, `inf`, `-inf`).

### Ép kiểu giữa `int` và `float`

- `int(float)` cắt phần thập phân về 0 (`2.9 → 2`, `-2.9 → -2`), khác với `math.round` (làm tròn nửa ra xa 0).
- `int(NaN)`, `int(+inf)`, `int(-inf)` hoặc giá trị nằm ngoài miền biểu diễn của `int` sẽ gây bẫy `VS0507`.

## Trường hợp biên và lỗi thường gặp

### Sai số biểu diễn và so sánh số thực

- `0.1 + 0.2` cho kết quả `0.30000000000000004` do biểu diễn nhị phân của `float`. Không nên so sánh bằng `==` giữa các số thực; thay vào đó dùng ngưỡng sai số (epsilon) hoặc chuyển bài toán về số nguyên.
- `math.round` và `str.to_fixed` có thể cho kết quả khác nhau ở biên làm tròn (ví dụ `2.5` và trường hợp như `2.675` chịu ảnh hưởng biểu diễn nhị phân). Cần chọn quy tắc phù hợp với ngữ cảnh (kế toán, thống kê, hiển thị).

### Tràn số, chia cho 0 và giá trị không hữu hạn

- Phép toán trên `int` tràn miền gây bẫy `VS0507` (bao gồm `+`, `**`, `lcm`, `abs_int(i64::MIN)`). Literal số nguyên tràn là lỗi `VS0104`.
- `float` khi tràn có thể cho `inf` hoặc `NaN` mà không gây bẫy.
- `int / 0` gây bẫy `VS0502`, trong khi `float / 0.0` cho `inf` hoặc `NaN` theo ngữ nghĩa IEEE-754.
- `NaN` không có literal; `1e999` bị từ chối ở mức literal (`VS0104`). Có thể dùng `float.nan`/`float.inf` hoặc tạo ra từ phép tính.

### Ngữ nghĩa của `NaN`

- `NaN == NaN` cho kết quả `false`.
- So sánh thứ tự có tham gia `NaN` có thể gây bẫy (`NaN < 1.0` gây `VS0501`).
- `math.min`/`math.max` với `NaN` có thể trả về toán hạng còn lại (ví dụ `math.min(NaN, x)` trả `x` theo quan sát trong tài liệu nguồn); `list.min_float` có thể trả `None`, trong khi `list.min` có thể gây bẫy. Cần kiểm tra bằng `math.is_nan`/`math.is_finite` trước khi xử lý.

### Một số bẫy khác

- `percent * int` cắt cụt phần lẻ; với VAT/chiết khấu cần quy tắc xử lý phần lẻ rõ ràng.
- `//` và `%` chỉ áp dụng cho `int`; khi dùng với `float` sẽ bị `VS0414`.
- `2**-1` gây bẫy `VS0501` (mũ âm); `2**63` tràn `VS0507`.
- `print` không phân biệt đầy đủ hình thức `int`/`float`: `2.0` có thể in là `2`, `-0.0` in là `-0`; `float` mất độ chính xác nguyên khi vượt `2^53` (ví dụ `float(9007199254740993)` cho giá trị xấp xỉ).
- `list.sum_by` yêu cầu khóa tổng hợp là `int`; khóa `float` bị từ chối ở pha kiểm tra (`VS0412`). Có thể dùng `list.sum_float(xs.map(x => f(x)))` hoặc thiết kế khóa `int`.

## Tham chiếu

### Hàm trong `std/math` (44 hàm)

Các hàm số thực nhận/trả `float` (ví dụ dùng `2.0`, không dùng `2`) và không gây bẫy với `NaN`/`inf` theo ngữ nghĩa IEEE-754; các biến thể `*_int` nhận/trả `int`. Với lũy thừa số nguyên, dùng toán tử `2**10` thay vì `math.pow`.

**Cơ bản, lũy thừa, logarit:**

| Hàm | Ý nghĩa | Ghi chú |
|---|---|---|
| `abs(x)` | Giá trị tuyệt đối | `abs(NaN)=NaN` |
| `sqrt(x)` | Căn bậc hai | `x < 0` cho `NaN` |
| `cbrt(x)` | Căn bậc ba | Nhận số âm; `cbrt(-0.0) = -0.0` |
| `pow(x, y)` | Lũy thừa `x^y` | Chỉ dùng cho `float`; `pow(10.0, 400.0) = inf` |
| `exp(x)` / `exp2(x)` | `e^x` / `2^x` | `exp2(1024) = inf` |
| `ln(x)` / `log2(x)` / `log10(x)` | Logarit tự nhiên / cơ số 2 / cơ số 10 | `x < 0` cho `NaN`; `x = 0` cho `-inf` |
| `hypot(x, y)` | `sqrt(x^2 + y^2)` | Giảm nguy cơ tràn/underflow |

**Lượng giác và hyperbolic:**

| Hàm | Ý nghĩa | Ghi chú |
|---|---|---|
| `sin` `cos` `tan` | Hàm lượng giác | Tham số theo radian |
| `asin` `acos` `atan` | Hàm lượng giác ngược | Miền hợp lệ `[-1, 1]`; ngoài miền cho `NaN` |
| `atan2(y, x)` | Góc theo góc phần tư | Thứ tự tham số là `y` trước, `x` sau |
| `sinh` `cosh` `tanh` | Hàm hyperbolic | `tanh(±inf) = ±1` |
| `asinh` `acosh` `atanh` | Hàm hyperbolic ngược | `acosh(x < 1) = NaN`; `atanh(±1) = ±inf` |

**Làm tròn, so sánh, kẹp miền:**

| Hàm | Ý nghĩa | Ghi chú |
|---|---|---|
| `floor(x)` / `ceil(x)` | Làm tròn xuống / lên | Trả `float` |
| `trunc(x)` | Cắt phần lẻ về 0 | `trunc(-1.9) = -1.0` |
| `round(x)` | Làm tròn | Nửa ra xa 0: `2.5 → 3`, `-2.5 → -3` |
| `min(x, y)` / `max(x, y)` | Giá trị nhỏ/lớn hơn | Cho `float` |
| `clamp(x, lo, hi)` | Kẹp vào `[lo, hi]` | Nếu `lo > hi`, hàm kẹp theo `lo` trước (không gây panic) |
| `signum(x)` | Dấu của số | Giữ `±0.0`; `NaN → NaN` |

**Số nguyên và số học rời rạc:**

| Hàm | Ý nghĩa | Ghi chú |
|---|---|---|
| `abs_int(n)` | Giá trị tuyệt đối | `i64::MIN` gây bẫy `VS0507` |
| `min_int` / `max_int` | Giá trị nhỏ/lớn hơn | Cho `int` |
| `clamp_int(n, lo, hi)` | Kẹp giá trị | Cùng quy ước với `clamp` |
| `signum_int(n)` | Dấu của số | Trả `-1`, `0` hoặc `1` |
| `gcd(a, b)` / `lcm(a, b)` | Ước chung lớn nhất / bội chung nhỏ nhất | Kết quả không âm; `lcm(0, x) = 0`; tràn gây `VS0507` |
| `is_prime(n)` | Kiểm tra nguyên tố | `n < 2` cho `false` |

**Hằng số và kiểm tra IEEE-754:**

| Hàm | Ý nghĩa |
|---|---|
| `pi()` / `e()` | Hằng số π và e |
| `is_nan(x)` | Kiểm tra `NaN` |
| `is_inf(x)` | Kiểm tra `±inf` |
| `is_finite(x)` | Kiểm tra giá trị hữu hạn (không phải `NaN`/`inf`) |

### Mô-đun và tài liệu liên quan

- `std/math`: các hàm toán học cho `float`/`int` và kiểm tra trạng thái IEEE-754.
- `std/str`: phân tích chuỗi (`parse_int`, `parse_float`, các biến thể `*_or`) và định dạng (`to_fixed`).
- `std/list`: các phép tổng hợp thống kê như `mean`, `median`, `stdev`, `sum_float`.
- Tài liệu liên quan trong kho mã: `docs/SPEC-lex.md` (đặc tả từ vựng/ngữ nghĩa mức ngôn ngữ), `docs/xu-ly-json.md`, `docs/xu-ly-tep.md`, `docs/xu-ly-loi.md`.
