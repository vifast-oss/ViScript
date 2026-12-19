<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý cấu hình trong ViScript

## Mục tiêu

Tài liệu này trình bày cách biểu diễn, đọc, ghép và kiểm tra dữ liệu cấu hình trong chương trình ViScript phiên bản 0.12.0. Trọng tâm là các thao tác trên cấu hình trong bộ nhớ bằng mô-đun thư viện chuẩn, cùng các quy ước cần tuân thủ để kết quả xử lý có thể dự đoán được.

## Phạm vi

Tài liệu bao gồm ba định dạng thường gặp: TOML, INI và nội dung dạng `.env`. Nội dung tập trung vào:

- giải mã và mã hóa dữ liệu cấu hình bằng `std/toml`, `std/ini`, `std/env`;
- truy xuất giá trị và áp dụng giá trị mặc định bằng `std/json`, `std/map`;
- ghép cấu hình theo lớp bằng `json.merge_patch`;
- kiểm tra tính hợp lệ và cách báo lỗi có cấu trúc.

Tài liệu không mô tả đầy đủ mọi API của từng mô-đun. Đối với cấu hình đọc từ tệp, ví dụ chỉ nêu nguyên tắc: đọc nội dung bằng `fs.read` (cần `cap[Dir]`) rồi giải mã bằng bộ giải mã tương ứng. Tệp `vis.toml` của dự án là tệp khai báo của công cụ quản lý gói, không phải đối tượng xử lý của `std/toml` trong ngữ cảnh hướng dẫn này.

## Nguồn cấu hình và định dạng

Ba nguồn/định dạng được xem xét có đặc tính khác nhau. Việc lựa chọn định dạng cần dựa trên cấu trúc dữ liệu, yêu cầu kiểu và quy tắc ghi đè.

| Nhu cầu | Công cụ khuyến nghị | Kiểu kết quả |
|---|---|---|
| Cấu hình có kiểu, có bảng lồng hoặc mảng bảng | `toml.decode` / `toml.encode` | `Json` (gốc là đối tượng) |
| Tệp cấu hình phẳng theo cặp `section.key` | `ini.parse` / `ini.encode` | `map[str, str]` |
| Nội dung văn bản theo cú pháp `.env` | `env.parse` | `map[str, str]` |
| Biến môi trường của tiến trình | `env.get_or` / `env.require` | `str` hoặc `Result` |
| Dữ liệu cấu hình lưu trên tệp | `fs.read` kết hợp bộ giải mã phù hợp | phụ thuộc bộ giải mã, cần `cap[Dir]` |

Các hàm `toml.decode`, `ini.parse` và `env.parse` đều trả về `Result`. Lỗi cú pháp được biểu diễn bằng giá trị `Err` (dữ liệu), không làm chương trình dừng đột ngột. Với TOML, `toml.encode` chỉ chấp nhận giá trị gốc là đối tượng; `Null` không được hỗ trợ để mã hóa; trên `main` (`0.13.0` chưa phát hành, `ST-1375`), chuỗi offset date-time RFC 3339 hợp lệ được mã hoá thành date-time không quote, còn local date/time/local date-time chưa được hỗ trợ.

## Đọc/ghép/ưu tiên cấu hình

### Đọc cấu hình TOML và áp dụng mặc định

Sau khi giải mã TOML, kết quả là một giá trị `Json`. Có thể truy xuất trường lồng nhau bằng các hàm `json.get_path_str`, `json.get_path_int`, `json.get_path_bool`, `json.get_path_float`. Các hàm này trả về `Option`: khi khóa không tồn tại hoặc kiểu không phù hợp, kết quả là `None`. Do đó, việc thiếu khóa nên được xử lý như trường hợp cần giá trị mặc định, thường bằng toán tử `??`.

### Ghép cấu hình theo lớp

Hàm `json.merge_patch(gốc, patch)` thực hiện ghép theo quy ước tương thích RFC 7386. Các khóa lồng nhau được ghép đệ quy; nếu một khóa trong bản vá có giá trị `Null`, khóa tương ứng ở cấu hình gốc bị loại bỏ. Cơ chế này phù hợp cho mô hình "cấu hình mặc định + cấu hình ghi đè theo môi trường".

### Biểu diễn phẳng bằng INI

Hàm `ini.parse` trả về ánh xạ phẳng kiểu `map[str, str]` với khóa có dạng `"section.key"`. Khi gặp khóa trùng, giá trị xuất hiện sau sẽ thắng (last-wins). Ký tự `;` và `#` chỉ được xem là bắt đầu chú thích khi đứng sau khoảng trắng, vì vậy các giá trị như URL chứa `#` vẫn được giữ nguyên. Hàm `ini.encode` sắp xếp khóa theo thứ tự tất định, thuận lợi cho việc lưu tệp cấu hình ổn định trong hệ thống quản lý phiên bản.

### Thứ tự ưu tiên cấu hình

Thư viện chuẩn không cung cấp cơ chế ưu tiên dựng sẵn. Chương trình cần tự quy định thứ tự áp dụng. Một quy ước phổ biến là: biến môi trường ghi đè tệp cấu hình, và tệp cấu hình ghi đè giá trị mặc định. Khi dùng `env.parse`, cần phân biệt khóa có giá trị rỗng (`A=`) với khóa hoàn toàn vắng mặt; có thể dùng `map.contains_key` để kiểm tra sự hiện diện của khóa.

## Ví dụ thực hành

### 1. Đọc TOML và lấy giá trị mặc định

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

Ví dụ trên minh họa cách dùng `Option` kết hợp `??`: khi `server.timeout` không tồn tại, chương trình nhận giá trị mặc định `30`.

### 2. Ghép cấu hình bằng `json.merge_patch`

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

Kết quả mong đợi là `host` được giữ nguyên từ cấu hình gốc, còn `port` được thay bởi giá trị trong bản vá.

### 3. Ghi và đọc lại INI (round-trip)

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

Ví dụ này cho thấy một ánh xạ phẳng có thể được mã hóa thành văn bản INI rồi giải mã lại để truy xuất theo khóa.

### 4. Quy tắc ưu tiên: môi trường, tệp, mặc định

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

Trong ví dụ, giá trị từ `env.parse` được ưu tiên hơn giá trị từ tệp. Đồng thời, khóa `A` tồn tại nhưng mang giá trị rỗng, nên `map.contains_key` trả về `true` dù giá trị mặc định `"thiếu"` không được dùng theo `get_or`.

### 5. Kiểm tra tính hợp lệ và xử lý lỗi

```python
use std/toml
use std/json

fn main():
    match toml.decode("a = 1\na = 2\n"):
        Ok(_): print("trùng khóa: lạ")
        Err(e): print("trùng khóa: Err")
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

Ví dụ minh họa ba tình huống: lỗi cú pháp TOML (khóa trùng), lỗi lệch kiểu khi truy xuất (`"8080"` là chuỗi nên `get_path_int` trả `None`), và việc mã hóa một đối tượng JSON hợp lệ sang TOML.

### 6. Mã lỗi ổn định và thông điệp theo ngôn ngữ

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

Quy ước khuyến nghị là giữ mã lỗi ổn định (ví dụ `E_PORT`) trong dữ liệu lỗi, còn thông điệp hiển thị được chọn theo ngôn ngữ. Cách tách này giúp kiểm thử và tự động hóa không phụ thuộc vào chuỗi hiển thị.

## Trường hợp biên/giới hạn

- **Giới hạn của TOML**: `toml.decode` hỗ trợ offset date-time RFC 3339 dưới dạng chuỗi chuẩn hoá (`YYYY-MM-DDTHH:MM:SS[.frac](Z|±HH:MM)`), còn local date/time chưa hỗ trợ; `toml.encode` mã hoá chuỗi RFC 3339 thành phần date-time không quote, không mã hóa được `Null` và yêu cầu giá trị gốc là đối tượng.
- **Quy tắc khóa trùng khác nhau**: TOML coi khóa trùng là lỗi cú pháp; ngược lại, INI và `env.parse` áp dụng quy tắc last-wins. Cần chọn định dạng phù hợp với kỳ vọng về tính nghiêm ngặt.
- **Khác biệt về kiểu**: TOML bảo toàn kiểu dữ liệu, trong khi INI và `.env` chỉ cho kết quả chuỗi. Ví dụ, `"8080"` và `8080` là hai giá trị khác kiểu; cần kiểm tra bằng các hàm truy xuất có kiểu.
- **Giá trị số đặc biệt**: `nan` và `inf` có thể xuất hiện trong TOML hợp lệ, nhưng không nên dùng cho các miền dữ liệu nhạy cảm như tiền tệ; cần có bước kiểm tra riêng.
- **Khóa rỗng và khóa thiếu**: với `env.parse`, dạng `A=` biểu diễn khóa tồn tại với giá trị rỗng, khác với việc khóa không xuất hiện.
- **Phạm vi của `env.parse`**: hàm này chỉ phân tích chuỗi đầu vào, không đọc môi trường tiến trình. Để đọc biến môi trường thực, dùng `env.get_or` hoặc `env.require`.
- **Đọc tệp cấu hình**: thao tác đọc tệp cần quyền `cap[Dir]`. `fs.read` trả lỗi nếu nội dung không phải UTF-8 hợp lệ; lỗi này thuộc lớp lỗi đọc/giải mã dữ liệu đầu vào, cần được phân biệt với lỗi cú pháp của bộ giải mã cấu hình.
- **Ranh giới với `vis.toml` của dự án**: `vis.toml` là tệp khai báo dự án cho công cụ gói; không nên đồng nhất nó với dữ liệu cấu hình ứng dụng được xử lý bằng `std/toml`. Ngoài ra, trường `[diagnostics] lang = "vi"|"en"|"ja"|"zh"|"ko"` trong `vis.toml` dùng để chọn ngôn ngữ chẩn đoán của công cụ, không phải cơ chế bản địa hóa cho thông điệp lỗi nghiệp vụ của ứng dụng.

## Tham chiếu

- [xu-ly-du-an.md](xu-ly-du-an.md): cấu trúc dự án, `vis.toml` và quyền truy cập tài nguyên.
- [xu-ly-json.md](xu-ly-json.md): thao tác JSON, truy xuất đường dẫn và các hàm hỗ trợ.
- [xu-ly-loi.md](xu-ly-loi.md): quy ước xử lý lỗi và chẩn đoán.
- [chan-doan-da-ngu.md](chan-doan-da-ngu.md): ngôn ngữ cho thông điệp chẩn đoán của công cụ.
- [cli.md](cli.md): các lệnh và tùy chọn liên quan đến chẩn đoán, kiểm tra và chạy chương trình.