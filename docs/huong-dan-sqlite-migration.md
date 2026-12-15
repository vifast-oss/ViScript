<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Migration SQLite (nâng schema không mất dữ liệu)

Ứng dụng thật đổi schema theo thời gian. Bài này áp migration **một lần**, **idempotent** khi
khởi động lại: bảng `migration(version PRIMARY KEY, ap_luc)` ghi phiên bản đã áp; mọi bước chạy
trong **một transaction**; lần chạy sau thấy đủ phiên bản thì không làm gì. Dữ liệu cũ được giữ.

Liên quan: [`xu-ly-sqlite.md`](xu-ly-sqlite.md) (transaction/metadata), [`huong-dan-csv-sqlite.md`](huong-dan-csv-sqlite.md)
(nhập dữ liệu), [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) (API + schema),
[`xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md) §6 (lô lớn).

## 1. Vì sao không dùng `PRAGMA user_version`

`PRAGMA user_version = 2` bị **authorizer của runtime từ chối** (`lỗi SQL … bị từ chối bởi quyền
(authorizer)`), nên đừng thiết kế migration dựa vào nó. Bảng `migration` vừa đọc/ghi được bằng
`execute`/`query` tham số hoá, vừa giữ **lịch sử** từng phiên bản và thời điểm áp — dễ kiểm toán
hơn.

## 2. `main.vis`

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std/io
use std/proc
use std/sqlite
from std/sqlite use SqlValue
use std/time

const DB: str = "mig.db"

fn phien_ban(h: str) -> int:
    match sqlite.query(h, "SELECT COALESCE(MAX(version), 0) FROM migration", []):
        Ok(r): sqlite.as_int(r.rows[0][0]) ?? 0
        Err(e): panic(e.message)

fn migrate(h: str) -> bool:
    let v = phien_ban(h)
    if v >= 2:
        return true
    match sqlite.begin(h):
        Ok(_): ()
        Err(e):
            io.eprintln("begin: " + e.message)
            return false
    if v < 1:
        match sqlite.execute_batch(h, "CREATE TABLE note (id INTEGER PRIMARY KEY AUTOINCREMENT, text TEXT NOT NULL)"):
            Ok(_): ()
            Err(e):
                io.eprintln("migration 1: " + e.message)
                match sqlite.rollback(h):
                    Ok(_): ()
                    Err(_): ()
                return false
    if v < 2:
        match sqlite.execute_batch(h, "ALTER TABLE note ADD COLUMN done INTEGER NOT NULL DEFAULT 0"):
            Ok(_): ()
            Err(e):
                io.eprintln("migration 2: " + e.message)
                match sqlite.rollback(h):
                    Ok(_): ()
                    Err(_): ()
                return false
    match sqlite.execute(h, "INSERT INTO migration (version, ap_luc) VALUES (?, ?)", [SqlValue.Integer(2), SqlValue.Integer(time.now_ms())]):
        Ok(_): ()
        Err(e):
            io.eprintln("ghi migration: " + e.message)
            match sqlite.rollback(h):
                Ok(_): ()
                Err(_): ()
            return false
    match sqlite.commit(h):
        Ok(_): true
        Err(e):
            io.eprintln("commit: " + e.message)
            false

fn main():
    let h = match sqlite.open(DB):
        Ok(v): v
        Err(e):
            io.eprintln("mở DB: " + e.message)
            proc.exit(2)
    match sqlite.execute_batch(h, "CREATE TABLE IF NOT EXISTS migration (version INTEGER PRIMARY KEY, ap_luc INTEGER NOT NULL)"):
        Ok(_): ()
        Err(e):
            io.eprintln("tạo bảng migration: " + e.message)
            proc.exit(2)
    let truoc = phien_ban(h)
    let thanh_cong = migrate(h)
    if not thanh_cong:
        proc.exit(1)
    print("truoc=" + str(truoc))
    print("sau=" + str(phien_ban(h)))
    match sqlite.query(h, "SELECT COUNT(*) FROM note", []):
        Ok(r):
            let n = sqlite.as_int(r.rows[0][0]) ?? -1
            print("note=" + str(n))
            if n == 0:
                match sqlite.execute(h, "INSERT INTO note (text) VALUES (?)", [SqlValue.Text("chào")]):
                    Ok(_): ()
                    Err(e): print("insert loi: " + e.message)
        Err(e): print("query loi: " + e.message)
    match sqlite.close(h):
        Ok(_): ()
        Err(_): ()
```

## 3. Chạy thử

```bash
rm -f mig.db
vis run --no-strict-caps main.vis
# truoc=0
# sau=2
# note=0
vis run --no-strict-caps main.vis     # chạy lại
# truoc=2
# sau=2
# note=1
```

Lần đầu: tạo bảng `note`, thêm cột `done`, ghi phiên bản 2, rồi chèn một ghi chú. Lần hai: thấy
`v = 2` nên **không chạy lại** migration; `note=1` chứng minh dữ liệu cũ còn nguyên.

Nâng cấp từ DB mới ở phiên bản 1 (đã có bảng `note`, bảng `migration` ghi version 1): chương
trình chỉ chạy bước 2, hàng cũ nhận `done = 0`:

```text
truoc=1
sau=2
note=1
```

## 4. Vì sao đúng

- **Nguồn phiên bản là dữ liệu**: `MAX(version)` trong `migration`; không phụ thuộc bộ nhớ hay
  thứ tự khởi động.
- **Một transaction cho cả lần áp**: lỗi bước 2 ⇒ rollback cả bước 1 lẫn cột mới; không có schema
  nửa vời. SQLite hỗ trợ DDL trong transaction.
- **Ghi phiên bản trong cùng transaction**: không thể có chuyện "schema đã đổi nhưng version
  chưa tăng" (hoặc ngược lại).
- **`CREATE TABLE IF NOT EXISTS migration` trước khi đọc**: lần chạy đầu chưa có bảng.
- **Chạy lại là no-op**: điều kiện `if v < n`; an toàn cho systemd restart/CI.

## 5. Bẫy

- **DB cũ chưa có bảng `migration`**: `v = 0` sẽ chạy lại bước 1 và có thể lỗi "table note đã
  tồn tại". Kiểm schema thực tế rồi **đánh dấu baseline** (`INSERT INTO migration(version, ap_luc)
  VALUES (1, …)`) trước khi bật migration tự động.
- **Sửa migration đã phát hành**: người đã áp version 1 sẽ không chạy lại; đổi nội dung version 1
  làm hai máy lệch schema. Quy tắc: migration chỉ **thêm** bước mới.
- **`ALTER TABLE` hạn chế**: SQLite không xoá/đổi kiểu cột trực tiếp; cần tạo bảng mới + copy +
  đổi tên, và làm trong transaction.
- **Backfill dữ liệu lớn**: `UPDATE` cả bảng trong transaction làm khoá lâu; chia lô và ghi
  version sau khi lô cuối xong.
- **Nhiều tiến trình khởi động cùng lúc**: SQLite một writer; dùng `open_with` busy timeout và
  chấp nhận một tiến trình thắng, tiến trình kia thấy `v` đã tăng.
- **Sao lưu trước migration phá huỷ**: copy tệp DB (khi không có writer) trước bước xoá/đổi kiểu;
  migration không thay thế được backup.
- **Kiểu cột SQLite linh hoạt**: `diem REAL`, `done INTEGER 0/1`; đừng dựa vào ràng buộc kiểu
  nghiêm như Postgres — kiểm ở tầng ứng dụng.
- **`PRAGMA` bị chặn**: như §1; nếu cần metadata khác (`application_id`) dùng hàm `sqlite.*` có sẵn,
  đừng viết PRAGMA ghi.
- **Quên đóng handle**: `sqlite.close` ở cuối; tiến trình thoát đột ngột vẫn an toàn nhờ transaction,
  nhưng log sẽ thiếu bước đóng.

## 6. Kiểm thử tự động

```bash
rm -f mig.db
out=$(vis run --no-strict-caps main.vis)
test "$(printf '%s\n' "$out" | sed -n 1p)" = "truoc=0"
test "$(printf '%s\n' "$out" | sed -n 3p)" = "note=0"
out=$(vis run --no-strict-caps main.vis)
test "$(printf '%s\n' "$out" | sed -n 1p)" = "truoc=2"
test "$(printf '%s\n' "$out" | sed -n 3p)" = "note=1"
```

## 7. Bài tập

1. Ghi **một hàng mỗi bước** (`version 1`, `version 2`) thay vì một hàng đích; đọc `MAX` vẫn đúng.
2. Thêm migration 3: tạo bảng `tag(note_id, ten)` + khoá ngoại; chạy lại hai lần.
3. Thêm cột `checksum` (SHA-256 của SQL) và từ chối nếu migration cũ bị sửa.
4. Viết migration xuống (`down`) chỉ cho môi trường dev, kèm cảnh báo mất dữ liệu.
