<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: API JSON + SQLite (CRUD đầu-cuối)

Bài này dựng một API ghi chú nhỏ nhưng đủ thật: `GET/POST /notes`, `GET/PATCH/DELETE /notes/<id>`,
dữ liệu lưu trong SQLite, đáp JSON bằng `http.json`. Chạy được trên một tiến trình, xử lý tuần tự
một yêu cầu (PA-A, `VD-766`).

Liên quan: [`xu-ly-http.md`](xu-ly-http.md) §8 (server + trần), [`xu-ly-sqlite.md`](xu-ly-sqlite.md)
(open/execute/query/RowSet), [`huong-dan-webhook.md`](huong-dan-webhook.md) (JSON + `time`),
[`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md) (dedupe bằng khoá duy nhất),
[`thu-vien-chuan.md`](thu-vien-chuan.md) §4.

## 1. Tạo dự án

```bash
vis new api-ghi-chu --template http
cd api-ghi-chu
```

Template `http` có `http.serve_once` + `/health`; bài này thay `src/main.vis` bằng API CRUD và
`http.serve` (chạy liên tục). Tệp DB mới `notes.db` nằm cạnh chương trình.

## 2. `src/main.vis`

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std/http
use std/json
use std/map
use std/sqlite
from std/sqlite use SqlValue
use std/str

type Note derives Json:
    id: int
    text: str
    done: bool

type Loi derives Json:
    error: str

fn loi(status: int, msg: str) -> map[str, Error]:
    http.json(status, Loi(error: msg))

fn main():
    let h = match sqlite.open("notes.db"):
        Ok(v): v
        Err(e):
            print("mở DB: " + e.message)
            return
    match sqlite.execute(h, "CREATE TABLE IF NOT EXISTS note (id INTEGER PRIMARY KEY AUTOINCREMENT, text TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0)", []):
        Ok(_): ()
        Err(e):
            print("tạo bảng: " + e.message)
            return
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "/")
        let m = map.get_or(req, "method", "GET")
        if p == "/notes" and m == "GET":
            match sqlite.query(h, "SELECT id, text, done FROM note ORDER BY id", []):
                Ok(rs):
                    var ds: list[Note] = []
                    for r in rs.rows:
                        ds.push(Note(id: sqlite.as_int(r[0]) ?? 0, text: sqlite.as_str(r[1]) ?? "", done: (sqlite.as_int(r[2]) ?? 0) != 0))
                    http.json(200, ds)
                Err(e): loi(500, e.message)
        elif p == "/notes" and m == "POST":
            let body = map.get_or(req, "body", "")
            let v = match json.decode(body):
                Ok(v): v
                Err(_): return loi(400, "body phải là JSON")
            let text = match json.get_path_str(v, "text"):
                Some(s): s
                None: return loi(400, "thiếu text")
            if str.trim(text) == "":
                return loi(400, "text rỗng")
            match sqlite.execute(h, "INSERT INTO note (text) VALUES (?)", [SqlValue.Text(text)]):
                Ok(_):
                    match sqlite.last_insert_rowid(h):
                        Ok(id): http.json(201, Note(id: id, text: text, done: false))
                        Err(e): loi(500, e.message)
                Err(e): loi(400, e.message)
        elif str.starts_with(p, "/notes/") and (m == "GET" or m == "DELETE" or m == "PATCH"):
            let phan = str.split(p, "/")
            let id = if phan.len() == 3: str.parse_int_or(phan[2], 0) else: 0
            if id <= 0:
                loi(400, "id không hợp lệ")
            elif m == "GET":
                match sqlite.query(h, "SELECT id, text, done FROM note WHERE id = ?", [SqlValue.Integer(id)]):
                    Ok(rs):
                        if rs.rows.len() == 0:
                            loi(404, "không thấy note")
                        else:
                            let r = rs.rows[0]
                            http.json(200, Note(id: sqlite.as_int(r[0]) ?? 0, text: sqlite.as_str(r[1]) ?? "", done: (sqlite.as_int(r[2]) ?? 0) != 0))
                    Err(e): loi(500, e.message)
            elif m == "DELETE":
                match sqlite.execute(h, "DELETE FROM note WHERE id = ?", [SqlValue.Integer(id)]):
                    Ok(_):
                        match sqlite.changes(h):
                            Ok(0): loi(404, "không thấy note")
                            Ok(_): http.resp(204, {}, "")
                            Err(e): loi(500, e.message)
                    Err(e): loi(500, e.message)
            else:
                let body = map.get_or(req, "body", "")
                let v = match json.decode(body):
                    Ok(v): v
                    Err(_): return loi(400, "body phải là JSON")
                let done = match json.get_path_bool(v, "done"):
                    Some(b): b
                    None: return loi(400, "thiếu done (bool)")
                match sqlite.execute(h, "UPDATE note SET done = ? WHERE id = ?", [SqlValue.Integer(if done: 1 else: 0), SqlValue.Integer(id)]):
                    Ok(_):
                        match sqlite.changes(h):
                            Ok(0): loi(404, "không thấy note")
                            Ok(_):
                                match sqlite.query(h, "SELECT id, text, done FROM note WHERE id = ?", [SqlValue.Integer(id)]):
                                    Ok(rs):
                                        let r = rs.rows[0]
                                        http.json(200, Note(id: sqlite.as_int(r[0]) ?? 0, text: sqlite.as_str(r[1]) ?? "", done: (sqlite.as_int(r[2]) ?? 0) != 0))
                                    Err(e): loi(500, e.message)
                            Err(e): loi(500, e.message)
                    Err(e): loi(500, e.message)
        else:
            http.resp(405, {"Allow": "GET, POST, DELETE, PATCH"}, "method/path không hỗ trợ")
    match http.serve("127.0.0.1:8080", xu_ly):
        Ok(_): print("kết thúc")
        Err(e): print("server: " + e.message)
    match sqlite.close(h):
        Ok(_): ()
        Err(_): ()
```

Vì sao viết như vậy:

- **Mở DB một lần** trong `main`, closure `xu_ly` dùng lại handle `h`. Server xử lý tuần tự nên
  không cần pool/khóa; đừng mở/đóng DB mỗi request.
- **Tham số hoá `?`**: mọi giá trị người dùng đi qua `SqlValue.*`, không ghép chuỗi SQL — chống
  injection.
- **`type Note derives Json`**: `http.json` mã hoá cả `list[Note]`; `done` là `bool` thật thay vì
  số 0/1 trong CSDL.
- **`sqlite.changes(h)`** phân biệt "xoá/sửa 0 hàng" (404) với thành công; `last_insert_rowid`
  lấy id vừa chèn.
- **`http.resp(204, {}, "")`** cho DELETE: không body, runtime tự đặt `Content-Length: 0`.
- **Nhánh 405** giữ `Allow` để client biết method hợp lệ.

## 3. Chạy thử

```bash
vis check src/main.vis
vis run --no-strict-caps src/main.vis
```

`--no-strict-caps` là **bắt buộc** với DB tệp: strict-caps chặn SQLite mở journal/WAL
(`VS0604`), và `cap[Dir]` không đủ — xem [`xu-ly-sqlite.md`](xu-ly-sqlite.md) §6.

Terminal khác (đã chạy thật, đầu ra đúng như dưới):

```bash
curl -sS http://127.0.0.1:8080/notes
# []

curl -sS -X POST --data '{"text":"mua sua"}' http://127.0.0.1:8080/notes
# {"id":1,"text":"mua sua","done":false}

curl -sS http://127.0.0.1:8080/notes/1
# {"id":1,"text":"mua sua","done":false}

curl -sS -X PATCH --data '{"done":true}' http://127.0.0.1:8080/notes/1
# {"id":1,"text":"mua sua","done":true}

curl -sS -i -X DELETE http://127.0.0.1:8080/notes/1 | head -1
# HTTP/1.1 204 No Content

curl -sS -i http://127.0.0.1:8080/notes/1 | head -1
# HTTP/1.1 404 Not Found
```

Dừng bằng `Ctrl-C`; dữ liệu còn trong `notes.db` cho lần chạy sau (xoá tệp để làm lại từ đầu).

## 4. Kiểm thử tự động

`vis test` chỉ chạy `tests/**` nên không khởi động server. Với API, thêm bước shell vào CI:

```bash
rm -f notes.db
vis run --no-strict-caps src/main.vis &
PID=$!
sleep 0.5
curl -fsS -X POST --data '{"text":"test"}' http://127.0.0.1:8080/notes > /tmp/note.json
grep -q '"id":1' /tmp/note.json
curl -fsS -X DELETE http://127.0.0.1:8080/notes/1
kill $PID
```

Tách phần thuần (validate body, dựng `Note` từ row) sang `src/lib.vis` nếu muốn `vis test` phủ.

## 5. Triển khai

Đặt Caddy/nginx làm TLS rồi `reverse_proxy` về `127.0.0.1:8080`; unit systemd mẫu, giới hạn body,
log và healthcheck ở [`xu-ly-http.md` §8.2](xu-ly-http.md#82-triển-khai-webhook-trên-máy-chủ).
Vì DB tệp cần `--no-strict-caps`, hãy giới hạn quyền hệ điều hành (`ReadWritePaths` chỉ thư mục
dữ liệu), sao lưu `notes.db` + `-wal`/`-shm` khi có, và không mở cổng trực tiếp ra Internet.

## 6. Bẫy thường gặp

- **Ghép chuỗi SQL** (`"... WHERE id = " + str(id)`) là lỗ hổng injection; luôn dùng `?` +
  `list[SqlValue]`.
- **`sqlite.changes` sau `query`**: chỉ đọc ngay sau `execute` của lệnh ghi.
- **Quên `ORDER BY`**: SQLite không hứa thứ tự hàng; API ổn định phải sắp.
- **Body quá lớn**: runtime chặn 8 MiB ⇒ 413; header 64 KiB ⇒ 431.
- **Server tuần tự**: handler chạy lần lượt; giữ keep-alive được (tối đa 1000 yêu cầu/kết nối, idle 20 s).
- **Handler trap** (assert, chia 0): runtime trả 500 cho request đó rồi tiếp tục.
- **DB bị giữ bởi tiến trình khác**: dùng `sqlite.open_with(path, false, 5000)` để chờ khóa.

## 7. Bài tập

1. Thêm `GET /notes?done=true` (đọc `query` trong map `req`).
2. Thêm cột `created_at` (mili-giây UTC) và trả trong `Note`.
3. Gộp POST + PATCH vào một transaction khi cập nhật nhiều bảng.
4. Thêm `GET /health` trả `http.json(200, {"ok": true})` và kiểm bằng `curl -f`.
