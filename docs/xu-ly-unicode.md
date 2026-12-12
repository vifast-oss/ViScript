<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý Unicode và tiếng Việt thực hành

ViScript đếm và cắt chuỗi theo **scalar Unicode** (một ký tự logic), không theo byte và
**không theo grapheme cluster**. Trang này chốt ba thước đo, cắt an toàn, hoa/thường tiếng
Việt, NFC/NFD, thứ tự so sánh và emoji. Phần API chuỗi cơ bản xem
[`xu-ly-chuoi.md`](xu-ly-chuoi.md) §1–2.

## 1. Ba thước: byte, scalar, grapheme

| Thước | Hàm | `"Việt"` | `"😀"` | `"👨‍👩‍👧"` |
|---|---|---|---|---|
| Byte UTF-8 | `byte_len` | 6 | 4 | 18 |
| Scalar | `.len()`, `len(s)`, `char_count` | 4 | 1 | 5 |
| Grapheme | **không có** | — | — | (1 về thị giác) |

`.len()` trên `str` là **scalar**, không phải byte; `byte_len` mới là byte. Không có API
`graphemes()`: chuỗi emoji gia đình là 5 scalar (bố, ZWJ, mẹ, ZWJ, con gái).

```python
use std.str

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

## 2. Cắt an toàn: `slice`, `char_at`, `chars`

- `str.slice(s, i, j)` nửa mở, **clamp** biên, không trap; `j < i` trả `""`.
- `str.char_at(s, i)` trả `Option[str]` (không phải `char`); âm/quá dài ⇒ `None`.
- `str.chars(s)` trả `list[str]`; cắt danh sách bằng `list.take/drop` (âm ⇒ trap, khác `slice`).
- **Không có** `s[i]`, `s.get(i)`, `str.len`, `str.take` — chỉ số luôn là scalar, không byte.

```python
use std.str
use std.list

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

## 3. `chars` / `from_chars` và `char`

`str.from_chars(list)` chỉ nhận phần tử đúng **1 scalar**; sai là `Err` dữ liệu (không trap).
`char` literal viết `'ố'`; `char` **khác** `str` (`'a'` không truyền được vào chỗ nhận `str`).

```python
use std.str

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

## 4. Hoa/thường tiếng Việt

`upper`/`lower` dùng ánh xạ Unicode đầy đủ: `đ` ⇄ `Đ` đúng, `ß` → `SS` (nở độ dài).
`title` viết hoa đầu từ. **Không** có normalize: chuỗi NFD `ê` + dấu sắc vẫn 2 scalar và
`upper` không ghép lại thành `Ế`.

```python
use std.str

fn main():
    print(str.upper("tiếng việt đ"))
    print(str.lower("TIẾNG VIỆT Đ"))
    print(str.title("đặng văn an"))
    print(str.upper("straße"))
    let nfd = "ê\u{0301}"
    print(str.char_count(str.upper(nfd)))
```

## 5. NFC/NFD: không có normalize

Cùng một chữ có thể ở dạng **NFC** (`ế` = 1 scalar) hoặc **NFD** (`ê` + dấu sắc = 2 scalar).
ViScript so sánh **từng scalar**, không tự chuẩn hoá, nên hai dạng **không bằng nhau**.

- Không có `str.normalize`; muốn so sánh người dùng nhập, chuẩn hoá **trước khi** đưa vào
  chương trình (editor/form) hoặc so sau khi tự gộp dấu.
- `char_count`/`byte_len`/`slice` đều đếm trên dạng đang có — NFD dài hơn NFC.

## 6. So sánh và sort: thứ tự byte/codepoint

So sánh `str` là so **codepoint**, không phải bảng chữ tiếng Việt hay collation:

- `"Z" < "a"` ⇒ `true` (chữ hoa đứng trước).
- `"10" < "2"` ⇒ `true` (so chuỗi, không phải số).
- `"đ" < "e"` ⇒ `false` (`đ` U+0111 đứng sau `e`).
- Sort `["ế","a","đ","b","á","â"]` ⇒ `[a, b, á, â, đ, ế]` — đúng codepoint, **không** đúng
  thứ tự từ điển tiếng Việt (`ă`/`â`/`đ` chen giữa bảng chữ).

```python
use std.list

fn main():
    print(list.sort(["ế", "a", "đ", "b", "á", "â"]))
    print("đ" < "e")
    print("Z" < "a")
    print("10" < "2")
    print("Việt" < "chuoi")
```

## 7. Emoji và grapheme bị tách

Mọi API chuỗi đi theo scalar, nên **grapheme cluster bị tách**:

- Gia đình `👨‍👩‍👧` = 5 scalar (có 2 ZWJ); `chars`/`slice`/`reverse` tách rời và
  `reverse` cho `👧‍👩‍👨` — hiển thị sai thị giác.
- Cờ `🇻🇳` = 2 scalar (hai regional indicator); cắt một nửa sẽ mất cờ.
- `reverse("aế😀")` vẫn đúng `😀ếa` vì các scalar này độc lập.

```python
use std.str

fn main():
    let fam = "👨‍👩‍👧"
    print(str.char_count(fam))
    print(str.byte_len(fam))
    print(str.chars(fam))
    print(str.reverse(fam))
    print(str.char_count("🇻🇳"))
    print(str.reverse("aế😀"))
```

## 8. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Đếm ký tự người thấy | `s.len()` / `len(s)` (scalar) |
| Đếm byte (kích thước UTF-8) | `str.byte_len(s)` |
| Cắt theo ký tự | `str.slice(s, i, j)` (clamp) |
| Lấy một ký tự | `str.char_at(s, i)` → `Option[str]` |
| Duyệt/cắt danh sách ký tự | `str.chars(s)` + `list.take/drop` |
| Ghép ký tự | `str.from_chars(list)` |
| Hoa/thường | `upper` / `lower` / `title` |

Bẫy thường gặp:

- **`.len()` không phải byte** — `"Việt".len()` = 4, `byte_len` = 6; đừng dùng `.len()` tính
  kích thước buffer.
- **Không có `s[i]`/`s.get(i)`** — dùng `char_at`/`slice`; chỉ số là scalar, không byte.
- **`slice` clamp còn `take/drop` trap** khi âm — chọn đúng API.
- **Không có grapheme/normalize/collation** — emoji gia đình, cờ, NFD đều bị tách; tự chuẩn
  hoá trước khi so sánh.
- **Sort là codepoint**, không phải từ điển tiếng Việt — cần thứ tự VN phải tự viết khoá.
- **`from_chars` đòi đúng 1 scalar/phần tử**; `"ab"` là `Err`, không cắt hộ.
- **`'a'` là `char`, khác `str`** — nội suy `'{c}'` in `'a'`; so sánh `char` với `str` là `VS0412`.
