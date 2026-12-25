<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý bảo mật thực hành

## Mục tiêu

Tài liệu này trình bày các nguyên tắc và thói quen bảo mật thực hành khi phát triển chương trình ViScript phiên bản 0.20.0. Trọng tâm của tài liệu là cách sử dụng mô hình quyền tường minh, các API an toàn theo mặc định của thư viện chuẩn, và cách nhận diện những giới hạn mà lập trình viên không nên diễn giải vượt quá phạm vi bảo đảm thực tế.

Mục tiêu không phải là khẳng định một cơ chế cách ly tuyệt đối, mà là giúp người viết chương trình giảm bề mặt tấn công thông qua: cấp quyền tối thiểu, kiểm soát dữ liệu đầu vào, tránh ghép chuỗi lệnh/ truy vấn, và bảo vệ vật liệu bí mật trong quá trình xử lý.

## Phạm vi

Tài liệu áp dụng cho các chương trình ViScript sử dụng các miền chức năng sau trong thư viện chuẩn:

- Hệ thống tệp (`std/fs`) với quyền `cap[Dir]`.
- Mạng (`std/net`, `std/http`) với quyền `cap[Net]`.
- Tiến trình con (`std/proc`) với quyền `cap[Proc]`, kèm `std/shell` (quote/join/split argv thuần, không chạy shell).
- Cơ sở dữ liệu SQLite (`std/sqlite`).
- Mật mã học và sinh giá trị ngẫu nhiên (`std/crypto`), gồm SHA-256/512, HMAC, BLAKE3.
- Biến môi trường và ghi nhật ký (`std/env`, `std/log`) với quyền `cap[Env]`.
- Terminal, nhập liệu tương tác (`std/term`, `std/io`) với quyền `cap[Term]`.

Các khuyến nghị dưới đây phản ánh hành vi của ViScript v0.20.0 (bản phát hành hiện hành, 2026-12-25; gồm cưỡng chế `cap[Env]`/`cap[Term]`, `ST-1387`/`ADR-039`; kiểm toán `cap[Net]` fail-closed `ST-1437`; guard SSRF/DNS pinning `VIS_SSRF_GUARD` từ `v0.15.0`; `http.parse_multipart`/`http.get_bytes` từ `v0.16.0`; `http.request_bytes`/`http.request_bytes_timeout` từ `v0.17.0`; `http.get_resp_bytes`/`http.get_resp_bytes_timeout` từ `v0.18.0`; `base64.encode_url_bytes`/`decode_url_bytes` từ `v0.19.0`; `compress.deflate_encode`/`deflate_decode` từ `v0.20.0`; `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` từ `v0.21.0`). Một số cơ chế cưỡng chế có tính chất phụ thuộc nền tảng. Đặc biệt, cơ chế cưỡng chế đường dẫn của `cap[Dir]` được mô tả theo triển khai Linux hiện hành, trong đó nhân hệ điều hành sử dụng `openat2` với các cờ `RESOLVE_BENEATH | NO_SYMLINKS`. Khi triển khai trên nền tảng khác, người đọc cần đối chiếu hành vi thực tế của môi trường mục tiêu.

Tài liệu này không thay thế đánh giá bảo mật ở tầng hệ điều hành, hạ tầng mạng, hay chính sách triển khai. Cơ chế strict-caps của ViScript là lớp phòng thủ theo quyền ở mức ngôn ngữ/thời gian chạy, không phải sandbox của hệ điều hành.

## Mô hình quyền và bề mặt tấn công

### Mô hình quyền

ViScript sử dụng mô hình quyền tường minh thông qua khai báo `cap[...]`. Theo mặc định, chương trình chạy ở chế độ strict-caps:

- Việc sử dụng `fs`/`net`/`proc`/`sqlite`/`env`/`term` mà không khai báo `cap[Dir]`/`cap[Net]`/`cap[Proc]`/
  `cap[Env]`/`cap[Term]` tương ứng sẽ gây ra trap `VS0604` (mã thoát 2). Đây là lỗi cưỡng chế quyền, không phải
  giá trị `Err` có thể bắt trong luồng xử lý thông thường. Từ `v0.13.0` (`ST-1387`),
  `cap[Env]` và `cap[Term]` đã được cưỡng chế thật dưới chế độ quyền.
- Tùy chọn `--no-strict-caps` chỉ bỏ qua kiểm tra trong trường hợp chương trình **chưa khai báo cap**; tùy chọn này **không làm nới lỏng** các cap đã được khai báo. Từ `v0.13.0`, nếu chương trình khai ít nhất một `cap` (kể cả loại khác) thì `--no-strict-caps`/`--audit-caps` vẫn fail-closed (`VS0604`) cho mọi truy cập thiếu cap chuyên biệt; chỉ khi **không** khai cap nào mới giữ hành vi cũ.
- Tùy chọn `--audit-caps` chỉ ghi nhận việc sử dụng quyền (`[audit-caps] thiếu cap[...]`, gồm `cap[Env]`/`cap[Term]`), không chặn thực thi.
- Nên khai báo cap hẹp nhất có thể. Ví dụ, `cap[Dir] @ p"./data"` phù hợp hơn `p"."` khi chương trình chỉ cần truy cập một thư mục dữ liệu; với biến môi trường dùng `cap[Env] @ "TÊN_BIẾN"` thay vì `cap[Env]` trần/`@ "*"` khi chỉ cần vài biến.

Nguyên tắc tối thiểu đặc quyền giúp thu hẹp phạm vi thiệt hại khi có lỗi logic hoặc khi dữ liệu đầu vào bị lợi dụng.

### Bề mặt tấn công chính

Các bề mặt tấn công cần được xem xét khi viết chương trình ViScript bao gồm:

- **Thoát khỏi gốc thư mục được cấp quyền**: dùng `..`, đường dẫn tuyệt đối, hoặc liên kết tượng trưng để truy cập ngoài phạm vi `cap[Dir]`.
- **Chèn lệnh qua chuỗi shell**: ghép dữ liệu người dùng vào lệnh hệ thống.
- **Chèn SQL**: ghép dữ liệu người dùng vào câu truy vấn.
- **Rò rỉ dữ liệu bí mật**: in secret ra nhật ký, truyền secret qua đối số dòng lệnh hoặc môi trường kế thừa không cần thiết.
- **Xác thực thông điệp sai cách**: so sánh MAC bằng phép so sánh thông thường thay vì so sánh hằng thời gian.
- **Mạng không an toàn**: dùng HTTP ra ngoài Internet, bỏ qua xác thực chứng chỉ, hoặc đặt máy chủ không có TLS/rate-limit trực tiếp ra môi trường không tin cậy.
- **Dữ liệu đầu vào không tin cậy**: thân yêu cầu, tiêu đề, đường dẫn, truy vấn và tải trọng webhook đều có thể chứa dữ liệu độc hại hoặc vượt quá giả định của chương trình.

## Thực hành an toàn theo miền

### 1. Hệ thống tệp và quyền `cap[Dir]`

Khi làm việc với `std/fs`, cần coi mọi đường dẫn đến từ bên ngoài là dữ liệu không tin cậy. Trên Linux, cơ chế cưỡng chế đường dẫn dùng `openat2` với `RESOLVE_BENEATH | NO_SYMLINKS`, qua đó ngăn truy cập vượt ra ngoài gốc được cấp quyền.

Khuyến nghị:

- Khai báo gốc quyền hẹp nhất, ví dụ `cap[Dir] @ p"./data"`.
- Không tự ghép hoặc "chuẩn hóa" đường dẫn rồi mở lại theo một đường dẫn khác, vì cách làm này dễ tạo kẽ hở thời gian kiểm tra/thời gian sử dụng (TOCTOU). Nên để các hàm `fs.*` tự kiểm tra tại thời điểm mở.
- Chấp nhận rằng `..`, đường dẫn tuyệt đối thoát gốc, và liên kết tượng trưng trỏ ra ngoài gốc đều bị từ chối bằng trap `VS0604`.
- `fs.canonicalize` chỉ trả về đường dẫn đã phân giải nằm trong phạm vi cap; nếu đích phân giải vượt ngoài gốc hoặc đi qua liên kết tượng trưng không được phép, thao tác sẽ bị trap.

### 2. Tiến trình con và quyền `cap[Proc]`

`proc.run(chương_trình, argv, stdin)` thực thi tiến trình trực tiếp, không thông qua shell. Do đó, các chuỗi như `;`, `$(...)`, `&&` trong đối số được truyền nguyên văn như dữ liệu, không được trình thông dịch shell thực thi.

Khuyến nghị:

- Luôn truyền đối số dưới dạng danh sách argv; không xây dựng lệnh bằng cách nối chuỗi.
- Hiểu đúng phạm vi của `cap[Proc]`: đây là quyền chạy tiến trình. Có thể giới hạn danh sách lệnh được phép bằng `--grant <tên>=<đường-dẫn-lệnh>` (nhiều lần cho cùng `cap[Proc]` ⇒ allowlist so đường dẫn canonical; không có `--grant` cho `cap[Proc]` thì không giới hạn lệnh ngoài strict-caps), hoặc ứng dụng tự kiểm tra tên/đường dẫn chương trình.
- Không truyền secret qua argv (có thể bị lộ qua công cụ quan sát tiến trình như `ps`) hoặc qua biến môi trường kế thừa nếu không cần thiết. Ưu tiên truyền qua stdin/pipe.
- Không có cơ chế `sh -c` ngầm định. Nếu chủ đích gọi shell, cần gọi `sh` với `["-c", ...]` và tự chịu trách nhiệm về việc trích dẫn đối số.
- Khi buộc phải tạo chuỗi dòng lệnh, dùng module **thuần** `std/shell` (từ `v0.13.0`,
  `ST-1380`): `shell.quote_posix`/`quote_windows`, `shell.join_posix`/`join_windows`,
  `shell.split_posix`/`split_windows` — đều trả `Result[..., Error]` và từ chối NUL. `quote_posix` bọc
  nháy đơn theo tập an toàn, `quote_windows` theo `CommandLineToArgvW`/MSVCRT (**không phải** escaping của
  `cmd.exe`); `split_posix` **không** thực hiện expansion/command substitution (giữ nguyên `$x`, backtick,
  `;|&`), không xử lý line-continuation/glob/`~`; `split_windows` chỉ tách space/tab. Các helper này không
  thay thế việc truyền `argv` riêng cho `proc.run*`.

### 3. Cơ sở dữ liệu SQLite

Với `std/sqlite`, nguyên tắc cơ bản là luôn tham số hóa dữ liệu bằng dấu hỏi `?`.

Khuyến nghị:

- Dùng `sqlite.execute` với câu lệnh có tham số và danh sách `SqlValue.*`, ví dụ `SqlValue.Text(x)`. Khi đó, dữ liệu độc hại như `x'); DROP TABLE u; --` được xử lý như giá trị dữ liệu, không phải như cú pháp SQL.
- Không nối chuỗi SQL từ dữ liệu người dùng.
- Lưu ý rằng `sqlite.execute_batch(h, sql)` **không nhận tham số** và **không có tính nguyên tử** khi thiếu `BEGIN`. Nếu lỗi xảy ra giữa chừng, các câu lệnh trước đó vẫn có thể đã được áp dụng.
- Với lô thao tác cần an toàn, nên dùng mẫu `begin` + `execute` có tham số + `commit`; khi có lỗi, thực hiện `rollback` theo cơ chế xử lý lỗi của ứng dụng/thư viện.

### 4. Mạng và quyền `cap[Net]`

`http.get` chỉ chấp nhận `https://` và `http://` cho loopback. Truy cập ra ngoài bằng `http://` bị từ chối với `Err`. Việc xác thực TLS sử dụng chứng chỉ thực; chứng chỉ tự ký hoặc hết hạn sẽ gây lỗi, và chương trình không nên tìm cách tắt xác thực.

Khuyến nghị:

- Dùng HTTPS cho truy cập ra ngoài Internet; giữ `cap[Net]` ở mức cần thiết. Audit `ST-1437` (`net_pkg_it/cap_net_audit.rs`) khoá fail-closed mọi lối TCP/TLS/HTTP/HTTP2/serve/UDP/DNS: thiếu cap ⇒ `VS0604` (async bọc `VS0506`, exit 101), cap khai hẹp không nới sang host/đích khác; các lối HTTP mới `http.parse_multipart` (không truy cập mạng), `http.get_bytes`/`http.get_bytes_timeout` (`ST-1452`) theo đúng biên cap này (`ST-1453`: frame async chạy hợp tác trên cùng state machine reactor `ThanBytes`, kiểm `cap[Net]` fail-closed, không fallback blocking).
- Từ `ST-1432`, đặt `VIS_SSRF_GUARD=1` để bật guard SSRF/DNS pinning: chặn loopback/private/link-local/unspecified/multicast/CGNAT/tài liệu (kể cả IPv4-mapped IPv6 như `::ffff:127.0.0.1`), kiểm sau khi phân giải DNS và nối đúng `SocketAddr` đã duyệt (giữ nguyên SNI); một địa chỉ bị chặn trong tập kết quả ⇒ từ chối cả tập; `net.resolve` cũng fail-closed. Mặc định tắt để giữ tương thích test loopback; nên bật trong dịch vụ xử lý URL do người dùng cung cấp.
- Coi lỗi chứng chỉ (`UnknownIssuer`, hết hạn, v.v.) là tín hiệu an toàn cần xử lý, không phải vật cản cần bỏ qua.
- Với máy chủ, `http.serve`/`serve_once` **không cung cấp TLS** và chỉ nên lắng nghe trên `127.0.0.1`. Khi triển khai thực tế, nên đặt sau reverse proxy (ví dụ Caddy/nginx) để kết thúc TLS, giới hạn kích thước thân yêu cầu và bổ sung các chính sách bảo vệ.
- Coi `path`, `query`, `headers`, `body` là dữ liệu không tin cậy; cần kiểm tra độ dài, kiểu và định dạng trước khi sử dụng. Khi dữ liệu không hợp lệ, nên trả lỗi 400 thay vì để chương trình rơi vào trạng thái trap.
- Thời gian chạy áp dụng các giới hạn fail-closed: dòng yêu cầu và header tối đa 64 KiB, body tối đa 8 MiB, tối đa 100 header, và 5 giây cho mỗi lần đọc. Không nên nới các giới hạn này nếu chưa có lý do rõ ràng.
- Khi trả HTML, cần thoát dữ liệu người dùng bằng `str.escape_html(s)` (`& < > " '`) **một lần** trên văn bản gốc trước khi ghép vào thẻ. Hàm này không phải bộ làm sạch HTML tổng quát, không dùng cho JSON/URL và không an toàn khi chèn vào ngữ cảnh `<script>`/`<style>`. Nếu cần cho phép một tập thẻ giới hạn, nên dùng allow-list hoặc Markdown.

### 5. Vật liệu bí mật và mật mã ứng dụng

Với dữ liệu nhạy cảm như token, khóa, mã ngẫu nhiên hoặc ID, cần sử dụng nguồn ngẫu nhiên an toàn mật mã do `std/crypto` cung cấp.

Khuyến nghị:

- Dùng `crypto.random_bytes(n)`, `crypto.random_token(n)`, `crypto.uuid_v4()` cho token/khoá/ID ngẫu nhiên. Nguồn ngẫu nhiên này dựa trên CSPRNG từ `/dev/urandom`.
- Không dùng `rand.*` cho mục đích bảo mật. `rand.*` chỉ phù hợp cho kiểm thử hoặc mô phỏng.
- Không ghi giá trị secret vào log hoặc đầu ra chuẩn. Chỉ nên ghi các thuộc tính không nhạy cảm như độ dài hoặc trạng thái tồn tại (`has=true/false`).
- Dùng `crypto.ct_eq(a, b)` để so sánh MAC theo cách hằng thời gian, thay cho `==`. Cần lưu ý rằng `ct_eq` vẫn có thể lộ độ dài, vì vậy không nên dùng để so sánh trực tiếp secret do người dùng cung cấp.
- Với HMAC, dùng `crypto.hmac_sha256(key, msg)` với khóa ở tham số đầu tiên. Khi MAC không khớp, hàm kiểm tra ở tầng ứng dụng nên trả về `false` thay vì phát sinh ngoại lệ không cần thiết.
- Đối với webhook, cần xác thực bằng MAC trên dữ liệu thô phù hợp (ví dụ kết hợp timestamp và body thô) và so sánh bằng `ct_eq`.
- Từ `v0.13.0` (`ST-1382`), `crypto.blake3(s)`/`crypto.blake3_bytes(list[int])` cung cấp BLAKE3 32 byte hex thuần Rust; từ `ST-1429` có thêm `crypto.blake3_keyed(key, msg)`/`crypto.blake3_keyed_bytes(key, list[int])` (khóa đúng 32 byte) cho `keyed_hash`; vẫn chưa derive-key/XOF/SIMD. BLAKE3 vẫn là hàm băm nhanh, **không** phải KDF cho mật khẩu và không thay `ct_eq` khi so sánh MAC.

### 6. Biến môi trường, terminal và quyền `cap[Env]`/`cap[Term]`

Từ `v0.13.0` (`ST-1387`/`ADR-039`), dưới chế độ quyền (`--strict-caps` mặc định hoặc
chương trình có khai cap):

- `cap[Env]` trần hoặc `cap[Env] @ "*"` cho phép đọc **mọi** biến môi trường; `cap[Env] @ "TÊN"` chỉ cho
  phép đúng tên đó (khớp chính xác); nhiều tham số `cap[Env] @ "A"`, `cap[Env] @ "B"` hợp thành allowlist.
  `@` trên `cap[Env]` chỉ nhận str literal (`cap[Env] @ p"…"` ⇒ `VS0412`, mẫu `t0627`).
- `env.get`/`env.has`/`env.get_or`/`env.require` kiểm theo đúng tên biến; biến ngoài allowlist hoặc thiếu
  `cap[Env]` ⇒ trap `VS0604` (exit 2). Thông điệp lỗi chỉ nêu **tên biến**, không bao giờ in giá trị secret.
  `env.vars` cần ít nhất một `cap[Env]` và chỉ trả các biến được phép (lọc trong `EnvGuard`).
  `env.os`/`env.arch` cần một `cap[Env]` bất kỳ; `env.home_dir` cần `cap[Env]` toàn quyền hoặc allowlist khớp
  `HOME`/`USERPROFILE`; `env.temp_dir` cần toàn quyền hoặc allowlist khớp `TMPDIR`/`TMP`/`TEMP`. `env.parse`
  là hàm thuần phân tích chuỗi nên **không** cần cap.
- `cap[Term]` cưỡng chế toàn bộ `std/term.*` (`supports_color`, `width`, `paint`, `table`) và
  `io.is_tty`, `io.read_line`, `io.read_stdin`; thiếu ⇒ trap `VS0604` (exit 2). `cap[Term]` **không** nhận
  `@` (`cap[Term] @ "x"` ⇒ `VS0412`, mẫu `t0044`). `io.eprint`/`io.eprintln`, `print`/stdout và `std/log`
  (ghi stderr) **không** cần `cap[Term]`.
- `std/log`/`std/term` đọc 6 biến cấu hình nội bộ cố định (`VIS_LOG_LEVEL`, `VIS_LOG_FORMAT`, `NO_COLOR`,
  `CLICOLOR`, `TERM`, `COLORTERM`) qua `EnvHost::get_cau_hinh` để không phá hành vi; gọi trực tiếp
  `env.get("TERM")` trong mã người dùng vẫn cần `cap[Env]` cho `TERM`.
- `--grant tên=giá-trị` thay allowlist/root của cap `Env` đã khai; tên không khai là lỗi dùng (exit 2).

Khuyến nghị:

- Chỉ khai `cap[Env] @ "TÊN"` cho từng biến thực sự cần; tránh `cap[Env]` trần/`@ "*"` nếu không cần toàn bộ
  môi trường (môi trường tiến trình thường chứa token, khoá API, đường dẫn nội bộ).
- Không đưa secret vào thông điệp lỗi/log/argv; khi bắt lỗi thiếu quyền chỉ ghi tên biến. Dùng `env.parse`
  cho nội dung `.env` đã đọc sẵn thay vì đọc thêm biến môi trường ngoài phạm vi cần thiết.
- Khai `cap[Term]` gọn cho chương trình CLI tương tác; không cần `cap[Term]` chỉ để ghi stderr bằng
  `io.eprint`/`io.eprintln` hay `std/log`.

## Ví dụ thực hành

### Ví dụ 1: Từ chối truy cập ngoài gốc `cap[Dir]`

```python
use std/fs

fn main(goc: cap[Dir] @ p"./data"):
    match fs.read("data/../outside.txt"):
        Ok(s): print("OK:" + s)
        Err(e): print("ERR:" + e.message)
```

Khi chạy trong thư mục có `data/` và `outside.txt`, chương trình được kỳ vọng phát sinh trap `VS0604` vì đường dẫn `..` vượt ra ngoài gốc quyền. Chỉ khi bỏ cap và chạy với `--no-strict-caps` thì thao tác mới có thể thành công; cấu hình này không phù hợp cho môi trường sản phẩm.

### Ví dụ 2: Kiểm tra canonicalize và liên kết tượng trưng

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

Có thể thử tạo liên kết tượng trưng `ln -s ../outside/secret.txt data/link_out.txt` rồi chạy chương trình. Kỳ vọng là `VS0604`, vì liên kết tượng trưng trỏ ra ngoài gốc bị từ chối.

### Ví dụ 3: Tham số hóa SQL để vô hiệu hóa chèn lệnh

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

Ví dụ này cho thấy payload mang cú pháp SQL độc hại chỉ được lưu như dữ liệu văn bản khi câu lệnh được tham số hóa.

### Ví dụ 4: So sánh MAC bằng `ct_eq`

```python
use std/crypto

fn main():
    let mac = crypto.hmac_sha256("key", "msg")
    print(crypto.ct_eq(mac, mac))
    print(crypto.ct_eq(mac, crypto.hmac_sha256("key", "msg2")))
    print(crypto.ct_eq("abc", "ab"))
```

`ct_eq` phù hợp cho việc kiểm tra MAC/HMAC. Tuy nhiên, do vẫn lộ độ dài, không nên dùng nó như cơ chế so sánh trực tiếp cho secret người dùng cung cấp.

### Ví dụ 5: Ghi nhật ký an toàn cho secret

```python
use std/env
use std/log

fn main(bi_mat: cap[Env] @ "MY_SECRET"):
    match env.get("MY_SECRET"):
        Some(s): log.info("token len={s.len()}")
        None: log.info("token len=0")
    print("has={env.has("MY_SECRET")}")
```

Khi chạy với `MY_SECRET=s3cr3t-value`, chương trình chỉ ghi độ dài và trạng thái tồn tại, không ghi giá trị bí mật.
Từ `v0.13.0`, tham số `cap[Env] @ "MY_SECRET"` là bắt buộc dưới `--strict-caps`; thiếu
cap hoặc đọc biến khác sẽ trap `VS0604` với thông điệp chỉ nêu tên biến. `log.info` ghi stderr nên **không**
cần `cap[Term]`.

## Trường hợp biên và giới hạn

### Bảng các nhận định sai thường gặp

| Nhận định sai | Thực tế kỹ thuật |
|---|---|
| `rand.seeded(42)` an toàn cho token | Kết quả tất định; chỉ phù hợp cho kiểm thử, không dùng để sinh token. |
| `rand.bytes` là CSPRNG | Không phải CSPRNG; không dùng cho khóa hoặc token. |
| `base64`/`hex` là cơ chế bảo mật | Chỉ là mã hóa định dạng; bất kỳ bên nào có chuỗi đều có thể giải mã. |
| `crypto.sha256` (hoặc `crypto.blake3`) đủ để bảo vệ mật khẩu | Băm nhanh, không phải KDF cho mật khẩu (không có muối và không có độ chậm cần thiết). |
| `std/shell.split_posix` diễn giải `$x`/`$(...)`/`;` | Không: hàm chỉ tokenize nhẹ, giữ nguyên ký tự như văn bản; không thay shell thật. |
| `shell.quote_windows` an toàn cho `cmd.exe` | Không: theo `CommandLineToArgvW`/MSVCRT cho `CreateProcess`, không phải escaping của `cmd.exe`. |
| `cap[Env]`/`cap[Term]` chưa được cưỡng chế | Đã cưỡng chế từ `v0.13.0` (`ST-1387`/`ADR-039`): `env.get/has/get_or/require` kiểm theo đúng tên (`cap[Env] @ "NAME"` hoặc trần/`@ "*"`), `env.vars` chỉ trả biến được phép, `env.os/arch` cần cap bất kỳ, `env.home_dir/temp_dir` cần toàn quyền hoặc allowlist khớp biến nền tảng; `cap[Term]` cưỡng chế `term.*`, `io.is_tty`, `io.read_line`, `io.read_stdin`; thiếu quyền ⇒ trap `VS0604` (exit 2), thông điệp chỉ nêu tên biến. `env.parse`, `io.eprint/eprintln`, `print`/stdout, `std/log` không cần `cap[Term]`. |
| Strict-caps tương đương sandbox OS | Chỉ là phòng thủ theo quyền ở mức ngôn ngữ/thời gian chạy; Landlock chỉ có khi dùng `--sandbox`. |

### Các trường hợp biên cần lưu ý

- **Đường dẫn và liên kết tượng trưng**: không tự kiểm tra `..` hoặc tự nối đường dẫn. Hãy để `fs.*` thực hiện kiểm tra tại thời điểm mở trong phạm vi cap.
- **TOCTOU**: tránh mẫu "canonicalize rồi mở theo đường dẫn khác"; việc kiểm tra và sử dụng cần gắn với cùng một thao tác mở có kiểm soát.
- **Shell và tiến trình con**: `proc.run` chỉ an toàn theo nghĩa không đi qua shell khi truyền argv list; nếu gọi `sh -c`, toàn bộ rủi ro trích dẫn lệnh thuộc về chương trình. `std/shell` chỉ là helper thuần (từ chối NUL; `split_posix` không expansion/line-continuation/glob; `quote_windows` không phải `cmd.exe`); nó không biến `sh -c` thành an toàn tuyệt đối.
- **SQL hàng loạt**: `execute_batch` không nhận tham số và không nguyên tử nếu thiếu `BEGIN`; không dùng cho dữ liệu không tin cậy.
- **So sánh MAC**: dùng `crypto.ct_eq` thay vì `==`; đồng thời thiết kế giao thức để không làm lộ thông tin qua độ dài.
- **HTTP ra ngoài**: `http://` chỉ dùng cho loopback; truy cập dịch vụ bên ngoài cần `https://`.
- **Máy chủ HTTP**: `http.serve`/`serve_once` không có TLS, chạy tuần tự và chưa có cơ chế xác thực/giới hạn tốc độ tích hợp. Có thể bind `0.0.0.0`/LAN, nhưng triển khai sản phẩm nên đặt sau reverse proxy có TLS và kiểm soát truy cập.
- **Giới hạn đầu vào mạng**: thời gian chạy áp dụng trần fail-closed (header/dòng yêu cầu 64 KiB, body 8 MiB, tối đa 100 header, 5 giây mỗi lần đọc). Ứng dụng vẫn phải tự kiểm tra tính hợp lệ ngữ nghĩa của dữ liệu.
- **XSS**: `str.escape_html` chỉ phù hợp để thoát văn bản trước khi chèn vào HTML thông thường; không dùng cho ngữ cảnh JavaScript, CSS, URL hoặc JSON. Đây không phải bộ sanitizer HTML.
- **Secret và quan sát hệ thống**: tránh đưa secret vào argv, biến môi trường kế thừa, log, hoặc thông điệp lỗi. Chỉ ghi độ dài hoặc trạng thái tồn tại khi cần chẩn đoán. Từ `v0.13.0`, lỗi thiếu `cap[Env]` cũng chỉ nêu tên biến, không in giá trị.
- **Quyền `cap[Env]`/`cap[Term]`**: chương trình dùng `std/env`, `std/term.*` hoặc `io.is_tty`/`read_line`/`read_stdin` phải khai cap tương ứng từ `v0.13.0` (xem mục 6); chạy `--audit-caps` để rà trước khi bật chặt, và nhớ `--no-strict-caps` không nới khi chương trình đã khai cap khác.
- **Sinh giá trị ngẫu nhiên**: dùng `crypto.random_bytes`/`crypto.random_token`/`crypto.uuid_v4` cho mục đích bảo mật; không dùng `rand.*`.
- **Regex**: `regex-lite` có đặc tính tuyến tính, nhưng ứng dụng vẫn nên giới hạn độ dài đầu vào để kiểm soát chi phí xử lý.
- **Plugin WASI**: audit `ST-1439` (`vis-plugin-host/tests/plugin_it/vs3_plugin.rs::st1439_stress_100_plugin_ac_y`) chạy 100 plugin ác ý (80 vòng lặp vô hạn bị kill theo `timeout_ms=25`, 20 phình bộ nhớ 128 MiB vượt `memory_max=32 MiB`): mọi lượt trả `VS0501` gọn, plugin lành sau đó vẫn chạy, fd không rò (Linux `4 → 4`), driver tạm tự dọn.

## Tham chiếu

- [Xử lý tệp](xu-ly-tep.md) — mô hình quyền và thao tác hệ thống tệp.
- [Xử lý dự án](xu-ly-du-an.md) — quy ước dự án và mục §7 về quyền/cap.
- [Xử lý HTTP](xu-ly-http.md) — mẫu HTTP, bao gồm lưu ý thoát HTML.
- [Hướng dẫn webhook HMAC](huong-dan-webhook-hmac.md) — mẫu xác thực webhook bằng HMAC.
- [Nâng cấp 0.12 → 0.13](nang-cap-0.12-len-0.13.md) — chi tiết cưỡng chế `cap[Env]`/`cap[Term]` và hướng dẫn nâng cấp.
- [Thư viện chuẩn](thu-vien-chuan.md) — hợp đồng `std/env`, `std/io`, `std/term`, `std/log`.
