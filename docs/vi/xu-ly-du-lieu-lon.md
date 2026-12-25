<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý dữ liệu lớn trong ViScript

## Mục tiêu

Tài liệu này trình bày cách tiếp cận xử lý dữ liệu có kích thước lớn trong ViScript phiên bản 0.20.0 theo hướng tiết kiệm bộ nhớ và giữ được tính đúng đắn của kết quả. Trọng tâm là phân biệt rõ các thao tác nạp toàn bộ dữ liệu vào bộ nhớ với các thao tác đọc theo luồng, từ đó lựa chọn kỹ thuật phù hợp cho từng dạng tệp và từng yêu cầu xử lý.

## Phạm vi

Tài liệu bao gồm các nội dung sau:

- Mô hình bộ nhớ và I/O của các hàm đọc tệp, CSV, NDJSON và tiến trình ngoài trong `std/fs`, `std/csv`, `std/json`, `std/proc`.
- Kỹ thuật xử lý theo dòng, theo lô và theo giao dịch.
- Ví dụ thực hành có thể chạy với các mô-đun `std/*`.
- Các trường hợp biên, giới hạn và lỗi thường gặp.

Tài liệu không đi sâu vào thiết kế nội bộ của trình thực thi; phần nền tảng API chi tiết xem thêm các tài liệu chuyên đề về tệp, CSV, JSON và SQLite.

## Mô hình bộ nhớ và I/O

### Phân loại thao tác eager và streaming

Trong ViScript 0.20.0, một số API đọc và gom toàn bộ dữ liệu trước khi trả kết quả (eager), trong khi một số API khác cho phép tiêu thụ dữ liệu tuần tự theo dòng/bản ghi (streaming). Sự khác biệt này quyết định trực tiếp mức sử dụng RAM.

| API | Đặc tính bộ nhớ/I/O |
|---|---|
| `fs.read` / `fs.read_bytes` / `fs.read_raw` | Nạp toàn bộ nội dung tệp vào bộ nhớ; giới hạn 16 MiB. |
| `fs.read_lines` | Trả về `list[str]` eager; giới hạn 16 MiB. |
| `fs.read_lines_stream(path)` | Trả về `Result[stream[str], Error]`; đọc lười từng dòng; mỗi dòng giới hạn 8 MiB. |
| `csv.parse(s)` | Phân tích cú pháp toàn bộ chuỗi CSV (cần toàn bộ chuỗi cho trường có nhiều dòng). |
| `csv.stream(path)` | Trả về `Result[stream[list[str]], Error]`; đọc CSV theo từng bản ghi. |
| `json.decode_lines(s)` | Giải mã NDJSON theo kiểu toàn bộ hoặc thất bại (một dòng lỗi làm cả lô lỗi). |
| `json.decode_lines_stream(s)` | Trả về `Result[stream[Json], Error]`; giải mã NDJSON theo từng dòng. |
| `proc.spawn` / `proc.spawn_with` | Đọc stdout tiến trình ngoài theo dòng (`spawn(cmd,args,stdin)`); `spawn_with` bổ sung `timeout_ms`, `idle_timeout_ms`, `stderr` và kill nhóm tiến trình khi hết hạn/drop. |
| `list.chunk` / `.stream()` | Chỉ chia lô hoặc tạo iterator lười sau khi danh sách nguồn đã nằm trong RAM. |

### Giới hạn kích thước

- Các hàm đọc của `std/fs` gồm `fs.read`, `fs.read_bytes`, `fs.read_lines`, `fs.read_raw` có giới hạn **16 MiB** (`FS_READ_MAX_BYTES`). Khi vượt ngưỡng, thao tác trả về `Err` hoặc gây trap tùy ngữ cảnh.
- Giới hạn 16 MiB này khác với giới hạn 8 MiB áp dụng cho `net.read`, HTTP, stdin và giới hạn một dòng của stream.
- `fs.append` và `fs.write` không áp dụng giới hạn đọc 16 MiB nêu trên; tuy nhiên, chúng vẫn chịu các ràng buộc I/O của hệ thống tệp.
- Các API stream theo dòng có giới hạn **8 MiB cho mỗi dòng**.

### Nguyên tắc lựa chọn

- Với tệp nhỏ hoặc vừa (trong ngưỡng 16 MiB), có thể dùng API eager để đơn giản hóa mã.
- Với tệp lớn hoặc kích thước chưa biết, nên kiểm tra trước bằng `fs.size(path)` và ưu tiên API streaming (`fs.read_lines_stream`, `csv.stream`, `json.decode_lines_stream`).
- Khi dữ liệu vượt ngưỡng bộ nhớ cho phép, cần chia nhỏ ở tầng ngoài (ví dụ: công cụ tách tệp, `head`, hoặc cơ sở dữ liệu) thay vì cố nạp toàn bộ vào RAM.
- Khi dùng `std/fs`, cần cấp quyền năng lực thư mục phù hợp (`cap[Dir]`); thao tác ghi yêu cầu quyền `(write)`.

## Kỹ thuật xử lý theo dòng/lô/giao dịch

### 1. Xử lý theo dòng

`fs.read_lines` trả về danh sách dòng đã loại bỏ ký tự `\r` ở cuối dòng và bỏ dòng rỗng phát sinh do ký tự xuống dòng cuối tệp; các dòng rỗng ở giữa tệp vẫn được giữ lại. Cách tiếp cận này phù hợp khi cần duyệt tuần tự và tính toán tích lũy (đếm, tổng hợp) mà không tự tách chuỗi thủ công.

Khuyến nghị:

- Duyệt danh sách một lần để tính toán; tránh tạo thêm bản sao trung gian không cần thiết.
- Không dùng `str.split("\n")` khi mục tiêu là xử lý dòng tệp theo ngữ nghĩa của `read_lines`, vì `split` có thể giữ lại ký tự xuống dòng cuối và `\r`.

Đối với tệp lớn, nên dùng `fs.read_lines_stream(path)` để tiêu thụ từng dòng theo kiểu lười, giảm áp lực bộ nhớ so với nạp toàn bộ danh sách.

### 2. Ghi theo lô

- `fs.write` ghi đè toàn bộ nội dung tệp.
- `fs.append` mở tệp ở chế độ nối và ghi toàn bộ dữ liệu bổ sung; thao tác này **không** đảm bảo tính nguyên tử hay `fsync`, và yêu cầu thư mục cha đã tồn tại.
- `fs.write_lines(path, xs)` ghi nhiều dòng và tự chèn ký tự xuống dòng giữa các phần tử.

Với khối lượng ghi lớn, việc ghi từng dòng trong vòng lặp sẽ tạo nhiều lời gọi hệ thống. Cách tiếp cận hiệu quả hơn là gom nội dung thành lô rồi ghi/append một lần.

### 3. Xử lý CSV

- `csv.parse(s)` trả về `list[list[str]]` (các dòng/cột). `csv.records(rows)` nhận kết quả đã parse (`list[list[str]]`, dòng đầu là tiêu đề) và trả về `list[map[str,str]]`.
- Khi trường CSV chứa dấu phẩy hoặc ký tự xuống dòng nằm trong dấu ngoặc kép, cần phân tích **toàn bộ chuỗi** bằng `csv.parse`; việc tách rồi parse từng dòng sẽ làm hỏng bản ghi nhiều dòng.
- `csv.encode(rows)` sinh chuỗi CSV và tự thêm dấu ngoặc kép khi cần.
- `csv.stream(path)` phù hợp cho tệp CSV lớn khi cần đọc theo từng bản ghi; `csv.parse(s)` vẫn là lựa chọn phù hợp khi dữ liệu nằm sẵn trong một chuỗi và cần xử lý bản ghi nhiều dòng.

### 4. Xử lý NDJSON và chia lô trong bộ nhớ

- `json.decode_lines(s)` có tính chất toàn bộ hoặc thất bại: chỉ cần một dòng không hợp lệ, cả thao tác trả về `Err`.
- Khi cần bỏ qua dòng lỗi và tiếp tục xử lý, nên lặp qua từng dòng và gọi `json.decode` riêng lẻ, bỏ qua các kết quả `Err`.
- `json.decode_lines_stream(s)` cho phép giải mã NDJSON theo dòng theo kiểu lười.
- `list.chunk(xs, n)` chia danh sách thành các lô và giữ lại phần dư; `chunks_exact` bỏ phần dư; `n = 0` gây trap `VS0501`.
- `.stream().take(k)` chỉ làm lười phần tính toán tiếp theo; nó **không** làm giảm bộ nhớ của danh sách nguồn đã có sẵn trong RAM.

### 5. Ghi dữ liệu lô vào SQLite bằng giao dịch

- `sqlite.execute_batch(h, sql)` không nhận tham số ràng buộc và không tự đảm bảo tính nguyên tử nếu thiếu `BEGIN`. Nếu lỗi xảy ra giữa chừng, các câu lệnh đã thực thi trước đó vẫn có thể được giữ lại.
- Mẫu an toàn cho ghi theo lô: mở giao dịch bằng `sqlite.begin(h)`, thực thi các câu lệnh tham số hóa bằng `sqlite.execute(h, "... VALUES (?)", [SqlValue...])`, sau đó `sqlite.commit(h)`. Khi có lỗi, gọi `sqlite.rollback(h)`.
- Để đọc nhiều dòng, dùng `sqlite.query`/`sqlite.query_one` và trích giá trị từ `SqlValue` bằng `sqlite.as_int`, `sqlite.as_str`, `sqlite.as_float`.

## Ví dụ thực hành

### Ví dụ 1: Đếm và tổng hợp theo dòng với `std/fs`

Ví dụ sau ghi một tệp nhỏ, đọc theo dòng bằng API eager, sau đó tính số dòng và tổng giá trị số nguyên.

```python
use std/fs
use std/str

fn main(goc: cap[Dir] @ p"." (write)):
    match fs.mkdir_all("vis-tmp-lon"):
        Ok(_): print("mkdir ok")
        Err(e): print(e.message)
    match fs.write("vis-tmp-lon/so.txt", "10\n20\n30\n"):
        Ok(_): print("ghi ok")
        Err(e): print(e.message)
    let dong = match fs.read_lines("vis-tmp-lon/so.txt"):
        Ok(v): v
        Err(e): panic(e.message)
    var tong = 0
    for d in dong:
        tong += match str.parse_int(d):
            Some(n): n
            None: 0
    print("dong={dong.len()}")
    print("tong={tong}")
    match fs.remove_all("vis-tmp-lon"):
        Ok(_): print("don ok")
        Err(e): print(e.message)
```

### Ví dụ 2: Ghi đè, nối và ghi nhiều dòng

Ví dụ minh họa khác biệt giữa `write`, `append` và `write_lines`.

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    match fs.mkdir_all("vis-tmp-lon"):
        Ok(_): print("mkdir ok")
        Err(e): print(e.message)
    match fs.write("vis-tmp-lon/a.txt", "một\n"):
        Ok(_): print("write ok")
        Err(e): print(e.message)
    match fs.append("vis-tmp-lon/a.txt", "hai\n"):
        Ok(_): print("append ok")
        Err(e): print(e.message)
    match fs.read_lines("vis-tmp-lon/a.txt"):
        Ok(v): print(v)
        Err(e): print(e.message)
    match fs.write_lines("vis-tmp-lon/b.txt", ["x", "y"]):
        Ok(_): print("write_lines ok")
        Err(e): print(e.message)
    match fs.read("vis-tmp-lon/b.txt"):
        Ok(s): print(s)
        Err(e): print(e.message)
    match fs.remove_all("vis-tmp-lon"):
        Ok(_): print("don ok")
        Err(e): print(e.message)
```

### Ví dụ 3: Phân tích CSV từ chuỗi hoàn chỉnh

Khi dữ liệu CSV đã có trong bộ nhớ dưới dạng chuỗi, cần parse toàn bộ chuỗi để bảo toàn đúng bản ghi.

```python
use std/csv

fn main():
    let rows = match csv.parse("An,8.5\nBình,9\n"):
        Ok(v): v
        Err(e): panic(e.message)
    for r in rows:
        print(r[0] + ": " + r[1])
    print(csv.encode([["a", "b"], ["x,y", "2"]]))
```

### Ví dụ 4: NDJSON chịu lỗi và chia lô trong bộ nhớ

Ví dụ sau bỏ qua dòng NDJSON không hợp lệ, chỉ cộng các dòng hợp lệ, đồng thời minh họa `list.chunk`.

```python
use std/json
use std/list

fn main():
    let lines = [r"""{"a":1}""", "hong", r"""{"a":2}"""]
    var ok: list[Json] = []
    for s in lines:
        match json.decode(s):
            Ok(v): ok = ok.push(v)
            Err(e): print("bo dong hong")
    var tong = 0
    for v in ok:
        tong += json.get_path_int(v, "a") ?? 0
    print("tong={tong}")
    print("chunk={list.chunk([1, 2, 3], 2)}")
```

### Ví dụ 5: Giao dịch SQLite cho ghi theo lô

Ví dụ sau dùng giao dịch và câu lệnh tham số hóa để chèn dữ liệu theo lô an toàn hơn.

```python
use std/sqlite
from std/sqlite use SqlValue

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(v): v
        Err(e): panic(e.message)
    sqlite.execute(h, "CREATE TABLE t (x INTEGER)", [])
    match sqlite.begin(h):
        Ok(_): print("begin ok")
        Err(e): print(e.message)
    sqlite.execute(h, "INSERT INTO t VALUES (?)", [SqlValue.Integer(1)])
    sqlite.execute(h, "INSERT INTO t VALUES (?)", [SqlValue.Integer(2)])
    match sqlite.commit(h):
        Ok(_): print("commit ok")
        Err(e): print(e.message)
    match sqlite.query_one(h, "SELECT COUNT(*) FROM t", []):
        Ok(r): print("count={sqlite.as_int(r.rows[0][0]) ?? 0}")
        Err(e): print(e.message)
    match sqlite.close(h):
        Ok(_): print("closed")
        Err(e): print(e.message)
```

## Trường hợp biên/giới hạn

| Nhu cầu | Lựa chọn phù hợp |
|---|---|
| Kiểm tra kích thước trước khi đọc | `fs.size(path)` |
| Đọc dòng (tệp trong ngưỡng) | `fs.read_lines` |
| Đọc dòng (tệp lớn) | `fs.read_lines_stream` |
| Xử lý CSV/NDJSON lớn | `csv.stream` / `json.decode_lines_stream` |
| Ghi đè / nối nội dung | `fs.write` / `fs.append` |
| Ghi nhiều dòng có xuống dòng tự động | `fs.write_lines` |
| Phân tích CSV từ chuỗi đầy đủ | `csv.parse` / `csv.records` |
| NDJSON cần chịu lỗi từng dòng | Lặp `json.decode` từng dòng |
| Chia danh sách trong bộ nhớ | `list.chunk` / `list.chunks_exact` |
| Ghi lô SQLite an toàn | `begin` + `execute` có tham số + `commit`/`rollback` |

Các điểm cần lưu ý:

- `fs.read`, `fs.read_lines`, `fs.read_bytes`, `fs.read_raw` nạp toàn bộ dữ liệu và bị giới hạn 16 MiB. Cần kiểm tra kích thước hoặc chuyển sang stream khi dữ liệu lớn.
- `fs.read_lines` loại bỏ dòng rỗng do ký tự xuống dòng cuối tệp, trong khi `str.split("\n")` có hành vi khác; cần chọn công cụ theo đúng ngữ nghĩa mong muốn.
- `fs.read_lines` xử lý `\r` cuối dòng, còn `split` giữ nguyên; khi phân tích số hoặc định dạng nghiêm ngặt, nên chuẩn hóa đầu vào.
- Trường CSV có nhiều dòng sẽ bị hỏng nếu parse từng dòng; phải parse toàn bộ chuỗi hoặc dùng `csv.stream`.
- Với NDJSON, một dòng hỏng làm `json.decode_lines` thất bại toàn bộ; nếu cần khả năng chịu lỗi, hãy giải mã từng dòng.
- `sqlite.execute_batch` không nhận tham số và không nguyên tử nếu thiếu giao dịch; với dữ liệu đầu vào không tin cậy hoặc ghi theo lô, nên dùng giao dịch và câu lệnh tham số hóa.
- `list.chunk` với `n = 0` gây trap `VS0501`; `chunk` giữ phần dư, còn `chunks_exact` bỏ phần dư.
- `stream` chỉ giúp lười hóa bước tính toán; nó không làm giảm dung lượng của dữ liệu nguồn đã nằm sẵn trong RAM.
- Nối chuỗi lặp đi lặp lại theo kiểu tạo bản sao mới trong vòng lặp lớn có thể dẫn đến chi phí bậc hai; nên gom dữ liệu rồi ghi một lần.

## Tham chiếu

- [Xử lý tệp](xu-ly-tep.md)
- [Xử lý CSV](xu-ly-csv.md)
- [Xử lý JSON](xu-ly-json.md)
- [Xử lý SQLite](xu-ly-sqlite.md)
