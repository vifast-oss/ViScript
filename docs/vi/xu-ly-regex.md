<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý biểu thức chính quy

Tài liệu này mô tả cách sử dụng mô-đun `std/regex` trong ViScript v0.33.0 để tìm kiếm, trích xuất, thay thế và tách chuỗi bằng biểu thức chính quy.

## Mục tiêu

- Cung cấp một khung tham chiếu có hệ thống cho các thao tác biểu thức chính quy trong ViScript.
- Làm rõ mô hình khớp, quy ước tham số, dạng kết quả và các giới hạn cần lưu ý khi dùng `std/regex`.
- Minh họa các tình huống xử lý văn bản phổ biến bằng ví dụ có thể chạy trực tiếp với thư viện chuẩn.

## Phạm vi

Tài liệu tập trung vào mô-đun `std/regex` của thư viện chuẩn. Các nội dung được đề cập gồm:

- kiểm tra tính hợp lệ của mẫu;
- kiểm tra khớp và tìm kiếm đoạn khớp;
- trích xuất nhóm bắt;
- thay thế theo mẫu;
- tách chuỗi theo mẫu;
- thoát ký tự đặc biệt để dùng chuỗi như mẫu literal.

Tài liệu không bao gồm các cú pháp không được `std/regex` hỗ trợ (chẳng hạn lookaround hoặc tham chiếu ngược trong mẫu). Các thao tác chuỗi không dựa trên biểu thức chính quy nên sử dụng `std/str`.

## Cú pháp và mô hình khớp

`std/regex` sử dụng động cơ `regex-lite`. Động cơ này có thời gian khớp tuyến tính theo kích thước mẫu và chuỗi đầu vào (`O(m·n)`), do đó tránh được hiện tượng backtracking thảm họa thường gặp ở một số triển khai khác.

### Quy ước gọi hàm

- Với các hàm nhận mẫu và chuỗi, đối số **mẫu** đứng trước, đối số **chuỗi đầu vào** đứng sau.
- Khi mẫu có cú pháp không hợp lệ, các hàm thực thi khớp/trích xuất/thay thế/tách trả về `Err` mang thông tin lỗi dữ liệu. Ngoại lệ: `regex.is_valid(mẫu)` chỉ trả `bool`.
- Mẫu được biên dịch lại ở mỗi lần gọi. Do đó, trong vòng lặp lớn, chi phí biên dịch vẫn phát sinh cho từng lời gọi.

### Cú pháp mẫu được hỗ trợ

`regex-lite` hỗ trợ tập con cú pháp biểu thức chính quy phổ biến. Trong ViScript v0.33.0, cần lưu ý các điểm sau:

- **Không hỗ trợ** lookaround (`(?=...)`, `(?!...)`, `(?<=...)`, `(?<!...)`) và backreference trong mẫu (ví dụ `\1`).
- **Cờ chỉ đặt dạng inline** ở đầu mẫu: `(?i)` không phân biệt hoa/thường ASCII, `(?m)` để `^` và `$` khớp theo từng dòng, `(?s)` để `.` khớp cả ký tự xuống dòng, `(?x)` bỏ qua khoảng trắng và cho phép chú thích trong mẫu. Không có tham số cờ riêng ở lời gọi hàm.
- **Lớp ký tự viết tắt theo ASCII**: `\d`, `\s`, `\w`, `\b` chỉ áp dụng cho phạm vi ASCII.
- **Neo chuỗi**: mặc định `^` và `$` neo đầu/cuối chuỗi; khi bật `(?m)`, chúng neo theo ranh giới dòng.

Khuyến nghị dùng chuỗi thô `r"..."` cho mẫu để tránh phải thoát ngược kép trong chuỗi thường. Với chuỗi thay thế có dạng `${ten}`, cũng nên dùng chuỗi thô để tránh bị hiểu nhầm là nội suy chuỗi.

## API tìm, nhóm, thay thế và tách

### Kiểm tra mẫu và thoát ký tự

| Hàm | Kết quả | Ghi chú |
|---|---|---|
| `regex.is_valid(mẫu)` | `bool` | Chỉ kiểm tra cú pháp mẫu, không thực hiện khớp. |
| `regex.escape(s)` | `str` | Biến chuỗi thành mẫu literal bằng cách thoát các ký tự đặc biệt. |

### Kiểm tra khớp và tìm đoạn khớp

| Hàm | Khi có kết quả | Khi không khớp |
|---|---|---|
| `regex.is_match(mẫu, s)` | `Ok(true)` | `Ok(false)` |
| `regex.find(mẫu, s)` | `Ok(Some(đoạn))` | `Ok(None)` |
| `regex.find_all(mẫu, s)` | `Ok([đoạn_1, ...])` | `Ok([])` |

`find` trả về đoạn khớp đầu tiên. `find_all` trả về các đoạn khớp không chồng lấn theo thứ tự xuất hiện.

### Trích xuất nhóm bắt

| Hàm | Khi có kết quả | Khi không khớp / không có nhóm |
|---|---|---|
| `regex.captures(mẫu, s)` | `Ok([g0, g1, ...])` | `Ok([])` |
| `regex.captures_all(mẫu, s)` | `Ok([[...], ...])` | `Ok([])` |
| `regex.group(mẫu, s, i)` | `Ok(Some(nhóm_i))` | `Ok(None)` |

Quy ước của `captures`:

- phần tử `0` là toàn bộ đoạn khớp;
- các phần tử tiếp theo tương ứng với nhóm bắt theo thứ tự;
- nhóm có mặt trong mẫu nhưng không tham gia vào lần khớp (thường do lượng từ `?`) có giá trị `None`.

`group(mẫu, s, i)` lấy trực tiếp một nhóm theo chỉ số. Chỉ số `0` là toàn bộ đoạn khớp. Chỉ số âm là lỗi dữ liệu và trả `Err` (không gây dừng chương trình).

### Thay thế và tách chuỗi

| Hàm | Kết quả | Ghi chú |
|---|---|---|
| `regex.replace_first(mẫu, s, thay)` | `Ok(chuỗi_mới)` | Chỉ thay lần khớp đầu tiên; nếu không khớp thì giữ nguyên chuỗi. |
| `regex.replace_all(mẫu, s, thay)` | `Ok(chuỗi_mới)` | Thay mọi lần khớp không chồng lấn; nếu không khớp thì giữ nguyên chuỗi. |
| `regex.split(mẫu, s)` | `Ok([phần_1, ...])` | Cắt theo mọi lần khớp; giữ cả đoạn rỗng ở biên; nếu không khớp thì trả danh sách chứa nguyên chuỗi. |

Trong chuỗi thay thế:

- dùng `$1`, `$2`, ... hoặc `${ten}` để chèn nhóm bắt;
- dùng `$$` để biểu diễn ký tự `$` literal;
- cú pháp `\1` không phải cú pháp thay thế của `std/regex`;
- chuỗi thay thế được hiểu theo quy tắc mở rộng nhóm bắt, không được hiểu là một biểu thức chính quy.

## Ví dụ thực hành

### Kiểm tra định dạng đầu vào

Ví dụ sau kiểm tra số điện thoại Việt Nam dạng 10 chữ số bắt đầu bằng `0`, đồng thời minh họa sự khác nhau giữa `is_match` và `find`.

```python
use std/regex

fn la_sdt_vn(s: str) -> bool:
    match regex.is_match(r"^0\d{9}$", s):
        Ok(b): b
        Err(_): false

fn main():
    print(la_sdt_vn("0901234567"))
    print(la_sdt_vn("090123456"))
    print(regex.find(r"\d{10}", "An 0901234567, Bình 0912345678"))
    print(regex.find(r"\d{10}", "không có số"))
```

### Trích xuất nhóm bắt

`captures` phù hợp khi cần lấy nhiều nhóm trong cùng một lần khớp. `group` phù hợp khi chỉ quan tâm một nhóm cụ thể.

```python
use std/regex

fn main():
    let dong = "2026-12-12 ERROR mất kết nối"
    match regex.captures(r"(\d{4}-\d{2}-\d{2}) (\w+) (.+)", dong):
        Ok(c):
            print(c.len())
            print(c[1])
            print(c[2])
        Err(e): print(e.message)
    print(regex.group(r"(\d{4})-(\d{2})-(\d{2})", dong, 2))
    print(regex.captures(r"không-khớp", dong))
```

### Tìm nhiều đoạn khớp và thay thế

Ví dụ dưới đây cho thấy `find_all`, `replace_first`, `replace_all`, và cách dùng nhóm đánh số hoặc nhóm đặt tên trong chuỗi thay thế.

```python
use std/regex

fn main():
    let s = "An: 0901234567, Bình: 0912345678"
    print(regex.find_all(r"\d{10}", s))
    print(regex.replace_all(r"(\w+): (\d{10})", s, "$1 -> $2"))
    print(regex.replace_first(r"\d{10}", s, "[SĐT]"))
    print(regex.replace_all(r"(?P<ten>\w+): (?P<sdt>\d{10})", s, r"${ten}/${sdt}"))
```

### Tách chuỗi, thoát ký tự và kiểm tra cú pháp mẫu

`split` cắt chuỗi theo mẫu; `escape` hữu ích khi mẫu được tạo từ dữ liệu người dùng; `is_valid` cho phép kiểm tra trước khi thực thi.

```python
use std/regex

fn main():
    print(regex.split(r",\s*", "a, b,c"))
    print(regex.escape("a.b*c"))
    print(regex.is_valid(r"\d{4}-\d{2}"))
    print(regex.is_valid("["))
    match regex.find("[", "abc"):
        Ok(_): print("không thể tới đây")
        Err(e): print("mẫu hỏng: " + e.message)
```

### Cờ inline và giới hạn của lớp ASCII

```python
use std/regex

fn main():
    print(regex.is_match(r"(?i)^xin chao$", "XIN CHAO"))
    print(regex.find_all(r"(?i)error|warning", "Error WARNING error"))
    print(regex.find_all(r"\w+", "café noir"))
```

Trong ví dụ cuối, `\w+` không nhận ký tự `é` vì lớp `\w` của `std/regex` chỉ bao phủ ASCII.

## Trường hợp biên và giới hạn

### Dạng kết quả khi không khớp

- `is_match` trả `Ok(false)`.
- `find` và `group` trả `Ok(None)`.
- `captures` trả `Ok([])` (danh sách rỗng), không phải `None`.
- `find_all` và `captures_all` trả `Ok([])`.
- `split` trả `Ok([s])` khi không có lần khớp nào.
- `replace_first` và `replace_all` trả `Ok(s)` khi không có lần khớp nào.

### Nhóm bắt và chỉ số nhóm

- Nhóm `0` là toàn bộ đoạn khớp.
- Nhóm không tham gia vào lần khớp có giá trị `None`.
- Với `group`, chỉ số âm là lỗi dữ liệu (`Err`); chỉ số vượt quá số nhóm hiện có cho kết quả `Ok(None)`.

### Chuỗi thay thế

- Dùng `$1` hoặc `${ten}`; không dùng `\1`.
- `$$` cho ra một ký tự `$` literal.
- Nếu tên/điểm tham chiếu nhóm không tồn tại, phần tham chiếu đó được thay bằng chuỗi rỗng.
- Khi cần chèn nhóm đánh số ngay trước chữ cái, chữ số hoặc `_`, nên dùng cú pháp có dấu ngoặc nhọn (ví dụ `${1}abc`) để tránh tên nhóm bị đọc dài hơn dự kiến.

### Giới hạn cú pháp và ngữ nghĩa

- Không hỗ trợ lookaround và backreference trong mẫu.
- Chỉ hỗ trợ cờ inline (`(?i)`, `(?m)`, `(?s)`, `(?x)`), không có tham số cờ ngoài mẫu.
- `\d`, `\s`, `\w`, `\b` là lớp ASCII; dữ liệu có dấu hoặc ngoài ASCII cần lớp ký tự tường minh hoặc bước tiền xử lý phù hợp.
- `^` và `$` chỉ neo đầu/cuối chuỗi nếu không bật `(?m)`.

### Giới hạn vận hành

- Mẫu được biên dịch ở mỗi lần gọi; không có cơ chế lưu mẫu đã biên dịch giữa các lần gọi.
- `regex-lite` có mô hình khớp tuyến tính, nhưng mẫu hoặc dữ liệu quá lớn vẫn tiêu tốn bộ nhớ.
- Các hàm tích lũy đầu ra (`find_all`, `captures_all`, `split`, `replace_*`) có giới hạn kích thước đầu ra (tối thiểu 16 MiB, hoặc 8 lần kích thước đầu vào đối với đầu vào lớn); khi vượt ngưỡng, hàm trả `Err` dữ liệu thay vì tiếp tục cấp phát.
- Mẫu rỗng có thể sinh rất nhiều vị trí khớp; với đầu vào lớn, điều này có thể chạm giới hạn đầu ra.

## Tham chiếu

- Mô-đun chuẩn: `std/regex`.
- Tài liệu liên quan: [Xử lý chuỗi](xu-ly-chuoi.md), [Xử lý lỗi](xu-ly-loi.md), [Thư viện chuẩn](thu-vien-chuan.md).
