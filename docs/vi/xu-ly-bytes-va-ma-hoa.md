<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý bytes và mã hóa trong ViScript

## Mục tiêu

Tài liệu này trình bày mô hình dữ liệu `bytes` trong ViScript, các phép biến đổi mã hóa thường dùng (hex, Base64), cùng các hàm băm/HMAC và so sánh an toàn trong `std/crypto`. Mục tiêu là giúp người đọc lựa chọn đúng biểu diễn dữ liệu, hiểu rõ điều kiện lỗi và tránh các nhầm lẫn ngữ nghĩa khi xử lý dữ liệu nhị phân.

## Phạm vi

Tài liệu tập trung vào các mô-đun `std/bytes`, `std/base64` và một phần `std/crypto` liên quan đến băm, HMAC, mã hóa hex và so sánh hằng thời gian. Các vấn đề liền kề như sinh số ngẫu nhiên, thao tác tệp, chuỗi Unicode và định dạng JSON chỉ được nhắc đến ở mức cần thiết để làm rõ ranh giới sử dụng.

## Mô hình bytes, chuỗi và mã hóa

### `bytes` là một kiểu dữ liệu riêng

`bytes` là dãy byte thô, có kiểu riêng trong hệ thống kiểu của ViScript. Kiểu này không đồng nhất với `str` và cũng không đồng nhất với `list[int]`. Do đó, các phép so sánh hoặc lời gọi hàm phải dùng đúng kiểu đầu vào.

- Literal byte có dạng `b"..."` và chỉ chấp nhận ký tự ASCII cùng escape `\xNN`.
- Độ dài của `bytes` được tính theo **số byte**. Ngược lại, `str.len()` đếm số scalar Unicode.
- Khi in giá trị `bytes`, biểu diễn đầu ra có tiền tố `b"..."`.
- So sánh `bytes == bytes` và `<` được thực hiện theo thứ tự từ điển trên từng byte.
- So sánh khác kiểu, chẳng hạn `bytes == "abc"`, là lỗi kiểu.

`bytes` cũng hỗ trợ cú pháp gọi phương thức cho một số thao tác phổ biến; dạng gọi qua mô-đun `std/bytes` vẫn hoàn toàn hợp lệ.

```python
use std/bytes

fn main():
    let b = b"Vi\x00\xff"
    print(b)
    print(b.len())
    print(bytes.len(b))
    print(bytes.list(bytes.from_str("Vi")))
    match bytes.from_hex("5669"):
        Ok(v): print(bytes.hex(v))
        Err(e): print(e.message)
    match bytes.from_list([0x56, 0x69]):
        Ok(v): print(bytes.hex(v))
        Err(e): print(e.message)
```

### Quan hệ với `str` và UTF-8

`bytes.from_str(s)` chuyển một chuỗi UTF-8 hợp lệ sang `bytes` bằng cách lấy biểu diễn byte của chuỗi đó. Chiều ngược lại, `bytes.to_str(b)` giải mã UTF-8 theo chế độ nghiêm ngặt: nếu dữ liệu không phải UTF-8 hợp lệ, hàm trả về `Err`.

Điều này có ý nghĩa thực tiễn quan trọng: `bytes` phù hợp cho dữ liệu nhị phân tùy ý, trong khi `str` chỉ nên dùng khi dữ liệu thực sự là văn bản UTF-8 hợp lệ.

## Thao tác bytes và Base64/hex

### Tạo và quan sát giá trị `bytes`

Các hàm khởi tạo cơ bản trong `std/bytes` gồm:

| Hàm | Đầu vào | Kết quả | Ghi chú |
|---|---|---|---|
| `bytes.from_str(s)` | `str` | `bytes` | Lấy biểu diễn UTF-8 của chuỗi |
| `bytes.from_hex(s)` | `str` | `Result[bytes, Error]` | Chấp nhận chữ hoa/thường |
| `bytes.from_list(xs)` | `list[int]` | `Result[bytes, Error]` | Mỗi phần tử phải nằm trong khoảng `0..=255` |

Khi `from_hex` hoặc `from_list` thất bại, thông điệp lỗi có kèm vị trí lỗi tính từ `0` trong dữ liệu nguồn.

Các hàm quan sát dữ liệu thường dùng:

- `bytes.len(b)`: trả về số byte.
- `bytes.hex(b)`: trả về chuỗi hex chữ thường.
- `bytes.list(b)`: trả về `list[int]`, trong đó mỗi phần tử là một byte.

`bytes.list(b)` đặc biệt hữu ích khi cần chuyển sang các API nhận `list[int]`, chẳng hạn một số hàm trong `std/crypto` hoặc `std/base64`.

Vị từ ASCII trên `bytes` (khớp `str.is_ascii*`/Rust `u8::is_ascii*`, từ `v0.38.0`, `ST-1547`/`VD-1100`/`ADR-069`; bổ sung lớp phân loại từ `v0.39.0`, `ST-1550`/`VD-1102`/`ADR-070`) và tách/thay nhị phân trực tiếp trên `bytes` (không qua `str`/UTF-8): `bytes.split(data, sep)` và `bytes.replace(data, cũ, mới)` (từ `v0.23.0`, `ST-1502`/`VD-1070`/`ADR-054`); nối/tách một lần: `bytes.join(parts, sep)`, `bytes.split_once(data, sep)`, `bytes.rsplit_once(data, sep)` (từ `v0.24.0`, `ST-1505`/`VD-1072`/`ADR-055`); tách phải→trái/thay đầu/cuối: `bytes.rsplit`, `bytes.replace_first`, `bytes.replace_last` (từ `v0.25.0`, `ST-1508`/`VD-1074`/`ADR-056`); cắt đầu/cuối theo tập byte: `bytes.trim`, `bytes.trim_start`, `bytes.trim_end` (từ `v0.26.0`, `ST-1511`/`VD-1076`/`ADR-057`); tìm/đếm: `bytes.last_index_of`, `bytes.contains`, `bytes.count` (từ `v0.27.0`, `ST-1514`/`VD-1078`/`ADR-058`); cắt lặp theo mẫu: `bytes.trim_matches`, `bytes.trim_start_matches`, `bytes.trim_end_matches` (từ `v0.28.0`, `ST-1517`/`VD-1080`/`ADR-059`); cắt khoảng trắng ASCII: `bytes.trim_ascii`, `bytes.trim_ascii_start`, `bytes.trim_ascii_end` (từ `v0.29.0`, `ST-1520`/`VD-1082`/`ADR-060`); tách/thay có giới hạn `n`: `bytes.splitn`, `bytes.replace_n` (từ `v0.30.0`, `ST-1523`/`VD-1084`/`ADR-061`); so khớp/chuyển hoa-thường ASCII: `bytes.eq_ignore_ascii_case`, `bytes.to_ascii_lowercase`, `bytes.to_ascii_uppercase` (từ `v0.31.0`, `ST-1526`/`VD-1086`/`ADR-062`), `bytes.starts_with_ignore_ascii_case`, `bytes.ends_with_ignore_ascii_case` (từ `v0.32.0`, `ST-1529`/`VD-1088`/`ADR-063`), `bytes.find_ignore_ascii_case`, `bytes.contains_ignore_ascii_case` (từ `v0.33.0`, `ST-1532`/`VD-1090`/`ADR-064`), `bytes.count_ignore_ascii_case` (từ `v0.34.0`, `ST-1535`/`VD-1092`/`ADR-065`), `bytes.rsplitn` (từ `v0.35.0`, `ST-1538`/`VD-1094`/`ADR-066`), `bytes.split_inclusive` (từ `v0.36.0`, `ST-1541`/`VD-1096`/`ADR-067`), `bytes.split_terminator` (từ `v0.37.0`, `ST-1544`/`VD-1098`/`ADR-068`) — xem mục `std/bytes` dưới đây.

```python
use std/bytes

fn main():
    let b = bytes.from_str("ViScript ✓")
    print(bytes.len(b))
    print("ViScript ✓".len())
    print(bytes.hex(b))
    print(bytes.hex(bytes.slice(b, 0, 2)))
    print(bytes.hex(bytes.slice(b, 9, 12)))
    print(bytes.index_of(b, bytes.from_str("✓")))
    print(bytes.starts_with(b, bytes.from_str("Vi")))
    print(bytes.ends_with(b, bytes.from_str("✓")))
    print(bytes.hex(bytes.concat(bytes.from_str("AB"), bytes.from_str("CD"))))
```

### Cắt, nối và tìm kiếm

`std/bytes` cung cấp các thao tác cấu trúc ở mức byte:

- `bytes.slice(b, i, j)`: cắt nửa mở `[i, j)` theo chỉ số byte. Chỉ số được chốt về biên hợp lệ; nếu `j <= i` thì kết quả là bytes rỗng.
- `bytes.concat(a, b)`: tạo ra một giá trị `bytes` mới bằng cách nối hai đầu vào.
- `bytes.index_of(b, mẫu)`: tìm vị trí byte đầu tiên của mẫu, trả về `Option[int]`. Nếu mẫu rỗng, kết quả là `Some(0)`.
- `bytes.starts_with(b, tiền_tố)` và `bytes.ends_with(b, hậu_tố)`: kiểm tra tiền tố/hậu tố theo byte.
- `bytes.get(b, i)`: đọc một byte tại vị trí `i`, trả về `Option[int]`.

Ngoài ra, mô-đun còn có các hàm đọc/ghi số nguyên không dấu theo thứ tự byte little-endian/big-endian (`read_u16_*`, `read_u32_*`, `read_u64_*`, `write_u16_*`, `write_u32_*`, `write_u64_*`) cho các bài toán định dạng nhị phân có cấu trúc.

### Biểu diễn hex và Base64

Hex và Base64 là hai cách mã hóa phổ biến để biểu diễn dữ liệu nhị phân dưới dạng văn bản.

Với hex:

- `bytes.hex(b)` mã hóa `bytes` thành chuỗi hex chữ thường.
- `bytes.from_hex(s)` giải mã chuỗi hex thành `bytes`.
- `crypto.hex_encode(xs)` mã hóa `list[int]` thành chuỗi hex.
- `crypto.hex_decode(s)` giải mã chuỗi hex thành `list[int]`.

Với Base64:

- `base64.encode_str(s)` mã hóa chuỗi và trả về `str`.
- `base64.encode(xs)` mã hóa `list[int]` và trả về `Result[str, Error]`.
- `base64.encode_bytes(b)` mã hóa trực tiếp `bytes` và trả về `str`.
- `base64.decode(s)` và `base64.decode_url(s)` giải mã thành `Result[list[int], Error]`.
- `base64.decode_str(s)` và `base64.decode_bytes(s)` lần lượt giải mã thành `Result[str, Error]` và `Result[bytes, Error]`.
- `base64.encode_url_bytes(b)` và `base64.decode_url_bytes(s)` là biến thể URL-safe không padding cho `bytes` (từ `ST-1489`, `VD-1062`/`ADR-050`), cùng bảng `A-Za-z0-9-_` và quy tắc lỗi với `encode_url`/`decode_url`; `ST-1490` tối ưu mã hoá `base64`/`hex` (giữ nguyên output/lỗi, A/B ~−35% base64 encode, ~−20% hex interp).
- `base64.encode_url_str(s)` và `base64.decode_url_str(s)` là biến thể URL-safe không padding cho `str` (từ `ST-1499`, `VD-1068`/`ADR-053`), dùng UTF-8 bytes của `str`; `decode_url_str` cùng quy tắc/lỗi với `decode_url`/`decode_url_bytes` rồi kiểm UTF-8 nghiêm ngặt (byte không phải UTF-8 ⇒ `Err(Error)` dữ liệu `"base64: byte giải mã không phải UTF-8"`).

Có hai biến thể cần phân biệt:

- **Base64 chuẩn**: dùng bảng ký tự `+` và `/`, có padding `=`.
- **Base64 URL-safe**: dùng `-` và `_`, không dùng padding.

```python
use std/base64

fn main():
    print(base64.encode_str("foo"))
    match base64.decode_str("Zm9v"):
        Ok(s): print("Ok(" + s + ")")
        Err(e): print(e.message)
    print(base64.encode([251, 255]))
    print(base64.encode_url([251, 255]))
    print(base64.decode_url("-_8="))
    print(base64.decode("Zg"))
    print(base64.decode("!!!!"))
    match base64.decode_str("/w=="):
        Ok(s): print(s)
        Err(e): print("không phải UTF-8: " + e.message)
```

## Băm, HMAC và so sánh an toàn

### Hàm băm

`std/crypto` cung cấp các hàm băm SHA-256 và SHA-512 ở hai dạng đầu vào:

- Nhận chuỗi: `crypto.sha256(s)` và `crypto.sha512(s)` trả về chuỗi hex.
- Nhận dữ liệu byte dạng `list[int]`: `crypto.sha256_bytes(xs)` và `crypto.sha512_bytes(xs)` trả về `Result[str, Error]`.

Khi dữ liệu gốc là `bytes`, cần chuyển sang `list[int]` bằng `bytes.list(b)` trước khi gọi biến thể `*_bytes`.

```python
use std/bytes
use std/crypto

fn main():
    print(crypto.sha256("abc"))
    print(crypto.sha256_bytes(bytes.list(bytes.from_str("abc"))))
    print(crypto.sha512("abc").len())
```

### HMAC

Hàm HMAC nhận hai chuỗi theo thứ tự `(key, msg)`:

- `crypto.hmac_sha256(key, msg)` trả về chuỗi hex.
- `crypto.hmac_sha512(key, msg)` trả về chuỗi hex.

Thứ tự tham số là một phần của ngữ nghĩa API. Việc đảo `key` và `msg` không gây lỗi kiểu, nhưng tạo ra mã xác thực khác.

### So sánh hằng thời gian

`crypto.ct_eq(a, b)` so sánh hai chuỗi theo cách giảm rủi ro rò rỉ thông tin qua thời gian thực thi so với so sánh thông thường. Hàm này phù hợp cho việc đối chiếu mã xác thực (MAC) hoặc giá trị bí mật tương đương.

Tuy nhiên, cần lưu ý rằng `ct_eq` vẫn làm lộ thông tin về **độ dài** của dữ liệu được so sánh. Vì vậy, nó không phải là biện pháp che giấu toàn bộ siêu dữ liệu.

```python
use std/crypto

fn main():
    print(crypto.hmac_sha256("key", "msg"))
    print(crypto.hmac_sha256("msg", "key"))
    print(crypto.ct_eq("abc", "abc"))
    print(crypto.hex_encode([0, 255]))
```

## Trường hợp biên và giới hạn

### Ranh giới kiểu và chuyển đổi

- `bytes`, `str` và `list[int]` là các kiểu khác nhau; không nên giả định chúng thay thế được cho nhau.
- Khi cần văn bản, hãy dùng `bytes.to_str(b)` và xử lý trường hợp `Err`.
- Khi cần truyền dữ liệu nhị phân vào API nhận `list[int]`, hãy dùng `bytes.list(b)`.
- Khi cần nhúng dữ liệu nhị phân vào JSON, nên mã hóa trước bằng hex hoặc Base64. Không nên đưa bytes thô trực tiếp vào `json.encode`, vì dữ liệu không phải UTF-8 có thể bị biến đổi theo cách làm mất khả năng khôi phục chính xác.

### Hành vi ở biên

- `bytes.slice(b, i, j)` chốt chỉ số về biên hợp lệ; khoảng rỗng cho kết quả rỗng.
- `bytes.index_of(b, mẫu)` trả `Some(0)` khi mẫu rỗng.
- `bytes.from_hex` và `bytes.from_list` báo vị trí lỗi tính từ `0`.
- `crypto.hex_encode` báo chỉ số lỗi theo quy ước riêng của hàm này; khi xử lý lỗi, cần đọc thông điệp lỗi thay vì giả định chung một quy ước chỉ số.
- Bộ giải mã Base64 chuẩn có thể chấp nhận đầu vào thiếu padding trong một số trường hợp; ngược lại, ký tự không thuộc bảng hoặc phần dư padding không hợp lệ sẽ cho `Err`.
- `base64.decode_str` yêu cầu kết quả giải mã là UTF-8 hợp lệ; nếu chỉ cần byte thô, hãy dùng `base64.decode` hoặc `base64.decode_bytes`.

### Hiệu năng và an toàn

- `bytes.concat` tạo dữ liệu mới. Nối lặp đi lặp lại trong vòng lặp lớn có thể dẫn đến chi phí bậc hai; cách tiếp cận an toàn hơn là gom dữ liệu trung gian rồi nối có chủ đích.
- `crypto.ct_eq` phù hợp cho so sánh giá trị nhạy cảm, nhưng không thay thế được các biện pháp thiết kế bảo mật khác.
- Các hàm băm/HMAC trả về biểu diễn hex dạng chuỗi, không trả về `bytes`.

## Tham chiếu

### `std/bytes`

- `bytes.len(b: bytes) -> int`
- `bytes.slice(b: bytes, i: int, j: int) -> bytes`
- `bytes.concat(a: bytes, b: bytes) -> bytes`
- `bytes.from_str(s: str) -> bytes`
- `bytes.to_str(b: bytes) -> Result[str, Error]`
- `bytes.hex(b: bytes) -> str`
- `bytes.list(b: bytes) -> list[int]`
- `bytes.from_list(xs: list[int]) -> Result[bytes, Error]`
- `bytes.from_hex(s: str) -> Result[bytes, Error]`
- `bytes.starts_with(b: bytes, tiền_tố: bytes) -> bool`
- `bytes.ends_with(b: bytes, hậu_tố: bytes) -> bool`
- `bytes.index_of(b: bytes, mẫu: bytes) -> Option[int]`
- `bytes.rsplit(b: bytes, sep: bytes) -> list[bytes]` — tách **phải → trái** tại mỗi lần khớp không chồng, trả thứ tự ngược (phần cuối trước): `b"a,b,c"` với `b","` ⇒ `[b"c", b"b", b"a"]`; không khớp/sep dài hơn `b` ⇒ `[b]`; `b` rỗng + sep khác rỗng ⇒ `[b""]`; `sep` rỗng theo nghĩa Rust `rsplit` (`b"abc"` ⇒ `[b"", b"c", b"b", b"a", b""]`, `b""` ⇒ `[b"", b""]`); chồng lấn không khớp lại (`b"aaa"` với `b"aa"` ⇒ `[b"", b"a"]`); vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên. Từ `v0.25.0` (`ST-1508`/`VD-1074`/`ADR-056`).
- `bytes.replace_first(b: bytes, cũ: bytes, mới: bytes) -> bytes` — thay **đúng lần khớp không chồng đầu tiên**; không khớp ⇒ nguyên `b`; `cũ` rỗng ⇒ chèn `mới` một lần ở **đầu** (`mới + b`, kể cả `b` rỗng); vượt `MAX_BYTES` ⇒ trap tài nguyên. Từ `v0.25.0`.
- `bytes.replace_last(b: bytes, cũ: bytes, mới: bytes) -> bytes` — thay **đúng lần khớp không chồng cuối cùng**; không khớp ⇒ nguyên `b`; `cũ` rỗng ⇒ nối `mới` một lần ở **cuối** (`b + mới`); vượt `MAX_BYTES` ⇒ trap tài nguyên. Từ `v0.25.0`.
- `bytes.trim(b: bytes, cutset: bytes) -> bytes` — bỏ mọi byte ở **đầu và cuối** `b` có mặt trong tập byte `cutset`; `cutset` rỗng ⇒ nguyên `b`; mọi byte thuộc tập ⇒ `b""`; bảng tra 256 byte, tuyến tính, xử lý nhị phân thật kể cả `0x00`/`0xFF`. Từ `v0.26.0` (`ST-1511`/`VD-1076`/`ADR-057`).
- `bytes.trim_start(b: bytes, cutset: bytes) -> bytes` — chỉ bỏ ở **đầu**; `cutset` rỗng ⇒ nguyên `b`. Từ `v0.26.0`.
- `bytes.trim_end(b: bytes, cutset: bytes) -> bytes` — chỉ bỏ ở **cuối**; `cutset` rỗng ⇒ nguyên `b`. Từ `v0.26.0`.
- `bytes.last_index_of(b: bytes, mẫu: bytes) -> int?` — vị trí **byte** (0-based) của lần xuất hiện **cuối cùng** của `mẫu`; không khớp/`mẫu` dài hơn `b` ⇒ `None`; `mẫu` rỗng ⇒ `Some(len(b))` (nghĩa Rust `rfind("")`); chồng lấn được phép (`b"aaaa"` với `b"aa"` ⇒ `Some(2)`, `b"aaa"` với `b"aa"` ⇒ `Some(1)`). Từ `v0.27.0` (`ST-1514`/`VD-1078`/`ADR-058`).
- `bytes.contains(b: bytes, mẫu: bytes) -> bool` — `true` khi và chỉ khi `mẫu` là dãy con của `b`; `mẫu` rỗng ⇒ `true` (kể cả `b` rỗng); `mẫu` dài hơn `b` ⇒ `false`. Từ `v0.27.0`.
- `bytes.count(b: bytes, mẫu: bytes) -> int` — số lần xuất hiện **không chồng** trái→phải (nghĩa Rust `matches`): `b"aaaa"` với `b"aa"` ⇒ `2`, `b"aaa"` với `b"aa"` ⇒ `1`, `b"banana"` với `b"na"` ⇒ `2`, không khớp ⇒ `0`; `mẫu` rỗng ⇒ `len(b) + 1` (`b""` ⇒ `1`); không cấp phát, không trần mới. Từ `v0.27.0`.
- `bytes.trim_start_matches(b: bytes, pattern: bytes) -> bytes` — bỏ **lặp lại** `pattern` ở **đầu** cho tới khi không còn khớp; `pattern` rỗng ⇒ nguyên `b`; không khớp/`pattern` dài hơn ⇒ nguyên `b`; toàn bộ ghép từ `pattern` ⇒ `b""`. Từ `v0.28.0` (`ST-1517`/`VD-1080`/`ADR-059`).
- `bytes.trim_end_matches(b: bytes, pattern: bytes) -> bytes` — bỏ **lặp lại** `pattern` ở **cuối**; `pattern` rỗng ⇒ nguyên `b`. Từ `v0.28.0`.
- `bytes.trim_matches(b: bytes, pattern: bytes) -> bytes` — bỏ `pattern` ở **đầu** trước rồi ở **cuối** phần còn lại, không cắt chồng (`b"aaa"`/`b"aa"` ⇒ `b"a"`, `b"ababa"`/`b"aba"` ⇒ `b"ba"`); `pattern` rỗng ⇒ nguyên `b`; nhị phân thật kể cả `0x00`/`0xFF`, tuyến tính. Từ `v0.28.0`.
- `bytes.trim_ascii(b: bytes) -> bytes` — bỏ khoảng trắng ASCII ở **đầu và cuối** theo đúng tập Rust `u8::is_ascii_whitespace` = space, `0x09` TAB, `0x0A` LF, `0x0C` FF, `0x0D` CR (không gồm `0x0B` VT, `0x00`, `0x85`, `0xA0`, byte ≥ `0x80`); toàn bộ khoảng trắng ⇒ `b""`. Từ `v0.29.0` (`ST-1520`/`VD-1082`/`ADR-060`).
- `bytes.trim_ascii_start(b: bytes) -> bytes` — chỉ bỏ ở đầu. Từ `v0.29.0`.
- `bytes.trim_ascii_end(b: bytes) -> bytes` — chỉ bỏ ở cuối. Từ `v0.29.0`.
- `bytes.splitn(b: bytes, sep: bytes, n: int) -> list[bytes]` — tách **trái → phải**, tối đa `n` phần; **phần cuối** giữ nguyên phần còn lại kể cả dấu phân cách chưa dùng (`b"a,b,c"`/`b","`/`2` ⇒ `[b"a", b"b,c"]`); `n == 0` ⇒ `[]`; `n == 1` ⇒ `[b]`; `n` quá số phần ⇒ như `bytes.split`; dấu phân cách cuối sinh phần rỗng cuối khi `n` đủ lớn (`b"a,b,"`/`b","`/`3` ⇒ `[b"a", b"b", b""]`); `sep` rỗng theo bảng Rust `str::splitn` trên đơn vị byte (`b"abc"` × `n=2` ⇒ `[b"", b"abc"]`, `n=3` ⇒ `[b"", b"a", b"bc"]`, `b""` × `n=2` ⇒ `[b"", b""]`, `n=1` ⇒ `[b""]`); `n < 0` ⇒ trap `VS0501` nêu `bytes.splitn`; kết quả vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên. Từ `v0.30.0` (`ST-1523`/`VD-1084`/`ADR-061`).
- `bytes.replace_n(b: bytes, cũ: bytes, mới: bytes, n: int) -> bytes` — thay tối đa `n` lần khớp **không chồng** đầu tiên, quét trái → phải, tiếp tục sau phần `cũ` vừa khớp (`b"aaaa"`/`b"aa"`/`b"b"`/`2` ⇒ `b"bb"`); `n == 0` ⇒ nguyên `b`; `n` quá số lần khớp ⇒ thay tất cả; không khớp ⇒ nguyên `b`; `cũ` rỗng theo bảng Rust `replacen` trên đơn vị byte (`b"abc"` × `n=1/2/3/4` ⇒ `b"-abc"`/`b"-a-bc"`/`b"-a-b-c"`/`b"-a-b-c-"`; `b""` × `n>=1` ⇒ `b"-"`); `n < 0` ⇒ trap `VS0501` nêu `bytes.replace_n`; kết quả vượt `MAX_BYTES` ⇒ trap tài nguyên. Từ `v0.30.0`.
- `bytes.eq_ignore_ascii_case(a: bytes, b: bytes) -> bool` — `true` khi cùng độ dài và mọi cặp byte khớp sau khi hạ ASCII `A-Z` về `a-z`; byte không phải chữ cái ASCII phải giống hệt (kể cả `@`, `[`, `0x7F`, `0x80..=0xFF`); `b""` với `b""` ⇒ `true`, khác độ dài ⇒ `false`. Từ `v0.31.0` (`ST-1526`/`VD-1086`/`ADR-062`).
- `bytes.to_ascii_lowercase(b: bytes) -> bytes` — bản sao với `A-Z` → `a-z`; mọi byte khác giữ nguyên; cùng độ dài, tuyến tính. Từ `v0.31.0`.
- `bytes.to_ascii_uppercase(b: bytes) -> bytes` — bản sao với `a-z` → `A-Z`; mọi byte khác giữ nguyên; cùng độ dài, tuyến tính. Từ `v0.31.0`.
- `bytes.starts_with_ignore_ascii_case(b: bytes, prefix: bytes) -> bool` — `true` khi `prefix` rỗng hoặc `b` bắt đầu bằng `prefix` theo `eq_ignore_ascii_case` (chỉ chữ cái ASCII `A-Z`/`a-z`; byte khác giống hệt); ngắn hơn/không khớp ⇒ `false`. Từ `v0.32.0` (`ST-1529`/`VD-1088`/`ADR-063`).
- `bytes.ends_with_ignore_ascii_case(b: bytes, suffix: bytes) -> bool` — `true` khi `suffix` rỗng hoặc `b` kết thúc bằng `suffix` theo `eq_ignore_ascii_case`; ngắn hơn/không khớp ⇒ `false`. Từ `v0.32.0`.
- `bytes.find_ignore_ascii_case(b: bytes, mẫu: bytes) -> int?` — vị trí byte đầu tiên của `mẫu` theo `eq_ignore_ascii_case` (chỉ chữ cái ASCII `A-Z`/`a-z`; byte khác giống hệt); `mẫu` rỗng ⇒ `Some(0)`; dài hơn/không khớp ⇒ `None`. Từ `v0.33.0` (`ST-1532`/`VD-1090`/`ADR-064`).
- `bytes.contains_ignore_ascii_case(b: bytes, mẫu: bytes) -> bool` — `true` khi `mẫu` rỗng hoặc có vị trí khớp theo quy tắc trên; ngược lại `false`. Từ `v0.33.0`.
- `bytes.count_ignore_ascii_case(b: bytes, mẫu: bytes) -> int` — số lần xuất hiện **không chồng** trái→phải của `mẫu` theo `eq_ignore_ascii_case` (chỉ chữ cái ASCII `A-Z`/`a-z`; byte khác giống hệt); `mẫu` rỗng ⇒ `b.len() + 1` (`b""` ⇒ `1`); không khớp/dài hơn ⇒ `0`. Từ `v0.34.0` (`ST-1535`/`VD-1092`/`ADR-065`).
- `bytes.rsplitn(b: bytes, sep: bytes, n: int) -> list[bytes]` — tách phải→trái tối đa `n` phần theo `sep`, trả theo thứ tự phải→trái (Rust `str::rsplitn` trên byte; `sep` rỗng theo bảng Rust `str::rsplitn`); `n < 0` trap `VS0501` nêu tên hàm; `n == 0` ⇒ `[]`; `n == 1` ⇒ `[b]`; vượt `MAX_LIST_ELEMS` ⇒ trap. Từ `v0.35.0` (`ST-1538`/`VD-1094`/`ADR-066`).
- `bytes.split_inclusive(b: bytes, sep: bytes) -> list[bytes]` — tách trái→phải theo khớp không chồng, mỗi phần giữ `sep` ở cuối (trừ phần cuối); Rust `str::split_inclusive` trên byte (`sep` rỗng: `b"abc"` ⇒ `[b"", b"a", b"b", b"c"]`, `b""` ⇒ `[b""]`; `data` rỗng + `sep` khác rỗng ⇒ `[]`); vượt `MAX_LIST_ELEMS` ⇒ trap. Từ `v0.36.0` (`ST-1541`/`VD-1096`/`ADR-067`).
- `bytes.split_terminator(b: bytes, sep: bytes) -> list[bytes]` — tách trái→phải theo khớp không chồng, bỏ phần rỗng cuối khi `data` kết thúc bằng `sep` (Rust `str::split_terminator` trên byte; `b"a,b,"`/b","` ⇒ `[b"a", b"b"]`; `b","` ⇒ `[b""]`; `b""`/b","` ⇒ `[]`; `sep` rỗng như `split_inclusive` rỗng); vượt `MAX_LIST_ELEMS` ⇒ trap. Từ `v0.37.0` (`ST-1544`/`VD-1098`/`ADR-068`).
- `bytes.is_ascii(b: bytes) -> bool` — `true` ⇔ mọi byte `< 0x80`; `b` rỗng ⇒ `true`; byte `0x80..=0xFF` bất kỳ ⇒ `false`. Từ `v0.38.0` (`ST-1547`/`VD-1100`/`ADR-069`).
- `bytes.is_ascii_digit(b: bytes) -> bool` — `true` ⇔ `b` không rỗng và mọi byte thuộc `0-9`. Từ `v0.38.0` (`ST-1547`/`VD-1100`/`ADR-069`).
- `bytes.is_ascii_alphabetic(b: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc `A-Z`/`a-z`. Từ `v0.38.0` (`ST-1547`/`VD-1100`/`ADR-069`).
- `bytes.is_ascii_alphanumeric(b: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc `0-9`/`A-Z`/`a-z`. Từ `v0.38.0` (`ST-1547`/`VD-1100`/`ADR-069`).
- `bytes.is_ascii_whitespace(b: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc đúng tập Rust `u8::is_ascii_whitespace`: space `0x20`, TAB `0x09`, LF `0x0A`, FF `0x0C`, CR `0x0D` (không gồm VT `0x0B`, NUL `0x00`, NBSP `0xA0`, byte ≥ `0x80`); khớp `str.is_ascii_whitespace` và `bytes.trim_ascii`. Từ `v0.38.0` (`ST-1547`/`VD-1100`/`ADR-069`).
- `bytes.is_ascii_hexdigit(b: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc `0-9`/`A-F`/`a-f`. Từ `v0.39.0` (`ST-1550`/`VD-1102`/`ADR-070`).
- `bytes.is_ascii_lowercase(b: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc `a-z`. Từ `v0.39.0` (`ST-1550`/`VD-1102`/`ADR-070`).
- `bytes.is_ascii_uppercase(b: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc `A-Z`. Từ `v0.39.0` (`ST-1550`/`VD-1102`/`ADR-070`).
- `bytes.is_ascii_control(b: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc `0x00..=0x1F` hoặc `0x7F` (Rust `u8::is_ascii_control`). Từ `v0.39.0` (`ST-1550`/`VD-1102`/`ADR-070`).
- `bytes.is_ascii_graphic(b: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte thuộc `0x21..=0x7E` (in được, không gồm space `0x20`). Từ `v0.39.0` (`ST-1550`/`VD-1102`/`ADR-070`).
- `bytes.is_ascii_punctuation(b: bytes) -> bool` — `true` ⇔ không rỗng và mọi byte in được không phải chữ/số (`is_ascii_graphic && !is_ascii_alphanumeric`, đúng tập `u8::is_ascii_punctuation`). Từ `v0.39.0` (`ST-1550`/`VD-1102`/`ADR-070`).
- `bytes.is_empty(b: bytes) -> bool` — `true` ⇔ `b` rỗng. Từ `v0.40.0` (`ST-1553`/`VD-1104`/`ADR-071`).
- `bytes.repeat(b: bytes, n: int) -> bytes` — nối `n` bản sao theo byte; `n < 0` trap `VS0501` nêu tên hàm; `b` rỗng ⇒ `b""` mọi `n >= 0`; tổng byte > `MAX_BYTES` 10^7 ⇒ trap tài nguyên; cùng quy ước `str.repeat`. Từ `v0.40.0` (`ST-1553`/`VD-1104`/`ADR-071`).
- `bytes.reverse(b: bytes) -> bytes` — đảo thứ tự byte, nhị phân thật (`b"abc"` ⇒ `b"cba"`; `b""` ⇒ `b""`). Từ `v0.40.0` (`ST-1553`/`VD-1104`/`ADR-071`).
- `bytes.remove_prefix(b: bytes, prefix: bytes) -> bytes` — khớp đầu ⇒ phần còn lại; không khớp/rỗng ⇒ nguyên `b`; không lỗi. Từ `v0.41.0` (`ST-1556`/`VD-1106`/`ADR-072`).
- `bytes.remove_suffix(b: bytes, suffix: bytes) -> bytes` — khớp cuối ⇒ phần còn lại; không khớp/rỗng ⇒ nguyên `b`; không lỗi. Từ `v0.41.0` (`ST-1556`/`VD-1106`/`ADR-072`).
- `bytes.strip_prefix(b: bytes, prefix: bytes) -> bytes?` — khớp đầu ⇒ `Some(phần còn lại)`; không khớp ⇒ `None`; `prefix` rỗng ⇒ `Some(b)`. Từ `v0.41.0` (`ST-1556`/`VD-1106`/`ADR-072`).
- `bytes.strip_suffix(b: bytes, suffix: bytes) -> bytes?` — khớp cuối ⇒ `Some(phần còn lại)`; không khớp ⇒ `None`; `suffix` rỗng ⇒ `Some(b)`. Từ `v0.41.0` (`ST-1556`/`VD-1106`/`ADR-072`).
- `bytes.chunks(b: bytes, size: int) -> list[bytes]` — `size <= 0` trap `VS0501` nêu tên hàm; `b` rỗng ⇒ `[]`; `size >= len(b)` ⇒ `[b]`; còn lại chia khối liên tiếp dài `size`, khối cuối có thể ngắn hơn (đúng `slice::chunks` Rust); vượt `MAX_LIST_ELEMS` trap tài nguyên. Từ `v0.42.0` (`ST-1559`/`VD-1108`/`ADR-073`).
- `bytes.windows(b: bytes, size: int) -> list[bytes]` — `size <= 0` trap `VS0501` nêu tên hàm; `size > len(b)` ⇒ `[]`; còn lại trả mọi cửa sổ trượt chồng nhau dài `size` trái→phải (đúng `slice::windows` Rust); vượt `MAX_LIST_ELEMS` trap tài nguyên. Từ `v0.42.0` (`ST-1559`/`VD-1108`/`ADR-073`).
- `bytes.chunks_exact(b: bytes, size: int) -> list[bytes]` — `size <= 0` trap `VS0501` nêu tên hàm; `b` rỗng ⇒ `[]`; `size > len(b)` ⇒ `[]`; còn lại trả `floor(len/size)` khối liên tiếp dài đúng `size`, bỏ phần dư cuối (đúng `slice::chunks_exact` Rust); vượt `MAX_LIST_ELEMS` trap tài nguyên. Từ `v0.43.0` (`ST-1562`/`VD-1110`/`ADR-074`).
- `bytes.rchunks(b: bytes, size: int) -> list[bytes]` — `size <= 0` trap `VS0501` nêu tên hàm; `b` rỗng ⇒ `[]`; `size >= len(b)` ⇒ `[b]`; còn lại chia từ phải sang trái thành các khối dài `size`, khối đầu bên trái có thể ngắn hơn (đúng `slice::rchunks` Rust); vượt `MAX_LIST_ELEMS` trap tài nguyên. Từ `v0.43.0` (`ST-1562`/`VD-1110`/`ADR-074`).
- `bytes.join(các_phần: list[bytes], sep: bytes) -> bytes` — nối các phần `bytes` bằng `sep`: danh sách rỗng ⇒ `b""`, một phần ⇒ bản sao, nhiều phần chèn `sep`; vượt `MAX_BYTES` (10^7 byte) ⇒ trap tài nguyên như `bytes.concat`, không panic; phần tử lạ ⇒ trap rõ. Từ `v0.25.0` (`ST-1505`/`VD-1072`/`ADR-055`).
- `bytes.split_once(b: bytes, sep: bytes) -> list[bytes]?` — tách tại lần khớp **không chồng đầu tiên** của `sep` thành `Some([phần_trước, phần_sau])`; không khớp ⇒ `None`; `sep` rỗng ⇒ `Some([b"", b])`; `b` rỗng + `sep` khác rỗng ⇒ `None` (nghĩa Rust `split_once`). Từ `v0.25.0`.
- `bytes.rsplit_once(b: bytes, sep: bytes) -> list[bytes]?` — tách tại lần khớp **không chồng cuối cùng**: `Some([phần_trước, phần_sau])`; không khớp ⇒ `None`; `sep` rỗng ⇒ `Some([b, b""])`; `b` rỗng + `sep` khác rỗng ⇒ `None` (nghĩa Rust `rsplit_once`). Từ `v0.25.0`.
- `bytes.split(b: bytes, sep: bytes) -> list[bytes]` — tách tại mọi lần xuất hiện **không chồng** trái → phải, **giữ phần rỗng** (`b"a,,b"` với `b","` ⇒ `[b"a", b"", b"b"]`; không khớp ⇒ `[b]`; `b""` với `b","` ⇒ `[b""]`); `sep` rỗng ⇒ tách từng byte một (`b"abc"` ⇒ `[b"a", b"b", b"c"]`, `b""` ⇒ `[]`); kết quả vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên như `bytes.concat` (không panic).
- `bytes.replace(b: bytes, cũ: bytes, mới: bytes) -> bytes` — thay mọi lần xuất hiện **không chồng** trái → phải; không khớp ⇒ trả nguyên `b`; `cũ` rỗng ⇒ chèn `mới` tại mọi biên byte kể cả đầu/cuối (`len(b)+1` lần, như `str.replace`); kết quả vượt `MAX_BYTES` (10^7 byte) ⇒ trap tài nguyên (không panic). Từ `v0.25.0` (`ST-1502`/`VD-1070`/`ADR-054`), xử lý nhị phân thật (kể cả `0x00`/`0xFF`), không cần UTF-8.
- `bytes.get(b: bytes, i: int) -> Option[int]`
- `bytes.read_u16_le`, `read_u16_be`, `read_u32_le`, `read_u32_be`, `read_u64_le`, `read_u64_be`
- `bytes.write_u16_le`, `write_u16_be`, `write_u32_le`, `write_u32_be`, `write_u64_le`, `write_u64_be`

### `std/base64`

- `base64.encode(xs: list[int]) -> Result[str, Error]`
- `base64.encode_url(xs: list[int]) -> Result[str, Error]`
- `base64.decode(s: str) -> Result[list[int], Error]`
- `base64.decode_url(s: str) -> Result[list[int], Error]`
- `base64.encode_str(s: str) -> str`
- `base64.decode_str(s: str) -> Result[str, Error]`
- `base64.encode_bytes(b: bytes) -> str`
- `base64.decode_bytes(s: str) -> Result[bytes, Error]`
- `base64.encode_url_bytes(b: bytes) -> str`
- `base64.decode_url_bytes(s: str) -> Result[bytes, Error]`
- `base64.encode_url_str(s: str) -> str`
- `base64.decode_url_str(s: str) -> Result[str, Error]`

### `std/crypto` (phần liên quan)

- `crypto.sha256(s: str) -> str`
- `crypto.sha256_bytes(xs: list[int]) -> Result[str, Error]`
- `crypto.sha512(s: str) -> str`
- `crypto.sha512_bytes(xs: list[int]) -> Result[str, Error]`
- `crypto.hmac_sha256(key: str, msg: str) -> str`
- `crypto.hmac_sha512(key: str, msg: str) -> str`
- `crypto.ct_eq(a: str, b: str) -> bool`
- `crypto.hex_encode(xs: list[int]) -> Result[str, Error]`
- `crypto.hex_decode(s: str) -> Result[list[int], Error]`
