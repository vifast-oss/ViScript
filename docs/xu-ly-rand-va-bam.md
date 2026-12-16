<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý ngẫu nhiên, băm và mã hoá thực hành

`std.rand` (Xoshiro256\*\*), `std.crypto` (CSPRNG, SHA-256/512, HMAC, hex), `std.base64` và `std.bytes`
phục vụ token, kiểm toàn vẹn và mã hoá dữ liệu. Trang này phân biệt ba kiểu `str`/`bytes`/
`list[int]`, cách làm **tất định** bằng `rand.seeded`, và các bẫy bảo mật thường gặp.

Bytes chuyên sâu (literal, hex/list, slice, base64 chuẩn & URL, SHA/HMAC, JSON lossy): [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md).

## 1. Ba kiểu dữ liệu và cầu nối

- `str` là UTF-8; `bytes` là kiểu riêng (đếm theo **byte**, không theo ký tự); `list[int]` là
  danh sách số `0..=255` dùng cho API base64.
- `bytes.from_str`/`bytes.to_str` chuyển `str` ↔ `bytes`; `bytes.list`/`bytes.from_list`
  chuyển `bytes` ↔ `list[int]`; `bytes.from_hex`/`bytes.hex` cho hex.
- `crypto.sha256`/`sha512`/`hmac_*` nhận `str`; bản `*_bytes` nhận `list[int]` và trả `Result`.

```python
use std/bytes
use std/crypto

fn main():
    let b = bytes.from_str("abc")
    print(bytes.len(b))
    print(bytes.hex(b))
    print(crypto.sha256("abc"))
    print(crypto.sha256_bytes(bytes.list(b)))
    match bytes.from_hex("00FFab"):
        Ok(x): print(bytes.hex(x))
        Err(e): print("hex lỗi: " + e.message)
```

## 2. Ngẫu nhiên tất định: `rand.seeded`

`rand.seeded(n)` đặt seed cho **phiên** (luôn `Ok(())`); sau đó `rand.int/choice/shuffle` cho
cùng kết quả ở mọi lần chạy — dùng trong test/giáo trình. `rand.int(min, max)` lấy **cả hai
đầu**; `rand.shuffle` trả **list mới**, list gốc không đổi.

```python
use std/rand

fn main():
    rand.seeded(42)
    print(rand.int(0, 10))
    print(rand.choice(["a", "b", "c"]))  # Some("a"/"b"/"c")
    let xs = [1, 2, 3, 4, 5]
    let ys = rand.shuffle(xs)
    print(ys)
    print(xs)
```

## 3. Không seed: chỉ in độ dài

Không gọi `seeded` thì nguồn ngẫu nhiên lấy thời gian + pid, **khác mỗi phiên** — đừng in giá
trị thô trong tài liệu/test. `rand.bytes(n)` trả `list[int]` (trần 1 MiB), `rand.uuid()` trả
chuỗi 36 ký tự. Đây **không phải CSPRNG**: không dùng cho mật khẩu/token bảo mật.

```python
use std/rand

fn main():
    print(rand.bytes(16).len())
    print(rand.uuid().len())
```

## 3b. Bí mật thật: CSPRNG trong `std.crypto`

Từ `VD-765` (ADR-015), `std.crypto` có ba hàm đọc nguồn ngẫu nhiên **của HĐH**
(`/dev/urandom`, 0 dependency, 0 `unsafe`):

- `crypto.random_bytes(n)` → `Result[bytes, Error]` — `n` byte thô (`1..=65536`).
- `crypto.random_token(n)` → `Result[str, Error]` — base64url **không padding** của `n` byte
  (32 byte ⇒ 43 ký tự), hợp cookie/header.
- `crypto.uuid_v4()` → `Result[str, Error]` — UUID v4 chuẩn (36 ký tự, bit version/variant đã đặt).

```python
use std/crypto

fn main():
    match crypto.random_token(16):
        Ok(t): print(t.len())          # 22
        Err(e): print(e.message)
    match crypto.uuid_v4():
        Ok(u): print(u.slice(14, 15))  # "4"
        Err(e): print(e.message)
```

Biên: `n` ngoài `1..=65536` là `Err` **dữ liệu** (không trap). Từ `ST-873` (`VD-897`), Windows dùng
`ring::rand::SystemRandom` qua feature `windows-csprng` (0 `unsafe`, 0 package Cargo mới); Unix giữ
`/dev/urandom`; WASI/không bật feature ⇒ trap `VS0604`. Đừng hạ cấp về `rand.*`. Ví dụ chạy được:
[`../web/server/static/content/examples/crypto-ngau-nhien.vis`](../web/server/static/content/examples/crypto-ngau-nhien.vis).

## 4. Băm dữ liệu: `crypto.sha256`, `sha512`

`crypto.sha256(s)`/`sha512(s)` trả hex **chữ thường**, không `Result`. `sha256_bytes`/
`sha512_bytes` nhận `list[int]` và trả `Result[str, Error]` (phần tử ngoài `0..=255` ⇒ `Err`).
SHA-256 **không phải** hàm băm mật khẩu: ví dụ dưới chỉ minh hoạ salt; sản phẩm thật cần
Argon2/bcrypt (chưa có trong `std`).

```python
use std/crypto

fn main():
    let ho = crypto.sha256("salt-co-dinh-de-minh-hoa:mat-khau-123")
    print(ho.len())
    print(crypto.sha512("abc").len())
    print(crypto.sha256("abc") == ho)
    match crypto.sha256_bytes([0, 255]):
        Ok(s): print(s.len())
        Err(e): print(e.message)
```

## 5. HMAC và so sánh hằng thời gian: `hmac_sha256`, `ct_eq`

`hmac_sha256(key, msg)`/`hmac_sha512` nhận hai `str` và trả hex (không `Result`). Khi so sánh
MAC/token, dùng `crypto.ct_eq(a, b)` thay `==` để giảm lộ thời gian; hàm vẫn lộ **độ dài**
(so sánh trên độ dài ngắn hơn + cờ lệch độ dài).

```python
use std/crypto

fn main():
    let mac = crypto.hmac_sha256("key", "msg")
    print(mac.len())
    print(crypto.ct_eq(mac, mac))
    print(crypto.ct_eq(mac, crypto.hmac_sha256("key", "msg2")))
    print(crypto.hmac_sha512("key", "msg").len())
```

## 6. Base64 chuẩn và URL-safe

`base64.encode(list[int])` dùng bảng chuẩn `+/` **có** padding `=`; `encode_url` dùng `-_`
**không** padding. `decode` chỉ nhận bảng chuẩn, `decode_url` chỉ nhận bảng URL — giải mã sai
bảng hoặc ký tự lạ ⇒ `Err` (không trap). `encode_str`/`decode_str` là đường tắt cho `str`
UTF-8; `decode_str` từ chối byte không phải UTF-8.

```python
use std/base64

fn main():
    print(base64.encode_str("foo"))
    print(base64.encode([251, 255]))
    print(base64.encode_url([251, 255]))
    print(base64.decode_url("-_8"))
    print(base64.decode_str("Zm9v"))
    match base64.decode("-_8"):
        Ok(_): print("không thể tới đây")
        Err(e): print("sai bảng: " + e.message)
```

## 7. Checksum nhanh: `hash.crc32`

`hash.crc32(bytes)` trả **CRC-32/ISO-HDLC (IEEE)** dạng `int` không dấu `0..=4294967295`,
cùng giá trị với Python `zlib.crc32`, Go `crc32.ChecksumIEEE`, C# `System.IO.Hashing.Crc32`.
Đây là checksum **không mật mã**: dùng kiểm tra tải file/cache key/phát hiện sửa bit, **không**
dùng thay `crypto.sha256` khi cần chống giả mạo. Đầu vào là `bytes`; chuỗi đổi bằng
`bytes.from_str`.

```python
use std/bytes
use std/hash

fn main():
    print(hash.crc32(bytes.from_str("")))                         # 0
    print(hash.crc32(bytes.from_str("123456789")))                # 3421780262 (0xCBF43926)
    print(hash.crc32(bytes.from_str("The quick brown fox jumps over the lazy dog")))
    print(hash.crc32(bytes.from_str("Tiếng Việt")))               # 1010232344
```

> **Cảnh báo bảo mật (đọc trước khi dùng `rand.*`)**: `rand.*` là **PRNG phi mã hoá** — cùng seed
> cho cùng dãy, và trạng thái đoán được. **Không** dùng để sinh token, khoá phiên, muối (salt),
> nonce hay UUID bảo mật. Dùng **`crypto.random_bytes/random_token/uuid_v4`** (§3b, CSPRNG của
> HĐH) cho mọi bí mật; `rand.*` chỉ dành cho mô phỏng/test.

## 8. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Ngẫu nhiên tất định trong test | `rand.seeded(n)` rồi `rand.int/choice/shuffle` |
| **Token/khoá/UUID bảo mật** | `crypto.random_token` / `random_bytes` / `uuid_v4` (CSPRNG) |
| Token/hash minh hoạ | `crypto.sha256`/`sha512` |
| MAC có khoá | `crypto.hmac_sha256`/`hmac_sha512` |
| So sánh MAC/token | `crypto.ct_eq` |
| Nhị phân ↔ text | `base64.encode_str`/`decode_str` (chuẩn), `encode_url`/`decode_url` |
| Checksum tải file/cache key | `hash.crc32(bytes)` (không mật mã) |
| Hex ↔ bytes | `bytes.hex`/`from_hex`, `crypto.hex_encode`/`hex_decode` |

Bẫy thường gặp:

- **`rand` không seed ⇒ khác mỗi lần**; `seeded` chỉ tất định trong phiên, không phải CSPRNG.
- **`shuffle` không tại chỗ** — phải gán kết quả; list gốc giữ nguyên.
- **`rand.bytes` trả `list[int]`**, không phải `bytes`; `rand.int` lấy **cả** `min` và `max`.
- **`bytes` ≠ `list[int]`** — dùng `bytes.list`/`from_list`, đừng truyền thẳng.
- **CRC-32 không chống giả mạo** — kẻ tấn công sửa dữ liệu kèm checksum; dùng `crypto.sha256`/HMAC khi cần toàn vẹn có xác thực.
- **Base64 URL-safe khác bảng chuẩn** và thiếu padding; giải mã chéo bảng ⇒ `Err`.
- **HMAC chỉ nhận `str`**; dữ liệu nhị phân phải hex/base64 trước, và key là đối số **đầu**.
- **`ct_eq` chỉ `str, str`**, vẫn lộ độ dài; không thay `==` cho dữ liệu thường.
- **Hex xuất luôn chữ thường**, nhập nhận cả hoa/thường; lỗi decode/hex/UTF-8 là `Err` phải
  `match`; `rand.choice([])` trả `None`; biên sai của `rand` (`min > max`, `bytes` âm, `bytes(n)` vượt trần) vẫn là **trap**.
