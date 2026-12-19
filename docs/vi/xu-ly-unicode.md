<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý Unicode và tiếng Việt

## Mục tiêu

Tài liệu này mô tả mô hình xử lý Unicode trong ViScript khi làm việc với chuỗi ký tự, đặc biệt là văn bản tiếng Việt. Nội dung tập trung vào ba đơn vị đo lường chuỗi (byte, scalar Unicode, grapheme), các thao tác cắt/duyệt/chuyển đổi an toàn, quy tắc so sánh và sắp xếp, cùng các trường hợp biên cần được tính đến khi thiết kế chương trình.

## Phạm vi

Tài liệu áp dụng cho ViScript v0.12.0. Phạm vi bao gồm:

- Kiểu chuỗi `str` và hàm dựng sẵn `len(s)`, phương thức `.len()` trên chuỗi.
- Các hàm trong mô-đun `std/str`: `byte_len`, `char_count`, `slice`, `char_at`, `chars`, `from_chars`, `upper`, `lower`, `title`, `reverse`.
- Một số hàm hỗ trợ trong `std/list` (`take`, `drop`, `sort`) khi thao tác trên danh sách ký tự.
- Trên `main` (`0.13.0` chưa phát hành, `ST-1373`), module `std/text` bổ sung chuẩn hoá Unicode và duyệt
  grapheme **xấp xỉ**: `text.normalize(s, form)` (NFC/NFD/NFKC/NFKD), `text.casefold(s)`,
  `text.graphemes(s)`, `text.word_count(s)` — xem mục cuối tài liệu và [`thu-vien-chuan.md`](thu-vien-chuan.md) §4.1.

Tài liệu không trình bày đầy đủ mọi API chuỗi; phần thao tác chuỗi cơ bản được mô tả tại [`xu-ly-chuoi.md`](xu-ly-chuoi.md).

## Mô hình Unicode (byte, scalar, grapheme)

ViScript định nghĩa đơn vị logic của chuỗi là **scalar Unicode** (Unicode scalar value, tương ứng một điểm mã Unicode hợp lệ). Cách đếm này khác với số byte trong mã hoá UTF-8 và khác với số grapheme cluster mà người dùng thường cảm nhận bằng mắt.

| Đơn vị đo | Cách đo | `"Việt"` | `"😀"` | `"👨‍👩‍👧"` |
|---|---|---:|---:|---:|
| Byte UTF-8 | `str.byte_len(s)` | 6 | 4 | 18 |
| Scalar Unicode | `s.len()`, `len(s)`, `str.char_count(s)` | 4 | 1 | 5 |
| Grapheme cluster | `text.graphemes(s)` (xấp xỉ UAX #29, `main`/`0.13.0`) | 4 | 1 | (thường được cảm nhận là 1) |

Các hệ quả quan trọng:

- `.len()` trên `str` trả về số scalar Unicode, không phải số byte. Khi cần kích thước bộ nhớ/UTF-8, dùng `str.byte_len`.
- `str.char_count(s)` cũng đếm theo scalar Unicode, cùng đơn vị với `len(s)`.
- Các API `std/str` không duyệt theo grapheme cluster; `text.graphemes(s)` (trên `main`, xấp xỉ UAX #29)
  mới gom cụm. Chuỗi emoji gia đình `"👨‍👩‍👧"` gồm 5 scalar (gồm cả ZWJ) theo `str.chars`, dù về mặt thị
  giác thường được nhìn nhận là một cụm; `text.graphemes` có xử lý ZWJ và đa số emoji nhưng có giới hạn đã
  biết (Hangul jamo, Indic conjunct, keycap lạ, GB9c).

```python
use std/str

fn main():
    let s = "Việt"
    print(s.len())
    print(len(s))
    print(str.byte_len(s))
    print(str.char_count(s))
    let emo = "😀"
    print(str.char_count(emo))
    print(str.byte_len(emo))
    let nfd = "ê\u{0301}"
    print(str.char_count(nfd))
    let nfc = "ế"
    print(str.char_count(nfc))
    print(nfd == nfc)
```

Ví dụ trên cho thấy cùng một chữ cái có thể có biểu diễn khác nhau: dạng NFD `ê\u{0301}` gồm 2 scalar, còn dạng NFC `ế` gồm 1 scalar; do đó hai chuỗi không bằng nhau khi so sánh trực tiếp.

## Thao tác chuỗi tiếng Việt và chuẩn hoá

### Duyệt và dựng chuỗi theo scalar

`str.chars(s)` tách chuỗi thành `list[str]`, trong đó mỗi phần tử là một chuỗi con chứa đúng một scalar Unicode. Ngược lại, `str.from_chars(list)` ghép một danh sách như vậy thành chuỗi.

`str.from_chars` chỉ chấp nhận phần tử có đúng một scalar. Nếu phần tử rỗng hoặc chứa nhiều scalar, hàm trả về `Err` mang thông tin lỗi dữ liệu (không gây dừng chương trình theo kiểu trap).

```python
use std/str

fn main():
    print(str.chars("đ😀x"))
    match str.from_chars(["a", "đ", "😀"]):
        Ok(s): print(s)
        Err(e): print(e.message)
    match str.from_chars(["ab"]):
        Ok(s): print(s)
        Err(e): print(e.message)
    print(str.char_at("ố", 0))
    print('ố')
```

Cần phân biệt kiểu `char` và `str`: literal `'ố'` có kiểu `char`, không phải `str`. Do đó, giá trị `char` không thể truyền vào vị trí yêu cầu `str`. Khi so sánh `char` với `str`, trình biên dịch báo lỗi kiểu (mã chẩn đoán `VS0412`).

### Chuyển đổi chữ hoa/thường cho tiếng Việt

Các hàm `str.upper`, `str.lower` và `str.title` áp dụng ánh xạ chữ hoa/thường theo Unicode. Với tiếng Việt, trường hợp `đ`/`Đ` được xử lý đúng. Một số ký tự có thể thay đổi độ dài khi chuyển đổi, ví dụ `ß` thành `SS`. `str.title` viết hoa ký tự đầu của mỗi từ.

```python
use std/str

fn main():
    print(str.upper("tiếng việt đ"))
    print(str.lower("TIẾNG VIỆT Đ"))
    print(str.title("đặng văn an"))
    print(str.upper("straße"))
    let nfd = "ê\u{0301}"
    print(str.char_count(str.upper(nfd)))
```

Lưu ý: ViScript không tự chuẩn hoá chuỗi trước khi đổi chữ hoa/thường. Với chuỗi NFD (`ê` + dấu sắc), các scalar được xử lý riêng lẻ; kết quả không được ghép tự động thành một scalar NFC tương ứng.

### Dạng tổ hợp NFC/NFD và giới hạn chuẩn hoá

Một ký tự tiếng Việt có thể được biểu diễn ở dạng NFC (ví dụ `ế` là một scalar) hoặc NFD (ví dụ `ê` theo sau dấu sắc kết hợp, gồm hai scalar). ViScript so sánh chuỗi theo từng scalar và không thực hiện chuẩn hoá tự động, vì vậy hai biểu diễn này không bằng nhau.

Hệ quả thực hành:

- Tiền tố `str` vẫn không có `str.normalize` và ngôn ngữ không tự chuẩn hoá chuỗi khi so sánh; trên `main`
  (`0.13.0` chưa phát hành) có `use std/text` + `text.normalize(s, form)` trả `Result[str, Error]`
  (NFC/NFD/NFKC/NFKD, form lạ ⇒ `Err`); `text.casefold(s)` là **xấp xỉ** full casefold (chưa gộp `ﬁ`/`ﬀ…`).
- Nếu cần so sánh dữ liệu do người dùng nhập từ nhiều nguồn, nên chuẩn hoá dữ liệu ở tầng nhập liệu (trình soạn thảo, biểu mẫu) hoặc gọi `text.normalize` trước khi đưa vào so sánh/chương trình.
- Các hàm `char_count`, `byte_len` và `slice` đều thao tác trên biểu diễn hiện có của chuỗi; chuỗi NFD thường có số scalar và số byte lớn hơn chuỗi NFC tương đương.

## So sánh, sắp xếp và cắt an toàn

### Cắt và truy xuất an toàn

Các thao tác truy xuất theo chỉ số scalar trong `std/str` được thiết kế để tránh một số lỗi biên phổ biến:

- `str.slice(s, i, j)` cắt nửa mở theo chỉ số scalar, có cơ chế kẹp biên (clamp). Nếu `j < i`, kết quả là chuỗi rỗng `""`.
- `str.char_at(s, i)` trả về `Option[str]`. Chỉ số âm hoặc vượt quá độ dài trả về `None`.
- `str.chars(s)` trả về `list[str]`; sau đó có thể dùng `list.take`/`list.drop` để cắt danh sách. Lưu ý rằng `list.take`/`list.drop` có quy ước riêng (chỉ số âm gây trap), khác với hành vi kẹp biên của `str.slice`.

ViScript không hỗ trợ cú pháp chỉ số chuỗi như `s[i]`, cũng không có `s.get(i)`, `str.len` hay `str.take`. Chỉ số trong các API trên là chỉ số scalar, không phải chỉ số byte.

```python
use std/str
use std/list

fn main():
    let s = "Việt"
    print(str.slice(s, 1, 3))
    print(str.slice(s, -99, 99))
    print([str.slice(s, 3, 1)])
    print(str.chars(s))
    print(list.take(str.chars(s), 2))
    print(list.drop(str.chars(s), 2))
    print(str.char_at(s + "😀", 4))
    print(str.char_at(s, -1))
```

### So sánh và sắp xếp theo codepoint

Phép so sánh chuỗi trong ViScript dựa trên thứ tự codepoint (scalar Unicode), không phải đối chiếu theo bảng chữ cái tiếng Việt và không phải collation theo ngôn ngữ.

Hệ quả cần lưu ý:

- `"Z" < "a"` cho kết quả `true` vì chữ hoa nằm trước chữ thường trong bảng mã.
- `"10" < "2"` cho kết quả `true` vì đây là so sánh chuỗi, không phải so sánh số.
- `"đ" < "e"` cho kết quả `false` vì `đ` (U+0111) nằm sau `e`.
- Sắp xếp danh sách `["ế", "a", "đ", "b", "á", "â"]` cho kết quả `[a, b, á, â, đ, ế]`, phù hợp thứ tự codepoint nhưng không phù hợp thứ tự từ điển tiếng Việt.

```python
use std/list

fn main():
    print(list.sort(["ế", "a", "đ", "b", "á", "â"]))
    print("đ" < "e")
    print("Z" < "a")
    print("10" < "2")
    print("Việt" < "chuoi")
```

Khi ứng dụng yêu cầu thứ tự tiếng Việt đúng quy ước từ điển, cần xây dựng khoá sắp xếp riêng ở tầng ứng dụng.

## Trường hợp biên và giới hạn

### Tách grapheme cluster

Mọi API `std/str` nêu trong tài liệu đều thao tác theo scalar Unicode. Do đó, các grapheme cluster gồm nhiều
scalar sẽ bị tách khi duyệt, cắt hoặc đảo chuỗi bằng `std/str`; dùng `use std/text` + `text.graphemes(s)`
(trên `main`, xấp xỉ UAX #29) nếu cần chia cụm (chú ý giới hạn đã nêu).

- Emoji gia đình `👨‍👩‍👧` gồm 5 scalar (bao gồm hai ký tự ZWJ). `chars`, `slice` và `reverse` sẽ tách cụm này; `reverse` có thể tạo ra chuỗi hiển thị không còn đúng nghĩa thị giác ban đầu.
- Cờ `🇻🇳` gồm 2 scalar (regional indicator). Cắt một nửa sẽ làm mất biểu diễn cờ.
- Chuỗi có các scalar độc lập như `"aế😀"` vẫn cho kết quả đảo hợp lệ theo scalar: `"😀ếa"`.

```python
use std/str

fn main():
    let fam = "👨‍👩‍👧"
    print(str.char_count(fam))
    print(str.byte_len(fam))
    print(str.chars(fam))
    print(str.reverse(fam))
    print(str.char_count("🇻🇳"))
    print(str.reverse("aế😀"))
```

### Bảng chọn nhanh

| Nhu cầu | API gợi ý |
|---|---|
| Đếm số ký tự theo scalar | `s.len()`, `len(s)`, `str.char_count(s)` |
| Đếm số byte UTF-8 | `str.byte_len(s)` |
| Cắt chuỗi theo chỉ số scalar | `str.slice(s, i, j)` |
| Lấy một ký tự theo chỉ số scalar | `str.char_at(s, i)` (trả về `Option[str]`) |
| Duyệt chuỗi thành danh sách scalar | `str.chars(s)` |
| Ghép danh sách scalar thành chuỗi | `str.from_chars(list)` |
| Đổi chữ hoa/thường | `str.upper(s)`, `str.lower(s)`, `str.title(s)` |
| Chuẩn hoá NFC/NFD/NFKC/NFKD (trên `main`) | `use std/text` + `text.normalize(s, form) -> Result[str, Error]` |
| So khớp không phân biệt hoa/thường (xấp xỉ, trên `main`) | `text.casefold(s)` |
| Tách cụm grapheme (xấp xỉ UAX #29, trên `main`) | `text.graphemes(s) -> list[str]` |
| Đếm từ theo khoảng trắng Unicode (trên `main`) | `text.word_count(s) -> int` |

### Các lỗi và giả định thường gặp

- **Nhầm đơn vị độ dài**: `.len()` không phải số byte. Ví dụ `"Việt".len()` bằng 4, còn `str.byte_len("Việt")` bằng 6.
- **Dùng cú pháp chỉ số chuỗi**: ViScript không có `s[i]` hay `s.get(i)`. Cần dùng `str.char_at` hoặc `str.slice`.
- **Nhầm hành vi biên**: `str.slice` kẹp biên và trả chuỗi rỗng khi khoảng cắt không hợp lệ; trong khi `list.take`/`list.drop` có thể trap khi nhận chỉ số âm.
- **Giả định có chuẩn hoá/collation/grapheme**: `std/str` không có `str.normalize` và không sắp xếp theo từ điển tiếng Việt; trên `main` dùng `use std/text` + `text.normalize`/`text.graphemes` (chuẩn hoá đầy đủ NFC/NFD/NFKC/NFKD; grapheme **xấp xỉ** UAX #29, còn giới hạn Hangul/Indic/keycap/GB9c).
- **Truyền dữ liệu không hợp lệ cho `from_chars`**: mỗi phần tử phải đúng một scalar. Chuỗi như `"ab"` sẽ cho `Err`, không được tự động tách.
- **Nhầm kiểu `char` và `str`**: `'a'` là `char`, khác với `"a"` (`str`). Khi nội suy chuỗi, `'{c}'` in ra dạng ký tự như `'a'`.

## Tham chiếu

- [Xử lý chuỗi cơ bản](xu-ly-chuoi.md)
- Mô-đun chuẩn: `std/str`, `std/list`
- Tài liệu đặc tả từ vựng và cú pháp: [SPEC-lex.md](../SPEC-lex.md)
