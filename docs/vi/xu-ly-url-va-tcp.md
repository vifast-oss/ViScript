<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý URL và TCP trong ViScript

## Mục tiêu

Tài liệu này mô tả cách sử dụng hai mô-đun thư viện chuẩn `std/url` và `std/net` để xử lý địa chỉ URL, chuỗi truy vấn (query string), và kết nối TCP ở mức thấp. Nội dung tập trung vào hành vi thực tế của từng hàm, điều kiện lỗi, và các ràng buộc an toàn cần tuân thủ khi viết chương trình.

## Phạm vi

- **`std/url`**: thao tác thuần túy trên chuỗi URL/query (phân tích, ghép, mã hóa/giải mã). Mô-đun này không thực hiện truy cập mạng và cho kết quả tất định.
- **`std/net`**: TCP thô (`"C<n>"` kết nối, `"L<n>"` listener) và từ `main`/`0.13.0` chưa phát hành (`ST-1379`) thêm UDP (`"U<n>"`) + DNS `resolve`. Mọi thao tác mạng cần quyền `cap[Net]`.
- Tài liệu không bao phủ HTTP ở mức giao thức ứng dụng; với nhu cầu HTTP/HTTPS, nên dùng `std/http` (xem tài liệu hướng dẫn HTTP).

### Lựa chọn mô-đun theo nhu cầu

| Nhu cầu | Mô-đun/hàm khuyến nghị | Ghi chú |
|---|---|---|
| Tách hoặc ghép URL, xử lý query | `std/url` | Thuần chuỗi, không cần mạng |
| Gọi HTTP/HTTPS | `std/http` + `cap[Net]` | Không cần tự ghép TCP |
| Viết giao thức TCP tùy chỉnh | `std/net` + `cap[Net]` | TCP thô, tay cầm mờ `C<n>`/`L<n>` |
| Gửi/nhận datagram UDP, phân giải DNS | `std/net` + `cap[Net]` | `udp_bind`/`udp_send_to`/`udp_recv_from`/`udp_close`, `resolve` (`main`/`0.13.0`) |
| Lắng nghe trên LAN/container | `net.listen` / `http.serve` với `0.0.0.0`, `[::]` hoặc IP LAN | Phía máy khách HTTP (`http://`) vẫn chỉ cho phép loopback |

## Xử lý URL và query

### Phân tích và ghép URL

`url.parse(s)` trả về `Result[map[str,str], Error]`. Khi thành công, bản đồ kết quả luôn có đủ 7 khóa: `scheme`, `userinfo`, `host`, `port`, `path`, `query`, `fragment`. Thành phần vắng mặt được biểu diễn bằng chuỗi rỗng `""`. Hàm không giải mã percent-encoding bên trong các thành phần.

`url.join(base, rel)` ghép URL tương đối theo RFC 3986. Tham số `base` phải là URL tuyệt đối (có `scheme`); nếu không, hàm trả về `Err`.

```python
use std/url

fn main():
    let u = match url.parse("https://user:pass@example.com:8080/a/b?x=1&y=2#top"):
        Ok(v): v
        Err(e): panic(e.message)
    print(u["scheme"])
    print(u["host"])
    print(u["port"])
    print(u["path"])
    print(u["query"])
    print(url.join("https://example.com/a/b", "../c"))
    match url.join("a/b", "c"):
        Ok(s): print(s)
        Err(e): print("join lỗi: " + e.message)
```

### Chuỗi truy vấn (query string)

- `url.parse_query(s)` trả về `map[str,str]`. Dấu `+` được giải mã thành khoảng trắng. Khi một khóa xuất hiện nhiều lần, giá trị cuối cùng được giữ (last-wins), nhưng **thứ tự xuất hiện đầu tiên** của khóa được bảo toàn trong bản đồ.
- `url.build_query(map)` sắp xếp khóa theo thứ tự từ điển và mã hóa khoảng trắng bằng `%20` (không dùng `+`). Do khác biệt về quy ước mã hóa và thứ tự, round-trip `parse_query` → `build_query` có thể làm thay đổi biểu diễn bề mặt (thứ tự khóa, dạng `+`/`%20`).

```python
use std/url

fn main():
    let q = url.parse_query("a=1&b=hai+ba&c=%C3%A9")
    print(q)
    print(url.build_query({"b": "hai ba", "a": "1"}))
```

### Mã hóa và giải mã percent-encoding

- `url.encode(s)` giữ nguyên các byte không dành riêng theo RFC 3986 (`A-Z`, `a-z`, `0-9`, `-`, `.`, `_`, `~`); các byte còn lại được mã hóa thành `%XX` với chữ cái thập lục phân viết hoa. Khoảng trắng được mã hóa thành `%20`.
- `url.decode(s)` là phép giải mã percent-encoding; hàm **không** chuyển `+` thành khoảng trắng (chỉ `parse_query` áp dụng quy ước đó). Hàm trả `Err` nếu gặp chuỗi `%` không hợp lệ hoặc kết quả sau giải mã không phải UTF-8 hợp lệ.
- Không nên mã hóa một chuỗi đã được mã hóa, vì ký tự `%` sẽ bị mã hóa thành `%25`.

```python
use std/url

fn main():
    print(url.encode("a b/c?"))
    print(url.encode("%20"))
    match url.decode("hai%20ba"):
        Ok(s): print(s)
        Err(e): print(e.message)
    print(url.decode("a+b"))
    match url.decode("%ZZ"):
        Ok(s): print(s)
        Err(e): print("decode lỗi: " + e.message)
```

## UDP và DNS trên `main` (`0.13.0` chưa phát hành)

Từ `ST-1379`, `std/net` có thêm 6 hàm host native (WASI ⇒ `VS0604`, frame async trả `Err` rõ thay vì chặn):

| Hàm | Ý nghĩa |
|---|---|
| `net.udp_bind(addr)` | Bind UDP (`"127.0.0.1:0"`), trả handle mờ `U<n>`; cần `cap[Net]` cho địa chỉ bind. |
| `net.udp_local_addr(h)` | Lấy địa chỉ cục bộ `ip:cổng`. |
| `net.udp_send_to(h, addr, data)` | Gửi datagram UTF-8 (payload ≤ 65507 byte), trả số byte; cần `cap[Net]` cho đích. |
| `net.udp_recv_from(h, max_bytes, timeout_ms)` | Nhận datagram; `max_bytes` trong `1..=65507`, `timeout_ms = 0` = chặn, âm ⇒ `Err`; trả map `{data, from, bytes}` đều `str`; dữ liệu non-UTF-8 ⇒ `Err`; phần dư bị cắt đúng ngữ nghĩa UDP. |
| `net.udp_close(h)` | Đóng handle UDP; `net.close(h)` cũng đóng được `U<n>`. |
| `net.resolve(host)` | IP literal ⇒ 1 phần tử; tên miền ⇒ resolver OS (lọc trùng, IPv4 trước); không nhận `host:port`, rỗng/khoảng trắng ⇒ `Err`; cần `cap[Net]` cho host. |

```python
use std/net
use std/map

fn main(quyen: cap[Net] @ "127.0.0.1"):
    match net.udp_bind("127.0.0.1:0"):
        Ok(a):
            match net.udp_bind("127.0.0.1:0"):
                Ok(b):
                    let ab = match net.udp_local_addr(b):
                        Ok(s): s
                        Err(e): panic(e.message)
                    net.udp_send_to(a, ab, "xin chào")
                    match net.udp_recv_from(b, 64, 1000):
                        Ok(goi): print(map.get_or(goi, "data", "?"))
                        Err(e): print(e.message)
                Err(e): print(e.message)
        Err(e): print(e.message)
```

## TCP/net cơ bản

Mô-đun `std/net` cung cấp API TCP mức thấp. Tay cầm kết nối/listener là chuỗi mờ do runtime cấp; chương trình không truy cập trực tiếp địa chỉ socket bên trong tay cầm.

Các hàm chính:

| Hàm | Ý nghĩa |
|---|---|
| `net.listen(addr)` | Lắng nghe TCP tại địa chỉ chỉ định, trả về tay cầm listener |
| `net.local_addr(listener)` | Lấy địa chỉ cục bộ thực tế của listener (hữu ích khi dùng cổng `0`) |
| `net.connect(addr)` | Kết nối TCP tới địa chỉ (mặc định timeout 1000 ms) |
| `net.accept_timeout(listener, timeout_ms)` | Chấp nhận một kết nối đang chờ; `timeout_ms = 0` nghĩa là chờ vô hạn |
| `net.read(handle, n, timeout_ms)` | Đọc tối đa `n` byte từ kết nối |
| `net.write(handle, data)` | Ghi toàn bộ chuỗi dữ liệu vào kết nối |
| `net.close(handle)` | Đóng kết nối |
| `net.close_listen(listener)` | Đóng listener |
| `net.udp_bind/udp_local_addr/udp_send_to/udp_recv_from/udp_close` | UDP + `cap[Net]` (trên `main`/`0.13.0`) |
| `net.resolve(host)` | DNS IP literal/tên miền + `cap[Net]` (trên `main`/`0.13.0`) |

Ràng buộc quyền và địa chỉ:
- Thiếu host mạng hoặc thiếu quyền `cap[Net]` dẫn đến trap `VS0604`.
- `net.connect` chỉ cho phép địa chỉ loopback (`localhost`, `127.0.0.0/8`, `::1`); địa chỉ từ xa bị chặn ở cả lớp kiểm tra quyền và lớp kiểm tra loopback.
- `net.listen` có thể bind `127.0.0.1`, `0.0.0.0`, `[::]` hoặc IP LAN/hostname phân giải được (phục vụ kịch bản LAN/container). Tuy nhiên, phía máy khách HTTP (`http://`) vẫn bị giới hạn ở loopback.
- Địa chỉ IPv6 phải viết dưới dạng `[::1]:port`.

## Ví dụ thực hành

### Ví dụ 1: Phân tích query và xử lý lỗi decode

```python
use std/url

fn main():
    match url.parse("http://[::1]:8080/x?from=home"):
        Ok(u):
            print(u["host"])
            print(u["path"])
        Err(e): print(e.message)

    let q = url.parse_query("a=1&&b=&a=2")
    print(q)
```

Ví dụ này minh họa hai điểm: (1) host IPv6 được giữ nguyên trong kết quả phân tích; (2) `parse_query` chấp nhận cặp rỗng và áp dụng quy tắc last-wins cho khóa lặp.

### Ví dụ 2: TCP loopback trong một tiến trình

Mô hình dưới đây không cần thread hay `spawn`: tạo listener trên cổng trống (`127.0.0.1:0`), lấy địa chỉ thực tế bằng `local_addr`, kết nối, rồi accept và trao đổi dữ liệu hai chiều.

```python
use std/net

fn phuc_vu() -> Result[(), Error]:
    let l = net.listen("127.0.0.1:0")?
    let a = net.local_addr(l)?
    let c = net.connect(a)?
    let s = net.accept_timeout(l, 2000)?
    net.write(c, "ping")?
    print("server nhận: " + net.read(s, 64, 2000)?)
    net.write(s, "pong")?
    print("client nhận: " + net.read(c, 64, 2000)?)
    net.close(s)?
    net.close(c)?
    net.close_listen(l)
    Ok(())

fn main(quyen: cap[Net] @ "127.0.0.1"):
    match phuc_vu():
        Ok(_): print("xong")
        Err(e): print("lỗi: " + e.message)
```

Chạy chương trình với quyền đã khai báo trong chữ ký `main`, hoặc dùng `--no-strict-caps` trong ngữ cảnh học tập/thử nghiệm.

## Trường hợp biên/giới hạn an toàn

### URL

- `url.decode` không chuyển `+` thành khoảng trắng; chỉ `url.parse_query` áp dụng quy ước `+ = space`.
- `url.build_query` sắp xếp khóa và dùng `%20`, trong khi chuỗi query gốc có thể dùng `+` và thứ tự khác; vì vậy biểu diễn có thể thay đổi sau round-trip.
- Không mã hóa hai lần: ký tự `%` sẽ trở thành `%25`.
- `url.parse` không giải mã percent-encoding trong `path`/`query`; cần tự gọi `url.decode` khi muốn giá trị đã giải mã.
- `url.join` yêu cầu `base` tuyệt đối; nếu `base` là đường dẫn tương đối, hàm trả về `Err`.

### TCP/net

- `net.read(h, n, timeout_ms)` đọc tối đa `n` byte, giới hạn trên là 8 MiB. Hàm có thể trả về chuỗi ngắn hơn `n` byte (đây không phải lỗi). Nếu `n` âm hoặc vượt giới hạn, hàm trả `Err`.
- Khi gặp EOF, `net.read` trả `Ok("")`.
- Dữ liệu byte không phải UTF-8 hợp lệ được chuyển đổi theo cơ chế lossy khi trả về chuỗi.
- `net.connect` dùng timeout mặc định 1000 ms. `net.accept_timeout(h, 0)` chờ vô hạn. `net.write` không nhận tham số timeout từ người gọi.
- Không có API half-close; hãy đóng kết nối bằng `net.close` và đóng listener bằng `net.close_listen`.
- Lỗi mạng/timeout được trả về như `Err` dữ liệu. Thiếu host hoặc thiếu `cap[Net]` gây trap `VS0604`.
- Với IPv6, phải dùng dạng có ngoặc vuông, ví dụ `[::1]:8080`.
- Khi cần cổng trống, nên dùng `127.0.0.1:0` rồi đọc lại bằng `net.local_addr`; không nên cố định cổng khi chạy thử tự động.
- Với UDP: `udp_recv_from` trả `Err` khi dữ liệu không phải UTF-8 hợp lệ; `max_bytes` ngoài `1..=65507` hoặc `timeout_ms` âm cũng trả `Err`; `udp_send_to` từ chối payload > 65507 byte; `net.close` đóng được cả handle `C<n>`/`L<n>` lẫn `U<n>`.
- Với DNS: `net.resolve` chỉ nhận hostname hoặc IP literal, **không** kèm cổng; thiếu `cap[Net]` cho host ⇒ `VS0604`.

## Tham chiếu

- Tài liệu HTTP mức ứng dụng: `docs/xu-ly-http.md`
- Tài liệu tổng quan thư viện chuẩn: `docs/thu-vien-chuan.md`
- Mã nguồn tham chiếu hành vi `std/url`: `crates/vis-runtime/src/stdlib/dispatch/url.rs`, `crates/vis-http/src/url.rs`
- Mã nguồn tham chiếu hành vi `std/net`: `crates/vis-runtime/src/stdlib/fs_net/dispatch.rs`, `crates/vis-host-native/src/net/mod.rs`
