<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý bytes và mã hoá thực hành

`bytes` là **dãy byte** riêng, không phải `list[int]` và không phải `str`. Trang này chốt tạo,
cắt, hex, base64, băm/HMAC và các bẫy nhị phân — phần băm/rand nền xem
[`xu-ly-rand-va-bam.md`](xu-ly-rand-va-bam.md), chuỗi xem [`xu-ly-chuoi.md`](xu-ly-chuoi.md).

## 1. `bytes` là gì

- Literal `b"Vi\x00\xff"` chỉ nhận ASCII + `\xNN`; ký tự > `0x7F` trong literal là `VS0106`.
- `bytes.len` đếm **byte** (khác `str.len()` đếm scalar); in ra có tiền tố `b"…"`.
- `bytes` **có method-sugar như `str`/`list`** (R5c, `ST-816`): `b.len()`, `b.hex()`,
  `b.slice(i, j)`, `b.to_str()` ≡ `bytes.len(b)`, `bytes.hex(b)`, `bytes.slice(b, i, j)`,
  `bytes.to_str(b)`; dạng module vẫn dùng được.
- So sánh `bytes == bytes` và `<` theo thứ tự từ điển; `bytes == "abc"` là `VS0412`.

```python
use std/bytes

fn main():
    print(b"Vi")
    print(b"Vi\x00\xff")
    print(bytes.list(bytes.from_str("Vi")))
    match bytes.from_hex("5669"):
        Ok(b): print(bytes.hex(b))
        Err(e): print(e.message)
    match bytes.from_list([0x56, 0x69]):
        Ok(b): print(bytes.hex(b))
        Err(e): print(e.message)
    print(bytes.list(bytes.from_str("Vi")))
```

## 2. Tạo bytes: `from_str`, `from_hex`, `from_list`

| Hàm | Nhận | Trả |
|---|---|---|
| `bytes.from_str(s)` | `str` (UTF-8) | `bytes` |
| `bytes.from_hex(s)` | hex hoa/thường | `Result[bytes, Error]` |
| `bytes.from_list(xs)` | `list[int]` 0..=255 | `Result[bytes, Error]` |

`from_hex`/`from_list` báo **vị trí lỗi 0-based** trong chuỗi/danh sách nguồn. Cầu từ tệp:
`fs.read_bytes` trả `list[int]` (cần `cap[Dir]`), rồi `bytes.from_list`.

## 3. Hex và danh sách byte

`bytes.hex(b)` trả chuỗi hex **chữ thường**; `bytes.list(b)` trả `list[int]` — đây là cầu bắt
buộc để gọi `crypto.sha256_bytes`, `base64.encode`, `crypto.hex_encode` (các hàm này nhận
`list[int]`, **không** nhận `bytes`).

```python
use std/bytes

fn main():
    let b = bytes.from_str("ViScript ✓")
    print(bytes.len(b))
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

## 4. Cắt, nối, tìm

- `bytes.slice(b, i, j)` nửa mở, **clamp**, `j <= i` trả rỗng — không trap.
- `bytes.concat(a, b)` trả bytes mới (copy); nối trong vòng lặp lớn là O(n²), gom list rồi nối
  một lần.
- `bytes.index_of(b, mẫu)` trả `Option[int]` theo **byte**; mẫu rỗng ⇒ `Some(0)`.

## 5. Sang `str` và JSON

- `bytes.to_str(b)` giải mã UTF-8 **nghiêm ngặt**; byte hỏng/thiếu ⇒ `Err` (không thay thế).
- **Không nhét bytes thô vào JSON**: `json.encode` dùng `from_utf8_lossy`, bytes hỏng UTF-8 bị
  thay `�` **lặng lẽ** — không tròn vòng. Muốn nhị phân trong JSON, mã hoá `bytes.hex` hoặc
  base64 trước.

```python
use std/bytes

fn main():
    let bad = match bytes.from_list([255]):
        Ok(b): b
        Err(e): panic(e.message)
    match bytes.to_str(bad):
        Ok(s): print(s)
        Err(e): print("Err(" + e.message + ")")
    print(bad)
    let tot = match bytes.from_list([226, 156, 147]):
        Ok(b): b
        Err(e): panic(e.message)
    match bytes.to_str(tot):
        Ok(s): print("Ok(" + s + ")")
        Err(e): print(e.message)
    print(tot == b"\xe2\x9c\x93")
```

## 6. Base64: chuẩn và URL

- `base64.encode_str(s)` trả `str` trần; `base64.encode(list[int])` trả `Result[str, Error]`.
- Bản chuẩn dùng `+ /` và **có** padding `=`; bản URL dùng `- _` và **không** padding.
- Decode **nới padding**: `decode("Zg")` vẫn `Ok([102])`; nhưng sai bảng/ký tự/dư `=`
  (quá 2) là `Err`.
- `decode_str` giải mã UTF-8; byte không hợp lệ ⇒ `Err` (dùng `decode` nếu cần byte thô).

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
        Err(e): print("không UTF-8: " + e.message)
```

## 7. Băm, HMAC và so sánh hằng thời gian

- `crypto.sha256(str)`/`sha512(str)` trả **hex str** trực tiếp (không `Result`).
- `sha256_bytes(list[int])`/`sha512_bytes` trả `Result[str, Error]` — phải `bytes.list(b)`.
- `hmac_sha256(key, msg)`/`hmac_sha512` nhận **hai `str`**, key **trước**, trả hex; không có bản
  nhận `bytes`.
- `crypto.ct_eq(a, b)` so sánh hằng thời gian (vẫn lộ **độ dài**) — dùng cho MAC, đừng dùng `==`.
- `crypto.hex_encode(list[int])` trả `Result[str]`; chỉ số lỗi **1-based** (khác `bytes.from_list`
  0-based).

```python
use std/bytes
use std/crypto

fn main():
    print(crypto.sha256("abc"))
    print(crypto.sha256_bytes(bytes.list(bytes.from_str("abc"))))
    print(crypto.sha512("abc").len())
    print(crypto.hmac_sha256("key", "msg"))
    print(crypto.hmac_sha256("msg", "key"))
    print(crypto.ct_eq("abc", "abc"))
    print(crypto.hex_encode([0, 255]))
```

## 8. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Chuỗi → bytes | `bytes.from_str(s)` |
| Hex → bytes | `bytes.from_hex(s)` |
| List số → bytes | `bytes.from_list(xs)` |
| Bytes → hex/list | `bytes.hex(b)` / `bytes.list(b)` |
| Cắt/nối/tìm | `bytes.slice` / `concat` / `index_of` |
| Bytes → chuỗi | `bytes.to_str(b)` (nghiêm ngặt, `Err` nếu hỏng) |
| Nhị phân trong JSON | `bytes.hex` hoặc base64 trước |
| Base64 chuẩn/URL | `encode`/`encode_url` + `decode`/`decode_url` |
| Băm chuỗi | `crypto.sha256(str)` (hex) |
| Băm nhị phân | `crypto.sha256_bytes(bytes.list(b))` |
| MAC | `hmac_sha256(key, msg)` + `ct_eq` |

Bẫy thường gặp:

- **`bytes` không phải `str`/`list[int]`** — có sugar như trên nhưng không `bytes == "abc"`.
- **`len` là byte**, còn `str.len()` là scalar — đừng lẫn khi cắt buffer.
- **Hash trả hex str**, không phải bytes; `sha256(b)` là `VS0412` — phải `bytes.list(b)`.
- **HMAC chỉ nhận `str`**, key đứng trước; đảo tham số ra MAC khác (không báo lỗi).
- **Base64 decode nới padding**, encode URL không padding; sai ký tự là `Err`.
- **`to_str` nghiêm ngặt**, còn `json.encode` bytes hỏng là **lossy lặng lẽ** — đừng dùng JSON
  thô cho nhị phân.
- **Chỉ số lỗi lệch**: `bytes.from_list` 0-based, `crypto.hex_encode` 1-based.
- **Nối bytes trong vòng lặp là O(n²)** — gom list rồi `concat` một lần.
