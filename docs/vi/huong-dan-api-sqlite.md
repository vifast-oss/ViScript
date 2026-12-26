<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Xây dựng API JSON + SQLite (CRUD đầu-cuối)

## Mục tiêu

Tài liệu này hướng dẫn xây dựng một dịch vụ ghi chú tối giản nhưng hoàn chỉnh về mặt chức năng: cung cấp các điểm cuối `GET/POST /notes` và `GET/PATCH/DELETE /notes/<id>`, lưu trữ dữ liệu trong SQLite, và trả về phản hồi JSON thông qua `std/http.json`. Mục tiêu của bài hướng dẫn là minh họa một đường đi đầu-cuối (end-to-end) từ tiếp nhận yêu cầu HTTP, kiểm tra dữ liệu đầu vào, thao tác cơ sở dữ liệu có tham số hóa, đến mã hóa phản hồi có cấu trúc.

## Phạm vi

- **Bao gồm**: một tiến trình máy chủ duy nhất; xử lý tuần tự từng yêu cầu (mô hình PA-A, theo `VD-766`); các thao tác CRUD cơ bản trên một bảng; kiểm chứng thủ công bằng `curl` và kịch bản kiểm thử shell tối giản.
- **Không bao gồm**: xác thực/ủy quyền, kiểm soát truy cập đồng thời ở mức ứng dụng, connection pool, di trú lược đồ (migration) phiên bản hóa, phân trang, nén phản hồi, TLS đầu cuối tại tiến trình ứng dụng, và triển khai phân tán.
- **Giả định phiên bản**: nội dung được viết cho ViScript `v0.52.0`. Các tên mô-đun và hàm sử dụng thuộc nhóm `std/*` như được minh họa.

## Điều kiện tiên quyết

Người đọc cần chuẩn bị các điều kiện sau:

1. **Môi trường ViScript 0.52.0** đã cài đặt và chạy được các lệnh `vis new`, `vis check`, `vis run`.
2. **Kiến thức nền**: cú pháp ViScript cơ bản, kiểu `Result`/`Option`, khớp mẫu (`match`), closure, và cách dùng mô-đun `std/http`, `std/json`, `std/map`, `std/sqlite`, `std/str`.
3. **Công cụ kiểm thử thủ công**: `curl` (hoặc công cụ HTTP tương đương) để gửi yêu cầu.
4. **Lưu ý về quyền thực thi**: khi cơ sở dữ liệu là tệp trên đĩa, chương trình cần chạy với `--no-strict-caps`. Chế độ strict-caps chặn thao tác mở journal/WAL của SQLite (mã lỗi `VS0604`), và `cap[Dir]` không đủ để khắc phục giới hạn này (xem [`xu-ly-sqlite.md`](xu-ly-sqlite.md) §6).

## Thiết kế/Mô hình dữ liệu

### Mô hình dữ liệu

Ứng dụng sử dụng một bảng duy nhất:

```sql
CREATE TABLE IF NOT EXISTS note (
    id   INTEGER PRIMARY KEY AUTOINCREMENT,
    text TEXT    NOT NULL,
    done INTEGER NOT NULL DEFAULT 0
)
```

- `id`: khóa chính tự tăng, định danh ghi chú.
- `text`: nội dung ghi chú, không rỗng theo quy ước kiểm tra ở tầng ứng dụng.
- `done`: trạng thái hoàn thành, lưu dạng số nguyên (`0/1`) trong SQLite và ánh xạ sang `bool` trong mô hình ứng dụng.

Mô hình phản hồi được biểu diễn bằng kiểu có dẫn xuất JSON:

```python
type Note derives Json:
    id: int
    text: str
    done: bool

type Loi derives Json:
    error: str
```

Việc dùng `derives Json` cho phép `http.json` mã hóa trực tiếp cả giá trị đơn lẫn `list[Note]`, đồng thời giữ `done` là `bool` ở biên API thay vì lộ biểu diễn số nguyên của tầng lưu trữ.

### Thiết kế giao diện HTTP

| Phương thức | Đường dẫn      | Hành vi | Phản hồi tiêu biểu |
|-------------|----------------|---------|--------------------|
| `GET`       | `/notes`       | Liệt kê toàn bộ ghi chú, sắp xếp theo `id` | `200` + `list[Note]` |
| `POST`      | `/notes`       | Tạo ghi chú mới từ JSON `{"text": ...}` | `201` + `Note` |
| `GET`       | `/notes/<id>`  | Lấy một ghi chú theo id | `200` + `Note` hoặc `404` |
| `PATCH`     | `/notes/<id>`  | Cập nhật trường `done` | `200` + `Note` hoặc `404` |
| `DELETE`    | `/notes/<id>`  | Xóa ghi chú theo id | `204` (không thân) hoặc `404` |
| Khác        | —              | Không hỗ trợ | `405` + header `Allow` |

Các trường hợp lỗi dữ liệu đầu vào trả `400`; lỗi truy vấn/cơ sở dữ liệu trả `500` với thân `{"error":"..."}`.

### Quyết định thiết kế chính

- **Mở cơ sở dữ liệu một lần trong `main`**: closure xử lý (`xu_ly`) bắt giữ handle `h` và tái sử dụng. Vì máy chủ xử lý tuần tự, mô hình này tránh chi phí mở/đóng DB theo từng yêu cầu và không đòi hỏi pool hay khóa ứng dụng.
- **Tham số hóa truy vấn bằng `?`**: mọi giá trị do người dùng cung cấp được truyền qua `list[SqlValue]` (`SqlValue.Text`, `SqlValue.Integer`, ...), không ghép chuỗi SQL, qua đó giảm nguy cơ SQL injection.
- **Phân biệt "không có hàng ảnh hưởng" và lỗi**: `sqlite.changes(h)` được đọc ngay sau lệnh ghi (`DELETE`/`UPDATE`) để trả `404` khi không có bản ghi phù hợp.
- **Lấy định danh sau khi chèn**: `sqlite.last_insert_rowid(h)` được dùng sau `INSERT` để dựng phản hồi `201`.
- **Phản hồi 204 không thân**: `http.resp(204, {}, "")` được dùng cho `DELETE` thành công; runtime tự đặt `Content-Length: 0`.
- **Thông báo khả năng hợp lệ**: nhánh `405` trả kèm header `Allow: GET, POST, DELETE, PATCH`.

## Triển khai

### 1. Khởi tạo dự án

```bash
vis new api-ghi-chu --template http
cd api-ghi-chu
```

Mẫu `http` cung cấp khung `http.serve_once` và điểm cuối `/health`. Trong bài này, ta thay `src/main.vis` bằng triển khai CRUD và dùng `http.serve` để phục vụ liên tục. Tệp cơ sở dữ liệu `notes.db` sẽ được tạo cạnh chương trình khi chạy.

### 2. Mã nguồn `src/main.vis`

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

### 3. Ghi chú triển khai

- **Đọc hàng kết quả**: `sqlite.query` trả `RowSet` với `rows: list[list[SqlValue]]`; các hàm `sqlite.as_int`/`sqlite.as_str` chuyển đổi từng ô về kiểu mong muốn và trả `Option`, nên cần xử lý giá trị mặc định (`??`) một cách thận trọng.
- **Kiểm tra đầu vào**: thân POST/PATCH được giải mã bằng `json.decode`; các trường bắt buộc được trích xuất bằng `json.get_path_str`/`json.get_path_bool`. Dữ liệu không hợp lệ bị từ chối sớm với mã `400`.
- **Phân tích id**: id lấy từ đường dẫn bằng `str.split` và `str.parse_int_or`; giá trị không hợp lệ (`<= 0`) bị từ chối.
- **Phân nhánh phương thức/đường dẫn**: ví dụ dùng cấu trúc `if/elif` để giữ mã nguồn tuyến tính, dễ đối chiếu với hành vi HTTP.

## Kiểm thử/kiểm chứng

### Kiểm tra cú pháp/kiểu

```bash
vis check src/main.vis
```

### Chạy thủ công

```bash
vis run --no-strict-caps src/main.vis
```

Lưu ý: `--no-strict-caps` là bắt buộc khi dùng DB tệp, vì strict-caps chặn SQLite mở journal/WAL (`VS0604`) và `cap[Dir]` không đủ.

Tại một terminal khác, có thể kiểm chứng các trường hợp chính:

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

Dừng máy chủ bằng `Ctrl-C`. Dữ liệu được giữ lại trong `notes.db` cho lần chạy sau; xóa tệp này nếu cần khởi tạo lại trạng thái.

### Kịch bản kiểm thử tự động tối giản

`vis test` chỉ chạy các ca trong `tests/**`, nên không khởi động máy chủ HTTP. Với API, có thể bổ sung bước shell trong CI:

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

Để tăng khả năng kiểm thử đơn vị bằng `vis test`, nên tách các hàm thuần (ví dụ: kiểm tra thân yêu cầu, dựng `Note` từ hàng kết quả) sang `src/lib.vis`.

## Giới hạn và lưu ý an toàn

- **SQL injection**: không ghép chuỗi SQL từ dữ liệu người dùng (ví dụ `"... WHERE id = " + str(id)`). Luôn dùng dấu `?` và `list[SqlValue]`.
- **Thứ tự đọc `sqlite.changes`**: chỉ gọi `sqlite.changes(h)` ngay sau `sqlite.execute` của lệnh ghi; không dùng sau `query`.
- **Thứ tự kết quả**: SQLite không bảo đảm thứ tự hàng nếu thiếu `ORDER BY`; API cần sắp xếp tường minh khi trả danh sách.
- **Giới hạn kích thước yêu cầu**: runtime HTTP chặn thân yêu cầu lớn hơn 8 MiB (trả `413`) và header lớn hơn 64 KiB (trả `431`).
- **Mô hình đồng thời**: máy chủ xử lý tuần tự; một handler chạy xong mới đến handler tiếp theo. Keep-alive được hỗ trợ (tối đa 1000 yêu cầu/kết nối, idle 20 giây).
- **Lỗi runtime trong handler**: nếu handler gây trap (ví dụ assert, chia 0), runtime trả `500` cho yêu cầu đó và tiếp tục phục vụ các yêu cầu sau.
- **Khóa tệp cơ sở dữ liệu**: khi DB bị tiến trình khác giữ, có thể dùng `sqlite.open_with(path, false, 5000)` để chờ khóa.
- **Triển khai**: khi đưa lên máy chủ, nên đặt Caddy/nginx phía trước để xử lý TLS và `reverse_proxy` về `127.0.0.1:8080`. Tham khảo cấu hình mẫu, giới hạn body, log và healthcheck tại mục “Triển khai webhook trên máy chủ” trong [`xu-ly-http.md`](xu-ly-http.md). Vì DB tệp cần `--no-strict-caps`, cần bù đắp bằng giới hạn ở mức hệ điều hành (ví dụ `ReadWritePaths` chỉ thư mục dữ liệu), sao lưu `notes.db` cùng các tệp `-wal`/`-shm` khi có, và không mở cổng dịch vụ trực tiếp ra Internet.

## Tài liệu liên quan

- [`xu-ly-http.md`](xu-ly-http.md) — máy chủ HTTP và giới hạn vận hành.
- [`xu-ly-sqlite.md`](xu-ly-sqlite.md) — `open`/`execute`/`query`/`RowSet`, giao dịch, và lưu ý strict-caps.
- [`huong-dan-webhook.md`](huong-dan-webhook.md) — mẫu JSON + `time`.
- [`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md) — khử trùng bằng khóa duy nhất.
- [`thu-vien-chuan.md`](thu-vien-chuan.md) — §4 (tổng quan thư viện chuẩn liên quan).
- [`huong-dan-csv-sqlite.md`](huong-dan-csv-sqlite.md) — nhập CSV hàng loạt (upsert + transaction).
- [`huong-dan-sqlite-migration.md`](huong-dan-sqlite-migration.md) — nâng lược đồ theo phiên bản.
- [`huong-dan-api-validate.md`](huong-dan-api-validate.md) — kiểm tra dữ liệu đầu vào cho API.
