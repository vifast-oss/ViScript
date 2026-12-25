<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý chuỗi trong ViScript

## Mục tiêu

Tài liệu này trình bày cách thao tác chuỗi trong ViScript phiên bản 0.39.0 một cách có hệ thống: mô hình biểu diễn ký tự, các phép cắt/tìm/thay thế/tách, chuyển đổi kiểu, định dạng, cùng các trường hợp biên cần lưu ý khi viết chương trình.

## Phạm vi

- Nội dung tập trung vào các hàm của mô-đun `std/str` và một số hành vi lõi liên quan đến chuỗi literal.
- Các ví dụ sử dụng cú pháp ViScript và các API `std/*` hiện có; tài liệu không giả định sự tồn tại của API ngoài phạm vi đã nêu.
- Tài liệu không đi sâu vào chuẩn hoá Unicode nâng cao, so sánh theo grapheme, hay sắp xếp theo ngữ cảnh. Các chủ đề đó được trình bày tại [Xử lý Unicode nâng cao](xu-ly-unicode.md).

## Mô hình Unicode và chỉ mục

Chuỗi ViScript được lưu dưới dạng UTF-8. Tuy nhiên, phần lớn hàm trong `std/str` làm việc theo **điểm mã Unicode vô hướng** (Unicode scalar value, tương ứng kiểu `char` của Rust), không theo byte và không theo cụm grapheme.

### Đơn vị đếm

- `str.byte_len(s)` trả về số byte UTF-8.
- `str.char_count(s)` trả về số scalar.
- Phương thức `s.len()` cũng trả về số scalar (không phải số byte).

### Truy cập và dựng chuỗi theo scalar

- `str.chars(s)` trả về `list[str]`, trong đó mỗi phần tử là một scalar.
- `str.char_at(s, i)` trả về `Some(str)` hoặc `None`; chỉ số âm hoặc vượt quá độ dài cho kết quả `None` (không gây dừng chương trình).
- `str.from_chars(xs)` ghép danh sách scalar thành chuỗi; nếu phần tử rỗng hoặc chứa nhiều hơn một scalar, hàm trả về `Err` và nêu rõ chỉ số phần tử không hợp lệ.

### Scalar và grapheme

Một scalar không đồng nhất với một grapheme mà người dùng nhìn thấy. Ví dụ, emoji ghép bằng ZWJ (như `👨‍👩‍👧`) gồm nhiều scalar. Vì vậy, các thao tác như `str.reverse` hoặc `str.slice` có thể phá vỡ cụm grapheme.

### Chuẩn hoá NFC và literal

Bộ phân tích cú pháp chuẩn hoá dạng NFC đối với literal trong mã nguồn. Ngược lại, escape `\u{...}` không được chuẩn hoá lại theo cùng quy trình đó. Do đó, hai biểu diễn nhìn tương đương có thể cho số scalar khác nhau nếu chúng đến từ các nguồn khác nhau.

```python
use std/str

fn main():
    print(str.byte_len("đ😀x"))
    print(str.char_count("đ😀x"))
    print(str.chars("đ😀x"))
    print(str.char_at("đ😀x", 1))
    print(str.char_count("👨‍👩‍👧"))
    print(str.from_chars(["a", "đ"]))
    print(str.from_chars(["ab"]))
```

### Biểu diễn literal chuỗi

ViScript hỗ trợ nhiều dạng literal chuỗi/byte/path với quy tắc escape và nội suy khác nhau:

| Dạng | Escape | Nội suy | Mục đích điển hình |
|---|---|---|---|
| `"..."` | có | có | Chuỗi thông thường |
| `r"..."` | không | không | JSON, biểu thức chính quy, đường dẫn Windows |
| `"""..."""` | có | có | Văn bản nhiều dòng |
| `r"""..."""` | không | không | Khối văn bản thô nhiều dòng |
| `b"..."` | chỉ `\xNN` | không | Dữ liệu byte ASCII |
| `p"..."` | không (giữ `\`) | có | Literal kiểu `path` |

```python
use std/fs

fn main():
    let ten = "bao"
    print(p"./{ten}.txt")        # ./bao.txt — path, giữ nguyên dấu \
    print(r"C:\tmp\a")           # C:\tmp\a — thô, không hiểu \t
    print("C:\tmp")              # C:<TAB>mp — "\t" là tab, không phải đường dẫn!
    print(b"\x41\x42")           # b"AB" — byte ASCII, không nội suy
    print("""dong1
dong2""")
```

Lưu ý: `p"..."` không diễn giải escape nhưng vẫn thực hiện nội suy; `b"..."` chỉ chấp nhận byte trong khoảng `0x00..0x7F` và escape `\xNN`.

Khi chuỗi đến từ biến/biểu thức, chuyển tường minh sang `path` bằng `path(s)` (ví dụ `path("a/b")`); hàm chỉ nhận `str` (sai kiểu báo `VS0412`, sai số đối số báo `VS0401`) và tương đương literal `p"..."` — kể cả `p"…{expr}…"` có nội suy.

## Thao tác cắt, tìm, thay thế và tách

### Cắt, đảo và lặp

- `str.slice(s, start, end)` cắt theo nửa khoảng `[start, end)` trên chỉ mục scalar. Chỉ số âm được tính từ cuối chuỗi; phạm vi được kẹp vào `0..=char_count`; nếu `start >= end` kết quả là chuỗi rỗng (không gây dừng chương trình).
- `str.reverse(s)` đảo thứ tự scalar (không bảo toàn grapheme).
- `str.repeat(s, n)`: nếu `n < 0` thì gây lỗi `VS0501`; nếu `n = 0` thì trả về chuỗi rỗng.

```python
use std/str

fn main():
    print(str.slice("ViScript", 2, 7))
    print(str.slice("ViScript", -4, 99))
    print("[{str.slice("abcdef", 1, -1)}]")
    print("[{str.slice("abc", 3, 1)}]")
    print(str.reverse("aế😀"))
```

### Tách chuỗi

| Hàm | Kết quả |
|---|---|
| `str.split(s, sep)` | Giữ phần rỗng ở cuối: `"a,b,"` → `[a, b, ]` |
| `str.split_terminator(s, sep)` | Bỏ phần rỗng ở cuối: `[a, b]` |
| `str.split_inclusive(s, sep)` | Giữ dấu phân cách ở cuối mỗi phần: `[a,, b,]` |
| `str.splitn(s, sep, n)` | Trả về tối đa `n` phần; phần cuối giữ nguyên phần còn lại |
| `str.split_once(s, sep)` | Trả về `Some([trước, sau])` tại lần khớp đầu tiên; nếu không khớp trả `None` |
| `str.split_whitespace(s)` | Gộp mọi khoảng trắng Unicode và bỏ khoảng trắng ở đầu/cuối |
| `str.lines(s)` | Tách theo `\n` hoặc `\r\n`, bỏ ký tự xuống dòng cuối |

Lưu ý: `str.split(s, "")` trả về từng scalar (theo ngữ nghĩa tương tự Rust). Phương thức lõi `"abc".split("")` lại gây lỗi `VS0501`; do đó, trong các ví dụ nên dùng dạng `str.split(s, sep)` để nhất quán.

```python
use std/str

fn main():
    print(str.split("a,b,", ","))
    print(str.split_terminator("a,b,", ","))
    print(str.split_inclusive("a,b,", ","))
    print(str.splitn("a,b,c", ",", 2))
    print(str.split_once("an:12", ":"))
    print(str.split_whitespace("  a  b\tc "))
    print(str.lines("a\nb\r\nc\n"))
```

### Cắt khoảng trắng, tiền tố/hậu tố, tìm kiếm và thay thế

- `trim`, `trim_start`, `trim_end` cắt khoảng trắng; `trim_matches` cắt tập scalar ở hai đầu.
- `strip_prefix`/`strip_suffix` trả về `Option`; `remove_prefix`/`remove_suffix` trả về chuỗi gốc khi không khớp.
- `find`/`rfind` trả về offset theo scalar; `count`/`matches` thực hiện khớp không chồng lấn. Mẫu tìm kiếm là **chuỗi con literal**, không phải biểu thức chính quy (cần biểu thức chính quy thì dùng `std/regex`).
- `replace` thay tất cả lần khớp; `replace_first`/`replace_last`/`replace_n` thay có giới hạn (`n < 0` gây lỗi `VS0501`); khi `from = ""`, hàm chèn tại mọi biên scalar.

```python
use std/str

fn main():
    print(str.trim("  an  "))
    print(str.strip_prefix("banana", "ban"))
    print(str.remove_prefix("banana", "ban"))
    print(str.remove_prefix("banana", "x"))
    print(str.find("đ😀x", "x"))
    print(str.rfind("banana", "na"))
    print(str.count("aaaa", "aa"))
    print(str.matches("a.c", "."))
    print(str.replace_first("banana", "na", "X"))
    print(str.replace("banana", "na", "X"))
```

## Chuyển đổi và định dạng

### Phân tích cú pháp dữ liệu

- `parse_int`/`parse_float` có kiểm tra chặt: không chấp nhận khoảng trắng đầu/cuối, dấu gạch dưới `_`, hay tiền tố hex; chấp nhận dấu `+`; tràn `i64` hoặc giá trị `inf`/`NaN` cho kết quả `None`.
- `parse_int_or`/`parse_float_or` trả về giá trị mặc định khi gặp lỗi. Cần lưu ý rằng nhóm hàm này không phân biệt lỗi cú pháp và lỗi tràn; chỉ nên dùng khi giá trị mặc định thực sự phù hợp với ngữ cảnh.
- `parse_bool` chỉ nhận đúng `true`/`false` (phân biệt hoa/thường); `parse_bool_or` có cách xử lý mặc định tương tự.
- `to_fixed(f, n)` làm tròn dựa trên biểu diễn nhị phân của số thực, với `n` trong khoảng `0..=17`; ngoài miền hợp lệ, hàm trả về `Err` dữ liệu (không gây dừng chương trình).

```python
use std/str

fn main():
    print(str.parse_int("42"))
    print(str.parse_int("1_000"))
    print(str.parse_int("+42"))
    print(str.parse_int_or("12x", -1))
    print(str.parse_float("1e3"))
    print(str.parse_float("inf"))
    print(str.to_fixed(3.14159, 2))
    print(str.to_fixed(1.0, 18))
```

### Biến đổi chữ hoa/thường và đệm độ rộng

- `pad_left`/`pad_right`/`center` đệm theo scalar. Nếu độ rộng không lớn hơn độ dài chuỗi, chuỗi gốc được giữ nguyên; nếu `fill` rỗng thì gây lỗi `VS0501`.
- `upper`/`lower`/`title` xử lý theo quy tắc Unicode; `title` viết hoa scalar đầu của mỗi từ.

```python
use std/str

fn main():
    print(str.repeat("ab", 3))
    print("[{str.pad_left("đ", 3, "-")}]")
    print("[{str.pad_right("ab", 5, "-")}]")
    print("[{str.center("ab", 5, "-")}]")
    let ten = "An"
    print("chào {ten} {{{ten}}} {{}}")
```

### Nội suy chuỗi và đặc tả định dạng

Chuỗi thường hỗ trợ nội suy bằng cú pháp `{expr}`; dùng `{{` và `}}` để in ký tự ngoặc. Chuỗi thô `r"..."` và `r"""..."""` không thực hiện nội suy, do đó phù hợp cho JSON hoặc đường dẫn Windows.

Trong `{...}`, ViScript chấp nhận biểu thức đầy đủ (bao gồm `if`, lời gọi hàm, `?.`) và literal chuỗi lồng. Dấu `}` nằm trong chuỗi lồng không được xem là ký tự đóng nội suy. Khi chuỗi ngoài cần escape dấu nháy, có thể viết `{f(\"ab\")}`; các escape lồng như `\"a\\\"b\"` hoặc `\n` cũng được xử lý đúng ở cả hai engine.

Đặc tả định dạng có dạng `{expr:spec}` với ngữ pháp `[fill][<|>|^][0][width][,][.prec][x|X|b|o]`. Thành phần `.N` giữ nguyên nghĩa là N chữ số thập phân. Đặc tả hỗ trợ căn lề (`{x:>8}`, `{x:*^9}`), đệm số 0 (`{n:06}` → `000042`, `{-5:04}` → `-005`), phân tách hàng nghìn `{n:,}` (chỉ áp dụng cho `int`), và cơ số `x/X/b/o` (chỉ áp dụng cho `int`). Khi đặt `width`, số được căn phải còn chuỗi được căn trái. Giới hạn là `width <= 4096` và `prec <= 17`; sai kiểu hoặc sai đặc tả sẽ được báo tĩnh với mã `VS0412` trước khi chạy.

```python
fn chao(s: str) -> str:
    "chào " + s

fn main():
    let ten = "An"
    print("một: {ten}")
    print("hai: {chao(\"Bình\")}")
    print("ba: {if ten.len() > 1: \"dài\" else: \"ngắn\"}")
    print("bốn: {3.14159:.2} và {{ten}} vẫn là {ten}")
```

## Trường hợp biên và hiệu năng

### Các bẫy thường gặp

- `len()` đếm scalar, không phải byte; khi cần kích thước byte UTF-8, dùng `byte_len`.
- Các thao tác `reverse` và `slice` không bảo toàn grapheme; với emoji ZWJ hoặc tổ hợp dấu, cần xử lý ở tầng ứng dụng theo đơn vị grapheme nếu mục tiêu là hiển thị cho người dùng.
- Do khác biệt chuẩn hoá (NFC ở literal nguồn, không chuẩn hoá lại `\u{...}`), không nên suy luận tương đương chuỗi chỉ dựa trên số scalar khi dữ liệu đến từ nhiều nguồn.
- Nhóm `parse_*_or` che giấu nguyên nhân lỗi: chẳng hạn `parse_int_or("999999999999999999999", 0)` trả về `0`. Khi cần phân biệt lỗi cú pháp và lỗi tràn, nên dùng `parse_int` rồi xử lý bằng `match`.
- `matches` và `count` dùng mẫu literal, không phải biểu thức chính quy. Ví dụ `matches("a.c", ".")` chỉ khớp dấu chấm; mẫu rỗng khớp tại mọi biên scalar (kể cả đầu và cuối chuỗi).
- Với chuỗi rỗng: `str.split("", sep)` trả về `[""]`, trong khi `split_terminator`, `split_inclusive` và `split_whitespace` (với `s == ""` và `sep != ""`) trả về `[]`.
- `replace_n` với `n < 0` gây lỗi `VS0501`; `repeat` với số âm cũng gây lỗi tương tự.
- `to_fixed` làm tròn theo biểu diễn nhị phân; ví dụ `2.675` với `n = 2` có thể cho `2.67` thay vì `2.68`.
- Đường dẫn Windows trong chuỗi thường có thể bị diễn giải escape (`\t`, `\x...`); nên dùng `r"..."` hoặc `p"..."`.
- `b"..."` chỉ dành cho byte ASCII; ký tự Unicode hoặc byte lớn hơn `0x7F` là lỗi `VS0106`.

### Lưu ý về hiệu năng

- Các API cắt, đếm, tìm kiếm theo scalar có chi phí tỉ lệ với độ dài chuỗi khi phải duyệt qua biên scalar UTF-8. Với dữ liệu lớn, nên tránh lặp lại nhiều lần các phép quét toàn chuỗi nếu có thể tái sử dụng kết quả.
- `find`/`rfind` trả offset theo scalar, không phải byte offset; nếu cần thao tác mức byte, cần chọn thuật toán và biểu diễn phù hợp từ đầu.
- Khi bài toán chỉ cần so khớp tiền tố/hậu tố hoặc tách đơn giản, nên ưu tiên hàm chuyên dụng (`starts_with`, `split_once`, `strip_prefix`, ...) thay vì tự cài đặt bằng nhiều bước cắt ghép.

## Tham chiếu

### Bảng chọn nhanh theo nhu cầu

| Nhu cầu | Gợi ý API |
|---|---|
| Đếm số ký tự theo scalar | `str.char_count(s)` / `s.len()` |
| Đo kích thước byte UTF-8 | `str.byte_len(s)` |
| Cắt chuỗi an toàn | `str.slice(s, start, end)` |
| Tách CSV/URL đơn giản | `str.split`, `str.split_once`, `str.splitn` |
| Bỏ tiền tố/hậu tố | `strip_prefix`/`strip_suffix` (`Option`) hoặc `remove_prefix`/`remove_suffix` |
| Tìm chuỗi con | `find`/`rfind`/`contains`/`matches` (literal) |
| Phân tích số an toàn | `parse_int`/`parse_float` kết hợp `match` |
| Đệm cột báo cáo | `pad_left`/`pad_right`/`center` |
| Ghép HTML an toàn | `str.escape_html(s)` |

### Danh mục hàm `std/str` theo nhóm chức năng

| Nhóm chức năng | Hàm |
|---|---|
| Đo và kiểm tra | `byte_len`, `char_count`, `char_at`, `chars`, `is_empty`, `is_blank`, `is_ascii`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`, `is_ascii_digit`, `is_ascii_whitespace`, `is_alphabetic` |
| Cắt, đảo, ghép | `slice`, `reverse`, `repeat`, `from_chars`, `join`, `lines` |
| Tách | `split`, `split_terminator`, `split_inclusive`, `splitn`, `split_once`, `rsplit`, `rsplit_once`, `split_whitespace` |
| Cắt khoảng trắng và tiền/hậu tố | `trim`, `trim_start`, `trim_end`, `trim_matches`, `trim_start_matches`, `trim_end_matches`, `strip_prefix`, `strip_suffix`, `remove_prefix`, `remove_suffix` |
| Tìm và đếm | `contains`, `starts_with`, `ends_with`, `find`, `rfind`, `count`, `matches` |
| Thay thế và mã hoá | `replace`, `replace_first`, `replace_last`, `replace_n`, `escape_html` |
| Phân tích và định dạng | `parse_int`, `parse_int_or`, `parse_float`, `parse_float_or`, `parse_bool`, `parse_bool_or`, `to_fixed` |
| Hoa/thường và đệm | `upper`, `lower`, `title`, `pad_left`, `pad_right`, `center` |

### Tài liệu liên quan

- [Xử lý Unicode nâng cao](xu-ly-unicode.md): ba thước đo byte/scalar/grapheme, chuẩn hoá NFD, sắp xếp và emoji.
- [Phương thức lõi](phuong-thuc-loi.md): các phương thức lõi không thuộc danh mục hàm mô-đun `std/str`.
- Tham chiếu ngữ nghĩa chi tiết và ví dụ bổ sung: xem các mục tương ứng trong tài liệu này (mục 3–6).

Ghi chú: `find`/`rfind` trả về offset scalar (`int?`), còn `matches`/`count` khớp không chồng lấn với mẫu là chuỗi con literal (không phải biểu thức chính quy).
