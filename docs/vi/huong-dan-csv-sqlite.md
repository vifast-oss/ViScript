<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Nhập CSV vào SQLite trong một giao dịch

## Mục tiêu

Tài liệu này trình bày một quy trình nhập dữ liệu từ tệp CSV vào cơ sở dữ liệu SQLite bằng ViScript v0.20.0, với các mục tiêu kỹ thuật sau:

- Bảo đảm tính **lũy đẳng** (idempotent) khi chạy lại: cùng một tệp đầu vào không làm nhân đôi bản ghi.
- Bảo đảm tính **nguyên tử ở mức lô nhập**: toàn bộ lần nhập nằm trong một giao dịch; khi gặp dòng không hợp lệ, hệ thống hoàn tác (`rollback`) để tránh trạng thái dữ liệu nửa vời.
- Dùng truy vấn tham số hóa (`?` + `SqlValue`) để tách dữ liệu khỏi câu lệnh SQL.
- Trả mã thoát phù hợp cho môi trường tự động hóa (CI) khi xảy ra lỗi.

## Phạm vi

Tài liệu áp dụng cho kịch bản nhập lô dữ liệu dạng bảng (CSV có dòng tiêu đề) vào một bảng SQLite cục bộ, sử dụng các mô-đun thư viện chuẩn `std/csv`, `std/sqlite`, `std/fs`, `std/map`, `std/str`, `std/io`, `std/proc`.

Trong phạm vi:

- Đọc toàn bộ tệp CSV vào bộ nhớ, phân tích cú pháp bằng `csv.parse`, rồi ánh xạ dòng theo tiêu đề bằng `csv.records`.
- Tạo bảng nếu chưa tồn tại (`CREATE TABLE IF NOT EXISTS`).
- Thực hiện upsert theo khóa chính bằng `ON CONFLICT ... DO UPDATE`.
- Kiểm tra tính hợp lệ tối thiểu của dữ liệu trước khi ghi.

Ngoài phạm vi:

- Nhập song song nhiều tiến trình ghi vào cùng một tệp SQLite.
- Di trú lược đồ (schema migration) phức tạp; xem tài liệu chuyên biệt về migration.
- Chuẩn hóa locale số (ví dụ dấu phẩy thập phân) ngoài quy ước của `str.parse_float`.
- Tối ưu cho tệp CSV cực lớn vượt quá bộ nhớ tiến trình.

## Điều kiện tiên quyết

Người đọc cần chuẩn bị:

- Bộ công cụ ViScript v0.20.0, có thể chạy `vis check` và `vis run`.
- Kiến thức cơ bản về cú pháp ViScript (`use`, `match`, `for`, `??`) và mô hình `Result`/`Option` trong thư viện chuẩn.
- Quyền truy cập hệ thống tệp để đọc `diem.csv` và tạo/cập nhật `diem.db` trong thư mục làm việc.
- Hiểu biết cơ bản về SQL và ràng buộc khóa chính trong SQLite.

Lưu ý về quyền truy cập (capability): `vis run` mặc định siết quyền. Khi chạy ví dụ cục bộ có thể dùng `--no-strict-caps`, hoặc khai báo `cap[Dir]`/`cap[File]` phù hợp cho `diem.csv` và `diem.db`.

## Mô hình dữ liệu/quy trình

### 1. Dữ liệu đầu vào

Giả sử tệp `diem.csv` có cấu trúc như sau:

```csv
ten,diem,lop
An,8.5,10A
Bình,7,10A
An,9,10A
Chi,8,10B
```

Quan sát: khóa nghiệp vụ được chọn là cặp `(ten, lop)`. Bản ghi `An/10A` xuất hiện hai lần; lần xuất hiện sau phải cập nhật điểm (8.5 → 9) thay vì tạo thêm một hàng.

### 2. Mô hình bảng đích

Bảng `diem` có khóa chính tổng hợp `(ten, lop)`:

```sql
CREATE TABLE IF NOT EXISTS diem (
  ten TEXT NOT NULL,
  lop TEXT NOT NULL,
  diem REAL NOT NULL,
  PRIMARY KEY (ten, lop)
)
```

Ràng buộc khóa chính là cơ sở để câu lệnh `INSERT ... ON CONFLICT(ten, lop) DO UPDATE ...` xác định xung đột và thực hiện upsert.

### 3. Quy trình xử lý

Quy trình được tổ chức thành các pha tuần tự:

1. **Mở tài nguyên**: mở cơ sở dữ liệu bằng `sqlite.open(...)`.
2. **Khởi tạo lược đồ**: chạy `sqlite.execute_batch(...)` để tạo bảng nếu chưa có.
3. **Đọc và phân tích CSV**: đọc tệp bằng `fs.read(...)`, phân tích bằng `csv.parse(...)`, sau đó duyệt các bản ghi ánh xạ theo tiêu đề bằng `csv.records(...)`.
4. **Bắt đầu giao dịch**: gọi `sqlite.begin(...)` để gom toàn bộ lô nhập vào một giao dịch.
5. **Kiểm tra và ghi từng dòng**: với mỗi bản ghi, chuẩn hóa chuỗi (`str.trim`), chuyển kiểu điểm (`str.parse_float`), kiểm tra điều kiện hợp lệ; nếu hợp lệ thì thực thi `INSERT ... ON CONFLICT ... DO UPDATE` với tham số `SqlValue`.
6. **Kết thúc giao dịch**:
   - nếu có lỗi ở bất kỳ dòng nào: `sqlite.rollback(...)`, ghi thông báo lỗi ra `stderr`, thoát với mã `1`;
   - nếu toàn bộ hợp lệ: `sqlite.commit(...)`.
7. **Kiểm chứng nhanh**: truy vấn `COUNT(*)` và truy vấn điểm của một khóa cụ thể để xác nhận kết quả.

Đặc tính quan trọng: vì upsert dựa trên khóa chính và toàn bộ lô nằm trong một giao dịch, việc chạy lại với cùng đầu vào cho kết quả ổn định (không nhân đôi bản ghi).

## Triển khai

Ví dụ sau là chương trình hoàn chỉnh (`main.vis`). Mã nguồn sử dụng các API `std/*` của ViScript v0.20.0 và có thể chạy trực tiếp.

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std/csv
use std/fs
use std/io
use std/map
use std/proc
use std/sqlite
from std/sqlite use SqlValue
use std/str

fn main():
    let h = match sqlite.open("diem.db"):
        Ok(v): v
        Err(e):
            io.eprintln("mở DB: " + e.message)
            proc.exit(1)
    match sqlite.execute_batch(h, "CREATE TABLE IF NOT EXISTS diem (ten TEXT NOT NULL, lop TEXT NOT NULL, diem REAL NOT NULL, PRIMARY KEY (ten, lop))"):
        Ok(_): ()
        Err(e):
            io.eprintln("tạo bảng: " + e.message)
            proc.exit(1)
    let s = match fs.read("diem.csv"):
        Ok(v): v
        Err(e):
            io.eprintln("đọc CSV: " + e.message)
            proc.exit(1)
    let rows = match csv.parse(s):
        Ok(v): v
        Err(e):
            io.eprintln("parse CSV: " + e.message)
            proc.exit(1)
    match sqlite.begin(h):
        Ok(_): ()
        Err(e):
            io.eprintln("begin: " + e.message)
            proc.exit(1)
    var nhap = 0
    var loi = ""
    for r in csv.records(rows):
        let ten = str.trim(map.get_or(r, "ten", ""))
        let lop = str.trim(map.get_or(r, "lop", ""))
        let diem = str.parse_float(str.trim(map.get_or(r, "diem", ""))) ?? -1.0
        if ten == "" or lop == "" or diem < 0.0 or diem > 10.0:
            loi = "dòng không hợp lệ: " + ten + "/" + lop + "/" + str(diem)
            break
        match sqlite.execute(h, "INSERT INTO diem (ten, lop, diem) VALUES (?, ?, ?) ON CONFLICT(ten, lop) DO UPDATE SET diem = excluded.diem", [SqlValue.Text(ten), SqlValue.Text(lop), SqlValue.Real(diem)]):
            Ok(_): nhap = nhap + 1
            Err(e):
                loi = e.message
                break
    if loi != "":
        match sqlite.rollback(h):
            Ok(_): ()
            Err(_): ()
        io.eprintln("nhập lỗi: " + loi)
        proc.exit(1)
    match sqlite.commit(h):
        Ok(_): ()
        Err(e):
            io.eprintln("commit: " + e.message)
            proc.exit(1)
    print("nhap=" + str(nhap))
    match sqlite.query(h, "SELECT COUNT(*) FROM diem", []):
        Ok(r):
            print("hang=" + str(sqlite.as_int(r.rows[0][0]) ?? -1))
        Err(e): print("dem loi: " + e.message)
    match sqlite.query(h, "SELECT diem FROM diem WHERE ten = ? AND lop = ?", [SqlValue.Text("An"), SqlValue.Text("10A")]):
        Ok(r):
            print("An=" + str(sqlite.as_float(r.rows[0][0]) ?? 0.0))
        Err(e): print("truy van loi: " + e.message)
    match sqlite.close(h):
        Ok(_): ()
        Err(_): ()
```

### Điểm thiết kế trong mã nguồn

- **Upsert theo khóa chính**: `PRIMARY KEY (ten, lop)` kết hợp `ON CONFLICT ... DO UPDATE` cho phép mô hình "nhập lại = cập nhật", không cần truy vấn tồn tại trước (tránh khe thời gian giữa kiểm tra và ghi).
- **Một giao dịch cho cả lô**: `begin` → (nhiều `execute`) → `commit`; khi lỗi thì `rollback`. Cách này vừa bảo toàn tính nguyên tử của lô, vừa giảm chi phí so với một giao dịch cho mỗi dòng.
- **Tham số hóa**: dữ liệu được truyền qua `SqlValue.Text`/`SqlValue.Real` với chỗ giữ chỗ `?`, tránh ghép chuỗi SQL và giảm nguy cơ lỗi cú pháp khi dữ liệu chứa ký tự đặc biệt.
- **Ánh xạ theo tiêu đề**: `csv.records(rows)` trả về bản ghi dạng map theo tên cột; việc đổi thứ tự cột trong CSV không làm sai logic đọc, và cột thiếu sẽ cho giá trị mặc định rỗng khi dùng `map.get_or`.
- **Mã thoát tiến trình**: `proc.exit(1)` tạo mã thoát thực cho CI; giá trị trả về của `main` không phải là mã thoát tiến trình.

## Kiểm thử/kiểm chứng

### 1. Chạy kịch bản cơ sở

```bash
rm -f diem.db
vis check main.vis
vis run --no-strict-caps main.vis
# nhap=4
# hang=3
# An=9
```

Diễn giải kết quả:

- `nhap=4`: chương trình đã xử lý 4 dòng dữ liệu.
- `hang=3`: bảng chỉ có 3 bản ghi do khóa `(ten, lop)` được upsert.
- `An=9`: lần xuất hiện sau của `An/10A` đã ghi đè giá trị trước đó (8.5 → 9).

### 2. Kiểm chứng tính lũy đẳng

Chạy lại lệnh `vis run --no-strict-caps main.vis` lần nữa: kết quả vẫn cho `hang=3`, chứng tỏ thao tác nhập không nhân đôi dữ liệu.

### 3. Kiểm chứng hoàn tác khi dữ liệu hỏng

Sửa giá trị `diem` của một dòng thành `abc` (không phân tích được thành số thực hợp lệ theo quy ước chương trình), rồi chạy:

```bash
vis run --no-strict-caps main.vis; echo "exit=$?"
# nhập lỗi: dòng không hợp lệ: ...
# exit=1
```

Chương trình kết thúc với mã `1` và thực hiện `rollback`, do đó cơ sở dữ liệu không bị cập nhật một phần.

### 4. Kịch bản kiểm thử tự động

```bash
rm -f diem.db
vis run --no-strict-caps main.vis > /tmp/nhap.out
test "$(sed -n 2p /tmp/nhap.out)" = "hang=3"
vis run --no-strict-caps main.vis > /tmp/nhap2.out
test "$(sed -n 2p /tmp/nhap2.out)" = "hang=3"   # chạy lại không nhân đôi
printf 'ten,diem,lop\nHong,abc,10A\n' > diem.csv
if vis run --no-strict-caps main.vis; then exit 1; fi   # phải exit 1
```

Kịch bản trên kiểm tra đồng thời ba tính chất: nhập thành công, lũy đẳng khi chạy lại, và thất bại có kiểm soát khi dữ liệu không hợp lệ.

## Giới hạn và lưu ý an toàn

- **Tính hợp lệ của dữ liệu đầu vào**: ví dụ chỉ kiểm tra rỗng và miền giá trị `[0, 10]`. Hệ thống thực tế nên bổ sung kiểm tra kiểu, độ dài, và quy tắc nghiệp vụ theo miền ứng dụng.
- **Khóa nghiệp vụ**: cặp `(ten, lop)` có thể không đủ để phân biệt hai người trùng tên trong cùng lớp. Nếu có định danh ổn định (ví dụ `ma_hs`), nên dùng làm khóa chính.
- **Kích thước lô**: với lô rất lớn (hàng trăm nghìn dòng), nên chia thành nhiều lô nhỏ và `begin/commit` theo từng lô để giới hạn thời gian giữ khóa và mức sử dụng bộ nhớ. Tránh mở giao dịch trong vòng lặp nhưng quên `commit`.
- **Bộ nhớ**: cách làm hiện tại đọc toàn bộ CSV vào bộ nhớ (`fs.read` + `csv.parse`). Với tệp lớn, cần cân nhắc chiến lược xử lý theo khối/phân luồng phù hợp với khả năng của thư viện.
- **Định dạng CSV**:
  - `csv.records` lấy tiêu đề từ dòng đầu; tiêu đề trùng hoặc thiếu có thể gây diễn giải sai. Nên kiểm tra cấu trúc bảng (ví dụ số dòng, sự hiện diện của cột bắt buộc) trước khi nhập.
  - `csv.parse` xử lý BOM UTF-8 ở đầu chuỗi và các dòng kết thúc kiểu CRLF theo RFC 4180; không nên tự tách dòng bằng `split("\n")` rồi phân tích lại.
- **Chuyển đổi số**: `str.parse_float("8,5")` trả về `None` vì dấu phẩy không phải dấu thập phân được chấp nhận ở đây. Mẫu `?? -1.0` giúp phát hiện giá trị không hợp lệ thay vì ngầm nhập sai.
- **Đồng thời và khóa tệp SQLite**: SQLite chỉ cho phép một writer tại một thời điểm. Nếu có tiến trình khác đang ghi cùng tệp, có thể gặp trạng thái bận (`busy`). Có thể dùng `sqlite.open_with` để cấu hình `busy_timeout` (theo ms) hoặc sắp xếp lịch nhập ngoài thời điểm ghi đồng thời.
- **Quyền truy cập**: cần cấp quyền đọc cho tệp CSV và quyền ghi/tạo cho tệp DB theo cơ chế capability của `vis run`; `--no-strict-caps` chỉ nên dùng trong ngữ cảnh phát triển/thử nghiệm có kiểm soát.
- **An toàn dữ liệu**: không ghép dữ liệu người dùng trực tiếp vào chuỗi SQL. Ví dụ đã dùng tham số hóa; đây là yêu cầu cơ bản cần giữ nguyên khi mở rộng chương trình.

## Tài liệu liên quan

- [`xu-ly-csv.md`](xu-ly-csv.md) — phân tích cú pháp CSV và ánh xạ bản ghi (`csv.parse`, `csv.records`).
- [`xu-ly-sqlite.md`](xu-ly-sqlite.md) — mở/đóng kết nối, truy vấn, giao dịch SQLite.
- [`huong-dan-etl.md`](huong-dan-etl.md) — quy trình CSV → JSON.
- [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) — CRUD qua HTTP với SQLite.
- [`huong-dan-sqlite-migration.md`](huong-dan-sqlite-migration.md) — nâng cấp lược đồ cơ sở dữ liệu.
- [`thu-vien-chuan.md`](thu-vien-chuan.md) — tổng quan thư viện chuẩn (mục liên quan đến `std/csv`, `std/sqlite`, `std/fs`, `std/proc`).
