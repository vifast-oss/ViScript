<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý URL và TCP thực hành

`std.url` xử lý chuỗi URL/query thuần (không cần mạng). `std.net` là TCP thô **chỉ loopback**,
tay cầm là chuỗi mờ `"C<n>"`/`"L<n>"`; cần `cap[Net]`. Với HTTP dùng [`xu-ly-http.md`](xu-ly-http.md)
thay vì tự ghép TCP.

## 1. Khi nào dùng gì

| Nhu cầu | Dùng |
|---|---|
| Tách/ghép URL, query | `std.url` (thuần, tất định) |
| Gọi HTTP/HTTPS | `std.http` + `cap[Net]` |
| TCP loopback tự viết giao thức | `std.net` + `cap[Net]` |
| Server LAN/container | `net.listen`/`http.serve` bind `0.0.0.0`/`[::]`/IP LAN (VD-867); client `http://` vẫn chỉ loopback |

## 2. Parse và ghép URL

`url.parse` trả `Result[map[str,str], Error]` với **đủ 7 khoá** `scheme/userinfo/host/port/path/
query/fragment` (vắng ⇒ `""`); không percent-decode thành phần. `url.join(base, rel)` theo RFC
3986, **base phải tuyệt đối** (có scheme), nếu không ⇒ `Err`.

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

## 3. Query string

- `url.parse_query(s)` trả `map[str,str]`; `+` ⇒ khoảng trắng, cặp lặp khoá **last-wins** nhưng
  giữ **thứ tự xuất hiện đầu**.
- `url.build_query(map)` **sắp khoá** và dùng `%20` (không dùng `+`) — khác chiều parse, nên
  round-trip có thể đổi thứ tự/`+`.

```python
use std/url

fn main():
    let q = url.parse_query("a=1&b=hai+ba&c=%C3%A9")
    print(q)
    print(url.build_query({"b": "hai ba", "a": "1"}))
```

## 4. Encode/decode

`url.encode` giữ `A-Z a-z 0-9 - . _ ~`, byte khác thành `%XX` **hoa** (space = `%20`).
`url.decode` **không** đổi `+` thành space (chỉ `parse_query` làm vậy) và báo `Err` khi `%`
hỏng/byte không UTF-8. Đừng encode chuỗi đã encode — `%` sẽ thành `%25`.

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

## 5. TCP loopback tối thiểu

Một tiến trình, không cần thread/spawn: `listen("127.0.0.1:0")` chọn cổng trống →
`local_addr` → `connect` (vào backlog) → `accept_timeout` → write/read hai chiều → `close`.
Khai `cap[Net] @ "127.0.0.1"` để strict-caps cho phép loopback.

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

Chạy thử: `vis run tcp.vis` (cap đã khai) hoặc `--no-strict-caps` khi học.

## 6. Timeout, EOF và giới hạn

- `read(h, n, timeout_ms)`: tối đa `n` byte, trần 8 MiB; **có thể trả ít hơn `n`** (không phải
  lỗi), `n` âm/quá trần ⇒ `Err`; EOF ⇒ `Ok("")`; byte không UTF-8 bị thay (lossy).
- `connect` mặc định **1000 ms**; `accept_timeout(h, 0)` chặn vô hạn; `write(h, data)` không có
  tham số timeout (deadline nội bộ 5 giây).
- Lỗi mạng/timeout là `Err` dữ liệu; thiếu host/cap là trap `VS0604`. Không có half-close API —
  đóng bằng `close`, listener bằng `close_listen`.
- Địa chỉ IPv6 phải `[::1]:port`; host remote bị chặn ở cả quyền lẫn kiểm loopback.

```python
use std/url

fn main():
    match url.parse("http://[::1]:8080/x"):
        Ok(u): print(u["host"])
        Err(e): print(e.message)
    print(url.parse_query("a=1&&b=&a=2"))
```

## 7. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Tách URL | `url.parse` (7 khoá) |
| Ghép tương đối | `url.join` (base tuyệt đối) |
| Query → map | `url.parse_query` (`+` = space, last-wins) |
| Map → query | `url.build_query` (sort, `%20`) |
| Encode một thành phần | `url.encode`/`decode` |
| TCP loopback | `net.listen/connect/accept_timeout/read/write/close` |

Bẫy thường gặp:

- **`url.decode` không đổi `+`**; chỉ `parse_query` đổi — đừng dùng lẫn.
- **`build_query` sắp khoá và dùng `%20`**, còn URL gốc có thể dùng `+`/thứ tự khác.
- **Encode hai lần**: `%` thành `%25`; chỉ encode thành phần chưa encode.
- **`url.parse` không decode** `%20` trong path/query — decode thủ công khi cần.
- **`url.join` cần base tuyệt đối**; base tương đối là `Err`.
- **`net` chỉ loopback**; `:0` mới lấy cổng trống, đừng hardcode cổng.
- **`read` có thể ngắn hơn `n`** — lặp tới EOF (`Ok("")`) nếu cần đủ dữ liệu.
- **Thiếu `cap[Net]`** ⇒ trap `VS0604`; lỗi kết nối/timeout ⇒ `Err`.
