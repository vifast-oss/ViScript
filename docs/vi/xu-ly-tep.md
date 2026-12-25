# Xử lý tệp và đường dẫn trong ViScript

## Mục tiêu

Tài liệu này trình bày cách thao tác với đường dẫn và hệ tệp trong ViScript v0.20.0 thông qua hai mô-đun thư viện chuẩn `std/path` và `std/fs`. Nội dung nhằm hệ thống hoá mô hình phân quyền truy cập, các thao tác đọc/ghi dữ liệu văn bản, JSON và dữ liệu nhị phân, các phép xử lý thư mục/siêu dữ liệu, cũng như các lưu ý về trường hợp biên khi làm việc với dữ liệu có kích thước lớn.

## Phạm vi

Tài liệu tập trung vào API của `std/path` và `std/fs` trong ViScript v0.20.0:

- xử lý đường dẫn thuần (không chạm hệ thống tệp);
- đọc/ghi tệp văn bản, dòng văn bản, JSON và byte;
- liệt kê, duyệt cây thư mục, truy vấn siêu dữ liệu;
- sao chép, đổi tên, thay thế và xoá;
- mô hình quyền `cap` và cơ chế `strict-caps`;
- các API đọc dòng theo luồng (stream) phục vụ tệp lớn.

Các hướng dẫn liên quan: [Xử lý chuỗi](xu-ly-chuoi.md), [Xử lý JSON](xu-ly-json.md), [Xử lý CSV](xu-ly-csv.md), [Xử lý SQLite](xu-ly-sqlite.md), [Xử lý dữ liệu lớn](xu-ly-du-lieu-lon.md). Danh sách chữ ký đầy đủ xem [Thư viện chuẩn](thu-vien-chuan.md).

## Mô hình quyền và đường dẫn

### Đường dẫn thuần với `std/path`

`std/path` cung cấp các hàm xử lý chuỗi đường dẫn theo hướng thuần túy: các hàm như `join`, `normalize`, `relative`, `with_extension` không truy cập đĩa, không kiểm tra sự tồn tại của tệp và không chuẩn hoá ngầm ngoài phép biến đổi được gọi. Đặc biệt, `normalize` mới là thao tác loại bỏ các thành phần `.`/`..` theo quy tắc chuỗi; các hàm khác giữ nguyên cấu trúc được truyền vào.

Đường dẫn tương đối được các hàm `std/fs` diễn giải theo thư mục làm việc hiện tại (cwd) của tiến trình, không phải theo vị trí tệp nguồn. `fs.canonicalize` và `fs.current_dir` là hai ngoại lệ về tính chất "chạm hệ thống": chúng truy cập đĩa/cwd, khác với các hàm `path.*`.

```python
use std/path

fn main():
    print(path.join("./", "a/../b.txt"))
    print(path.normalize("./a//b/./c/../d/"))
    print(path.relative("/a/b", "/a/c/d"))
    print(path.basename("/a/b.txt"))
    print(path.with_extension("/a/b.txt", "md"))
```

### Quyền truy cập `cap` và `strict-caps`

Chương trình ViScript mặc định chạy ở chế độ `strict-caps`: mọi thao tác chạm hệ tệp/mạng phải nằm trong phạm vi đã được khai báo bằng tham số `cap` của `main`. Literal truyền cho `cap` phải đúng loại.

```text
fn main(data: cap[Dir] @ p"./data", out: cap[Dir] @ p"./out" (write),
         net: cap[Net] @ "api.example.com"):
```

Các quy tắc chính:

- `cap[Dir]`/`cap[File]` nhận path literal dạng `p"..."`; `cap[Net]` nhận chuỗi host.
- Chuyển chuỗi sang kiểu `path` tường minh bằng `path(s)` (từ `v0.12.0`/`ST-1292`) hoặc literal `p"..."`; các hàm `std/path`/`std/fs` nhận `str | path` ở đối số đường dẫn (từ `ST-1297`/`VD-952`; đuôi/tên/stem, mẫu `fs.glob`, tiền tố `fs.temp_*` và nội dung ghi vẫn là `str`); `sqlite.open`/`open_with` cũng nhận `str | path` cho đường dẫn DB (`ST-1306`), `cwd` của `proc.run_with`/`run_with_out` nhận `str | path` (`ST-1309`), và `cmd` của `proc.*` cũng vậy (`ST-1319`).
- Ở chế độ mặc định (strict-caps bật), thao tác đọc/ghi ngoài phạm vi khai báo gây trap `VS0604` (mã thoát `2`), dù `vis check` vẫn có thể báo mã nguồn hợp lệ.
- Cờ `--no-strict-caps` chỉ tắt lớp kiểm tra bổ sung của chế độ strict; cờ này không mở rộng quyền của các `cap` đã khai báo.
- Root của `cap` phải tồn tại, trừ trường hợp chính chương trình tạo ra nó. Đường dẫn tương đối được tính theo cwd.
- `--grant tên=đường-dẫn` thay thế root của cap có tên tương ứng; cơ chế này không cộng thêm quyền mới.
- `--dry` in quyền rồi thoát; `--sandbox-check` in chẩn đoán sandbox; `--explain-perms` in nhật ký quyền (hữu ích khi quan sát `proc` hoặc cơ sở dữ liệu).

```bash
vis run app.vis                         # strict-caps: chỉ trong cap đã khai
vis run --dry app.vis                   # in quyền rồi thoát
vis run --sandbox-check app.vis         # chẩn đoán sandbox
vis run --no-strict-caps app.vis        # phục vụ học tập, không nới cap đã khai
vis run --grant data=./khac app.vis     # thay root cap tên `data`
```

## Đọc/ghi dữ liệu văn bản và JSON

### Văn bản theo dòng

`fs.read` và `fs.write` làm việc với toàn bộ nội dung chuỗi của tệp. `fs.append` nối thêm nội dung vào cuối tệp hiện có (thư mục cha phải tồn tại). `fs.read_lines` trả về danh sách dòng và loại bỏ ký tự `\r` cuối dòng (tương thích CRLF). `fs.write_lines` ghi danh sách chuỗi thành các dòng và từ chối phần tử chứa `\n` hoặc `\r`.

Các lỗi I/O hoặc lỗi dữ liệu được trả về dưới dạng `Err`. Truy cập ngoài phạm vi `cap` gây trap `VS0604`.

Ví dụ sau tự tạo, ghi đọc và dọn thư mục tạm `vis-tmp-doc` trong cwd; vì vậy cần quyền ghi cwd (`cap[Dir] @ p"." (write)`).

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    let d = "vis-tmp-doc/van-ban"
    match fs.mkdir_all(d):
        Ok(_): print("mkdir ok")
        Err(e): print("mkdir: " + e.message)
    match fs.write(d + "/a.txt", "một\nhai\n"):
        Ok(_): print("write ok")
        Err(e): print("write: " + e.message)
    match fs.append(d + "/a.txt", "ba\n"):
        Ok(_): print("append ok")
        Err(e): print("append: " + e.message)
    match fs.read_lines(d + "/a.txt"):
        Ok(xs): print(xs)
        Err(e): print("read_lines: " + e.message)
    match fs.write_lines(d + "/b.txt", ["x", "y"]):
        Ok(_): print("write_lines ok")
        Err(e): print("write_lines: " + e.message)
    match fs.read(d + "/b.txt"):
        Ok(s): print("nội dung: " + s)
        Err(e): print("read: " + e.message)
    match fs.remove_all("vis-tmp-doc"):
        Ok(_): print("dọn ok")
        Err(e): print("dọn: " + e.message)
```

### JSON và dữ liệu nhị phân

Đối với JSON, `fs.write_json(p, v)` tuần tự hoá giá trị `Json` ở dạng compact (không thêm newline cuối) và từ chối `NaN`/`inf`. `fs.read_json(p)` đọc và giải mã JSON strict, trả về `Result[Json, Error]`.

Đối với dữ liệu nhị phân, API hiện hành khuyến nghị là `fs.write_raw(p, bytes)` và `fs.read_raw(p)`, làm việc trực tiếp với kiểu `bytes`. `fs.read_raw` trả `Result[bytes, Error]`; `fs.write_raw` ghi/cắt tệp đích. Hai hàm `fs.write_bytes`/`fs.read_bytes` vẫn được giữ làm API di sản, dùng `list[int]` với ràng buộc mỗi phần tử nằm trong khoảng `0..=255`; `write_bytes` kiểm tra toàn bộ phần tử trước khi chạm đĩa. `fs.size` trả kích thước tệp tính theo byte.

```python
use std/fs
use std/json

fn main(goc: cap[Dir] @ p"." (write)):
    let d = "vis-tmp-json"
    match fs.mkdir_all(d):
        Ok(_): print("mkdir ok")
        Err(e): print(e.message)
    let v = match json.decode(r"""{"a":1,"b":[true,null]}"""):
        Ok(j): j
        Err(e): panic(e.message)
    match fs.write_json(d + "/c.json", v):
        Ok(_): print("write_json ok")
        Err(e): print("write_json: " + e.message)
    match fs.read_json(d + "/c.json"):
        Ok(j):
            match json.encode(j):
                Ok(s): print(s)
                Err(e): print(e.message)
        Err(e): print("read_json: " + e.message)
    match fs.write_bytes(d + "/b.bin", [0, 127, 255]):
        Ok(_): print("write_bytes ok")
        Err(e): print("write_bytes: " + e.message)
    match fs.read_bytes(d + "/b.bin"):
        Ok(xs): print(xs)
        Err(e): print("read_bytes: " + e.message)
    match fs.size(d + "/b.bin"):
        Ok(n): print("size={n}")
        Err(e): print("size: " + e.message)
    match fs.remove_all(d):
        Ok(_): print("dọn ok")
        Err(e): print(e.message)
```

## Thao tác hệ tệp và thư mục

### Liệt kê và siêu dữ liệu

`fs.list(d)` trả về tên các mục con trực tiếp (đã sắp xếp). `fs.walk(d)` duyệt đệ quy cây thư mục, bỏ qua symlink; tên thư mục con trong kết quả có dấu `/` ở cuối. `fs.glob(d, "*.txt")` lọc mục theo mẫu.

`fs.exists` trả `bool` (không trả `Result`); các hàm `is_file`, `is_dir`, `is_symlink`, `size`, `modified` trả `Result` và báo `Err` khi không đọc được siêu dữ liệu. Cần lưu ý: `exists` trên một symlink gãy trả `false`, trong khi `is_symlink` vẫn có thể trả `true`. Ngoài ra, dù `exists` trả `bool`, việc gọi nó ngoài phạm vi `cap` vẫn gây trap `VS0604`.

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    let d = "vis-tmp-meta"
    fs.mkdir_all(d + "/sub")
    fs.write(d + "/a.txt", "abc")
    fs.write(d + "/b.txt", "de")
    match fs.list(d):
        Ok(xs): print(xs)
        Err(e): print(e.message)
    match fs.walk(d):
        Ok(xs): print(xs)
        Err(e): print(e.message)
    match fs.glob(d, "*.txt"):
        Ok(xs): print(xs)
        Err(e): print(e.message)
    print(fs.exists(d + "/a.txt"))
    print(fs.exists(d + "/khong.txt"))
    match fs.is_file(d + "/a.txt"):
        Ok(b): print(b)
        Err(e): print(e.message)
    match fs.is_dir(d + "/sub"):
        Ok(b): print(b)
        Err(e): print(e.message)
    match fs.size(d + "/a.txt"):
        Ok(n): print(n)
        Err(e): print(e.message)
    match fs.modified(d + "/a.txt"):
        Ok(n): print(n > 0)
        Err(e): print(e.message)
    match fs.remove_all(d):
        Ok(_): print("dọn ok")
        Err(e): print(e.message)
```

### Sao chép, đổi tên và xoá

`fs.copy` không ghi đè: nếu đích đã tồn tại, kết quả là `Err`. `fs.copy_all` sao chép đệ quy và cũng báo `Err` khi đích đã tồn tại. `fs.rename` đổi tên/di chuyển đường dẫn và báo lỗi nếu đích đã có hoặc thao tác vượt qua ranh giới ổ đĩa.

`fs.replace` đổi tên theo kiểu ghi đè đích đã có (khác với `fs.rename`): nguồn biến mất và đích nhận nội dung mới. Trên Unix, thao tác này dựa trên `renameat` với ngữ nghĩa nguyên tử; trên Windows, hiện thực có thể là xoá-rồi-đổi-tên nên không có cùng bảo đảm nguyên tử. Nguồn phải là tệp thường; nếu đích là thư mục hoặc symlink thì kết quả là `Err`. Một mẫu ghi an toàn thường dùng là ghi vào tệp tạm rồi thay thế: `fs.write(x + ".tmp", du_lieu)` sau đó `fs.replace(x + ".tmp", x)`.

Ba hàm xoá có ngữ nghĩa khác nhau: `fs.remove` xoá tệp; `fs.remove_dir` chỉ xoá thư mục rỗng; `fs.remove_all` xoá đệ quy (gốc phải là thư mục thật; symlink nằm bên trong bị xoá chính nó, không bị đi theo).

```python
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    let d = "vis-tmp-copy"
    fs.mkdir_all(d + "/sub")
    fs.write(d + "/a.txt", "abc")
    match fs.copy(d + "/a.txt", d + "/b.txt"):
        Ok(_): print("copy ok")
        Err(e): print("copy: " + e.message)
    match fs.copy(d + "/a.txt", d + "/b.txt"):
        Ok(_): print("copy lần 2 ok")
        Err(_): print("copy lần 2: Err")
    match fs.rename(d + "/b.txt", d + "/c.txt"):
        Ok(_): print("rename ok")
        Err(e): print("rename: " + e.message)
    match fs.remove_dir(d + "/sub"):
        Ok(_): print("remove_dir rỗng ok")
        Err(e): print("remove_dir: " + e.message)
    fs.mkdir_all(d + "/sub")
    fs.write(d + "/sub/x.txt", "x")
    match fs.remove_dir(d + "/sub"):
        Ok(_): print("remove_dir không rỗng ok")
        Err(_): print("remove_dir không rỗng: Err")
    match fs.remove(d + "/c.txt"):
        Ok(_): print("remove file ok")
        Err(e): print("remove: " + e.message)
    match fs.remove_all(d):
        Ok(_): print("dọn ok")
        Err(e): print(e.message)
```

## Luồng/stream và xử lý dữ liệu lớn

ViScript phân biệt rõ giữa các API đọc gom toàn bộ (eager) và các API đọc theo luồng (stream). Các hàm như `fs.read`, `fs.read_bytes`, `fs.read_raw` và `fs.read_lines` nạp dữ liệu vào bộ nhớ; đối với các hàm đọc này, kích thước tệp bị giới hạn ở mức 16 MiB (vượt ngưỡng dẫn đến `Err` hoặc trap tuỳ thao tác). Ngược lại, `fs.append` và `fs.write` không áp dụng cùng giới hạn đọc này.

Khi dữ liệu vượt ngưỡng đọc gom hoặc cần xử lý gia tăng, có thể dùng các API stream:

- `fs.read_lines_stream(path)` — trả `Result[stream[str], Error]`, đọc từng dòng một cách lười biếng.
- `csv.stream(path)` — trả `Result[stream[list[str]], Error]`, đọc CSV theo từng bản ghi.
- `json.decode_lines_stream(path)` — trả `Result[stream[Json], Error]`, đọc NDJSON từng dòng.

Các stream trên đọc theo dòng và không nạp toàn bộ tệp vào bộ nhớ; mỗi dòng có giới hạn 8 MiB (vượt giới hạn sẽ gây trap `VS0501` tại thời điểm kéo dòng). Việc gọi `.collect()` trên stream sẽ vật chất hoá toàn bộ dữ liệu vào bộ nhớ, vì vậy chỉ nên dùng khi khối lượng đã được kiểm soát.

Lựa chọn thực hành:

- Tệp nhỏ/đủ nhỏ: `fs.read`, `fs.read_lines`, `fs.read_json` cho mã đơn giản.
- Tệp dòng lớn: ưu tiên `fs.read_lines_stream`.
- CSV/NDJSON lớn: ưu tiên `csv.stream` hoặc `json.decode_lines_stream`.
- Kiểm kích thước trước khi đọc gom: dùng `fs.size`.

Thảo luận chi tiết hơn về mô hình bộ nhớ và mẫu xử lý lô xem tại [Xử lý dữ liệu lớn](xu-ly-du-lieu-lon.md).

### Nén/giải nén tệp và `defer` dọn tệp tạm (`v0.13.0`)

Từ `v0.13.0`, `use std/compress` cung cấp 4 hàm trên `bytes`
(`compress.gzip_encode`/`gzip_decode`, `compress.zlib_encode`/`zlib_decode`); từ `v0.20.0` thêm 2 hàm
DEFLATE thô RFC 1951 (`compress.deflate_encode`/`deflate_decode`, `ST-1493/VD-1064`); từ `v0.21.0` thêm 3 hàm
chọn mức nén `0..=9` (`compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`, `ST-1496/VD-1066`;
mức 6 khớp `*_encode`, ngoài `0..=9` ⇒ `Err(Error)` dữ liệu); gzip decode dùng
`MultiGzDecoder` (nhận nhiều member nối tiếp), trần giải nén **64 MiB** chống zip-bomb, dữ liệu hỏng/vượt
trần trả `Err(Error)` dữ liệu; ba định dạng gzip/zlib/deflate không tự nhận dạng chéo. Kết hợp với `fs.read_raw`/`fs.write_raw`:

```python
use std/bytes
use std/compress
use std/fs

fn main(goc: cap[Dir] @ p"." (write)):
    let tmp = "vis-tmp-gz.bin"
    defer fs.remove(tmp)
    let raw = bytes.from_str("xin chào")
    match compress.gzip_encode(raw):
        Ok(gz):
            match fs.write_raw(tmp, gz):
                Ok(_): print("đã nén")
                Err(e): print(e.message)
        Err(e): print(e.message)
```

`defer <expr>` (`ST-1370`) là từ khoá mềm đầu câu lệnh: chụp snapshot biến lúc gặp và chạy LIFO khi rời
phạm vi lexical (khối/thân hàm/cấp tệp) trên `return`/`break`/`continue`/`?`; từ `ST-1416` trap/`panic` cũng
chạy defer LIFO xuyên khối/hàm (giữ trap gốc, defer lỗi vẫn chạy tiếp defer còn lại); `Pending` chỉ treo nên
không chạy defer. `return`/`break`/`continue`/`?` trong biểu thức `defer` bị từ chối tĩnh `VS0412`. **Giới
hạn:** `defer` chỉ nhận một biểu thức; huỷ tác vụ ở frame purge sâu chưa gỡ defer.

## Trường hợp biên/giới hạn

- **Thiếu quyền `cap`**: chương trình có thể vượt qua `vis check` nhưng bị trap `VS0604` khi chạy. Với ví dụ tự chứa cần ghi trong cwd, khai báo `cap[Dir] @ p"." (write)`; chỉ dùng `--no-strict-caps` cho mục đích học tập.
- **Root chưa tồn tại**: nếu `cap[Dir] @ p"./data"` được khai báo nhưng thư mục `data/` chưa có, chương trình sẽ lỗi; cần tạo trước bằng `fs.mkdir_all` hoặc dùng một root đã tồn tại.
- **`copy`/`copy_all` không ghi đè**: khi đích đã tồn tại, kết quả là `Err`; cần xoá hoặc chọn đích khác.
- **`remove_dir` chỉ áp dụng cho thư mục rỗng**: nếu còn nội dung, thao tác trả `Err`; dùng `remove_all` khi cần xoá đệ quy.
- **Symlink**: `exists` trên liên kết gãy trả `false`; `walk` bỏ qua symlink; `modified` trên liên kết có thể trả `Err` tuỳ tình huống.
- **Đường dẫn tương đối phụ thuộc cwd**: cùng một đường dẫn tương đối có thể trỏ tới vị trí khác nhau khi chạy từ thư mục khác.
- **Định dạng JSON của `write_json`**: đầu ra là compact và không có newline cuối; không dùng `write_json` để ghi log dạng NDJSON theo từng dòng.
- **Ràng buộc của `write_lines`**: phần tử chứa `\n` hoặc `\r` bị từ chối để bảo toàn tính nhất quán số dòng.
- **`append` yêu cầu thư mục cha tồn tại**: thao tác không tự tạo cây thư mục trung gian.
- **Giới hạn đọc gom**: `fs.read`/`fs.read_bytes`/`fs.read_raw`/`fs.read_lines` có trần 16 MiB; mỗi dòng của API stream có trần 8 MiB.
- **Ngữ nghĩa `replace` phụ thuộc nền tảng**: nguyên tử trên Unix; trên Windows có thể không nguyên tử. Nguồn phải là tệp thường và đích không được là thư mục/symlink.

## Tham chiếu

### Bảng chọn nhanh

| Nhu cầu | API gợi ý |
|---|---|
| Ghép/chuẩn hoá đường dẫn | `path.join` / `path.normalize` / `path.relative` |
| Đọc/ghi toàn bộ tệp văn bản | `fs.read` / `fs.write` |
| Đọc/ghi theo dòng (gom) | `fs.read_lines` / `fs.write_lines` |
| Đọc theo dòng (stream) | `fs.read_lines_stream` |
| JSON | `fs.read_json` / `fs.write_json` |
| Dữ liệu nhị phân | `fs.read_raw` / `fs.write_raw` (khuyến nghị), `fs.read_bytes` / `fs.write_bytes` (di sản) |
| Liệt kê/duyệt | `fs.list` / `fs.walk` / `fs.glob` |
| Kiểm tra tồn tại/loại | `fs.exists` (bool), `fs.is_file` / `fs.is_dir` / `fs.is_symlink` |
| Sao chép/đổi tên/thay thế | `fs.copy` / `fs.copy_all` / `fs.rename` / `fs.replace` |
| Xoá | `fs.remove` (tệp), `fs.remove_dir` (thư mục rỗng), `fs.remove_all` (đệ quy) |

### Mục lục hàm `std/path` và `std/fs`

`std/path` là tập hàm chuỗi thuần, không chạm hệ thống. `std/fs` chạm hệ tệp và chịu sự kiểm soát của `cap[Dir]`/`cap[File]` dưới `strict-caps`.

| Nhóm | Hàm |
|---|---|
| `std/path` | `ancestors`, `basename`, `components`, `dirname`, `ext`, `is_absolute`, `is_relative`, `join`, `join_all`, `normalize`, `relative`, `stem`, `strip_prefix`, `with_extension`, `with_file_name`, `with_stem` |
| `fs` — đọc/ghi | `read`, `read_lines`, `read_lines_stream`, `read_bytes`, `read_raw`, `read_json`, `write`, `append`, `write_lines`, `write_bytes`, `write_raw`, `write_json` |
| `fs` — kiểm tra/siêu dữ liệu | `exists`, `size`, `modified`, `is_file`, `is_dir`, `is_symlink` |
| `fs` — thư mục/liệt kê | `list`, `walk`, `glob`, `mkdir`, `mkdir_all`, `current_dir` |
| `fs` — di chuyển/xoá/liên kết | `copy`, `copy_all`, `rename`, `replace`, `remove`, `remove_dir`, `remove_all`, `read_link`, `canonicalize` |

Ghi chú: các hàm tệp tạm (`temp_dir`, `temp_file`) cũng thuộc `std/fs` trong v0.13.0; xem [Thư viện chuẩn](thu-vien-chuan.md) để tra cứu chữ ký và điều kiện quyền chi tiết. Bài toán xử lý dữ liệu lớn nên tham chiếu thêm [Xử lý dữ liệu lớn](xu-ly-du-lieu-lon.md).

Từ `v0.12.0`, giá trị `path` nhận method sugar của `std/path` (`ST-1300`/`VD-952`):
`p.basename()`, `p.dirname()`, `p.ext()`, `p.normalize()`, `p.join("b")`, `p.with_extension("md")`…
tương đương `path.basename(p)`, `path.normalize(p)`, ... và nhận `str`/`path` ở đối số phụ.
