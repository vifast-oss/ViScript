<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý cấu hình thực hành

Ba định dạng cấu hình thường dùng: **TOML** (có kiểu, bảng lồng, mảng bảng), **INI** (phẳng
`section.key`, mọi giá trị là `str`), **dotenv** (`env.parse` cho nội dung `.env`). Trang này
chốt đọc/ghép/ghi cấu hình trong bộ nhớ; đọc tệp thật dùng `fs.read` + `cap[Dir]`.

## 1. Chọn định dạng

| Nhu cầu | Dùng | Kiểu trả |
|---|---|---|
| Cấu hình có kiểu, bảng lồng | `toml.decode`/`encode` | `Json` (root `Obj`) |
| File cấu hình phẳng kiểu cũ | `ini.parse`/`encode` | `map[str, str]` |
| Nội dung `.env` | `env.parse` | `map[str, str]` |
| Đọc tệp thật | `fs.read` + `toml.decode`/`ini.parse` | cần `cap[Dir]` |
| Biến môi trường tiến trình | `env.get_or`/`env.require` | `str`/`Result` |

`toml.decode` / `ini.parse` / `env.parse` đều trả `Result`; lỗi cú pháp là `Err` dữ liệu, không
trap. `toml.encode` chỉ nhận root `Obj` (không `Null`, không date/time).

## 2. Đọc TOML và giá trị mặc định

Dùng `json.get_path_str/int/bool/float` (trả `Option`) rồi `??` cho mặc định. Thiếu khoá **không
phải lỗi** — đó là chỗ đặt mặc định.

```python
use std/toml
use std/json

fn main():
    let cfg = match toml.decode("[server]\nhost = \"127.0.0.1\"\nport = 8080\n"):
        Ok(v): v
        Err(e): panic(e.message)
    print(json.get_path_str(cfg, "server.host") ?? "?")
    print(json.get_path_int(cfg, "server.port") ?? 0)
    print(json.get_path_int(cfg, "server.timeout") ?? 30)
```

## 3. Ghép cấu hình: `json.merge_patch`

`json.merge_patch(gốc, patch)` theo RFC 7386: khoá lồng được ghép, `Null` trong patch **xoá**
khoá. Tiện cho file mặc định + file ghi đè theo môi trường.

```python
use std/toml
use std/json

fn main():
    let goc = match toml.decode("[server]\nhost = \"127.0.0.1\"\nport = 8080\n"):
        Ok(v): v
        Err(e): panic(e.message)
    let patch = match json.decode(r"""{"server":{"port":9090}}"""):
        Ok(v): v
        Err(e): panic(e.message)
    let hop = json.merge_patch(goc, patch)
    print(json.get_path_str(hop, "server.host") ?? "?")
    print(json.get_path_int(hop, "server.port") ?? 0)
```

## 4. INI round-trip

`ini.parse` trả map phẳng `"section.key"`; trùng khoá thì **last-wins** (ngược TOML). Comment
`;`/`#` chỉ tính sau khoảng trắng (URL có `#` vẫn giữ). `ini.encode` sắp khoá tất định — tốt cho
file cấu hình ổn định trong git.

```python
use std/ini
use std/map

fn main():
    let goc = {"app.ten": "demo", "app.muc": "info"}
    let s = match ini.encode(goc):
        Ok(v): v
        Err(e): panic(e.message)
    print(s)
    let doc_lai = match ini.parse(s):
        Ok(v): v
        Err(e): panic(e.message)
    print(map.get_or(doc_lai, "app.ten", "?"))
```

## 5. Ưu tiên: env > file > mặc định

Không có precedence dựng sẵn — chương trình tự chọn. Mẫu: đọc file, rồi biến môi trường ghi
đè, cuối cùng mới tới mặc định. `A=` là **rỗng**, khác "thiếu" (kiểm bằng `map.contains_key`).

```python
use std/env
use std/map

fn main():
    let tu_file = {"APP_MUC": "info"}
    let tu_env = match env.parse("APP_MUC=debug\n"):
        Ok(v): v
        Err(e): panic(e.message)
    let muc = map.get_or(tu_env, "APP_MUC", map.get_or(tu_file, "APP_MUC", "warn"))
    print(muc)
    let rong = match env.parse("A=\n"):
        Ok(v): v
        Err(e): panic(e.message)
    print(map.get_or(rong, "A", "thiếu"))
    print(map.contains_key(rong, "A"))
```

## 6. Validate và báo lỗi

`toml.decode` bắt lỗi cú pháp (trùng khoá, trùng bảng, date/time chưa hỗ trợ, số `0` đứng đầu…).
Sau khi decode, kiểm kiểu bằng `get_path_*`/`json.as_*`; thiếu/sai kiểu thì dùng mặc định hoặc
báo `Err` có ngữ cảnh.

```python
use std/toml
use std/json

fn main():
    match toml.decode("a = 1\na = 2\n"):
        Ok(_): print("trùng khoá: lạ")
        Err(e): print("trùng khoá: Err")
    let cfg = match toml.decode("port = \"8080\"\n"):
        Ok(v): v
        Err(e): panic(e.message)
    print(json.get_path_int(cfg, "port") ?? -1)
    let j = match json.decode(r"""{"a":1}"""):
        Ok(v): v
        Err(e): panic(e.message)
    match toml.encode(j):
        Ok(s): print(s)
        Err(e): print(e.message)
```

### 6.1 Mã lỗi cấu hình + thông điệp theo ngôn ngữ

Giữ **mã lỗi ổn định** (`E_PORT`, `E_DB`…) trong `Result[_, str]`, chỉ dịch **câu hiển thị** —
đổi ngôn ngữ không đổi mã, nên test/script vẫn bắt được lỗi:

```python
fn thong_diep(ma: str, ngon_ngu: str) -> str:
    match ma:
        "E_PORT":
            if ngon_ngu == "en":
                "server.port must be an integer"
            elif ngon_ngu == "ja":
                "server.port は整数である必要があります"
            else:
                "server.port phải là số nguyên"
        _:
            if ngon_ngu == "en":
                "invalid configuration ({ma})"
            else:
                "cấu hình không hợp lệ ({ma})"

fn main():
    for ngon_ngu in ["vi", "en", "ja"]:
        print(thong_diep("E_PORT", ngon_ngu))
```

Quy tắc: **không dịch chuỗi đã ghép** (tên khoá, số dòng, giá trị) — dịch **mẫu câu có tham số**;
mã lỗi **không** phụ thuộc locale. Chẩn đoán của trình biên dịch (`VSxxxx`) là hợp đồng riêng:
tra bằng `vis explain VS0412 --lang en|ja|zh|ko` — xem [`xu-ly-loi.md`](xu-ly-loi.md) §8 và
[`chan-doan-da-ngu.md`](chan-doan-da-ngu.md).

## 7. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Cấu hình có kiểu | `toml.decode` + `json.get_path_*` |
| Ghi đè theo môi trường | `json.merge_patch` |
| File `.ini` phẳng | `ini.parse`/`ini.encode` |
| Nội dung `.env` | `env.parse` |
| Biến môi trường thật | `env.get_or`/`env.require` |
| Đọc/ghi tệp | `fs.read`/`fs.write` + `cap[Dir]` |

Bẫy thường gặp:

- **TOML không có date/time** (báo lỗi), `Null` không encode được, root encode phải `Obj`.
- **Trùng khoá TOML là lỗi**, còn **INI/env trùng khoá là last-wins** — ngược nhau.
- **TOML có kiểu**, INI/env chỉ `str`: `"8080"` khác `8080`; validate bằng `get_path_int`.
- **`nan`/`inf` TOML hợp lệ** nhưng `get_path_float` có thể `None` — đừng dùng cho tiền.
- **`A=` là rỗng**, khác thiếu; precedence env > file > mặc định do bạn viết.
- **`env.parse` chỉ đọc chuỗi**, không đọc môi trường tiến trình; dùng `env.get/require` cho
  biến thật (cần host).
- **Đọc tệp cần `cap[Dir]`** và `fs.read` lỗi UTF-8 ⇒ `Err`; đừng lẫn với `env.parse`.
- **`vis.toml` của dự án** là manifest của `vis pkg`, không phải `std.toml` — xem
  [`xu-ly-du-an.md`](xu-ly-du-an.md). Riêng `[diagnostics] lang = "vi"|"en"|"ja"|"zh"|"ko"` chọn ngôn ngữ
  `cause`/`fix` của `vis check --with-help` và `vis explain` (CLI/env thắng; ST-792/ST-796).
