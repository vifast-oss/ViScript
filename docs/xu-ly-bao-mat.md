<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý bảo mật thực hành

ViScript phòng thủ theo **quyền tường minh** (`cap[...]`) và các API an toàn mặc định
(HTTP TLS, `proc.run` không shell, SQL tham số hoá). Trang này chốt các thói quen bắt buộc và
các **giới hạn** — strict-caps không phải sandbox OS. Nền tảng quyền xem
[`xu-ly-tep.md`](xu-ly-tep.md) và [`xu-ly-du-an.md`](xu-ly-du-an.md) §7.

## 1. Quyền: strict-caps mặc định, `VS0604` là trap

- Mặc định **strict-caps**: dùng `fs`/`net`/`proc` mà không khai `cap[Dir]`/`cap[Net]`/`cap[Proc]`
  là **trap `VS0604`** (exit 2), không phải `Err` bắt được.
- `--no-strict-caps` chỉ bỏ kiểm tra khi **chưa khai cap**; nó **không nới** cap đã khai.
- `--audit-caps` chỉ ghi nhận, không chặn.
- Khai cap hẹp nhất: `cap[Dir] @ p"./data"` thay vì `p"."`.

```python
use std/fs

fn main(goc: cap[Dir] @ p"./data"):
    match fs.read("data/../outside.txt"):
        Ok(s): print("OK:" + s)
        Err(e): print("ERR:" + e.message)
```

Chạy tay trong thư mục có `data/` và `outside.txt`: kỳ vọng `VS0604` — `..` không thoát gốc
cap. Bỏ cap + `--no-strict-caps` mới đọc được (đừng làm trong sản phẩm).

## 2. Đường dẫn: `..`, tuyệt đối, symlink

Cap `Dir` được cưỡng chế bằng `openat2` với `RESOLVE_BENEATH | NO_SYMLINKS`:

- `..` và đường tuyệt đối ra ngoài gốc ⇒ `VS0604`.
- **Symlink** trỏ ra ngoài ⇒ `VS0604` (không đi theo).
- `fs.canonicalize` chỉ trả đường đã phân giải **trong** cap; đích symlink/`..` cũng trap.
- Đừng tự `canonicalize` rồi mở bằng đường khác (TOCTOU) — để `fs.*` tự kiểm lúc mở.

```python
use std/fs

fn main(goc: cap[Dir] @ p"./data"):
    match fs.canonicalize("data/inside.txt"):
        Ok(p): print(p)
        Err(e): print("ERR:" + e.message)
    match fs.read("data/link_out.txt"):
        Ok(s): print("OK:" + s)
        Err(e): print("ERR:" + e.message)
```

Chạy tay: `ln -s ../outside/secret.txt data/link_out.txt` rồi chạy — kỳ vọng `VS0604`.

## 3. Tiến trình con: argv list, không shell

`proc.run(chương_trình, argv, stdin)` chạy **trực tiếp**, không qua shell: `a; echo PWNED`,
`$(...)`, `&&` trong đối số được truyền **nguyên văn**, không thực thi.

- `cap[Proc]` chỉ là quyền chạy tiến trình — **không phải allowlist** lệnh; muốn giới hạn phải
  tự kiểm `chương_trình`.
- Đừng đưa secret vào **argv** (lộ qua `ps`) hay `env` kế thừa; ưu tiên stdin/pipe.
- Không có `sh -c`; nếu cần shell phải gọi `sh` với `["-c", …]` và tự chịu trách nhiệm quoting.

## 4. SQL: luôn tham số hoá `?`

- Dùng `sqlite.execute(h, "INSERT … VALUES (?)", [SqlValue.Text(x)])` — payload
  `x'); DROP TABLE u; --` chỉ thành **dữ liệu**, bảng còn nguyên.
- Không nối chuỗi SQL bằng dữ liệu người dùng.
- `sqlite.execute_batch(h, sql)` **không nhận tham số** và **không nguyên tử** khi thiếu
  `BEGIN`: lỗi giữa chừng vẫn để lại các câu trước. Lô an toàn: `begin` + `execute(?)` +
  `commit` (lỗi tự `rollback`).

```python
use std/sqlite
from std/sqlite use SqlValue

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE u (ten TEXT)", [])
    let evil = "x'); DROP TABLE u; --"
    match sqlite.execute(h, "INSERT INTO u VALUES (?)", [SqlValue.Text(evil)]):
        Ok(n): print("insert={n}")
        Err(e): print("ERR:" + e.message)
    match sqlite.query_one(h, "SELECT COUNT(*) AS n FROM u", []):
        Ok(r): print("count={r.rows[0][0]}")
        Err(e): print("ERR:" + e.message)
    match sqlite.close(h):
        Ok(_): print("closed")
        Err(e): print(e.message)
```

## 5. Mạng: HTTPS + `cap[Net]`, chứng chỉ xấu là `Err`

- `http.get` chỉ nhận `https://` (và `http://` **loopback**); ra ngoài bằng `http://` là `Err`.
- TLS xác thực chứng chỉ thật: tự ký ⇒ `UnknownIssuer`, hết hạn ⇒ lỗi — **không tắt** xác thực.
- `cap[Net]` vẫn cần cho client; `std.net` chỉ loopback.
- **Server**: `http.serve`/`serve_once` **không TLS**, chỉ nên nghe `127.0.0.1`; đặt Caddy/nginx
  làm TLS + giới hạn body rồi `reverse_proxy`. Chưa có auth/rate-limit sẵn — làm ở proxy hoặc
  trong handler; coi `path/query/headers/body` là **không tin cậy** (kiểm độ dài/kiểu trước khi dùng).
- Trần fail-closed của runtime: header + dòng yêu cầu 64 KiB, body 8 MiB, tối đa 100 header,
  5 s mỗi lần đọc (chống Slowloris); đừng nới trần khi chưa có lý do.
- **XSS**: trả HTML thì thoát mọi dữ liệu người dùng bằng `str.escape_html(s)` (`& < > " '`)
  **một lần** trên văn bản gốc trước khi ghép thẻ; không dùng cho JSON/URL hay trong
  `<script>`/`<style>`. Mẫu chạy được: [`xu-ly-http.md`](xu-ly-http.md) §8.4; đây không phải
  sanitizer — cần cho phép thẻ thì dùng allow-list/Markdown.

## 6. Secret: không log giá trị, MAC dùng `ct_eq`

- Token/khoá/ID ngẫu nhiên: `crypto.random_bytes(n)`, `crypto.random_token(n)`,
  `crypto.uuid_v4()` — CSPRNG từ `/dev/urandom` (`VD-765`); `rand.*` chỉ cho test/mô phỏng.

- Không log/print secret; chỉ log **độ dài** hoặc `has=true/false`.
- `crypto.ct_eq(a, b)` so sánh hằng thời gian cho MAC — dùng thay `==`. Nó vẫn **lộ độ dài**,
  nên đừng so sánh trực tiếp secret người dùng.
- `crypto.hmac_sha256(key, msg)` với key **trước**; MAC sai trả `false`, không ném. Mẫu xác thực
  webhook đầy đủ (timestamp + body thô + `ct_eq`):
  [`huong-dan-webhook-hmac.md`](huong-dan-webhook-hmac.md).

```python
use std/crypto

fn main():
    let mac = crypto.hmac_sha256("key", "msg")
    print(crypto.ct_eq(mac, mac))
    print(crypto.ct_eq(mac, crypto.hmac_sha256("key", "msg2")))
    print(crypto.ct_eq("abc", "ab"))
```

```python
use std/env
use std/log

fn main():
    match env.get("MY_SECRET"):
        Some(s): log.info("token len={s.len()}")
        None: log.info("token len=0")
    print("has={env.has("MY_SECRET")}")
```

Chạy tay với `MY_SECRET=s3cr3t-value`: chỉ in độ dài, **không** in giá trị.

## 7. Giả bảo mật & bảng bẫy

| Tưởng là bảo mật | Thực tế |
|---|---|
| `rand.seeded(42)` | **Tất định** — chỉ dùng cho test, không sinh token |
| `rand.bytes` | **Không phải CSPRNG** — không dùng cho khoá/token |
| `base64`/`hex` | Chỉ là **mã hoá định dạng**, ai có chuỗi là đọc được |
| `crypto.sha256` | Băm nhanh, **không** phải KDF mật khẩu (không salt/chậm) |
| `cap[Env]` | Hiện **chưa cưỡng chế**; đừng tin để che secret |
| Strict-caps | Phòng thủ theo quyền, **không sandbox OS**; Landlock chỉ khi `--sandbox` |

Bẫy thường gặp:

- **`..`/symlink tự chế** — để `fs.*` kiểm bằng `openat2`, đừng tự ghép đường dẫn.
- **`sh -c` hoặc nối chuỗi lệnh** — `proc.run` an toàn chỉ khi truyền argv list.
- **Nối chuỗi SQL** — luôn `?` + `SqlValue`; `execute_batch` không tham số/không nguyên tử.
- **So MAC bằng `==`** — dùng `crypto.ct_eq`.
- **`http://` ra ngoài** — chỉ loopback; dùng `https`.
- **Secret trong log/argv/env** — chỉ log độ dài/`has`.
- **`rand.*` sinh token** — `rand.*` là PRNG tất định; token/khoá dùng `crypto.random_bytes`/
  `random_token`/`uuid_v4` (CSPRNG).
- **Mở `http.serve` trực tiếp ra Internet** — không TLS, tuần tự, không rate-limit; bind
  `0.0.0.0`/LAN được (VD-867) nhưng production nên đặt sau reverse proxy TLS và giới hạn truy cập.
- **Tin `body`/`headers`/`query`** — là dữ liệu không tin cậy; kiểm độ dài/kiểu, trả 400 thay vì trap.
- **Regex không giới hạn** — `regex-lite` tuyến tính nhưng vẫn nên chặn độ dài input.
