<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn nâng cấp lược đồ SQLite (Migration)

## Mục tiêu

Tài liệu này trình bày một quy trình nâng cấp lược đồ cơ sở dữ liệu SQLite (schema migration) trong ViScript v0.23.0, nhằm đáp ứng các yêu cầu sau:

- **Bảo toàn dữ liệu**: dữ liệu hiện hữu không bị mất khi lược đồ thay đổi.
- **Tính lũy đẳng (idempotent)**: mỗi bước migration chỉ được áp dụng một lần; khi chương trình khởi động lại, các bước đã hoàn tất không được thực thi lặp.
- **Tính nguyên tử ở mức lần áp dụng**: toàn bộ các bước của một lần nâng cấp được thực hiện trong một giao dịch (transaction); nếu có lỗi, hệ thống quay lui (rollback) về trạng thái trước lần áp dụng.
- **Khả năng kiểm toán**: phiên bản lược đồ và thời điểm áp dụng được ghi nhận tường minh trong cơ sở dữ liệu.

Cách tiếp cận được mô tả dựa trên bảng `migration` do ứng dụng tự quản lý, kết hợp các primitive của `std/sqlite`.

## Phạm vi

Tài liệu áp dụng cho các tình huống sau:

- Ứng dụng ViScript sử dụng `std/sqlite` với tệp cơ sở dữ liệu cục bộ.
- Lược đồ thay đổi theo mô hình tuyến tính, tăng dần theo số nguyên `version` (1, 2, 3, ...).
- Mỗi lần khởi động ứng dụng cần tự kiểm tra và nâng cấp lược đồ đến phiên bản mục tiêu.

Tài liệu không bao hàm:

- Hạ cấp lược đồ (downgrade) trong môi trường sản xuất.
- Migration phân tán hoặc điều phối đa dịch vụ.
- Các cơ chế ORM hay công cụ migration bên ngoài.

## Điều kiện tiên quyết

Người đọc cần chuẩn bị và nắm được các nội dung sau:

- Bộ công cụ ViScript v0.23.0 (`vis`), có thể chạy chương trình bằng `vis run`.
- Kiến thức cơ bản về `std/sqlite`: mở/đóng kết nối (`open`, `close`), thực thi câu lệnh (`execute`, `execute_batch`), truy vấn (`query`), và điều khiển giao dịch (`begin`, `commit`, `rollback`).
- Hiểu cách biểu diễn giá trị tham số hoá bằng `std/sqlite.SqlValue` và cách đọc kết quả bằng `sqlite.as_int`.
- Quyền ghi tệp trong thư mục làm việc (để tạo/cập nhật tệp `.db`).
- Các lệnh minh hoạ trong tài liệu sử dụng cờ `--no-strict-caps` khi chạy `vis run`, phù hợp với ngữ cảnh ví dụ cục bộ.

## Mô hình phiên bản và quy trình

### Lưu vết phiên bản bằng bảng `migration`

Phiên bản lược đồ được lưu trong chính cơ sở dữ liệu thông qua bảng:

```sql
CREATE TABLE IF NOT EXISTS migration (
  version INTEGER PRIMARY KEY,
  ap_luc INTEGER NOT NULL
)
```

Trong đó:

- `version`: định danh phiên bản migration đã áp dụng.
- `ap_luc`: thời điểm áp dụng (mili-giây, lấy từ `std/time.now_ms()`).

Phiên bản hiện tại được xác định bằng truy vấn `SELECT COALESCE(MAX(version), 0) FROM migration`. Cách này lấy dữ liệu làm nguồn chân lý (source of truth), không phụ thuộc trạng thái bộ nhớ tiến trình hay thứ tự khởi động.

### Lý do không sử dụng `PRAGMA user_version`

`PRAGMA user_version = 2` bị cơ chế authorizer của runtime từ chối (lỗi dạng `lỗi SQL … bị từ chối bởi quyền (authorizer)`). Do đó, không nên thiết kế migration dựa trên PRAGMA ghi. Bảng `migration` có hai lợi thế: (1) có thể đọc/ghi bằng `execute`/`query` với tham số hoá; (2) lưu được lịch sử từng phiên bản cùng thời điểm áp dụng, thuận lợi cho kiểm toán.

### Quy trình áp dụng

Quy trình khuyến nghị cho mỗi lần khởi động:

1. Mở kết nối cơ sở dữ liệu.
2. Bảo đảm bảng `migration` tồn tại (`CREATE TABLE IF NOT EXISTS ...`).
3. Đọc phiên bản hiện tại `v = MAX(version)`.
4. Nếu `v` đã đạt phiên bản mục tiêu, kết thúc (no-op).
5. Nếu chưa đạt, mở transaction.
6. Thực hiện tuần tự các bước migration có điều kiện `if v < n`.
7. Ghi nhận phiên bản đích vào bảng `migration` trong cùng transaction.
8. `commit`; nếu bất kỳ bước nào thất bại, `rollback` và trả lỗi.

Tính đúng của quy trình dựa trên các bất biến sau:

- **Một transaction cho toàn bộ lần áp dụng**: lỗi ở bước sau sẽ rollback cả các thay đổi ở bước trước, tránh trạng thái lược đồ nửa vời. SQLite hỗ trợ DDL trong transaction.
- **Ghi phiên bản trong cùng transaction**: không xảy ra tình trạng lược đồ đã đổi nhưng phiên bản chưa được ghi (hoặc ngược lại).
- **Điều kiện theo phiên bản (`if v < n`)**: bảo đảm tính lũy đẳng khi chạy lại (ví dụ khi dịch vụ khởi động lại bởi systemd hoặc khi chạy trong CI).

## Triển khai

### Ví dụ chương trình `main.vis`

Ví dụ sau tạo hoặc nâng cấp cơ sở dữ liệu `mig.db` đến phiên bản 2. Lược đồ mục tiêu gồm bảng `note(id, text, done)` và bảng `migration`.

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

### Diễn giải các điểm chính

- `phien_ban(h)` đọc phiên bản hiện tại từ `migration`; khi chưa có bản ghi nào, `COALESCE(MAX(version), 0)` cho kết quả `0`.
- `migrate(h)` chỉ mở transaction khi cần nâng cấp (`v < 2`). Mỗi bước được bảo vệ bởi điều kiện `if v < n`, nên việc chạy lại không lặp tác vụ đã hoàn tất.
- Mỗi nhánh lỗi trong transaction đều thực hiện `rollback` trước khi trả về `false`, nhằm tránh để giao dịch dang dở.
- Bản ghi phiên bản (`version = 2`, `ap_luc = time.now_ms()`) được chèn trong cùng transaction với các thay đổi lược đồ.
- `main()` bảo đảm bảng `migration` tồn tại trước khi đọc phiên bản; sau migration, chương trình in trạng thái trước/sau và kiểm tra số dòng trong `note`.

### Thực thi mẫu

Khởi tạo mới và chạy hai lần liên tiếp:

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

Quan sát:

- Lần chạy đầu: tạo bảng `note`, bổ sung cột `done`, ghi phiên bản 2, sau đó chèn một bản ghi mẫu.
- Lần chạy thứ hai: phát hiện `v = 2` nên không thực thi lại migration; giá trị `note=1` cho thấy dữ liệu cũ được giữ nguyên.

Trường hợp nâng cấp từ cơ sở dữ liệu đã ở phiên bản 1 (đã có bảng `note` và bản ghi `version = 1` trong `migration`): chương trình chỉ thực hiện bước 2, các hàng cũ nhận giá trị mặc định `done = 0`.

```text
truoc=1
sau=2
note=1
```

## Kiểm thử và kiểm chứng

### Kịch bản kiểm thử tự động

Kịch bản shell sau kiểm chứng hai thuộc tính: (1) lần chạy đầu nâng cấp từ phiên bản 0 lên 2; (2) lần chạy sau là no-op về migration và bảo toàn dữ liệu.

```bash
rm -f mig.db
out=$(vis run --no-strict-caps main.vis)
test "$(printf '%s\n' "$out" | sed -n 1p)" = "truoc=0"
test "$(printf '%s\n' "$out" | sed -n 3p)" = "note=0"
out=$(vis run --no-strict-caps main.vis)
test "$(printf '%s\n' "$out" | sed -n 1p)" = "truoc=2"
test "$(printf '%s\n' "$out" | sed -n 3p)" = "note=1"
```

### Tiêu chí chấp nhận

- Lần chạy đầu cho `truoc=0`, `sau=2`, `note=0` (sau đó chương trình chèn một bản ghi mẫu).
- Lần chạy thứ hai cho `truoc=2`, `sau=2`, `note=1`.
- Không có lỗi transaction/SQL; tiến trình kết thúc với mã thoát 0.
- Không quan sát thấy hiện tượng áp lại migration (dữ liệu không bị nhân đôi ngoài hành vi chèn mẫu có điều kiện `n == 0`).

### Bài tập mở rộng

1. Ghi **một hàng cho mỗi bước** (`version 1`, `version 2`) thay vì một hàng đích; xác nhận `MAX(version)` vẫn cho kết quả đúng.
2. Thêm migration 3: tạo bảng `tag(note_id, ten)` có khoá ngoại; kiểm chứng hành vi chạy lại hai lần.
3. Thêm cột `checksum` (SHA-256 của SQL migration) và từ chối khởi động nếu phát hiện migration cũ bị sửa đổi.
4. Thiết kế migration xuống (`down`) chỉ dùng cho môi trường phát triển, kèm cảnh báo rõ về nguy cơ mất dữ liệu.

## Giới hạn và lưu ý an toàn

- **Cơ sở dữ liệu cũ chưa có bảng `migration` (baseline)**: nếu lược đồ đã tồn tại nhưng chưa có lịch sử phiên bản, `v = 0` có thể khiến bước 1 chạy lại và gặp lỗi "table note đã tồn tại". Cần kiểm tra lược đồ thực tế, sau đó đánh dấu baseline (ví dụ `INSERT INTO migration(version, ap_luc) VALUES (1, ...)`) trước khi bật migration tự động.
- **Không sửa migration đã phát hành**: các môi trường đã áp phiên bản 1 sẽ không chạy lại bước 1. Việc sửa nội dung phiên bản cũ gây lệch lược đồ giữa các môi trường. Quy tắc vận hành: migration đã phát hành là bất biến; chỉ bổ sung bước mới.
- **Hạn chế của `ALTER TABLE` trong SQLite**: SQLite không hỗ trợ xoá/đổi kiểu cột trực tiếp. Với thay đổi phức tạp, cần mô hình "tạo bảng mới → sao chép dữ liệu → đổi tên", và thực hiện trong transaction.
- **Backfill dữ liệu lớn**: câu lệnh `UPDATE` trên toàn bộ bảng lớn trong một transaction có thể giữ khoá ghi lâu. Cần chia lô (batch) và chỉ ghi nhận phiên bản sau khi lô cuối cùng hoàn tất.
- **Nhiều tiến trình khởi động đồng thời**: SQLite chỉ cho phép một writer tại một thời điểm. Nên dùng `open_with` với busy timeout phù hợp; chấp nhận một tiến trình thắng cuộc, các tiến trình còn lại sẽ thấy phiên bản đã được nâng.
- **Sao lưu trước migration phá huỷ**: với các bước xoá/đổi kiểu dữ liệu, cần sao lưu tệp DB khi không có writer. Migration không thay thế cơ chế backup.
- **Kiểu dữ liệu linh hoạt của SQLite**: ví dụ `diem REAL`, `done INTEGER 0/1`. Không nên giả định ràng buộc kiểu nghiêm ngặt như ở Postgres; cần kiểm tra ở tầng ứng dụng khi cần.
- **PRAGMA bị chặn bởi authorizer**: như đã nêu ở phần mô hình phiên bản, không dùng PRAGMA ghi (ví dụ `user_version`). Nếu cần metadata khác (như `application_id`), chỉ dùng các hàm `sqlite.*` được runtime cung cấp.
- **Đóng kết nối**: cần gọi `sqlite.close` ở cuối luồng xử lý. Dù transaction giúp bảo toàn tính nhất quán khi tiến trình thoát đột ngột, việc không đóng handle vẫn làm mất tín hiệu quan sát trong log/vận hành.

## Tài liệu liên quan

- [`xu-ly-sqlite.md`](xu-ly-sqlite.md) — transaction, truy vấn tham số hoá và metadata SQLite.
- [`huong-dan-csv-sqlite.md`](huong-dan-csv-sqlite.md) — nhập dữ liệu CSV vào SQLite.
- [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) — kết hợp API và lược đồ SQLite.
- [`xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md) (mục 6) — xử lý dữ liệu/lô lớn.
