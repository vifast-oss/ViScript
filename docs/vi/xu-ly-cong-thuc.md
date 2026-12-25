<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Công thức xử lý thường dùng trong ViScript

## Mục tiêu

Tài liệu này hệ thống hóa một tập công thức lập trình ngắn, có thể tái sử dụng, cho các tác vụ xử lý dữ liệu phổ biến trong ViScript. Mỗi công thức được trình bày theo cùng một khuôn: mục đích xử lý, mô-đun thư viện chuẩn tương ứng, ví dụ mã tối thiểu và các lưu ý về ngữ nghĩa. Mục tiêu là giúp người đọc tra cứu nhanh cách biểu đạt đúng, đồng thời hiểu lý do chọn công cụ thay vì chỉ sao chép mã.

## Phạm vi

- Tài liệu áp dụng cho ViScript **v0.18.0** và các API thuộc thư viện chuẩn (`std/*`) được minh họa trong các ví dụ.
- Nội dung tập trung vào các tác vụ thường gặp: đọc/ghi tệp, xử lý JSON/CSV, gọi HTTP, truy vấn SQLite, trích xuất bằng biểu thức chính quy, phân tích tham số dòng lệnh, đọc cấu hình, bất đồng bộ, kiểm thử, thao tác tập hợp, xử lý bytes/băm, và duyệt luồng lười.
- Các ví dụ được thiết kế ở mức tối thiểu để minh họa công thức; chúng không thay thế đặc tả API đầy đủ của từng mô-đun.
- Một số ví dụ cần quyền năng lực (capability) hoặc môi trường chạy phù hợp (ví dụ: tệp, mạng, dịch vụ HTTP giả lập cục bộ). Các ví dụ này có thể được kiểm tra tĩnh bằng `vis check`, nhưng việc thực thi phụ thuộc vào môi trường.

## Nguyên tắc chọn công cụ

Khi lựa chọn công thức, nên ưu tiên các nguyên tắc sau để mã vừa đúng ngữ nghĩa vừa dễ bảo trì:

1. **Chọn mô-đun theo miền dữ liệu.** Dùng `std/fs` cho tệp, `std/json`/`std/csv` cho biểu diễn dữ liệu, `std/http` cho truy cập mạng, `std/sqlite` cho lưu trữ quan hệ, `std/regex` cho trích xuất theo mẫu, `std/args`/`std/env` cho đầu vào cấu hình.
2. **Tôn trọng kiểu trả về của API.** Các thao tác có thể thất bại thường trả `Result` hoặc `Option`; cần xử lý tường minh bằng `match`, `??` hoặc lan truyền lỗi theo ngữ cảnh. Không giả định API luôn thành công.
3. **Khai báo quyền năng lực ở biên chương trình.** Tác vụ chạm tệp hoặc mạng phải thể hiện yêu cầu quyền ở chữ ký `fn main(...)` tương ứng với môi trường chạy, thay vì ẩn phụ thuộc vào trạng thái toàn cục.
4. **Ưu tiên biểu diễn dữ liệu rõ ràng.** Dùng `Json` cho dữ liệu cây, record/list cho dữ liệu trong bộ nhớ, `SqlValue` cho tham số SQL, `bytes` cho dữ liệu nhị phân. Tránh chuyển đổi qua lại không cần thiết.
5. **Giữ công thức nhỏ và quan sát được.** Mỗi ví dụ nên có đầu vào, thao tác, và điểm quan sát kết quả (`print`, `assert`, hoặc giá trị trả về) để người đọc kiểm chứng hành vi.
6. **Chọn chiến lược tính toán phù hợp quy mô.** Với dữ liệu lớn hoặc chỉ cần một phần kết quả, ưu tiên duyệt lười (`stream()`); với dữ liệu nhỏ, cách viết trực tiếp thường dễ đọc hơn.

## Công thức theo tác vụ phổ biến

Bảng dưới đây tóm tắt ánh xạ từ tác vụ đến mô-đun và API tiêu biểu. Các tiểu mục tiếp theo cung cấp công thức chi tiết.

| Tác vụ | Mô-đun chính | API tiêu biểu | Ghi chú ngữ nghĩa |
|---|---|---|---|
| Đọc/ghi tệp văn bản | `std/fs` | `read_lines`, `write`, `remove` | Cần capability thư mục; kết quả I/O trả `Result`. |
| Đọc/sửa JSON theo đường dẫn | `std/json` | `decode`, `get_path_*`, `set_path` | `set_path` trả JSON mới; cần xử lý `Option`/`Result`. |
| Phân tích/ghi CSV | `std/csv` | `parse`, `records`, `encode` | `encode` trả `str` và dùng CRLF giữa các hàng. |
| Gọi HTTP và đọc JSON | `std/http`, `std/json` | `get_json`, `get_path_int` | Lỗi khi phản hồi không phải 2xx hoặc JSON không hợp lệ. |
| Truy vấn SQLite | `std/sqlite` | `open`, `execute`, `query`, `close` | Dùng tham số `?` với `SqlValue`; `:memory:` không cần tệp. |
| Trích xuất bằng regex | `std/regex` | `captures` | Nhóm bắt có kiểu `str?`; cần giá trị mặc định hoặc kiểm tra. |
| Phân tích tham số CLI | `std/args`, `std/json` | `parse`, `get_path_*` | Dùng `--` để tách argv; kết quả phân tích là `Json`. |
| Đọc cấu hình env/file | `std/env`, `std/map` | `parse`, `get_or` | Thứ tự ưu tiên (env/file/mặc định) do chương trình quyết định. |
| Chạy hai tác vụ bất đồng bộ | (cú pháp ngôn ngữ) | `spawn`, `await` | `spawn` chưa chạy thân cho đến khi được `await`. |
| Kiểm thử đơn vị | (cú pháp ngôn ngữ) | `test fn`, `assert` | Tệp chỉ chứa test không được có `fn main`. |
| Đếm tần suất và gom cặp | `std/list`, `std/map`, `std/str` | `frequency`, `entries`, `from_entries` | Tuple không truy cập theo chỉ số; `from_entries` giữ giá trị cuối. |
| Bytes, hex, SHA-256 | `std/bytes`, `std/crypto` | `from_str`, `len`, `hex`, `sha256` | Độ dài bytes khác số ký tự Unicode. |
| Duyệt lười và dừng sớm | (phương thức luồng) | `stream`, `filter`, `map`, `take`, `collect` | `collect()` mới thực thi; danh sách gốc không đổi. |

### 1. Đọc tệp và đếm số dòng

**Mục đích.** Ghi dữ liệu tạm, đọc lại theo dòng, rồi dọn tài nguyên.

**Mô-đun.** `std/fs`.

**Công thức.**

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    fs.write("tmp.txt", "a\nb\nc\n")
    match fs.read_lines("tmp.txt"):
        Ok(xs): print(xs.len())
        Err(e): print(e.message)
    match fs.remove("tmp.txt"):
        Ok(_): print("don xong")
        Err(e): print(e.message)
```

**Lưu ý.** Thao tác tệp cần capability thư mục phù hợp. Các hàm `write`, `read_lines`, `remove` trả `Result`, nên cần nhánh xử lý lỗi.

Tham chiếu chi tiết: [`xu-ly-tep.md`](xu-ly-tep.md).

### 2. Đọc và cập nhật giá trị JSON theo đường dẫn

**Mục đích.** Giải mã JSON, đọc một trường lồng nhau và tạo bản JSON mới với giá trị được cập nhật.

**Mô-đun.** `std/json`.

**Công thức.**

```python
use std/json

fn main():
    let v = match json.decode(r"""{"server":{"port":8080}}"""):
        Ok(v): v
        Err(e): panic(e.message)
    print(json.get_path_int(v, "server.port") ?? 0)
    let m = match json.set_path(v, "server.port", Json.Num(9090)):
        Ok(j): j
        Err(e): panic(e.message)
    print(json.get_path_int(m, "server.port") ?? 0)
```

**Lưu ý.** `get_path_int` trả `Option`, do đó cần giá trị mặc định hoặc nhánh `None`. `set_path` trả `Result` chứa giá trị JSON mới; giá trị ban đầu không bị sửa tại chỗ theo cách viết này.

Tham chiếu chi tiết: [`xu-ly-json.md`](xu-ly-json.md).

### 3. Phân tích và xuất CSV

**Mục đích.** Phân tích chuỗi CSV thành các bản ghi có tên cột, sau đó mã hóa lại.

**Mô-đun.** `std/csv`.

**Công thức.**

```python
use std/csv

fn main():
    let rows = match csv.parse("ten,diem\nAn,8\nBình,9\n"):
        Ok(r): r
        Err(e): panic(e.message)
    for rec in csv.records(rows):
        print(rec["ten"] + "=" + rec["diem"])
    print(csv.encode(rows))
```

**Lưu ý.** `csv.parse` có thể thất bại nên trả `Result`. `csv.encode` trả `str` (không phải `Result`) và dùng ký tự xuống dòng CRLF giữa các hàng.

Tham chiếu chi tiết: [`xu-ly-csv.md`](xu-ly-csv.md).

### 4. Gọi HTTP và đọc trường JSON

**Mục đích.** Gửi yêu cầu GET tới một điểm cuối JSON và trích xuất trường cần dùng.

**Mô-đun.** `std/http`, `std/json`.

**Công thức.**

```python
use std/http
use std/json

fn main(net: cap[Net] @ "127.0.0.1"):
    match http.get_json("http://127.0.0.1:8765/data.json"):
        Ok(j):
            match json.get_path_int(j, "server.port"):
                Some(n): print("port={n}")
                None: print("port=?")
        Err(e): print(e.message)
```

**Lưu ý.** Ví dụ cần chạy thủ công trong môi trường có dịch vụ giả lập phù hợp (chẳng hạn `python3 web/server/static/content/examples/http-mock.py`). `http.get_json` trả lỗi khi mã trạng thái không thuộc nhóm 2xx hoặc nội dung không phải JSON hợp lệ.

Tham chiếu chi tiết: [`xu-ly-http.md`](xu-ly-http.md).

### 5. Truy vấn SQLite trong bộ nhớ

**Mục đích.** Tạo bảng tạm, chèn dữ liệu có tham số hóa và truy vấn kết quả.

**Mô-đun.** `std/sqlite`.

**Công thức.**

```python
use std/sqlite
from std/sqlite use SqlValue

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t (ten TEXT, diem REAL)", [])
    sqlite.execute(h, "INSERT INTO t VALUES (?, ?)", [SqlValue.Text("An"), SqlValue.Real(9.5)])
    match sqlite.query(h, "SELECT ten, diem FROM t", []):
        Ok(rs): print(rs.rows)
        Err(e): print(e.message)
    let _ = sqlite.close(h)
```

**Lưu ý.** Cơ sở dữ liệu `:memory:` không cần tệp hay capability thư mục. Dữ liệu đầu vào nên được truyền qua tham số `?` với `SqlValue` để tránh ghép chuỗi SQL không an toàn.

Tham chiếu chi tiết: [`xu-ly-sqlite.md`](xu-ly-sqlite.md).

### 6. Trích xuất nhóm bằng biểu thức chính quy

**Mục đích.** Lấy các nhóm bắt được từ một chuỗi theo mẫu cố định.

**Mô-đun.** `std/regex`.

**Công thức.**

```python
use std/regex

fn main():
    match regex.captures(r"(\d{4}-\d{2}-\d{2}) (\w+) (.+)", "2026-12-12 ERROR mat ket noi"):
        Ok(c):
            print(c[1] ?? "?")
            print(c[2] ?? "?")
            print(c[3] ?? "?")
        Err(e): print(e.message)
```

**Lưu ý.** Mỗi nhóm bắt có kiểu `str?`. Khi in hoặc sử dụng tiếp, nên cung cấp giá trị mặc định bằng `??` hoặc kiểm tra tường minh.

Tham chiếu chi tiết: [`xu-ly-regex.md`](xu-ly-regex.md).

### 7. Phân tích tham số dòng lệnh

**Mục đích.** Khai báo lược đồ tham số và đọc giá trị đã phân tích.

**Mô-đun.** `std/args`, `std/json`.

**Công thức.**

```python
use std/args
use std/json

fn main(argv: list[str]):
    match args.parse(argv, ["mode:str=dev", "port|p:int=8080"]):
        Ok(k):
            print(json.get_path_str(k, "values.mode") ?? "?")
            print(json.get_path_int(k, "values.port") ?? 0)
        Err(e): print(e.message)
```

**Lưu ý.** Khi chạy chương trình, dùng `--` để tách phần argv dành cho chương trình. `args.parse` trả `Json`, nên việc đọc giá trị thường kết hợp với các hàm `json.get_path_*`.

Tham chiếu chi tiết: [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md).

### 8. Đọc cấu hình từ biến môi trường và chuỗi `.env`

**Mục đích.** Kết hợp giá trị mặc định, giá trị từ tệp/chuỗi cấu hình, và giá trị từ môi trường tiến trình.

**Mô-đun.** `std/env`, `std/map`.

**Công thức.**

```python
use std/env
use std/map

fn main():
    let tu_file = {"APP_MUC": "info"}
    let tu_env = match env.parse("APP_MUC=debug\n"):
        Ok(v): v
        Err(e): panic(e.message)
    print(map.get_or(tu_env, "APP_MUC", map.get_or(tu_file, "APP_MUC", "warn")))
    print(env.get_or("VIS_DEMO", "chua-dat"))
```

**Lưu ý.** `env.parse` phân tích nội dung dạng `.env` trong chuỗi; `env.get_or` đọc biến môi trường của tiến trình. Thứ tự ưu tiên (ví dụ: môi trường > tệp > mặc định) cần được chương trình quy định rõ.

Tham chiếu chi tiết: [`xu-ly-cau-hinh.md`](xu-ly-cau-hinh.md).

### 9. Khởi chạy và chờ hai tác vụ bất đồng bộ

**Mục đích.** Tạo hai tác vụ bất đồng bộ và thu kết quả khi cần.

**Cú pháp.** `async fn`, `spawn`, `await`.

**Công thức.**

```python
async fn viec(n: int) -> int:
    n * 2

fn main():
    let t1 = spawn viec(3)
    let t2 = spawn viec(4)
    let a = await t1
    let b = await t2
    print(a + b)
```

**Lưu ý.** `spawn` nhận hàm/phương thức `async` hoặc closure (kể cả lambda nội tuyến). Nếu chưa `await`, thân tác vụ chưa được thực thi.

Tham chiếu chi tiết: [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md).

### 10. Viết kiểm thử đơn vị

**Mục đích.** Kiểm tra hành vi của hàm bằng các khẳng định đơn giản.

**Cú pháp.** `test fn`, `assert`.

**Công thức.**

```python
fn cong(a: int, b: int) -> int:
    a + b

test fn cong_dung():
    assert cong(1, 2) == 3
    assert cong(-1, 1) == 0
```

**Lưu ý.** Tệp kiểm thử không được đồng thời chứa `fn main`. Chạy kiểm thử bằng lệnh `vis test <tệp>`.

Tham chiếu chi tiết: [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md).

### 11. Đếm tần suất, sắp xếp và khôi phục map

**Mục đích.** Đếm số lần xuất hiện của từ, chọn các mục nổi bật, và dựng map từ danh sách cặp.

**Mô-đun.** `std/list`, `std/map`, `std/str`.

**Công thức.**

```python
use std/list
use std/map
use std/str

fn main():
    let dem = list.frequency(str.split("vi script vi chạy nhanh vi script", " "))
    var rows: list[{ten: str, n: int}] = []
    for (k, v) in dem.entries():
        rows.push({ten: k, n: v})
    print(rows.sort_by(r => r.n).reverse().take(2))
    var chuan: list[tuple[str, str]] = []
    for (ten, sdt) in [(" An ", "1"), ("Bình", "2"), ("An", "3")]:
        chuan.push((str.trim(ten), sdt))
    let ds = map.from_entries(chuan)
    print(ds, ds.get("An"))
```

**Lưu ý.** `entries()` trả danh sách cặp theo thứ tự chèn. `from_entries()` là phép dựng ngược; khi khóa lặp lại, giá trị xuất hiện sau sẽ thắng. Tuple không hỗ trợ truy cập theo chỉ số, nên khi cần sắp xếp theo trường, nên chuyển sang record.

Tham chiếu chi tiết: [`phuong-thuc-loi.md`](phuong-thuc-loi.md).

### 12. Xử lý bytes, biểu diễn hex và băm SHA-256

**Mục đích.** Chuyển chuỗi sang bytes, quan sát độ dài/biểu diễn hex, và tính giá trị băm.

**Mô-đun.** `std/bytes`, `std/crypto`.

**Công thức.**

```python
use std/bytes
use std/crypto

fn main():
    let bs = bytes.from_str("ViScript")
    print(bytes.len(bs))          # 8
    print(bytes.hex(bs))          # 5669536372697074
    print(crypto.sha256("ViScript"))
```

**Lưu ý.** `bytes.len` đếm số byte, không phải số ký tự Unicode. Do đó, độ dài byte có thể khác với độ dài theo ký tự của chuỗi.

Tham chiếu chi tiết: [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md).

### 13. Duyệt lười và dừng sớm

**Mục đích.** Biến đổi một dãy phần tử nhưng chỉ vật chất hóa phần kết quả cần thiết.

**Cú pháp/phương thức.** `stream()`, `filter`, `map`, `take`, `collect`.

**Công thức.**

```python
fn main():
    let xs = [1, 2, 3, 4, 5, 6]
    let kq = xs.stream().filter(n => n % 2 == 0).map(n => n * n).take(2).collect()
    print(kq)     # [4, 16]
    print(xs)     # list gốc không đổi
```

**Lưu ý.** Chuỗi thao tác trên `stream()` là lười; chỉ khi gọi `collect()` thì phép tính mới được thực thi. Cách viết này phù hợp khi chỉ cần vài phần tử đầu hoặc muốn tránh tạo danh sách trung gian.

Tham chiếu chi tiết: [`xu-ly-hieu-nang.md`](xu-ly-hieu-nang.md).

## Ví dụ thực hành

Các công thức ở mục trước đều là ví dụ tối thiểu có thể chạy độc lập. Phần này bổ sung một kịch bản ghép nối nhỏ, trong đó đầu ra của một bước trở thành đầu vào của bước kế tiếp.

### Kịch bản: trích dữ liệu CSV và xuất báo cáo JSON

Kịch bản sau phân tích dữ liệu CSV, chọn trường cần quan tâm, rồi mã hóa kết quả thành chuỗi JSON. Ví dụ minh họa cách kết hợp `std/csv`, `std/json` và các thao tác danh sách cơ bản.

```python
use std/csv
use std/json
use std/list

fn main():
    let rows = match csv.parse("ten,diem\nAn,8\nBình,9\nChi,7\n"):
        Ok(r): r
        Err(e): panic(e.message)
    var ten_list: list[str] = []
    for rec in csv.records(rows):
        ten_list.push(rec["ten"])
    match json.encode(ten_list):
        Ok(s): print(s)
        Err(e): print(e.message)
```

Điểm cần quan sát:
- `csv.parse` chuyển văn bản CSV thành cấu trúc hàng; `csv.records` giúp truy cập cột theo tên.
- Dữ liệu trung gian (`ten_list`) có kiểu tường minh để dễ kiểm soát.
- `json.encode` trả `Result`, vì vậy bước xuất dữ liệu vẫn cần xử lý lỗi.

## Trường hợp biên và giới hạn

Khi áp dụng các công thức trên, cần chú ý các giới hạn ngữ nghĩa sau:

- **Quyền năng lực và môi trường thực thi.** Ví dụ dùng `std/fs` hoặc `std/http` phụ thuộc vào capability (`cap[Dir]`, `cap[Net]`) và môi trường bên ngoài. Kiểm tra tĩnh có thể thành công trong khi thực thi thất bại nếu thiếu quyền hoặc thiếu dịch vụ.
- **Kết quả thất bại được mô hình hóa tường minh.** Nhiều API trả `Result` (`Ok`/`Err`) hoặc `Option` (`Some`/`None`). Bỏ qua nhánh lỗi hoặc dùng giá trị mặc định không phù hợp có thể che mất sự cố dữ liệu.
- **CSV có quy ước định dạng riêng.** `csv.encode` trả `str` và dùng CRLF làm dấu phân tách dòng. Điều này cần được tính đến khi so sánh chuỗi hoặc ghi tệp trên các hệ thống khác nhau.
- **HTTP chỉ coi JSON hợp lệ ở phản hồi thành công là kết quả hữu ích.** `http.get_json` báo lỗi khi mã trạng thái không phải 2xx hoặc thân phản hồi không phải JSON hợp lệ.
- **Tham số SQL phải được tách khỏi câu lệnh.** Với `std/sqlite`, nên truyền dữ liệu qua `?` và `SqlValue`; không nên ghép chuỗi dữ liệu vào câu SQL.
- **Nhóm bắt regex có thể vắng mặt.** `regex.captures` trả các nhóm có kiểu `str?`; cần xử lý trường hợp `None` thay vì giả định luôn có giá trị.
- **Độ dài byte không đồng nhất với độ dài ký tự.** `bytes.len` đếm byte, trong khi độ dài chuỗi theo ký tự Unicode là một khái niệm khác. Không nên dùng hai thước đo này thay thế cho nhau.
- **`spawn` không đồng nghĩa với thực thi ngay.** Một tác vụ được tạo bằng `spawn` chỉ thực sự chạy khi được `await`.
- **Tệp kiểm thử có ràng buộc cấu trúc.** Tệp dùng `test fn` không được đồng thời khai báo `fn main`; kiểm thử được chạy bằng `vis test <tệp>`.
- **Cấu trúc dữ liệu có khác biệt thao tác.** `map.entries()` trả cặp theo thứ tự chèn; `map.from_entries()` giữ giá trị cuối khi khóa lặp. Tuple không truy cập theo chỉ số, nên cần chuyển sang record khi muốn đặt tên trường hoặc sắp xếp theo thuộc tính.
- **Luồng lười chỉ vật chất hóa khi cần.** Chuỗi `stream()` không tạo kết quả cuối cho đến khi gọi `collect()`; điều này hữu ích cho thao tác dừng sớm nhưng cũng có nghĩa là chưa `collect()` thì chưa có danh sách kết quả.

## Tham chiếu

Các trang sau cung cấp hướng dẫn chi tiết cho từng nhóm công thức:

- [Xử lý tệp](xu-ly-tep.md)
- [Xử lý JSON](xu-ly-json.md)
- [Xử lý CSV](xu-ly-csv.md)
- [Xử lý HTTP](xu-ly-http.md)
- [Xử lý SQLite](xu-ly-sqlite.md)
- [Xử lý biểu thức chính quy](xu-ly-regex.md)
- [Xử lý CLI và môi trường](xu-ly-cli-va-moi-truong.md)
- [Xử lý cấu hình](xu-ly-cau-hinh.md)
- [Xử lý bất đồng bộ](xu-ly-bat-dong-bo.md)
- [Xử lý kiểm thử](xu-ly-kiem-thu.md)
- [Phương thức lõi và kiểu dữ liệu](phuong-thuc-loi.md)
- [Xử lý bytes và mã hóa](xu-ly-bytes-va-ma-hoa.md)
- [Xử lý hiệu năng](xu-ly-hieu-nang.md)
