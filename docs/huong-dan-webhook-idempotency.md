<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Webhook idempotent với SQLite (chống xử lý trùng)

Nhà cung cấp webhook gửi lại khi timeout/5xx, nên cùng một sự kiện có thể đến **nhiều lần**.
Bài này dựng webhook nhận `POST /hook` với header `Idempotency-Key`: lần đầu ghi DB và trả `201`,
các lần sau trả `200` mà **không** xử lý lại. Dùng `http.serve` + SQLite, một tiến trình.

Liên quan: [`xu-ly-http.md`](xu-ly-http.md) §6.1 (retry/backoff phía gọi), §8 (server, trần),
[`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) (CRUD + `http.json`),
[`xu-ly-sqlite.md`](xu-ly-sqlite.md) (open/execute/RowSet), [`xu-ly-json.md`](xu-ly-json.md).

## 1. Tạo dự án

```bash
vis new webhook-idem --template http
cd webhook-idem
```

Template `http` có `/health` và `http.serve_once`; bài này thay `src/main.vis` bằng webhook + `serve`.

## 2. `src/main.vis`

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

## 3. Chạy thử

```bash
rm -f webhook.db
vis run --no-strict-caps src/main.vis &
```

Gửi cùng một sự kiện hai lần, rồi một sự kiện mới và một request thiếu khoá:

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

Kiểm tra DB chỉ có **hai** hàng:

```bash
sqlite3 webhook.db 'SELECT khoa, body FROM su_kien ORDER BY khoa'
# evt-1|{"a":1}
# evt-2|{"a":2}
```

## 4. Vì sao đúng

- **Khoá chính là trọng tài**, không phải biến trong RAM: `khoa TEXT PRIMARY KEY` + `INSERT OR IGNORE`
  bảo đảm trùng bị bỏ qua kể cả sau khi restart hay khi có tiến trình thứ hai.
- **`execute` trả số hàng đổi**: `1` = vừa chèn (sự kiện mới, `201`), `0` = đã có (trùng, `200`).
  Không cần `SELECT` trước — tránh khe thời gian giữa kiểm và ghi.
- **`200` khác `201`** cho phía gọi biết đã xử lý hay chỉ nhận lại; body vẫn là JSON hợp lệ
  (`trung: true/false`) để client log được.
- **Header đã hạ chữ thường** (`idempotency-key`), đúng như `HttpReq` mô tả ở `xu-ly-http.md` §8.
- **Trần 128 ký tự** chặn khoá phình to; body lưu để đối soát — production nên lưu hash thay vì
  raw nếu payload có PII.

## 5. Bẫy

- **Client sinh khoá mới mỗi lần retry** thì không chống trùng được: khoá phải ổn định theo sự kiện
  (id do nhà cung cấp cấp, không phải timestamp/random mỗi lần gọi).
- **Cùng khoá nhưng payload khác**: ví dụ đang **bỏ qua im lặng**; chặt hơn là lưu `sha256(body)`
  và trả `409` khi hash khác (bài tập 1). Đừng ghi đè body cũ.
- **Khoá do client gửi không phải bằng chứng xác thực**: kiểm chữ ký/HMAC hoặc token **trước**,
  rồi mới dedupe; nếu không, kẻ lạ gửi khoá trùng để chặn sự kiện thật.
- **SQLite một writer**: một tiến trình `serve` tuần tự thì ổn; nhiều instance cùng mở một tệp trên
  NFS/ổ chia sẻ **không** an toàn — scale ngang cần Postgres/queue hoặc một writer duy nhất.
- **Không giữ mãi**: thêm job xoá `nhan_luc < now - 30 ngày` (cùng cửa sổ dedupe của nhà cung cấp);
  bảng phình làm chậm tra cứu khoá.
- **Side effect ngoài DB** (gửi mail, gọi API) phải nằm **sau** khi ghi khoá và có retry riêng;
  đừng gọi mạng trong transaction, và nhớ rằng crash giữa ghi khoá và side effect vẫn có thể mất
  một lần xử lý — thiết kế outbox nếu cần đúng tuyệt đối.

## 6. Kiểm thử tự động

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

`kill` gửi SIGTERM; `serve` chưa có shutdown mềm nên chỉ dừng sau request đang đọc — chạy test lúc
rảnh, hoặc thêm `/health` và chờ nó trả trước khi kill.

## 7. Bài tập

1. Lưu thêm cột `hash TEXT NOT NULL`; cùng khoá mà hash khác ⇒ `409` kèm thông báo.
2. Dọn sự kiện cũ hơn 30 ngày bằng `sqlite.execute(h, "DELETE FROM su_kien WHERE nhan_luc < ?", [...])`
   trong lúc khởi động.
3. Chấp nhận cả header `X-Webhook-Id` khi không có `Idempotency-Key`.
4. Đổi sang `http.serve_once` + hai request trong test để kiểm cả trường hợp không có khoá.
