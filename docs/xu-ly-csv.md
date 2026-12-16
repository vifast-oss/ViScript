<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý CSV thực hành

`std.csv` theo **RFC 4180** (dấu phẩy, quote kép), có thêm `parse_with`/`encode_with` cho dấu
phân cách khác. `csv.parse` nhận **toàn bộ chuỗi** và trả `Result[list[list[str]], Error]`;
`csv.encode` là chiều ngược. Trang này đi từ parse/encode tới `records`, chọn cột, tổng hợp
nhóm và các bẫy thường gặp. Bài đầu-cuối (CSV → nhóm/tổng → JSON): [`huong-dan-etl.md`](huong-dan-etl.md). Nhập thẳng vào SQLite (upsert + transaction): [`huong-dan-csv-sqlite.md`](huong-dan-csv-sqlite.md).

## 1. Parse và encode

- BOM UTF-8 ở **đầu chuỗi** được bỏ qua; CRLF, LF và CR đơn đều kết thúc hàng.
- Newline cuối **không** tạo thêm hàng; dòng trống giữa dữ liệu là một ô rỗng; parser **không**
  trim khoảng trắng.
- Trong ngoặc kép: `""` là một dấu `"`, dấu phẩy/xuống dòng được giữ nguyên.
- Quote chưa đóng, quote giữa field, hoặc ký tự lạ sau quote đóng ⇒ `Err` dữ liệu (không trap).
- `csv.encode` quote field chứa dấu phân cách/`"`/CR/LF và nhân đôi `"`; dùng CRLF giữa các
  hàng và **không** thêm CRLF cuối.

```python
use std/csv

fn main():
    let rows = match csv.parse("\u{feff}ten,diem\r\nAn,8\nBình,\"9\"\"x\""):
        Ok(r): r
        Err(e): panic(e.message)
    print(rows.len())
    print(rows[1])
    print(csv.encode(rows))
```

## 2. Header → `records`

`csv.records(rows)` biến bảng có **dòng tiêu đề** thành `list[map[str, str]]`:

- Khoá là header **nguyên văn** (không trim, không đổi hoa/thường).
- Header trùng tên: **last-wins tại vị trí chèn đầu**.
- Hàng ngắn hơn header ⇒ pad `""`; cột thừa ngoài header bị bỏ.
- `[]` hoặc chỉ có header ⇒ `[]`.

```python
use std/csv

fn main():
    let rows = match csv.parse("ten,ten,lop\nAn,2\nBình,7C,3\n"):
        Ok(r): r
        Err(e): panic(e.message)
    for rec in csv.records(rows):
        print(rec.len())
        print(rec)
```

## 3. Chọn cột

- `csv.column_index(header, ten)`: **trim + lower** hai phía khi so; trùng ⇒ chỉ số đầu tiên;
  không thấy ⇒ `None`. Lưu ý bất đối xứng: `records` giữ khoá nguyên văn, còn hàm này chuẩn hoá.
- `csv.column(rows, i)`: trả `Result[list[str], Error]`; hàng ngắn hơn `i` ⇒ `""`; bảng rỗng ⇒ `Ok([])`; `i < 0` ⇒ `Err` dữ liệu
  `VS0501` (exit `101`).

```python
use std/csv

fn main():
    let rows = match csv.parse(" Ten ,DIEM\nAn,8\nBinh\n"):
        Ok(r): r
        Err(e): panic(e.message)
    let i = match csv.column_index(rows[0], " diem"):
        Some(n): n
        None: panic("thiếu cột diem")
    print(i)
    let col = match csv.column(rows, i):
        Ok(c): c
        Err(e): panic(e.message)
    print(col)
    print(col.len())
```

## 4. Tổng hợp, nhóm, lọc

Đi theo `csv.records` rồi dùng `map`/`str.parse_int_or`; không cần tự cắt chuỗi.

```python
use std/csv
use std/map
use std/str

fn main():
    let rows = match csv.parse("khu,tien\nBắc,12\nNam,7\nBắc,9\n"):
        Ok(r): r
        Err(e): panic(e.message)
    var tong: map[str, int] = {}
    for rec in csv.records(rows):
        let so = str.parse_int_or(rec["tien"], 0)
        tong[rec["khu"]] = tong.get_or(rec["khu"], 0) + so
    for k in map.keys_sorted(tong):
        print("{k}: {tong[k]}")
```

Muốn **lọc**, thêm `if so >= 10:` quanh phần cộng dồn; muốn giữ thứ tự xuất hiện thì duyệt
`map.keys(tong)` thay vì `keys_sorted`.

## 5. Dấu phân cách khác (`;`, tab…)

`parse_with`/`encode_with` nhận **một ký tự** phân cách. Dấu phân cách không hợp lệ (chuỗi
rỗng/nhiều ký tự/`"`/CR/LF/NUL) ⇒ `Err`, không panic. Field chứa dấu phân cách vẫn được quote.

```python
use std/csv

fn main():
    let rows = match csv.parse_with("ten;ghi chú\nAn;\"a;b\"\nBình;x,y\n", ";"):
        Ok(r): r
        Err(e): panic(e.message)
    print(rows[1])
    match csv.encode_with(rows, ";"):
        Ok(s): print(s)
        Err(e): print("lỗi: " + e.message)
```

## 6. Ghi theo schema và luồng tệp

`csv.encode_records(recs, cols)` luôn ghi header `cols` theo đúng thứ tự:

- Thiếu khoá trong bản ghi ⇒ `""`; khoá thừa bị bỏ; trùng tên trong `cols` thì lặp lại cột.
- `cols` rỗng ⇒ `Err`; `recs` rỗng ⇒ chỉ header.
- Dùng CRLF giữa hàng, không CRLF cuối.

```python
use std/csv

fn main():
    let recs: list[map[str, str]] = [{"ten": "An", "diem": "8"}, {"ten": "Bình", "lop": "7C"}]
    match csv.encode_records(recs, ["diem", "ten", "lop"]):
        Ok(s): print(s)
        Err(e): print("lỗi: " + e.message)
    match csv.parse("\"chưa đóng"):
        Ok(_): print("không lỗi?")
        Err(e): print("lỗi: " + e.message)
```

Luồng tệp thực tế: `fs.read(path_str)` → `csv.parse` → xử lý → `csv.encode`/`encode_records` →
`fs.write`. Hiện **chưa có streaming**: cả tệp nằm trong bộ nhớ, nên chia lô nếu tệp rất lớn.
Xem mẫu chạy được [`../web/server/static/content/examples/csv-tong-hop.vis`](../web/server/static/content/examples/csv-tong-hop.vis) và
[`../web/server/static/content/examples/csv-join.vis`](../web/server/static/content/examples/csv-join.vis) (file sau có parser mini cũ, **không** dùng
làm chuẩn — chỉ minh hoạ luồng đọc/ghi).

## 7. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Bảng có header, truy cập theo tên | `csv.parse` + `csv.records` |
| Chọn một cột theo tên | `csv.column_index` + `csv.column` |
| Ghi bảng theo cột cố định | `csv.encode_records` |
| Dấu phân cách `;`/tab | `csv.parse_with`/`csv.encode_with` |
| Lọc/nhóm/tổng hợp | `records` + `map`/`str.parse_int_or` |

Bẫy thường gặp:

- **Quote hỏng** là `Err` dữ liệu, không phải trap; đừng `panic` trong thư viện, hãy trả lỗi.
- **Header trùng** ⇒ `records` last-wins; còn `column_index` lấy cột **đầu tiên** khớp.
- **Hàng ngắn** được pad `""`; hàng dài bị cắt theo header — kiểm `rows[i].len()` nếu cần cảnh báo.
- **`column` với chỉ số âm** trap `VS0501`; kiểm `i >= 0` trước khi gọi.
- **CRLF khi encode**: so sánh tệp trên Linux có thể thấy khác; `csv.encode` cố ý dùng CRLF.
- **BOM** chỉ bị bỏ ở đầu chuỗi; BOM nằm giữa dữ liệu là ký tự thường.
- **Không streaming**: `parse` nhận cả chuỗi; tệp lớn cần chia lô ở tầng ứng dụng.
