<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý SQLite trong ViScript

## Mục tiêu

Tài liệu này trình bày cách sử dụng `std/sqlite` để thao tác cơ sở dữ liệu SQLite nhúng: mở kết nối, thực thi câu lệnh, truy vấn, quản lý giao dịch và xử lý lỗi.

## Phạm vi

- Tập trung vào API `std/sqlite` ở mức ứng dụng (CRUD, transaction, metadata).
- Các ví dụ dùng `":memory:"` để có thể chạy độc lập; thao tác với tệp DB chịu ràng buộc strict-caps (xem mục quyền truy cập).

## Điều kiện tiên quyết

- ViScript `v0.51.0`, module `std/sqlite`.
- Hiểu mô hình `Result[T, Error]` và cách truyền tham số SQL bằng `SqlValue`.

## 1. Mở, tạo bảng, ghi

Bài đầu-cuối API CRUD (server + SQLite + JSON): [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md). Nhập CSV hàng loạt (upsert + một transaction): [`huong-dan-csv-sqlite.md`](huong-dan-csv-sqlite.md). Nâng schema theo phiên bản: [`huong-dan-sqlite-migration.md`](huong-dan-sqlite-migration.md).

- `sqlite.open(":memory:")` trả handle `str` (`db:…`); `sqlite.open`/`open_with` nhận đường dẫn DB kiểu `str | path` (`PathLike`, `ST-1306`); `sqlite.close(h)` đóng.
- `sqlite.execute(h, sql, [tham_số])` trả `Result[int, Error]` — số hàng bị ảnh hưởng.
  Tham số truyền bằng `?` + `list[SqlValue]` (`SqlValue.Integer/Real/Text/Blob/Null`).
- `sqlite.changes(h)` và `sqlite.last_insert_rowid(h)` đọc sau khi ghi.

```python
use std/sqlite
from std/sqlite use SqlValue

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic("sqlite: " + e.message)
    match sqlite.execute(h, "CREATE TABLE hoc_sinh (id INTEGER PRIMARY KEY, ten TEXT NOT NULL, diem REAL)", []):
        Ok(n): print("tạo bảng: {n} hàng")
        Err(e): print("lỗi tạo: " + e.message)
    match sqlite.execute(h, "INSERT INTO hoc_sinh (ten, diem) VALUES (?, ?)", [SqlValue.Text("An"), SqlValue.Real(9.5)]):
        Ok(n): print("chèn: {n} hàng")
        Err(e): print("lỗi chèn: " + e.message)
    match sqlite.changes(h):
        Ok(n): print("changes={n}")
        Err(e): print(e.message)
    match sqlite.last_insert_rowid(h):
        Ok(n): print("rowid={n}")
        Err(e): print(e.message)
    match sqlite.close(h):
        Ok(_): print("đã đóng")
        Err(e): print(e.message)
```

## 2. Đọc `RowSet` và `SqlValue`

- `sqlite.query(h, sql, params)` trả `RowSet` với `columns: list[str]`, `rows: list[list[SqlValue]]`.
- `sqlite.query_one` giống `query` nhưng chỉ lấy **một** hàng (dùng cho `COUNT(*)`, `MAX`…).
- `sqlite.row_maps(rs)` đổi thành `list[map[str, SqlValue]]` để truy cập theo tên cột.
- `sqlite.as_int/as_str/as_float(v)` trả `Option` — `None` nếu NULL hoặc khác kiểu.

```python
use std/sqlite
from std/sqlite use SqlValue

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t (id INTEGER, ten TEXT, diem REAL)", [])
    sqlite.execute(h, "INSERT INTO t VALUES (?, ?, ?)", [SqlValue.Integer(1), SqlValue.Text("An"), SqlValue.Real(9.5)])
    let rs = match sqlite.query(h, "SELECT id, ten, diem FROM t", []):
        Ok(r): r
        Err(e): panic(e.message)
    print(rs.columns)
    print(rs.rows)
    print(sqlite.row_maps(rs))
    let row = rs.rows[0]
    print(sqlite.as_int(row[0]))
    print(sqlite.as_str(row[1]))
    print(sqlite.as_float(row[2]))
    print(sqlite.as_int(row[1]))
```

## 3. Giao dịch

`sqlite.begin(h)` → `execute…` → `sqlite.commit(h)` hoặc `sqlite.rollback(h)`.
Kiểm trạng thái bằng `sqlite.in_transaction(h)`. Lỗi giữa chừng **không** tự rollback —
chương trình phải gọi `rollback` (hoặc đóng handle) theo ý mình.

```python
use std/sqlite
from std/sqlite use SqlValue

fn dem(h: str) -> int:
    match sqlite.query_one(h, "SELECT COUNT(*) AS n FROM t", []):
        Ok(r): sqlite.as_int(r.rows[0][0]) ?? 0
        Err(_): 0

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT NOT NULL)", [])
    match sqlite.begin(h):
        Ok(_): print("begin ok")
        Err(e): print(e.message)
    match sqlite.in_transaction(h):
        Ok(b): print("đang giao dịch: {b}")
        Err(e): print(e.message)
    sqlite.execute(h, "INSERT INTO t (v) VALUES (?)", [SqlValue.Text("a")])
    match sqlite.rollback(h):
        Ok(_): print("rollback ok")
        Err(e): print(e.message)
    print("sau rollback: {dem(h)}")
    sqlite.begin(h)
    sqlite.execute(h, "INSERT INTO t (v) VALUES (?)", [SqlValue.Text("b")])
    match sqlite.commit(h):
        Ok(_): print("commit ok")
        Err(e): print(e.message)
    print("sau commit: {dem(h)}")
```

## 4. Lỗi thường gặp

Mọi lỗi dưới đây là `Err`, không trap:

- Vi phạm ràng buộc (`NOT NULL`, `UNIQUE`, khóa ngoại).
- Thiếu/thừa tham số `?`.
- SQL sai cú pháp, bảng chưa tạo.
- Dùng handle đã `close`.

```python
use std/sqlite
from std/sqlite use SqlValue

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT NOT NULL)", [])
    match sqlite.execute(h, "INSERT INTO t (v) VALUES (?)", [SqlValue.Null()]):
        Ok(_): print("NULL ok?")
        Err(e): print("NOT NULL: " + e.message)
    match sqlite.execute(h, "INSERT INTO t (v) VALUES (?)", []):
        Ok(_): print("thiếu tham số ok?")
        Err(e): print("tham số: " + e.message)
    match sqlite.execute(h, "INSERT INTo sai (", []):
        Ok(_): print("SQL sai ok?")
        Err(e): print("cú pháp: " + e.message)
    sqlite.close(h)
    match sqlite.query(h, "SELECT 1", []):
        Ok(_): print("handle đóng ok?")
        Err(e): print("handle: " + e.message)
```

## 5. Metadata

`sqlite.tables`, `columns`, `indexes`, `index_exists`, `table_exists`, `schema_sql` giúp kiểm
schema/migration mà không cần nhớ SQL; `primary_keys`/`index_columns` cho chi tiết khoá/chỉ mục,
`explain` trả `RowSet` kế hoạch, `database_list` liệt kê DB đang gắn.

```python
use std/sqlite

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t (id INTEGER PRIMARY KEY, ten TEXT)", [])
    sqlite.execute(h, "CREATE INDEX idx_ten ON t (ten)", [])
    print(sqlite.tables(h))
    print(sqlite.indexes(h, "t"))
    print(sqlite.index_exists(h, "idx_ten"))
    print(sqlite.table_exists(h, "t"))
    print(sqlite.table_exists(h, "khong"))
    match sqlite.columns(h, "t"):
        Ok(cs): print(cs)
        Err(e): print(e.message)
    match sqlite.schema_sql(h, "t"):
        Ok(s): print(s)
        Err(e): print(e.message)
```

## 6. Tệp DB, quyền và sandbox

- **`:memory:`** luôn được phép; **tệp DB** bị **strict-caps** từ chối (trap `VS0604`) vì
  SQLite mở thêm journal/WAL/temp mà chưa có bằng chứng kiểm soát I/O. Khi học/ETL cục bộ,
  chạy `--no-strict-caps`; đừng hứa rằng chỉ cần khai `cap[Dir]` là mở được tệp DB.
- `open_with(path, create, busy_timeout_ms)` mở tệp DB với tùy chọn tạo mới (`create=true`: mở/tạo; `create=false`: mở DB đã tồn tại, không tạo mới) và thời gian chờ khóa (`busy_timeout_ms`). Chế độ chỉ đọc chuyên biệt không phải API của `open_with`.
- `--sqlite-debug` in banner phiên bản SQLite + thông điệp thô; `--explain-perms` báo rò
  connection khi kết thúc phiên.
- Sandbox/authorizer chặn `ATTACH`/`VACUUM INTO` ra ngoài phạm vi; xem
  [`../web/server/static/content/examples/etl-sqlite.vis`](../../web/server/static/content/examples/etl-sqlite.vis) cho luồng CSV → SQLite.

```bash
vis run --no-strict-caps etl.vis     # học/ETL với tệp DB cục bộ
vis run --sqlite-debug app.vis       # xem banner + log SQLite thô
```

## 7. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| DB tạm, test | `sqlite.open(":memory:")` |
| Chạy một câu ghi | `sqlite.execute` |
| Nhiều câu không tham số | `sqlite.execute_batch` |
| Đọc nhiều hàng | `sqlite.query` + `row_maps` |
| Đọc một hàng | `sqlite.query_one` |
| Giao dịch | `begin`/`commit`/`rollback` |
| Đổi kiểu giá trị | `as_int`/`as_str`/`as_float` (Option) |
| Kiểm schema | `tables`/`columns`/`indexes` |

Bẫy thường gặp:

- **Tệp DB + strict-caps** ⇒ `VS0604`; dùng `:memory:` hoặc `--no-strict-caps` khi học.
- **Quên `commit`** ⇒ thay đổi mất khi `rollback`/đóng; kiểm `in_transaction`.
- **Lỗi giữa transaction không tự rollback** — tự gọi `rollback`.
- **`last_insert_rowid`** chỉ đúng sau `INSERT`, không phải sau `UPDATE`.
- **NULL khác kiểu**: `as_int(Null)` trả `None`, không phải `0`; đừng dùng `?? 0` nếu cần phân biệt.
- **Tham số `?` theo thứ tự**, không nối chuỗi SQL (chống injection).
- **Số đọc từ cột TEXT** vẫn là `Text`; dùng `CAST` trong SQL hoặc `as_*` đúng kiểu. `SqlValue.Real(NaN)` bị từ chối khi bind.
