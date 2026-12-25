# Xử lý JSON trong ViScript

## Mục tiêu

Tài liệu này trình bày cách sử dụng mô-đun `std/json` trong ViScript v0.31.0 để thực hiện các tác vụ thường gặp: giải mã và mã hoá dữ liệu JSON, truy xuất và cập nhật giá trị theo đường dẫn, xử lý dòng JSON (NDJSON), cũng như nhận biết các trường hợp biên và giới hạn ngữ nghĩa cần lưu ý.

## Phạm vi

Nội dung tập trung vào API của `std/json` trong thư viện chuẩn ViScript v0.31.0, bao gồm:

- giải mã/mã hoá JSON và NDJSON;
- truy xuất giá trị theo dot-path và JSON Pointer (RFC 6901);
- cập nhật/xoá giá trị theo dot-path và JSON Pointer;
- gộp đối tượng theo JSON Merge Patch (RFC 7386);
- ánh xạ giữa kiểu người dùng và `Json` thông qua `derives Json`.

Tài liệu cũng đề cập ngắn gọn đến module `std/http` (hàm `http.get_json`) như một cách nạp JSON từ nguồn HTTP. Danh sách chữ ký đầy đủ của mô-đun được trình bày tại [thu-vien-chuan.md](thu-vien-chuan.md) §4.3; các ví dụ chạy được có tại [`json-duong-dan.vis`](../../web/server/static/content/examples/json-duong-dan.vis) và [`json-sua.vis`](../../web/server/static/content/examples/json-sua.vis).

## Khái niệm và kiểu dữ liệu JSON

`std/json` biểu diễn giá trị JSON bằng kiểu liệt kê `Json`. Các biến thể tương ứng với các kiểu dữ liệu JSON chuẩn và được khởi tạo trực tiếp bằng constructor của enum:

- `Json.Null()` — giá trị rỗng (`null`);
- `Json.Bool(true|false)` — giá trị logic;
- `Json.Num(...)` — số (số nguyên hoặc số thực);
- `Json.Str("...")` — chuỗi;
- `Json.Arr([...])` — mảng các giá trị `Json`;
- `Json.Obj({"k": ...})` — đối tượng ánh xạ khoá chuỗi sang giá trị `Json`.

Các thao tác có thể thất bại theo ngữ nghĩa dữ liệu (ví dụ: cú pháp JSON không hợp lệ, đường dẫn không hợp lệ) được mô hình hoá bằng `Result[..., Error]`. Các thao tác truy vấn có thể không tìm thấy giá trị hoặc gặp sai kiểu được biểu diễn bằng kiểu tuỳ chọn (`Json?`/`Some`/`None`), giúp người dùng xử lý tường minh mà không dựa vào ngoại lệ ngầm.

### Ánh xạ kiểu ViScript và JSON (`derives Json`)

Khi một `type` hoặc `enum` được khai báo với `derives Json`, trình biên dịch sinh hai phương thức:

- `.to_json()` — chuyển giá trị ViScript thành `Json` (trap nếu giá trị không chuyển được);
- `.from_json(j) -> Result[T, Error]` — khôi phục giá trị từ `Json`.

Khoá đối tượng được xử lý như chuỗi `str` thô, tương thích với `json.decode`, `json.encode`, `get_path`, `set_path`. Đối với `map` lồng, khoá phải thuộc các kiểu `str`/`path`/`char`; dùng khoá số sẽ gây trap. Kiểu generic có `derives Json` được hỗ trợ theo từng thể hiện cụ thể (ví dụ `Box[int]`, `Pair[int, str]`); khi có nhiều thể hiện, nên gọi tường minh dạng `Box.from_json[int](../j)`. Kiểu generic đệ quy vẫn bị từ chối khi khởi tạo thể hiện vì descriptor JSON hữu hạn không biểu diễn được chu trình.

```python
use std/json

type CauHinh derives Json:
    port: int
    host: str

fn main():
    let c = CauHinh(port: 8080, host: "127.0.0.1")
    let j = c.to_json()
    match json.encode(j):
        Ok(s): print(s)
        Err(e): print(e.message)
    match CauHinh.from_json(j):
        Ok(v): print("{v.host}:{v.port}")
        Err(e): print("lỗi: " + e.message)
```

## Thao tác cơ bản (decode/encode)

### Giải mã và mã hoá

`json.decode` nhận một chuỗi JSON strict và trả về `Result[Json, Error]`. Lỗi cú pháp được trả về dưới dạng `Err` (dữ liệu), không gây trap. `json.encode` sinh chuỗi JSON dạng compact; `json.encode_pretty` sinh chuỗi có thụt dòng để thuận tiện cho quan sát.

```python
use std/json

fn main():
    let v = match json.decode(r"""{"ten":"An","diem":[8,9]}"""):
        Ok(v): v
        Err(e): panic(e.message)
    match json.encode(v):
        Ok(s): print(s)
        Err(e): print("lỗi: " + e.message)
    match json.encode_pretty(v):
        Ok(s): print(s)
        Err(e): print("lỗi: " + e.message)
```

### Gộp đối tượng bằng JSON Merge Patch

`json.merge_patch(gốc, patch)` áp dụng quy tắc RFC 7386: khi cả hai phía là đối tượng thì gộp đệ quy; nếu một khoá trong `patch` có giá trị `Null` thì khoá đó bị xoá khỏi kết quả; các trường hợp còn lại thay thế giá trị. Cách này phù hợp để áp lớp cấu hình phủ (overlay) lên cấu hình mặc định.

```python
use std/json

fn main():
    let goc = match json.decode(r"""{"a":1,"giu":true}"""):
        Ok(v): v
        Err(e): panic(e.message)
    let patch = match json.decode(r"""{"a":2,"giu":null}"""):
        Ok(v): v
        Err(e): panic(e.message)
    match json.encode(json.merge_patch(goc, patch)):
        Ok(s): print(s)
        Err(e): print("lỗi: " + e.message)
```

Lưu ý: `merge_patch` coi `Null` trong patch là tín hiệu xoá khoá; ngược lại, `set_path`/`set_pointer` gán `Null` như một giá trị thực sự.

### Đọc JSON từ HTTP

`http.get_json(url)` (sau `use std/http`) kết hợp `http.get` và `json.decode`: chỉ phản hồi 2xx mới được giải mã; lỗi mạng, lỗi HTTP hoặc lỗi JSON đều trả về `Err(Error)`. Thời hạn mặc định là 5000 ms; khi cần điều chỉnh, sử dụng `http.get_json_timeout(url, ms)`.

```python
use std/http
use std/json

fn main():
    match http.get_json("https://example.com/data.json"):
        Ok(v):
            match json.get_path_str(v, "ten"):
                Some(ten): print("ten: " + ten)
                None: print("ten: ?")
        Err(e): print("lỗi: " + e.message)
```

## Truy cập/sửa đổi theo đường dẫn và JSON Pointer

### Truy cập theo dot-path

`json.get_path(v, "a.b.0")` truy xuất giá trị theo dot-path và trả về `Json?`. Các hàm typed như `get_path_int`, `get_path_float`, `get_path_bool`, `get_path_str`, `get_path_list`, `get_path_map` gộp hai tình huống "thiếu khoá" và "sai kiểu" thành `None`, do đó giảm nhu cầu lồng nhiều phép `match`.

```python
use std/json

fn main():
    let v = match json.decode(r"""{"server":{"port":8080},"bat":true}"""):
        Ok(v): v
        Err(e): panic(e.message)
    match json.get_path_int(v, "server.port"):
        Some(n): print("port: {n}")
        None: print("port: ?")
    match json.get_path_bool(v, "bat"):
        Some(b): print("bật: {b}")
        None: print("bật: ?")
```

### Cập nhật và xoá theo dot-path

`json.set_path` và `json.remove_path` trả về một cây JSON mới; giá trị gốc không bị thay đổi (tính bất biến của dữ liệu đầu vào). Dot-path dùng dấu chấm làm dấu phân cách, vì vậy không phù hợp với khoá chứa ký tự dấu chấm. `set_path` chỉ tự tạo các đối tượng trung gian (`Obj`); đối với mảng (`Arr`), chỉ mục chỉ được thay thế khi nhỏ hơn độ dài hiện có. Ngoài ra, `set_path` có thể gán `Null` như một giá trị hợp lệ.

```python
use std/json

fn enc(j: Json) -> str:
    match json.encode(j):
        Ok(s): s
        Err(e): "lỗi: " + e.message

fn main():
    let v = match json.decode(r"""{"server":{"port":8080}}"""):
        Ok(v): v
        Err(e): panic(e.message)
    let moi = match json.set_path(v, "server.port", Json.Num(9090)):
        Ok(j): j
        Err(e): panic(e.message)
    let xoa = match json.remove_path(moi, "server.port"):
        Ok(j): j
        Err(e): panic(e.message)
    print(enc(v))
    print(enc(moi))
    print(enc(xoa))
```

### JSON Pointer cho khoá có ký tự đặc biệt

Khi khoá chứa dấu chấm, dấu gạch chéo hoặc ký tự `~`, nên dùng JSON Pointer (RFC 6901) với `json.set_pointer`/`json.remove_pointer` (và các hàm đọc `pointer*`). Mỗi đoạn của pointer là một khoá nguyên vẹn: `/a.b` chỉ khoá `"a.b"` ở gốc, trong khi `/server/host` chỉ trường `host` lồng trong `server`. Quy tắc escape trong mỗi đoạn: `~1` biểu diễn `/`, `~0` biểu diễn `~`. Token `-` (append vào cuối mảng) không được hỗ trợ và trả về `Err`.

```python
use std/json

fn main():
    let v = match json.decode(r"""{"server":{"host":"127.0.0.1","port":8080},"a.b":1}"""):
        Ok(v): v
        Err(e): panic(e.message)
    let v2 = match json.set_pointer(v, "/a.b", Json.Num(7)):
        Ok(j): j
        Err(e): panic(e.message)
    let v3 = match json.remove_pointer(v2, "/server/host"):
        Ok(j): j
        Err(e): panic(e.message)
    match json.encode(v3):
        Ok(s): print(s)
        Err(e): print("lỗi: " + e.message)
```

## NDJSON và ghi tệp

NDJSON (Newline Delimited JSON) là định dạng trong đó mỗi dòng là một giá trị JSON độc lập. `json.decode_lines` giải mã nhiều dòng, bỏ qua dòng trắng nhưng vẫn đếm theo dòng vật lý khi báo lỗi. Nếu một dòng lỗi, toàn bộ kết quả là `Err` (hành vi all-or-nothing). `json.encode_lines` thực hiện chiều ngược lại và không thêm ký tự xuống dòng ở cuối.

```python
use std/json

fn main():
    let text = r"""{"a":1}

{"a":2}
"""
    match json.decode_lines(text):
        Ok(xs): print("so dong: {xs.len()}")
        Err(e): print("lỗi: " + e.message)
    let lai = match json.decode(r"""["x",2]"""):
        Ok(v): v
        Err(e): panic(e.message)
    match json.encode_lines([lai]):
        Ok(s): print(s)
        Err(e): print("lỗi: " + e.message)
```

Chuỗi kết quả từ `json.encode` hoặc `json.encode_lines` có thể được ghi ra tệp thông qua mô-đun `std/fs` của thư viện chuẩn, tuỳ theo nhu cầu của chương trình.

## Trường hợp biên/giới hạn

Các hành vi sau cần được xem là quy ước ngữ nghĩa của API và nên được kiểm thử rõ ràng trong mã gọi:

| Tình huống | Hành vi |
|---|---|
| `set_path(v, "", x)` | Thay thế giá trị gốc bằng `x`. |
| `remove_path(v, "")` | Trả về `Err`. |
| `arr.<len>` (chỉ số bằng độ dài mảng) | `Err` (không hỗ trợ append). |
| Đi xuyên qua scalar hoặc `Null` khi truy cập/cập nhật đường dẫn | `Err`. |
| `json.encode` với `NaN` hoặc `±inf` | Bị từ chối (`Err`). |
| `decode`/`get_path`/`pointer` với dữ liệu thiếu hoặc sai kiểu | Trả `Err`/`None` theo kiểu trả về của hàm, không trap. |
| `merge_patch` khi patch chứa `Null` | Xoá khoá tương ứng. |
| `set_path`/`set_pointer` với giá trị `Null` | Gán `Null` như giá trị thật. |
| Token `-` trong JSON Pointer | Không hỗ trợ, trả `Err`. |

Bảng chọn nhanh theo mục đích sử dụng:

| Mục đích | Hàm khuyến nghị | Ghi chú |
|---|---|---|
| Đọc theo khoá lồng | `get_path` / `get_path_*` | Thiếu khoá hoặc sai kiểu trả `None`. |
| Sửa/xoá khoá thông thường | `set_path` / `remove_path` | Dot-path; trả về cây mới. |
| Sửa/xoá khoá chứa `.`, `/`, `~` | `set_pointer` / `remove_pointer` | RFC 6901; `-` trả `Err`. |
| Áp lớp phủ cấu hình | `merge_patch` | `Null` trong patch nghĩa là xoá khoá. |
| Nhiều bản ghi, mỗi dòng một JSON | `decode_lines` / `encode_lines` | NDJSON; lỗi một dòng làm lỗi toàn bộ. |

## Tham chiếu

- Danh sách hàm `std/json` (30 hàm):
  - Mã hoá/giải mã: `encode`, `encode_pretty`, `encode_lines`, `decode`, `decode_lines`, `decode_lines_stream`.
  - Bóc kiểu từ `Json`: `as_int`, `as_float`, `as_bool`, `as_str`, `as_list`, `as_map`, `is_null`.
  - Dot-path (đọc): `get_path`, `get_path_int`, `get_path_float`, `get_path_bool`, `get_path_str`, `get_path_list`, `get_path_map`.
  - Dot-path (ghi/xoá): `set_path`, `remove_path`.
  - JSON Pointer (đọc): `pointer`, `pointer_int`, `pointer_float`, `pointer_bool`, `pointer_str`.
  - JSON Pointer (ghi/xoá): `set_pointer`, `remove_pointer`.
  - Gộp: `merge_patch`.
- Tài liệu liên quan trong kho tài liệu:
  - [thu-vien-chuan.md](thu-vien-chuan.md) (§4.3 — chữ ký chi tiết `std/json`)
  - [huong-dan-api-validate.md](huong-dan-api-validate.md) (kiểm hợp lệ payload và lỗi theo trường)
  - [han-che-ngon-ngu.md](han-che-ngon-ngu.md)
  - [getting-started.md](guide/getting-started.md)
- Ví dụ chạy được:
  - [`json-duong-dan.vis`](../../web/server/static/content/examples/json-duong-dan.vis)
  - [`json-sua.vis`](../../web/server/static/content/examples/json-sua.vis)

Ghi chú về ngữ nghĩa: `encode` là phép mã hoá nghiêm ngặt (từ chối `NaN`/`±inf`; các giá trị không biểu diễn JSON như `chan`/`stream`/`task` cho `Err`, còn `cap` được mã hoá thành `null`). `decode` trả về `Json` và cần được bóc kiểu bằng các hàm `as_*` hoặc truy vấn theo đường dẫn. Các thao tác `get_path`/`pointer` không thực hiện append phần tử mảng.
