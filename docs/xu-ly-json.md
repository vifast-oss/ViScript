# Xử lý JSON — đọc, sửa, ghi

Validate payload + lỗi theo trường: [`huong-dan-api-validate.md`](huong-dan-api-validate.md).

**Mục tiêu:** dùng `std.json` đúng cách cho bốn việc thường gặp — đọc cấu hình, đọc theo
đường dẫn, sửa theo đường dẫn, và ghi/đọc NDJSON — kèm các bẫy hay gặp.

Danh sách chữ ký đầy đủ ở [`thu-vien-chuan.md`](thu-vien-chuan.md) §4.3; ví dụ chạy được ở
[`../web/server/static/content/examples/json-duong-dan.vis`](../web/server/static/content/examples/json-duong-dan.vis) và
[`../web/server/static/content/examples/json-sua.vis`](../web/server/static/content/examples/json-sua.vis).

## 1. Đọc và ghi

`json.decode` nhận **một chuỗi JSON strict** và trả `Result[Json, Error]`; `json.encode`
ngược lại (compact), `json.encode_pretty` thụt dòng. Lỗi cú pháp là `Err` dữ liệu — không trap.
Tạo `Json` trực tiếp bằng constructor của enum: `Json.Num(9090)` (int hoặc float),
`Json.Str("x")`, `Json.Bool(true)`, `Json.Null()`, `Json.Arr([...])`, `Json.Obj({"k": …})`.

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

## 2. Đọc theo đường dẫn

`json.get_path(v, "a.b.0")` trả `Json?` (dot-path); các bản typed gộp “thiếu khoá” và
“sai kiểu” thành `None`, nên không cần lồng `match` hai lớp.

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

## 3. Sửa theo dot-path

`json.set_path`/`json.remove_path` trả **cây mới**, không sửa giá trị gốc. Dot-path dùng dấu
chấm làm dấu phân cách nên **không** dùng được cho khoá chứa dấu chấm (xem mục 4).
`set_path` chỉ tạo `Obj` trung gian, `Arr` chỉ thay khi chỉ số `< len`, và `Null` được **đặt**
thật (khác `merge_patch`).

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

## 4. Khoá chứa dấu chấm: JSON Pointer

`json.set_pointer`/`json.remove_pointer` nhận **JSON Pointer** RFC 6901: mỗi đoạn là một
khoá, nên `/a.b` là khoá `"a.b"` ở gốc, còn `/server/host` mới là `host` lồng trong `server`.
Trong đoạn, `/` viết `~1`, `~` viết `~0`. `-` (append) **không** hỗ trợ — trả `Err`.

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

## 5. Gộp cấu hình: `merge_patch`

`json.merge_patch(gốc, patch)` theo RFC 7386: `Obj` gộp đệ quy, `Null` trong patch **xoá**
khoá, còn lại thay thế. Đây là cách gọn để áp “lớp phủ” cấu hình mặc định.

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

## 6. NDJSON — mỗi dòng một JSON

`json.decode_lines` bỏ dòng trắng nhưng vẫn đếm **dòng vật lý** khi báo lỗi, và lỗi một dòng
là `Err` toàn bộ. `json.encode_lines` làm chiều ngược, không thêm newline cuối.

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

## 7. JSON từ HTTP

`http.get_json(url)` ghép `http.get` + `json.decode`: **chỉ 2xx** mới decode, lỗi HTTP/mạng/JSON
đều là `Err(Error)` dữ liệu. Mặc định 5000 ms; cần hạn riêng dùng `http.get_json_timeout(url, ms)`.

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

## 8. Record/enum ↔ Json: `derives Json`

Thêm `derives Json` vào `type`/`enum` để sinh `.to_json()` (chuyển giá trị, trap nếu không
chuyển được) và `.from_json(j) -> Result[T, Error]`. Khoá object là `str` trần giống
`json.decode`, nên `json.encode`/`get_path`/`set_path` dùng được ngay. `map` lồng phải có khoá
`str`/`path`/`char` (khoá số ⇒ trap). `type[T]`/`enum[T]` generic `derives Json` được hỗ trợ
theo từng instantiation (`Box[int]`, `Pair[int, str]`); gọi tĩnh `Box.from_json[int](j)` khi
có nhiều instantiation. Kiểu generic **đệ quy** vẫn bị từ chối khi instantiate (descriptor JSON
hữu hạn không biểu diễn chu trình).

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

## 9. Chọn nhanh & bẫy thường gặp

| Việc | Dùng | Ghi nhớ |
|---|---|---|
| Đọc theo khoá lồng | `get_path` / `get_path_*` | thiếu/sai kiểu ⇒ `None` |
| Sửa/xoá khoá thường | `set_path` / `remove_path` | dot-path; trả cây mới |
| Sửa/xoá khoá chứa `.`/`/`/`~` | `set_pointer` / `remove_pointer` | RFC 6901; `-` ⇒ `Err` |
| Áp lớp phủ cấu hình | `merge_patch` | `Null` trong patch = xoá khoá |
| Nhiều bản ghi mỗi dòng | `decode_lines` / `encode_lines` | NDJSON; all-or-nothing |

Bẫy: `set_path(v, "", x)` thay **gốc**; `remove_path(v, "")` là `Err`; `arr.<len>` là `Err`
(không append); đi xuyên qua scalar/`Null` là `Err`; `json.encode` từ chối `NaN`/`±inf`.

Xem thêm: [`han-che-ngon-ngu.md`](han-che-ngon-ngu.md),
[`getting-started.md`](getting-started.md).

## 10. Mục lục 29 hàm `std.json`

| Việc | Hàm |
|---|---|
| Mã hoá/giải mã | `encode` `encode_pretty` `encode_lines` `decode` `decode_lines` |
| Bóc kiểu từ `Json` | `as_int` `as_float` `as_bool` `as_str` `as_list` `as_map` `is_null` |
| Dot-path — đọc | `get_path` `get_path_int` `get_path_float` `get_path_bool` `get_path_str` `get_path_list` `get_path_map` |
| Dot-path — ghi/xoá | `set_path` `remove_path` |
| JSON Pointer — đọc | `pointer` `pointer_int` `pointer_float` `pointer_bool` `pointer_str` |
| JSON Pointer — ghi/xoá | `set_pointer` `remove_pointer` |
| Gộp | `merge_patch` |

Nhắc nhanh: `encode` **nghiêm** (từ chối `NaN`/`±inf`; `chan`/`stream`/`task` ⇒ `Err`, `cap`
thành `null`); `decode` trả `Json` phải bóc bằng `as_*`; `get_path`/`pointer` không append mảng.
Chi tiết ở §1–§9.
