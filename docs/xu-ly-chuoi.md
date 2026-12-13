<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý chuỗi thực hành

Chuỗi ViScript là UTF-8, nhưng hầu hết hàm `std.str` đếm theo **scalar Unicode** (một `char`
Rust), **không** theo byte và **không** theo grapheme. Trang này gom cách đếm, cắt, tách, tìm,
parse và định dạng — kèm các bẫy hay gặp.

Unicode nâng cao (ba thước byte/scalar/grapheme, NFD, sort, emoji): [`xu-ly-unicode.md`](xu-ly-unicode.md).

## 1. Độ dài và ký tự

- `str.byte_len(s)` đếm **byte** UTF-8; `str.char_count(s)` đếm **scalar**; method `s.len()`
  cũng đếm **scalar** (không phải byte).
- `str.chars(s)` trả `list[str]` mỗi phần tử một scalar; `str.char_at(s, i)` trả `Some(str)`/
  `None` (âm hoặc quá dài ⇒ `None`, không trap).
- `str.from_chars(xs)` ghép list scalar; phần tử rỗng/nhiều scalar ⇒ `Err` nêu chỉ số.
- **Scalar ≠ grapheme**: emoji ghép bằng ZWJ (👨‍👩‍👧) là nhiều scalar; `str.reverse`/`slice`
  có thể phá cụm. Lexer chuẩn hoá **NFC** trên literal nguồn, còn escape `\u{...}` không bị
  chuẩn hoá lại — cùng một chữ có thể ra số scalar khác nhau.

```python
use std.str

fn main():
    print(str.byte_len("đ😀x"))
    print(str.char_count("đ😀x"))
    print(str.chars("đ😀x"))
    print(str.char_at("đ😀x", 1))
    print(str.char_count("👨‍👩‍👧"))
    print(str.from_chars(["a", "đ"]))
    print(str.from_chars(["ab"]))
```

## 2. Cắt, đảo, lặp

- `str.slice(s, start, end)` nửa mở `[start, end)` theo **scalar**; chỉ số âm tính từ cuối;
  clamp vào `0..=char_count`; `start >= end` ⇒ `""` (không trap).
- `str.reverse(s)` đảo theo scalar (không bảo toàn grapheme).
- `str.repeat(s, n)`: `n < 0` ⇒ trap `VS0501`; `n = 0` ⇒ `""`.

```python
use std.str

fn main():
    print(str.slice("ViScript", 2, 7))
    print(str.slice("ViScript", -4, 99))
    print("[{str.slice("abcdef", 1, -1)}]")
    print("[{str.slice("abc", 3, 1)}]")
    print(str.reverse("aế😀"))
```

## 3. Tách chuỗi

| Hàm | Kết quả |
|---|---|
| `str.split(s, sep)` | giữ phần rỗng cuối: `"a,b,"` ⇒ `[a, b, ]` |
| `str.split_terminator(s, sep)` | bỏ phần rỗng cuối: `[a, b]` |
| `str.split_inclusive(s, sep)` | giữ dấu phân cách ở cuối phần: `[a,, b,]` |
| `str.splitn(s, sep, n)` | tối đa `n` phần, phần cuối giữ nguyên phần còn lại |
| `str.split_once(s, sep)` | `Some([trước, sau])` lần khớp đầu, trượt ⇒ `None` |
| `str.split_whitespace(s)` | gộp mọi khoảng trắng Unicode, bỏ đầu/cuối |
| `str.lines(s)` | tách theo `\n`/`\r\n`, bỏ newline cuối |

Lưu ý: `str.split(s, "")` trả từng scalar `[a, b, c]` (nghĩa Rust), còn method core
`"abc".split("")` **trap** `VS0501` — trong tài liệu này luôn dùng dạng `str.split(s, sep)`.

```python
use std.str

fn main():
    print(str.split("a,b,", ","))
    print(str.split_terminator("a,b,", ","))
    print(str.split_inclusive("a,b,", ","))
    print(str.splitn("a,b,c", ",", 2))
    print(str.split_once("an:12", ":"))
    print(str.split_whitespace("  a  b\tc "))
    print(str.lines("a\nb\r\nc\n"))
```

## 4. Trim, tìm và thay

- `trim`/`trim_start`/`trim_end` cắt khoảng trắng; `trim_matches` cắt **tập scalar** ở hai đầu.
- `strip_prefix`/`strip_suffix` trả `Option`; `remove_prefix`/`remove_suffix` trượt ⇒ nguyên chuỗi.
- `find`/`rfind` trả offset **scalar**; `count`/`matches` khớp **không chồng**, pattern là
  **chuỗi con literal** (không phải regex — dùng `std.regex` nếu cần).
- `replace` thay mọi lần; `replace_first`/`replace_last`/`replace_n` thay có giới hạn
  (`n < 0` ⇒ trap); `from = ""` chèn tại mọi biên scalar.

```python
use std.str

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

## 5. Parse số và định dạng

- `parse_int`/`parse_float` **chặt**: không nhận khoảng trắng đầu/cuối, `_`, hex; nhận dấu `+`;
  tràn `i64` hoặc `inf`/`NaN` ⇒ `None`.
- `parse_int_or`/`parse_float_or` trả mặc định khi lỗi — **nuốt cả lỗi cú pháp lẫn tràn**;
  chỉ dùng khi mặc định thật sự chấp nhận được.
- `parse_bool` chỉ đúng `true`/`false` (phân biệt hoa/thường); `parse_bool_or` tương tự.
- `to_fixed(f, n)` làm tròn theo biểu diễn nhị phân, `n` trong `0..=17`; ngoài miền ⇒ `Err`
  dữ liệu (không trap).

```python
use std.str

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

## 6. Đệm, đổi hoa và nội suy

- `pad_left`/`pad_right`/`center` đệm theo **scalar**, độ rộng ≤ độ dài ⇒ nguyên chuỗi;
  `fill` rỗng ⇒ trap `VS0501`.
- `upper`/`lower`/`title` theo Unicode; `title` viết hoa scalar đầu mỗi từ.
- Nội suy `{expr}` trong chuỗi thường; `{{`/`}}` in ngoặc; chuỗi thô `r"..."`/`r"""..."""`
  không nội suy (hợp cho JSON/đường dẫn Windows).
- Trong `{…}` nhận **biểu thức đầy đủ** (kể cả `if`, lời gọi hàm, `?.`) và literal chuỗi lồng:
  `{f("a}b")}` — dấu `}` trong chuỗi không đóng nội suy. Khi chuỗi ngoài cần escape dấu nháy,
  viết `{f(\"ab\")}`; escape **lồng** (`\"a\\\"b\"`, `\n`) cũng chạy đúng ở cả hai engine.
- Định dạng `{expr:spec}` (`ST-819`): ngữ pháp `[fill][<|>|^][0][width][,][.prec][x|X|b|o]`.
  `.N` giữ nguyên nghĩa (N chữ số thập phân, không nhầm với `:` của `if`); thêm căn lề
  (`{x:>8}`, `{x:*^9}`), đệm 0 (`{n:06}` → `000042`, `{-5:04}` → `-005`), phân tách nghìn
  `{n:,}` (chỉ `int`), cơ số `x/X/b/o` (chỉ `int`), `width` trần: số căn phải, chuỗi căn trái.
  `width` ≤ 4096, `prec` ≤ 17; sai kiểu/sai spec báo tĩnh `VS0412` trước khi chạy.

```python
use std.str

fn main():
    print(str.repeat("ab", 3))
    print("[{str.pad_left("đ", 3, "-")}]")
    print("[{str.pad_right("ab", 5, "-")}]")
    print("[{str.center("ab", 5, "-")}]")
    let ten = "An"
    print("chào {ten} {{{ten}}} {{}}")
```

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

## 7. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Đếm ký tự người dùng thấy | `str.char_count(s)` / `s.len()` (scalar) |
| Cắt an toàn | `str.slice(s, start, end)` (clamp, không trap) |
| Tách CSV/URL đơn giản | `str.split`/`split_once`/`splitn` |
| Bỏ tiền tố/hậu tố | `strip_prefix`/`strip_suffix` (`Option`) |
| Tìm chuỗi con | `find`/`rfind`/`contains`/`matches` (literal) |
| Parse số an toàn | `parse_int`/`parse_float` + `match` |
| Đệm cột báo cáo | `pad_left`/`pad_right`/`center` |
| Ghép HTML an toàn | `str.escape_html(s)` (thoát `& < > " '`) |

Bẫy thường gặp:

- **`len()` là scalar, không phải byte**; `byte_len` mới là byte UTF-8.
- **Grapheme/emoji ZWJ** không được bảo toàn bởi `reverse`/`slice`; cần xử lý cụm thì tách theo
  grapheme ở tầng ứng dụng.
- **NFC**: literal nguồn được chuẩn hoá, escape `\u{...}` thì không — đừng so sánh chuỗi dựa
  trên số scalar nếu dữ liệu đến từ nhiều nguồn.
- **`parse_*_or` nuốt lỗi**: `parse_int_or("999999999999999999999", 0)` trả `0`; nếu cần phân
  biệt sai cú pháp/tràn, dùng `parse_int` rồi `match`.
- **`matches` là literal**, không phải regex: `matches("a.c", ".")` chỉ khớp dấu chấm;
  pattern rỗng khớp tại **mọi biên scalar** (kể cả đầu/cuối).
- **Chuỗi rỗng**: `str.split("", sep)` trả `[""]`, còn `split_terminator`/`split_inclusive`/
  `split_whitespace` với `s == ""` và `sep != ""` trả `[]`.
- **`replace_n` với `n < 0`** trap `VS0501`; `repeat` âm cũng trap.
- **`to_fixed` làm tròn nhị phân**: `2.675` với `n = 2` có thể ra `2.67`, không phải `2.68`.

## 8. Chuỗi thô, bytes và đường dẫn

Năm dạng chuỗi + literal `path` khác nhau ở **escape** và **nội suy**:

| Dạng | Escape | Nội suy | Dùng cho |
|---|---|---|---|
| `"..."` | có | có | chuỗi thường |
| `r"..."` | **không** | **không** | JSON, regex, `C:\path\to` |
| `"""..."""` | có | có | văn bản nhiều dòng |
| `r"""..."""` | **không** | **không** | khối thô nhiều dòng |
| `b"..."` | chỉ `\xNN` | **không** | byte ASCII |
| `p"..."` | **không** (giữ `\`) | **có** | literal `path` |

```python
use std.fs

fn main():
    let ten = "bao"
    print(p"./{ten}.txt")        # ./bao.txt — path, giữ nguyên dấu \
    print(r"C:\tmp\a")           # C:\tmp\a — thô, không hiểu \t
    print("C:\tmp")              # C:<TAB>mp — "\t" là tab, không phải đường dẫn!
    print(b"\x41\x42")           # b"AB" — byte ASCII, không nội suy
    print("""dong1
dong2""")
```

Bẫy thường gặp:

- Đường dẫn Windows viết `"C:\temp\x"` sẽ bị hiểu escape (`\t`, `\x…`); dùng `r"C:\temp\x"`
  hoặc `p"C:\temp\x"`.
- `p"..."` **không** escape nhưng **có** nội suy: `p"./{ten}.txt"` chèn biến, còn `\` giữ nguyên.
- `b"..."` chỉ nhận byte 0x00–0x7F và `\xNN`; ký tự Unicode/byte > 0x7F là `VS0106` — văn bản
  Unicode dùng `"..."`.
- `r"..."`/`r"""..."""` không nội suy, nên `{` là ký tự thường — hợp cho template JSON.

## 9. Mục lục 61 hàm `std.str` theo việc

| Việc | Hàm |
|---|---|
| Đo và kiểm | `byte_len` `char_count` `char_at` `chars` `is_empty` `is_blank` `is_ascii` `is_ascii_alphabetic` `is_ascii_alphanumeric` `is_ascii_digit` `is_ascii_whitespace` `is_alphabetic` |
| Cắt, đảo, ghép | `slice` `reverse` `repeat` `from_chars` `join` `lines` |
| Tách | `split` `split_terminator` `split_inclusive` `splitn` `split_once` `rsplit` `rsplit_once` `split_whitespace` |
| Trim và tiền/hậu tố | `trim` `trim_start` `trim_end` `trim_matches` `trim_start_matches` `trim_end_matches` `strip_prefix` `strip_suffix` `remove_prefix` `remove_suffix` |
| Tìm và đếm | `contains` `starts_with` `ends_with` `find` `rfind` `count` `matches` |
| Thay và mã hoá | `replace` `replace_first` `replace_last` `replace_n` `escape_html` |
| Parse và định dạng | `parse_int` `parse_int_or` `parse_float` `parse_float_or` `parse_bool` `parse_bool_or` `to_fixed` |
| Hoa/thường và đệm | `upper` `lower` `title` `pad_left` `pad_right` `center` |

Chi tiết ngữ nghĩa + ví dụ ở §1–§6; hàm chỉ có dạng **method** (không nằm trong `API-STD`) xem
[`phuong-thuc-loi.md`](phuong-thuc-loi.md). Nhắc nhanh: `find`/`rfind` trả **offset scalar**
(`int?`), `matches`/`count` khớp **không chồng** và pattern là **chuỗi con literal** (không regex).
