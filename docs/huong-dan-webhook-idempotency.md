<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Thiết kế idempotency cho webhook với SQLite trong ViScript

## Mục tiêu

Tài liệu này trình bày một mẫu triển khai tối thiểu để tiếp nhận webhook theo hướng **idempotent** (chống xử lý trùng) trong ViScript v0.8.0. Mục tiêu cụ thể là xây dựng điểm cuối `POST /hook` sử dụng header `Idempotency-Key` để nhận diện sự kiện:

- Lần tiếp nhận đầu tiên đối với một khoá: ghi nhận sự kiện vào cơ sở dữ liệu và trả về `201 Created`.
- Các lần tiếp nhận tiếp theo với cùng khoá: không xử lý lại nghiệp vụ, trả về `200 OK`.

Mẫu này dùng `std/http` (hàm `http.serve`) kết hợp SQLite (`std/sqlite`) trong **một tiến trình**, phù hợp để minh hoạ cơ chế khoá chống trùng dựa trên ràng buộc dữ liệu bền vững thay vì trạng thái trong bộ nhớ.

## Phạm vi

Tài liệu bao gồm:

- Thiết kế khoá idempotency dựa trên khoá chính SQLite (`PRIMARY KEY`) và phép chèn `INSERT OR IGNORE`.
- Triển khai webhook tối thiểu bằng `http.serve`, đọc header `Idempotency-Key`, kiểm tra đầu vào cơ bản và trả JSON.
- Cách kiểm chứng thủ công bằng `curl` và kiểm chứng tự động bằng kịch bản shell.
- Các giả định, giới hạn và lưu ý an toàn khi áp dụng mẫu này.

Tài liệu không bao gồm: xác thực chữ ký/HMAC của nhà cung cấp, hàng đợi thông điệp, mô hình đa tiến trình/đa nút, cơ chế outbox đầy đủ, hay chính sách lưu trữ dữ liệu theo quy định pháp lý.

## Điều kiện tiên quyết

- ViScript v0.8.0 (lệnh `vis` có sẵn).
- Công cụ dòng lệnh `curl` để gửi yêu cầu thử nghiệm.
- Công cụ `sqlite3` (tuỳ chọn) để đối soát dữ liệu trong tệp `webhook.db`.
- Kiến thức nền tảng về các mô-đun chuẩn được sử dụng: `std/http`, `std/json`, `std/map`, `std/sqlite`, `std/time`.

Tài liệu liên quan nên đọc cùng:

- [`xu-ly-http.md`](xu-ly-http.md) §6.1 (retry/backoff phía gọi), §8 (server, giới hạn).
- [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) (CRUD + `http.json`).
- [`xu-ly-sqlite.md`](xu-ly-sqlite.md) (`open`/`execute`/RowSet).
- [`xu-ly-json.md`](xu-ly-json.md).

## Mô hình đe doạ/giả định

### Giả định vận hành

- Nhà cung cấp webhook có thể gửi lại cùng một sự kiện khi gặp timeout hoặc phản hồi `5xx`; do đó, cùng một sự kiện có thể đến **nhiều lần**.
- Máy khách (nhà cung cấp hoặc tầng gọi trung gian) gửi một khoá idempotency **ổn định theo sự kiện** trong header `Idempotency-Key` (ví dụ: định danh sự kiện do nhà cung cấp cấp). Khoá không được sinh mới ngẫu nhiên ở mỗi lần retry.
- Ứng dụng chạy một tiến trình và xử lý yêu cầu theo mô hình của `http.serve` trong ví dụ này.
- Cơ sở dữ liệu SQLite cục bộ (`webhook.db`) là nơi lưu trạng thái đã tiếp nhận sự kiện.

### Mối đe doạ cần xét

- **Xử lý trùng**: cùng sự kiện được xử lý nhiều lần do retry, gây tác dụng phụ lặp (ghi nhận trùng, gửi thông báo trùng, v.v.).
- **Khoá idempotency bị dùng sai**: máy khách sinh khoá mới mỗi lần retry khiến cơ chế chống trùng vô hiệu.
- **Xung đột ngữ nghĩa khoá**: cùng khoá nhưng payload khác nhau; nếu bỏ qua im lặng có thể làm mất dữ liệu cần điều tra.
- **Giả mạo yêu cầu**: khoá do máy khách gửi **không phải** bằng chứng xác thực. Kẻ tấn công có thể gửi khoá trùng để chặn sự kiện thật nếu hệ thống không kiểm tra chữ ký/HMAC/token trước.
- **Lộ dữ liệu nhạy cảm**: lưu nguyên body có thể chứa PII; cần cân nhắc lưu giá trị băm trong môi trường production.

## Thiết kế idempotency

Thiết kế dựa trên các nguyên tắc sau:

1. **Khoá chính là trọng tài bền vững**. Trường `khoa TEXT PRIMARY KEY` kết hợp `INSERT OR IGNORE` đảm bảo bản ghi trùng bị bỏ qua ở tầng cơ sở dữ liệu. Tính đúng không phụ thuộc biến trong RAM, vẫn giữ được sau khi tiến trình khởi động lại và có ý nghĩa rõ ràng trong phạm vi một tệp DB được một writer quản lý.

2. **Dựa trên số hàng bị ảnh hưởng để phân biệt lần đầu/trùng**. Hàm `sqlite.execute` trả về số hàng thay đổi: `1` nghĩa là vừa chèn bản ghi mới (sự kiện mới, trả `201`), `0` nghĩa là khoá đã tồn tại (trùng, trả `200`). Cách này tránh mẫu "SELECT rồi INSERT", qua đó giảm khe thời gian giữa bước kiểm tra và bước ghi.

3. **Phân biệt mã phản hồi**. `201` cho biết sự kiện được ghi nhận lần đầu; `200` cho biết yêu cầu được tiếp nhận lại nhưng không xử lý lại. Thân phản hồi vẫn là JSON hợp lệ có trường `trung` (`true`/`false`) để phía gọi có thể ghi log.

4. **Chuẩn hoá và kiểm tra khoá**. Header được đọc theo tên chữ thường `idempotency-key`, phù hợp với mô tả `HttpReq` trong `xu-ly-http.md` §8. Khoá rỗng bị từ chối (`400`). Khoá dài hơn 128 ký tự bị từ chối (`400`) để giới hạn kích thước lưu trữ và chi phí tra cứu.

5. **Lưu dấu vết tối thiểu**. Bảng `su_kien` lưu `khoa`, `nhan_luc` (thời điểm nhận, mili giây) và `body` để đối soát. Trong môi trường production, nên cân nhắc lưu hash của payload thay vì raw body nếu payload có thể chứa dữ liệu cá nhân.

## Triển khai

### 1. Khởi tạo dự án

```bash
vis new webhook-idem --template http
cd webhook-idem
```

Template `http` tạo sẵn điểm cuối `/health` và ví dụ `http.serve_once`; ở bước tiếp theo, thay nội dung `src/main.vis` bằng webhook dùng `serve`.

### 2. Mã nguồn `src/main.vis`

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std/http
use std/json
use std/map
use std/sqlite
from std/sqlite use SqlValue
use std/time

type KQ derives Json:
    ok: bool
    trung: bool

type Loi derives Json:
    error: str

fn main():
    let h = match sqlite.open("webhook.db"):
        Ok(v): v
        Err(e):
            print("mở DB: " + e.message)
            return
    match sqlite.execute(h, "CREATE TABLE IF NOT EXISTS su_kien (khoa TEXT PRIMARY KEY, nhan_luc INTEGER NOT NULL, body TEXT NOT NULL)", []):
        Ok(_): ()
        Err(e):
            print("tạo bảng: " + e.message)
            return
    let xu_ly = fn(req):
        let hs = map.get_or(req, "headers", {})
        let khoa = map.get_or(hs, "idempotency-key", "")
        if khoa == "":
            return http.json(400, Loi(error: "thiếu Idempotency-Key"))
        if khoa.len() > 128:
            return http.json(400, Loi(error: "khoá quá dài (≤ 128)"))
        let body = map.get_or(req, "body", "")
        match sqlite.execute(h, "INSERT OR IGNORE INTO su_kien (khoa, nhan_luc, body) VALUES (?, ?, ?)", [SqlValue.Text(khoa), SqlValue.Integer(time.now_ms()), SqlValue.Text(body)]):
            Ok(n):
                http.json(if n == 0: 200 else: 201, KQ(ok: true, trung: n == 0))
            Err(e):
                http.json(500, Loi(error: e.message))
    match http.serve("127.0.0.1:18085", xu_ly):
        Ok(_): print("kết thúc")
        Err(e): print("server: " + e.message)
    match sqlite.close(h):
        Ok(_): ()
        Err(_): ()
```

### 3. Chạy thử thủ công

Khởi chạy máy chủ:

```bash
rm -f webhook.db
vis run --no-strict-caps src/main.vis &
```

Gửi cùng một sự kiện hai lần, sau đó gửi một sự kiện mới và một yêu cầu thiếu khoá:

```bash
curl -sS -i -X POST -H 'Idempotency-Key: evt-1' --data '{"a":1}' http://127.0.0.1:18085/hook | head -1
# HTTP/1.1 201 Created
curl -sS -i -X POST -H 'Idempotency-Key: evt-1' --data '{"a":1}' http://127.0.0.1:18085/hook | head -1
# HTTP/1.1 200 OK
curl -sS -i -X POST -H 'Idempotency-Key: evt-2' --data '{"a":2}' http://127.0.0.1:18085/hook | head -1
# HTTP/1.1 201 Created
curl -sS -i -X POST --data '{}' http://127.0.0.1:18085/hook | head -1
# HTTP/1.1 400 Bad Request
```

Đối soát cơ sở dữ liệu; kết quả mong đợi chỉ có hai hàng:

```bash
sqlite3 webhook.db 'SELECT khoa, body FROM su_kien ORDER BY khoa'
# evt-1|{"a":1}
# evt-2|{"a":2}
```

## Kiểm thử/kiểm chứng

### Kiểm chứng quan sát được

Một lần kiểm chứng tối thiểu cần xác nhận ba tính chất:

- **Tính idempotent**: hai lần gửi cùng `Idempotency-Key` cho cùng sự kiện không tạo thêm bản ghi thứ hai.
- **Phân biệt trạng thái**: lần đầu trả `201`, lần lặp trả `200`.
- **Ràng buộc đầu vào**: yêu cầu thiếu khoá bị từ chối với `400`.

### Kiểm thử tự động bằng shell

Kịch bản sau thực hiện kiểm thử khói (smoke test) cho các trường hợp chính:

```bash
rm -f webhook.db
vis run --no-strict-caps src/main.vis > /dev/null 2>&1 &
PID=$!
sleep 1
ma() {
    curl -sS -o /dev/null -w '%{http_code}' -X POST \
        -H "Idempotency-Key: $1" --data '{"a":1}' http://127.0.0.1:18085/hook
}
test "$(ma evt-1)" = 201
test "$(ma evt-1)" = 200
test "$(ma evt-2)" = 201
kill "$PID"
```

Lưu ý vận hành: `kill` gửi SIGTERM; `serve` chưa có cơ chế tắt mềm nên tiến trình chỉ dừng sau khi request đang được đọc hoàn tất. Khi chạy kiểm thử, nên thực hiện lúc dịch vụ rảnh, hoặc bổ sung điểm cuối `/health` và chờ phản hồi trước khi kết thúc tiến trình.

### Bài tập đề xuất

Các biến thể sau giúp mở rộng mức kiểm chứng và độ chặt của thiết kế:

1. Lưu thêm cột `hash TEXT NOT NULL`; cùng khoá nhưng hash payload khác thì trả `409` kèm thông báo.
2. Dọn sự kiện cũ hơn 30 ngày bằng `sqlite.execute(h, "DELETE FROM su_kien WHERE nhan_luc < ?", [...])` trong lúc khởi động.
3. Chấp nhận cả header `X-Webhook-Id` khi không có `Idempotency-Key`.
4. Đổi sang `http.serve_once` và dùng hai request trong kiểm thử để kiểm cả trường hợp không có khoá.

## Giới hạn và lưu ý an toàn

- **Ổn định của khoá là điều kiện tiên quyết**. Nếu máy khách sinh khoá mới cho mỗi lần retry, hệ thống không thể nhận diện trùng lặp.
- **Cùng khoá nhưng payload khác**. Mẫu hiện tại bỏ qua im lặng bản ghi trùng theo khoá. Thiết kế chặt hơn là lưu `sha256(body)` và trả `409` khi hash khác; không ghi đè body cũ.
- **Không nhầm khoá idempotency với xác thực**. Cần kiểm tra chữ ký/HMAC hoặc token xác thực **trước** khi thực hiện dedupe. Nếu bỏ qua bước xác thực, kẻ lạ có thể gửi khoá trùng để chặn sự kiện hợp lệ.
- **Giới hạn đồng thời của SQLite**. Một tiến trình `serve` xử lý tuần tự là phù hợp với mẫu này. Nhiều instance cùng mở một tệp SQLite trên NFS/ổ chia sẻ **không** an toàn; khi cần mở rộng ngang, cần Postgres/queue hoặc một writer duy nhất.
- **Quản lý vòng đời dữ liệu**. Không nên giữ bản ghi idempotency vô hạn. Cần có job xoá bản ghi cũ (ví dụ `nhan_luc < now - 30 ngày`) theo cùng cửa sổ dedupe của nhà cung cấp; bảng phình sẽ làm chậm tra cứu khoá.
- **Tác dụng phụ ngoài DB**. Các hành động như gửi mail hoặc gọi API ngoài phải nằm **sau** khi ghi khoá và có cơ chế retry riêng. Không gọi mạng trong transaction. Cần lưu ý cửa sổ lỗi giữa bước ghi khoá và bước thực hiện tác dụng phụ: nếu tiến trình crash ở giữa, có thể mất một lần xử lý. Khi yêu cầu đúng-một-lần nghiêm ngặt hơn, cần thiết kế outbox.
- **Dữ liệu nhạy cảm**. Body được lưu để đối soát; với payload chứa PII, nên lưu hash hoặc dạng đã được tối thiểu hoá.

## Tài liệu liên quan

- [`xu-ly-http.md`](xu-ly-http.md) — §6.1 (retry/backoff phía gọi), §8 (server, giới hạn).
- [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) — CRUD + `http.json`.
- [`xu-ly-sqlite.md`](xu-ly-sqlite.md) — `open`/`execute`/RowSet.
- [`xu-ly-json.md`](xu-ly-json.md) — xử lý JSON trong ViScript.
