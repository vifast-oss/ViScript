<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý CSV trong ViScript

## Mục tiêu

Tài liệu này trình bày cách sử dụng mô-đun `std/csv` trong ViScript để đọc, kiểm tra, chuyển đổi và ghi dữ liệu CSV. Nội dung hướng tới người đọc cần một quy trình thực hành rõ ràng: từ chuỗi CSV thô đến cấu trúc dữ liệu có thể truy vấn, sau đó xuất kết quả trở lại định dạng CSV.

## Phạm vi

Tài liệu áp dụng cho ViScript v0.17.0 và các API CSV trong `std/csv`:

- `csv.parse` và `csv.encode` cho dấu phân cách mặc định (dấu phẩy).
- `csv.parse_with` và `csv.encode_with` cho dấu phân cách một ký tự do người dùng chỉ định.
- `csv.records` và `csv.encode_records` để chuyển đổi giữa bảng hàng/cột và danh sách bản ghi dạng ánh xạ.
- `csv.column_index` và `csv.column` để tra cứu và trích cột.
- `csv.stream` để đọc CSV theo luồng từ đường dẫn tệp.

Tài liệu không đi sâu vào đặc tả RFC 4180 như một văn bản độc lập; thay vào đó, nó mô tả hành vi thực tế của `std/csv` và các lưu ý cần thiết khi xử lý dữ liệu đầu vào.

## Mô hình dữ liệu CSV

`std/csv` tuân theo quy ước RFC 4180 với dấu phẩy làm dấu phân cách mặc định, đồng thời cho phép chọn dấu phân cách khác bằng `parse_with`/`encode_with`.

Các quy ước dữ liệu chính:

- Dữ liệu đầu vào được xử lý như một chuỗi văn bản UTF-8. Nếu chuỗi bắt đầu bằng BOM UTF-8, BOM sẽ bị bỏ qua.
- Ký tự kết thúc hàng được chấp nhận gồm CRLF, LF và CR.
- Một dòng mới ở cuối tệp/chuỗi không tạo thêm hàng rỗng; một dòng trống ở giữa dữ liệu được biểu diễn như một hàng có một trường rỗng.
- Bộ phân tích cú pháp không tự động cắt bỏ khoảng trắng ở đầu/cuối trường.
- Khi một trường nằm trong dấu ngoặc kép, cặp `""` biểu diễn một dấu ngoặc kép chữ nghĩa; dấu phẩy, dấu xuống dòng và khoảng trắng được giữ nguyên trong trường.
- Trường hợp dấu ngoặc kép không đóng, dấu ngoặc kép xuất hiện trong trường không được bao bởi ngoặc kép, hoặc có ký tự không hợp lệ sau dấu ngoặc kép đóng sẽ cho kết quả lỗi dữ liệu (`Err`), không gây dừng chương trình theo kiểu trap.

Kết quả phân tích cú pháp được biểu diễn dưới dạng `list[list[str]]`, trong đó mỗi phần tử ngoài là một hàng và mỗi phần tử trong là một trường văn bản. Mô hình bản ghi dùng `list[map[str, str]]`, phù hợp cho các truy vấn theo tên cột.

## Đọc, ghi và chuyển đổi

### Phân tích cú pháp và mã hóa chuỗi

`csv.parse` nhận toàn bộ chuỗi CSV và trả về `Result[list[list[str]], Error]`. `csv.encode` thực hiện phép biến đổi ngược lại, nhận `list[list[str]]` và trả về chuỗi CSV.

Quy ước mã hóa của `csv.encode`:

- Trường chứa dấu phân cách, dấu ngoặc kép, CR hoặc LF sẽ được bao bởi dấu ngoặc kép.
- Dấu ngoặc kép trong trường được nhân đôi.
- Các hàng được nối bằng CRLF.
- Không thêm CRLF ở cuối chuỗi kết quả.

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

### Dấu phân cách tùy chỉnh

Khi dữ liệu dùng dấu chấm phẩy hoặc tab, có thể dùng `csv.parse_with` và `csv.encode_with`. Tham số dấu phân cách phải là một chuỗi có đúng một ký tự.

- `csv.parse_with` trả `Err` nếu dấu phân cách không hợp lệ (chuỗi rỗng, nhiều ký tự, dấu ngoặc kép, CR, LF hoặc NUL), hoặc nếu dữ liệu CSV không hợp lệ.
- `csv.encode_with` cũng trả `Err` khi dấu phân cách không hợp lệ.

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

### Chuyển đổi giữa bảng và bản ghi

`csv.records(rows)` biến bảng có dòng tiêu đề thành `list[map[str, str]]`:

- Tên khóa được giữ nguyên văn như trong dòng tiêu đề (không cắt khoảng trắng, không chuẩn hóa hoa/thường).
- Nếu tiêu đề trùng tên, giá trị sau cùng sẽ thắng nhưng vị trí khóa giữ theo lần xuất hiện đầu tiên.
- Hàng ngắn hơn tiêu đề được bổ sung chuỗi rỗng `""`; cột thừa ngoài tiêu đề bị bỏ qua.
- Đầu vào rỗng hoặc chỉ có dòng tiêu đề cho kết quả `[]`.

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

`csv.encode_records(recs, cols)` thực hiện chiều ngược lại theo lược đồ cột cố định:

- Luôn ghi dòng tiêu đề `cols` theo đúng thứ tự.
- Nếu bản ghi thiếu khóa, giá trị được ghi là `""`; khóa thừa bị bỏ qua.
- Nếu `cols` chứa tên lặp, cột tương ứng được ghi lặp lại.
- `cols` rỗng cho `Err`; `recs` rỗng cho chuỗi chỉ gồm dòng tiêu đề.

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

### Đọc theo luồng từ tệp

Ngoài cách phân tích toàn bộ chuỗi, `std/csv` cung cấp `csv.stream(path)` để đọc CSV từ tệp và trả về `Result[stream[list[str]], Error]`. Mỗi phần tử của luồng là một hàng đã được phân tách thành `list[str]`.

Cách tiếp cận này phù hợp khi cần duyệt dữ liệu tuần tự mà không muốn tự quản lý bước đọc dòng ở tầng ứng dụng. Luồng có thể được thu thập bằng `collect()` hoặc duyệt tuần tự tùy nhu cầu xử lý.

```python
use std/csv

fn main():
    match csv.stream("data.csv"):
        Ok(s):
            let rows = s.collect()
            print(rows.len())
            for row in rows:
                print(row)
        Err(e): print("lỗi: " + e.message)
```

Khi làm việc với tệp ở mức chuỗi, luồng xử lý phổ biến vẫn là: `fs.read` để đọc nội dung, `csv.parse` để phân tích, xử lý dữ liệu, rồi `csv.encode` hoặc `csv.encode_records` để ghi lại bằng `fs.write`.

## Tổng hợp và truy vấn

### Tra cứu và trích cột

- `csv.column_index(header, ten)` tìm chỉ số cột theo tên. Hàm này cắt khoảng trắng và chuẩn hóa chữ thường ở cả tên cần tìm lẫn tên cột; nếu có nhiều cột khớp, chỉ số đầu tiên được trả về; nếu không tìm thấy, kết quả là `None`.
- `csv.column(rows, i)` trích một cột theo chỉ số và trả về `Result[list[str], Error]`. Nếu hàng ngắn hơn chỉ số yêu cầu, giá trị trả về tại hàng đó là `""`. Với bảng rỗng, kết quả là `Ok([])`. Nếu `i < 0`, hàm trả về `Err` dữ liệu.

Cần lưu ý sự bất đối xứng có chủ đích trong cách tra cứu: `csv.records` giữ nguyên tên khóa như trong tiêu đề, trong khi `csv.column_index` áp dụng chuẩn hóa để tìm kiếm thuận tiện hơn.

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

### Lọc, nhóm và tổng hợp

Sau khi chuyển bảng thành bản ghi, có thể kết hợp `map` và `str.parse_int_or` để tính toán. Cách làm này tránh thao tác cắt chuỗi thủ công và giữ mã nguồn dễ kiểm chứng.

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

Nếu cần lọc theo điều kiện, có thể thêm điều kiện trước bước cộng dồn (ví dụ chỉ nhận giá trị từ một ngưỡng nhất định). Nếu cần giữ thứ tự xuất hiện ban đầu của khóa, nên duyệt `map.keys(tong)` thay vì `map.keys_sorted(tong)`.

## Trường hợp biên và giới hạn

Các trường hợp sau cần được xử lý tường minh trong chương trình:

- **Dữ liệu CSV không hợp lệ**: dấu ngoặc kép không đóng, dấu ngoặc kép đặt sai vị trí, hoặc ký tự không hợp lệ sau dấu ngoặc kép đóng sẽ trả về `Err` dữ liệu. Ở tầng thư viện, nên truyền lỗi lên caller thay vì kết thúc chương trình.
- **Tiêu đề trùng tên**: `csv.records` áp dụng quy tắc giá trị sau cùng thắng nhưng giữ vị trí khóa đầu tiên; `csv.column_index` trả về cột khớp đầu tiên.
- **Hàng ngắn hoặc dài**: khi tạo bản ghi, hàng ngắn được bổ sung `""`; khi hàng dài hơn tiêu đề, các cột vượt quá tiêu đề bị bỏ qua. Nếu cần cảnh báo chất lượng dữ liệu, nên kiểm tra độ dài hàng trước khi chuyển đổi.
- **Chỉ số cột âm**: `csv.column` trả về `Err` dữ liệu khi chỉ số âm.
- **Dấu phân cách không hợp lệ**: `parse_with` và `encode_with` từ chối dấu phân cách rỗng, nhiều ký tự, hoặc thuộc nhóm ký tự không cho phép.
- **Chuẩn hóa kết thúc dòng khi mã hóa**: `csv.encode` và `csv.encode_with` dùng CRLF giữa các hàng và không thêm ký tự kết thúc dòng ở cuối chuỗi.
- **BOM**: chỉ được bỏ qua ở đầu chuỗi đầu vào; nếu xuất hiện ở vị trí khác, BOM được xem như ký tự dữ liệu bình thường.
- **Kích thước dữ liệu**: `csv.parse` làm việc trên toàn bộ chuỗi đầu vào. Với tệp lớn, `csv.stream` cho phép duyệt từng hàng theo luồng từ đường dẫn tệp; tuy nhiên, nếu ứng dụng gọi `collect()` thì toàn bộ kết quả vẫn được đưa vào bộ nhớ.

## Tham chiếu

- Hướng dẫn luồng ETL CSV sang JSON: [huong-dan-etl.md](huong-dan-etl.md)
- Hướng dẫn nạp CSV vào SQLite: [huong-dan-csv-sqlite.md](huong-dan-csv-sqlite.md)
- Ví dụ chương trình: [`../web/server/static/content/examples/csv-tong-hop.vis`](../../web/server/static/content/examples/csv-tong-hop.vis)
- Ví dụ minh họa luồng đọc/ghi: [`../web/server/static/content/examples/csv-join.vis`](../../web/server/static/content/examples/csv-join.vis)
