<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Nhập CSV vào SQLite bằng một transaction

Bài này nhập danh sách điểm từ `diem.csv` vào `diem.db` sao cho **chạy lại không nhân đôi**:
khoá chính `(ten, lop)` + `ON CONFLICT ... DO UPDATE`. Toàn bộ lần nhập nằm trong **một
transaction**: gặp dòng hỏng thì `rollback`, không để dữ liệu nửa vời. Dùng `csv.records`,
`SqlValue` tham số hoá và `proc.exit` cho CI.

Liên quan: [`xu-ly-csv.md`](xu-ly-csv.md) (parse/records), [`xu-ly-sqlite.md`](xu-ly-sqlite.md)
(open/execute/transaction), [`huong-dan-etl.md`](huong-dan-etl.md) (CSV → JSON),
[`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) (CRUD + `http.json`),
[`thu-vien-chuan.md`](thu-vien-chuan.md) §4; nâng schema: [`huong-dan-sqlite-migration.md`](huong-dan-sqlite-migration.md).

## 1. Dữ liệu đầu vào

```csv
ten,diem,lop
An,8.5,10A
Bình,7,10A
An,9,10A
Chi,8,10B
```

`An` xuất hiện hai lần: lần sau **cập nhật** điểm (upsert), không tạo hàng thứ tư.

## 2. `main.vis`

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std.csv
use std.fs
use std.io
use std.map
use std.proc
use std.sqlite
from std.sqlite use SqlValue
use std.str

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

## 3. Chạy thử

```bash
rm -f diem.db
vis check main.vis
vis run --no-strict-caps main.vis
# nhap=4
# hang=3
# An=9
```

`An=9` chứng minh lần xuất hiện sau **ghi đè** điểm cũ (8.5 → 9). Chạy lại lần nữa vẫn
`hang=3` — nhập là **idempotent** theo khoá `(ten, lop)`.

Thử dòng hỏng (sửa `diem` thành `abc`), chương trình thoát **1** và DB **không đổi**:

```bash
vis run --no-strict-caps main.vis; echo "exit=$?"
# nhập lỗi: dòng không hợp lệ: Hỏng/10A/-1
# exit=1
```

## 4. Vì sao đúng

- **Upsert bằng khoá chính**: `PRIMARY KEY (ten, lop)` + `ON CONFLICT ... DO UPDATE` biến
  "nhập lại" thành "cập nhật", không cần `SELECT` trước (tránh khe thời gian).
- **Một transaction cho cả lô**: `begin` … `commit`; lỗi bất kỳ ⇒ `rollback`. SQLite ghi nhanh
  hơn nhiều so với một transaction mỗi dòng, và không để bảng ở trạng thái nửa vời.
- **Tham số hoá `?` + `SqlValue.Real`**: dấu phẩy/nháy trong tên không thể phá SQL; số thực
  không phải chuỗi ghép.
- **`csv.records`** ánh xạ header → map, nên đổi thứ tự cột không làm sai dữ liệu; cột thiếu trả `""`.
- **`proc.exit(1)`** là mã thoát thật cho CI; `return` của `main` không phải mã thoát.

## 5. Bẫy

- **Header/ô trống**: `csv.records` lấy header từ dòng đầu; tên cột trùng hoặc thiếu header làm
  dữ liệu khó đoán — kiểm `rows.len() > 1` và các cột bắt buộc trước khi nhập.
- **BOM UTF-8**: `csv.parse` bỏ BOM ở **đầu chuỗi** (tệp Excel thường có), nên `records` vẫn
  thấy cột `ten`; đừng tự cắt BOM bằng tay rồi parse — dễ cắt nhầm khi tệp không có BOM.
- **CRLF**: `csv.parse` xử lý `\r\n` theo RFC 4180, nhưng đừng tự `split("\n")` rồi parse lại.
- **Số theo locale**: `str.parse_float("8,5")` ⇒ `None` (dấu phẩy là phân cách CSV); chỉ nhận
  dấu chấm. Dùng `?? -1.0` để phát hiện dòng hỏng thay vì lặng lẽ nhập 0.
- **Transaction quá lớn**: lô vài trăm nghìn dòng nên chia theo lô (mỗi lô `begin/commit`) để
  giới hạn bộ nhớ và thời gian khoá; đừng mở transaction trong vòng lặp `for` rồi quên `commit`.
- **Khoá nghiệp vụ sai**: `(ten, lop)` có thể trùng người khác tên; thêm cột `ma_hs` nếu có.
- **Strict-caps**: `vis run` mặc định siết quyền; hoặc dùng `--no-strict-caps`, hoặc khai
  `cap[Dir]`/`cap[File]` đúng cho `diem.csv`/`diem.db`.
- **SQLite một writer**: nhập hàng loạt trong lúc API đang ghi cùng tệp có thể gặp `busy`;
  `sqlite.open_with` có `busy_timeout`, hoặc chạy nhập ngoài giờ.

## 6. Kiểm thử tự động

```bash
rm -f diem.db
vis run --no-strict-caps main.vis > /tmp/nhap.out
test "$(sed -n 2p /tmp/nhap.out)" = "hang=3"
vis run --no-strict-caps main.vis > /tmp/nhap2.out
test "$(sed -n 2p /tmp/nhap2.out)" = "hang=3"   # chạy lại không nhân đôi
printf 'ten,diem,lop\nHong,abc,10A\n' > diem.csv
if vis run --no-strict-caps main.vis; then exit 1; fi   # phải exit 1
```

## 7. Bài tập

1. Chia lô 1.000 dòng: `begin`/`commit` mỗi lô, in số lô đã nhập.
2. Đổi `DO UPDATE` thành `DO NOTHING` và so sánh kết quả khi chạy lại.
3. In bảng điểm trung bình theo lớp bằng `SELECT lop, AVG(diem) ... GROUP BY lop`.
4. Nhận đường dẫn CSV/DB từ `args.parse` thay vì hằng chuỗi.
