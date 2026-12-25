<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý ngẫu nhiên, băm và mã hoá trong ViScript

## Mục tiêu

Tài liệu này trình bày một cách có hệ thống các cơ chế sinh số ngẫu nhiên, băm mật mã, mã xác thực thông điệp (HMAC) và mã hoá biểu diễn dữ liệu trong ViScript v0.34.0. Mục tiêu chính gồm:

- Phân biệt rõ ràng hai lớp nguồn ngẫu nhiên: bộ sinh giả ngẫu nhiên có thể tái lập (PRNG) và bộ sinh ngẫu nhiên mật mã học dựa trên hệ điều hành (CSPRNG).
- Làm rõ mô hình kiểu dữ liệu (`str`, `bytes`, `list[int]`) và các phép chuyển đổi giữa chúng.
- Cung cấp các ví dụ thực hành đúng với API `std/*`, đồng thời nêu các giới hạn, điều kiện lỗi và lưu ý an toàn cần tuân thủ.

## Phạm vi

Tài liệu áp dụng cho ViScript v0.34.0 với các mô-đun sau:

- `std/rand`: PRNG Xoshiro256\*\* cho mô phỏng, kiểm thử và minh hoạ có thể tái lập.
- `std/crypto`: CSPRNG của hệ điều hành, hàm băm SHA-256/SHA-512, HMAC-SHA-256/SHA-512, so sánh hằng thời gian và tiện ích mã hoá/giải mã hex.
- `std/base64`: mã hoá/giải mã Base64 (bảng chuẩn và biến thể URL-safe).
- `std/bytes`: kiểu dữ liệu byte và các phép chuyển đổi giữa `str`, `bytes`, `list[int]`, hex.
- `std/hash`: hàm kiểm tra CRC-32 (không phải cơ chế mật mã).

Ngoài phạm vi: các hàm dẫn xuất khoá/băm mật khẩu chuyên dụng như Argon2, bcrypt hay scrypt hiện chưa có trong thư viện chuẩn.

## Sinh số ngẫu nhiên (PRNG/CSPRNG)

### Mô hình kiểu dữ liệu và phép chuyển đổi

Trước khi thao tác với dữ liệu ngẫu nhiên hoặc dữ liệu nhị phân, cần phân biệt ba biểu diễn thường gặp:

- `str`: chuỗi UTF-8.
- `bytes`: dãy byte riêng biệt (độ dài tính theo byte, không phải theo ký tự Unicode).
- `list[int]`: danh sách số nguyên trong miền `0..=255`, thường dùng làm đầu vào/đầu ra của một số API.

Các phép chuyển đổi cơ bản:

- `bytes.from_str` / `bytes.to_str`: chuyển giữa `str` và `bytes`.
- `bytes.list` / `bytes.from_list`: chuyển giữa `bytes` và `list[int]`.
- `bytes.from_hex` / `bytes.hex`: chuyển giữa biểu diễn hex và `bytes`.

Lưu ý về chữ ký API: `crypto.sha256` / `crypto.sha512` / `crypto.hmac_*` nhận `str`; các biến thể `*_bytes` nhận `list[int]` và trả về `Result`.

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

### PRNG có thể tái lập: `std/rand` với hạt giống

`std/rand` hiện thực PRNG Xoshiro256\*\*. Khi cần kết quả lặp lại được (ví dụ trong kiểm thử tự động hoặc giáo trình), chương trình nên đặt hạt giống bằng `rand.seeded(n)`. Trong cùng một phiên chạy, cùng một hạt giống và cùng một trình tự lời gọi sẽ cho cùng kết quả.

- `rand.seeded(n)` đặt hạt giống cho phiên (trả `Ok(())`).
- `rand.int(min, max)` sinh số nguyên trong đoạn đóng `[min, max]` (bao gồm cả hai đầu mút).
- `rand.choice(xs)` chọn một phần tử từ danh sách và trả `Some(...)`; nếu danh sách rỗng trả `None`.
- `rand.shuffle(xs)` trả về **danh sách mới** đã xáo trộn; danh sách gốc không bị thay đổi.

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

### PRNG không đặt hạt giống

Khi không gọi `rand.seeded`, nguồn khởi tạo của `std/rand` phụ thuộc vào thời gian và mã tiến trình, do đó kết quả sẽ khác nhau giữa các phiên chạy. Vì tính không tất định này, không nên đưa giá trị thô vào kiểm thử so khớp chính xác hay tài liệu kỳ vọng đầu ra cố định.

- `rand.bytes(n)` trả `list[int]` có `n` phần tử (giới hạn tối đa 1 MiB).
- `rand.uuid()` trả chuỗi UUID dạng văn bản dài 36 ký tự.

Các hàm `rand.*` **không phải CSPRNG**. Chúng không thích hợp cho mật khẩu, token xác thực, khoá phiên, giá trị salt, nonce hay bất kỳ bí mật bảo mật nào.

```python
use std/rand

fn main():
    print(rand.bytes(16).len())
    print(rand.uuid().len())
```

### CSPRNG của hệ điều hành: `std/crypto`

Đối với nhu cầu sinh bí mật, `std/crypto` cung cấp các hàm đọc trực tiếp từ nguồn ngẫu nhiên của hệ điều hành (trên Unix sử dụng `/dev/urandom`; trên Windows sử dụng nguồn ngẫu nhiên hệ thống tương ứng). Các hàm này không dựa vào `std/rand`.

- `crypto.random_bytes(n)` → `Result[bytes, Error]`: sinh `n` byte ngẫu nhiên, với `n` thuộc `1..=65536`.
- `crypto.random_token(n)` → `Result[str, Error]`: sinh token dạng base64url **không padding** từ `n` byte ngẫu nhiên (ví dụ `n = 32` cho chuỗi dài 43 ký tự), phù hợp cho cookie hoặc header.
- `crypto.uuid_v4()` → `Result[str, Error]`: sinh UUID phiên bản 4 chuẩn (36 ký tự, đã đặt đúng bit phiên bản và biến thể).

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

Khuyến nghị: với mọi giá trị cần tính bất đoán về mặt bảo mật, sử dụng `crypto.random_bytes` / `crypto.random_token` / `crypto.uuid_v4`; chỉ sử dụng `rand.*` cho mô phỏng, trò chơi, hoặc kiểm thử có kiểm soát.

## Băm/HMAC/mã hoá

### Băm SHA-256 và SHA-512

`crypto.sha256(s)` và `crypto.sha512(s)` nhận `str` và trả về chuỗi hex chữ thường (không bọc `Result`). Các biến thể `crypto.sha256_bytes(xs)` và `crypto.sha512_bytes(xs)` nhận `list[int]` (mỗi phần tử phải thuộc `0..=255`) và trả `Result[str, Error]`.

Cần nhấn mạnh: SHA-256/SHA-512 là hàm băm mật mã dùng cho kiểm toàn vẹn dữ liệu, **không phải** hàm băm mật khẩu. Ví dụ có salt dưới đây chỉ mang tính minh hoạ; trong hệ thống thực tế, cần dùng thuật toán chuyên dụng cho mật khẩu (chẳng hạn Argon2 hoặc bcrypt) khi thư viện chuẩn hỗ trợ.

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

### HMAC và so sánh hằng thời gian

`crypto.hmac_sha256(key, msg)` và `crypto.hmac_sha512(key, msg)` nhận hai tham số `str` (khoá và thông điệp, theo đúng thứ tự này) và trả về chuỗi hex (không bọc `Result`).

Khi so sánh MAC hoặc token bí mật, nên dùng `crypto.ct_eq(a, b)` thay vì `==` để giảm rủi ro rò rỉ thông tin qua khác biệt thời gian thực thi. Tuy nhiên, `ct_eq` chỉ nhận `str` và vẫn làm lộ **độ dài** (hàm so sánh trên độ dài ngắn hơn rồi cộng thêm cờ khác độ dài), vì vậy không xem đây là phép so sánh an toàn cho mọi kiểu dữ liệu.

```python
use std/crypto

fn main():
    let mac = crypto.hmac_sha256("key", "msg")
    print(mac.len())
    print(crypto.ct_eq(mac, mac))
    print(crypto.ct_eq(mac, crypto.hmac_sha256("key", "msg2")))
    print(crypto.hmac_sha512("key", "msg").len())
```

### Base64 chuẩn và Base64 URL-safe

`std/base64` hỗ trợ hai biến thể:

- Bảng chuẩn (`+/`, có padding `=`): `base64.encode(list[int])` và `base64.decode(str)`.
- Biến thể URL-safe (`-_`, không padding): `base64.encode_url(list[int])` và `base64.decode_url(str)`.

Hai biến thể **không tương thích** với nhau khi giải mã: giải mã chéo bảng hoặc gặp ký tự không hợp lệ sẽ trả `Err` (không gây trap).

Các hàm tiện lợi cho chuỗi UTF-8:
- `base64.encode_str(s)` trả `str`.
- `base64.decode_str(s)` trả `Result[str, Error]` và sẽ báo lỗi nếu dữ liệu giải mã không phải UTF-8 hợp lệ.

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

### Kiểm tra nhanh bằng CRC-32 (không mật mã)

`hash.crc32(bytes)` trả giá trị CRC-32/ISO-HDLC (IEEE) dưới dạng số nguyên không dấu trong miền `0..=4294967295`. Giá trị này tương thích với `zlib.crc32` (Python), `crc32.ChecksumIEEE` (Go), và `System.IO.Hashing.Crc32` (C#).

CRC-32 chỉ phù hợp cho kiểm tra lỗi ngẫu nhiên (ví dụ kiểm tra tải tệp, khoá cache, phát hiện hỏng bit). Đây **không** phải cơ chế chống giả mạo: kẻ tấn công có thể sửa dữ liệu và tính lại checksum tương ứng. Khi cần đảm bảo toàn vẹn có xác thực, hãy dùng `crypto.sha256`/`crypto.sha512` hoặc HMAC.

```python
use std/bytes
use std/hash

fn main():
    print(hash.crc32(bytes.from_str("")))                         # 0
    print(hash.crc32(bytes.from_str("123456789")))                # 3421780262 (0xCBF43926)
    print(hash.crc32(bytes.from_str("The quick brown fox jumps over the lazy dog")))
    print(hash.crc32(bytes.from_str("Tiếng Việt")))               # 1010232344
```

## Ví dụ thực hành

Ví dụ sau kết hợp các mô-đun để minh hoạ một luồng điển hình: sinh token bằng CSPRNG, tạo và xác minh HMAC, mã hoá dữ liệu nhị phân sang Base64, và sinh dữ liệu tái lập cho kiểm thử.

```python
use std/crypto
use std/rand
use std/bytes
use std/base64

fn main():
    # 1) Sinh token bí mật (CSPRNG). Chỉ in độ dài để tránh đưa bí mật vào log.
    match crypto.random_token(16):
        Ok(tok):
            print(tok.len())          # 22
        Err(e):
            print(e.message)

    # 2) Tạo HMAC cho thông điệp và xác minh bằng so sánh hằng thời gian.
    let khoa = "khoa-minh-hoa"
    let thong_diep = "don-hang=42"
    let mac = crypto.hmac_sha256(khoa, thong_diep)
    print(crypto.ct_eq(mac, crypto.hmac_sha256(khoa, thong_diep)))  # true
    print(crypto.ct_eq(mac, crypto.hmac_sha256(khoa, "don-hang=43"))) # false

    # 3) Mã hoá dữ liệu nhị phân sang Base64 để truyền tải dạng văn bản.
    let du_lieu = bytes.list(bytes.from_str("ViScript"))
    match base64.encode(du_lieu):
        Ok(s): print(s)
        Err(e): print(e.message)

    # 4) Dãy giá trị tái lập cho kiểm thử (PRNG có hạt giống).
    rand.seeded(7)
    print(rand.int(1, 6))
    print(rand.shuffle([1, 2, 3]))
```

## Trường hợp biên/giới hạn an toàn

### Giới hạn và điều kiện lỗi

| API | Điều kiện hợp lệ | Hành vi khi vi phạm |
|---|---|---|
| `rand.seeded(n)` | Số nguyên `n` bất kỳ | Trả `Ok(())` trong phiên |
| `rand.int(min, max)` | `min <= max` | Vi phạm miền là trap |
| `rand.bytes(n)` | `n >= 0` và không vượt trần 1 MiB | Giá trị âm hoặc vượt trần là trap |
| `rand.choice(xs)` | Danh sách có thể rỗng | Danh sách rỗng trả `None` |
| `crypto.random_bytes(n)` | `n` trong `1..=65536` | Ngoài miền trả `Err` (không trap) |
| `crypto.random_token(n)` | `n` trong `1..=65536` | Ngoài miền trả `Err` (không trap) |
| `crypto.sha256_bytes(xs)` / `crypto.sha512_bytes(xs)` | Mỗi phần tử thuộc `0..=255` | Phần tử ngoài miền trả `Err` |
| `crypto.hex_decode(s)` | Chuỗi hex hợp lệ | Chuỗi không hợp lệ trả `Err` |
| `base64.decode(s)` / `base64.decode_url(s)` | Đúng bảng và ký tự hợp lệ | Sai bảng/ký tự trả `Err` (không trap) |
| `base64.decode_str(s)` | Base64 hợp lệ và kết quả là UTF-8 | Không phải UTF-8 hoặc dữ liệu sai trả `Err` |

### Lưu ý an toàn

- **Phân biệt PRNG và CSPRNG**: `rand.*` là PRNG phi mật mã; cùng hạt giống cho cùng dãy và trạng thái có thể bị suy đoán. Không dùng `rand.*` cho token, khoá phiên, salt, nonce hay UUID bảo mật. Hãy dùng `crypto.random_bytes` / `crypto.random_token` / `crypto.uuid_v4`.
- **Tính tất định chỉ trong phiên**: `rand.seeded` tạo tính tái lập trong một phiên chạy; không coi đây là nguồn bí mật.
- **`rand.shuffle` không thay đổi tại chỗ**: hàm trả về danh sách mới; danh sách gốc giữ nguyên.
- **Khác biệt kiểu dữ liệu**: `rand.bytes(n)` trả `list[int]`, không phải `bytes`. Khi API yêu cầu `bytes` hoặc `list[int]`, cần chuyển đổi tường minh bằng `bytes.list` / `bytes.from_list`.
- **CRC-32 không chống giả mạo**: chỉ dùng cho phát hiện lỗi ngẫu nhiên; không dùng thay cho hàm băm mật mã hoặc HMAC khi cần chống sửa đổi có chủ đích.
- **HMAC nhận `str`**: hai đối số của `hmac_sha256`/`hmac_sha512` là `str`, trong đó khoá là đối số đầu tiên. Dữ liệu nhị phân cần được biểu diễn (ví dụ hex hoặc base64) trước khi đưa vào.
- **`crypto.ct_eq` có giới hạn**: chỉ so sánh `str` với `str` và vẫn làm lộ độ dài. Không dùng làm phép thay thế cho `==` trong mọi ngữ cảnh dữ liệu thông thường.
- **Base64 chuẩn và URL-safe không thay thế được nhau**: hai biến thể khác bảng ký tự và quy ước padding; giải mã chéo bảng sẽ cho `Err`.
- **Biểu diễn hex**: đầu ra hex là chữ thường; đầu vào giải mã chấp nhận cả chữ hoa và chữ thường. Các lỗi giải mã/định dạng/UTF-8 được báo bằng `Err` và cần được xử lý bằng `match`.
- **Môi trường không hỗ trợ CSPRNG**: trên môi trường WASI hoặc khi tính năng CSPRNG không được bật, các hàm CSPRNG có thể gây trap `VS0604`.

## Tham chiếu

- Tài liệu chuyên sâu về bytes, literal, hex, slice, Base64 và JSON lossy: [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md)
- Ví dụ chạy được (CSPRNG): [`../web/server/static/content/examples/crypto-ngau-nhien.vis`](../../web/server/static/content/examples/crypto-ngau-nhien.vis)
