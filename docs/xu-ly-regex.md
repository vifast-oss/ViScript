<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý regex thực hành

`std.regex` bọc `regex-lite`: tuyến tính `O(m·n)`, **không** lookaround/backreference, lớp ký tự
`\d\s\w\b` chỉ ASCII. Mọi hàm nhận **mẫu trước, chuỗi sau**; mẫu sai cú pháp trả `Err` dữ liệu
(trừ `is_valid` trả `bool`). Dùng chuỗi thô `r"..."` để khỏi phải nhân đôi `\`.

## 1. Chọn hàm theo nhu cầu

| Nhu cầu | Hàm | Khi không khớp |
|---|---|---|
| Kiểm tra có khớp | `regex.is_match(mẫu, s)` | `Ok(false)` |
| Lấy đoạn khớp đầu tiên | `regex.find` | `Ok(None)` |
| Lấy mọi đoạn khớp | `regex.find_all` | `Ok([])` |
| Tách nhóm bắt | `regex.captures` | `Ok([])` |
| Tách nhóm từng lần khớp | `regex.captures_all` | `Ok([])` |
| Lấy một nhóm theo số | `regex.group(mẫu, s, i)` | `Ok(None)` |
| Thay lần đầu / mọi lần | `regex.replace_first` / `replace_all` | nguyên chuỗi |
| Cắt chuỗi | `regex.split` | `[s]` |
| Kiểm mẫu hợp lệ | `regex.is_valid(mẫu)` | `false` (không `Err`) |
| Thoát ký tự đặc biệt | `regex.escape(s)` | — |

## 2. Kiểm tra định dạng: `is_match`, `find`

`regex.find` trả `str?`, nên in ra `Some(...)`/`None`. `is_match` tiện cho validate.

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

## 3. Nhóm bắt: `captures`, `group`

`captures` trả `list[str?]`: phần tử 0 là cả đoạn khớp, 1.. là từng nhóm; nhóm không tham gia
(thường do `(...)?`) là `None`. Không khớp gì ⇒ `[]` (khác `find` ⇒ `None`).
`group(mẫu, s, i)` lấy trực tiếp nhóm `i`; `i` âm là **lỗi dữ liệu** trả `Err` (không trap).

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

## 4. Quét và thay thế: `find_all`, `replace_*`

Thay thế dùng `$1`/`${ten}` (không phải `\1`); `$$` là một `$` literal. Chuỗi thay thế **không**
được hiểu là regex. `replace_first` chỉ thay lần đầu.

```python
use std/regex

fn main():
    let s = "An: 0901234567, Bình: 0912345678"
    print(regex.find_all(r"\d{10}", s))
    print(regex.replace_all(r"(\w+): (\d{10})", s, "$1 -> $2"))
    print(regex.replace_first(r"\d{10}", s, "[SĐT]"))
    print(regex.replace_all(r"(?P<ten>\w+): (?P<sdt>\d{10})", s, r"${ten}/${sdt}"))
```

## 5. Cắt chuỗi và thoát ký tự: `split`, `escape`, `is_valid`

`regex.split` cắt theo mọi lần khớp; `escape` biến chuỗi thành mẫu literal (hữu ích khi mẫu do
người dùng nhập). `is_valid` chỉ kiểm cú pháp, không chạy khớp.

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

## 6. Cờ inline và Unicode

Chỉ hỗ trợ cờ **inline** ở đầu mẫu: `(?i)` không phân biệt hoa/thường (chỉ ASCII), `(?m)` `^`/`$` theo
dòng, `(?s)` `.` khớp cả xuống dòng, `(?x)` bỏ khoảng trắng/chú thích. Không có tham số cờ
riêng. `\w`/`\d`/`\b` chỉ ASCII: `"café"` tách bằng `\w+` sẽ mất `é`.

```python
use std/regex

fn main():
    print(regex.is_match(r"(?i)^xin chao$", "XIN CHAO"))
    print(regex.find_all(r"(?i)error|warning", "Error WARNING error"))
    print(regex.find_all(r"\w+", "café noir"))
```

## 7. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Có khớp không | `regex.is_match` |
| Một đoạn khớp | `regex.find` |
| Nhiều đoạn khớp | `regex.find_all` |
| Nhóm bắt | `regex.captures` / `regex.group` |
| Thay thế | `regex.replace_first` / `replace_all` |
| Tách theo dấu phân cách | `regex.split` |
| Mẫu literal từ người dùng | `regex.escape` rồi `find`/`replace` |

Bẫy thường gặp:

- **`captures` không khớp trả `[]`**, còn `find`/`group` trả `None` — đừng kiểm `c.len() == 0`
  thay cho `None`.
- **`$1`, không phải `\1`**; trong chuỗi thường `${ten}` bị hiểu là nội suy, phải dùng raw string
  `r"${ten}"`.
- **Nhóm `(…)?` không tham gia ⇒ `None`**, không phải chuỗi rỗng.
- **`group` với `i` âm trả `Err` dữ liệu**; `i = 0` là cả đoạn khớp.
- **Không có lookaround/backreference** (`(?=…)`, `(?!…)`, `\1` trong mẫu đều là lỗi cú pháp).
- **`\d`/`\w`/`\b` ASCII** — dữ liệu tiếng Việt có dấu cần lớp ký tự tường minh hoặc xử lý trước.
- **`^`/`$` chỉ là đầu/cuối chuỗi** trừ khi bật `(?m)`.
- **Mẫu biên dịch lại mỗi lời gọi** — trong vòng lặp lớn, nâng mẫu ra ngoài và kiểm `is_valid`
  một lần vẫn không tránh được chi phí biên dịch; cân nhắc `str`/`list` khi chỉ cần tách đơn giản.
- **`regex-lite` tuyến tính**, không có backtracking thảm hoạ, nhưng mẫu quá lớn vẫn tốn bộ nhớ —
  đừng nhận mẫu tuỳ ý từ mạng mà không giới hạn độ dài.
