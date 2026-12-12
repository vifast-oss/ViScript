<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Thư viện chuẩn ViScript — hướng dẫn sử dụng

Tài liệu này hướng dẫn **dùng** thư viện chuẩn theo tác vụ thường gặp. Chữ ký đầy đủ
từng hàm nằm ở [`../agent/API-STD.txt`](../agent/API-STD.txt); bảng tra nhanh ViScript ↔
Python ↔ Rust ở [`../CHEAT-SHEET-ViScript.md`](../CHEAT-SHEET-ViScript.md) §9.

Mốc hiện tại trên `main`: **337 hàm / 26 module** (`API-STD = 337`, sau `ST-536/VD-627`
thêm `math.sinh/cosh/asinh/acosh/atanh/exp2`, tiếp nối `ST-528a/VD-622`
(`math.atan`/`math.cbrt`/`math.tanh`/`json.encode_lines`/`str.is_alphabetic`), tiếp nối
`ST-525a/VD-619` (`math.signum`/`math.is_finite`/`bytes.from_hex`), `bytes.from_list` ở
`ST-521c/VD-614`, `regex.escape`/`json.decode_lines` ở `ST-519a` và `str.slice`/`list.slice`
ở `ST-518a`). Bản phát hành `v0.4.0` đóng băng 318 hàm; mọi hàm mới đều
có test trong `test/std`/`test/conformance` và case smoke ở `test/vi-du-smoke.sh`.

## 1. Dùng thư viện trong 30 giây

Mỗi module phải `use` trước khi gọi:

```python
use std.json
use std.str

fn main():
    let s = str.trim("  ViScript  ")
    let j = json.encode({ten: s, phien_ban: 2})
    match j:
        Ok(text): print(text)
        Err(e): print("lỗi mã hoá: " + e.message)
```

Quy ước:

- Tên đầy đủ là `module.hàm` (`json.encode`, `path.join`), không phải `std.json.encode`.
- Nhiều hàm có **method sugar** trên giá trị: `s.trim()` ≡ `str.trim(s)`,
  `xs.sort()` ≡ `list.sort(xs)`, `m.get_or(k, 0)` ≡ `map.get_or(m, k, 0)`.
- Hàm thuần (chuỗi, danh sách, JSON, toán, URL, CSV, thời gian UTC…) **không cần host**.
  Hàm chạm hệ thống (`fs`, `env`, `io`, `proc`, `net`, `http`, `sqlite`, `rand`) đi qua
  host/capability; thiếu host hoặc thiếu `cap` ⇒ `VS0604`.
- `--strict-caps` bật mặc định. Khi học với tệp tùy ý, chạy tạm
  `vis run --no-strict-caps <tệp>` rồi khai `cap` đúng khi đóng gói.

## 2. `Result`, `Option`, `Error` và trap

Ba kiểu lỗi khác nhau, đừng trộn:

| Dạng | Dùng khi | Cách xử lý |
|---|---|---|
| `Result[T, Error]` | Lỗi **dữ liệu dự kiến** (JSON hỏng, tệp thiếu, regex sai, HTTP lỗi) | `match`, `if let`, `?` trong hàm trả `Result` |
| `Option[T]` (`T?`) | **Vắng mặt** hợp lệ (không có khoá, tìm không thấy, rỗng) | `match`, `??`, `if let` |
| trap `VS05xx` | Bất biến lập trình bị phá (chia 0, index OOB, tràn `i64`, `panic`) | Không bắt; sửa chương trình |

```python
use std.json

fn doc_cong(text: str) -> int:
    let v = match json.decode(text):
        Ok(v): v
        Err(e): panic(e.message)
    let cong = match json.get_path(v, "server.port"):
        Some(x): x
        None: return 8080
    match json.as_int(cong):
        Some(n): n
        None: 8080

fn main():
    print(doc_cong(r"""{"server":{"port":9090}}"""))
```

`Error` là bản ghi dựng sẵn `{ message: str, source: Error?, span: Span? }`; in lỗi bằng
`e.message`, không nối chuỗi `e` trực tiếp.

## 3. Bản đồ 26 module

| Module | Nhóm | Hàm tiêu biểu |
|---|---|---|
| `std.str` | Chuỗi Unicode | `split`, `split_once`, `trim`, `replace`, `pad_left`, `parse_int`, `parse_float`, `chars`, `slice`, `to_fixed`, `is_alphabetic` |
| `std.list` | Danh sách | `sort`, `sort_by`, `map`/`filter` (method), `slice`, `take`, `drop`, `chunk`, `flatten`, `unique`, `zip`, `reduce`, `frequency`, `group_by`, `partition` |
| `std.map` | Ánh xạ | `keys`, `values`, `get_or`, `insert`, `remove`, `merge`, `invert`, `filter`, `contains_key` |
| `std.path` | Đường dẫn thuần chuỗi | `join`, `join_all`, `basename`, `dirname`, `ext`, `stem`, `normalize`, `relative`, `components`, `with_extension` |
| `std.fs` | Tệp/thư mục | `read`, `write`, `read_lines`, `list`, `walk`, `glob`, `copy`, `rename`, `mkdir_all`, `read_json`, `write_json` |
| `std.json` | JSON | `encode`, `encode_lines`, `encode_pretty`, `decode`, `decode_lines`, `get_path`, `pointer`, `merge_patch`, `as_int`, `as_str`, `as_list`, `as_map` |
| `std.csv` | CSV RFC 4180 | `parse`, `encode`, `parse_with`, `encode_with` |
| `std.toml` | TOML subset | `decode`, `encode` |
| `std.ini` | INI phẳng | `parse`, `encode` |
| `std.time` | Thời gian UTC | `now_ms`, `from_utc`, `format_utc`, `parse_utc`, `parse_duration`, `format_duration`, `sleep_ms` |
| `std.url` | URL/query | `parse`, `parse_query`, `build_query`, `encode`, `decode`, `join` |
| `std.regex` | Regex (`regex-lite`) | `is_match`, `find`, `find_all`, `replace_all`, `split`, `captures`, `captures_all`, `escape` |
| `std.math` | Toán | `abs`, `sqrt`, `pow`, `round`, `signum`, `atan`, `cbrt`, `tanh`, `sinh`, `cosh`, `asinh`, `acosh`, `atanh`, `exp2`, `floor`, `ceil`, `min`, `max`, `clamp`, `gcd`, `lcm`, `is_prime`, `is_finite`, `pi`, `e` |
| `std.bytes` | Byte thô | `from_str`, `from_list`, `from_hex`, `to_str`, `len`, `slice`, `hex`, `concat`, `starts_with`, `ends_with`, `index_of` |
| `std.crypto` | Băm/HMAC | `sha256`, `sha512`, `hmac_sha256`, `hmac_sha512`, `ct_eq`, `hex_encode`, `hex_decode` |
| `std.base64` | Base64 | `encode`, `decode`, `encode_url`, `decode_url`, `encode_str`, `decode_str` |
| `std.env` | Môi trường | `get`, `get_or`, `require`, `vars`, `os`, `arch`, `home_dir`, `temp_dir`, `parse` |
| `std.io` | Vào/ra | `eprint`, `eprintln`, `read_line`, `read_stdin`, `is_tty` |
| `std.args` | Tham số CLI | `parse`, `help` |
| `std.log` | Log stderr | `debug`, `info`, `warn`, `error`, `with_fields` |
| `std.proc` | Tiến trình ngoài | `run`, `run_with` |
| `std.net` | TCP | `listen`, `accept`, `connect`, `read`, `write`, `close` |
| `std.http` | HTTP client | `get`, `get_resp`, `post`, `post_json`, `request`, `put`, `patch`, `delete` |
| `std.sqlite` | SQLite | `open`, `execute`, `query`, `query_one`, `execute_batch`, `tables`, `schema_sql` |
| `std.rand` | Ngẫu nhiên | `seeded`, `int`, `float`, `bool`, `bytes`, `uuid`, `choice`, `shuffle` |
| `std.semver` | SemVer 2.0.0 | `is_valid`, `compare` |

Chi tiết biên của từng hàm (âm/clamp/rỗng/tràn) nằm ở bảng `std.*` trong
[`../CHEAT-SHEET-ViScript.md`](../CHEAT-SHEET-ViScript.md) §9.

## 4. Hướng dẫn theo tác vụ

### 4.1. Chuỗi và Unicode

ViScript đếm **scalar Unicode**, không phải byte: `str.byte_len("ế")` = 3 nhưng
`str.char_count("ế")` = 1. `str.slice` cũng theo scalar.

```python
use std.str

fn main():
    let dong = "  an:12  "
    let sach = str.trim(dong)
    match str.split_once(sach, ":"):
        Some(parts):
            print(str.title(str.trim(parts[0])))
            print(str.parse_int(str.trim(parts[1])) ?? 0)
        None:
            print("dòng sai định dạng")
    print(str.slice("ViScript", 2, 7))       # Scrip
    print(str.slice("ViScript", -4, 99))    # ript
```

Mẫu đầy đủ: [`../vi-du/chuoi-bao-cao.vis`](../vi-du/chuoi-bao-cao.vis),
[`../vi-du/chuoi-unicode.vis`](../vi-du/chuoi-unicode.vis).

### 4.2. Danh sách, map, set

`map`/`filter`/`each` là **method** trả list ngay (eager). `list.*` là hàm thư viện cho
sort/chunk/analytics. `slice` cắt theo phần tử, âm tính từ cuối, **không trap**; `take`/
`drop` vẫn trap khi `n < 0` (quy ước cũ).

```python
use std.list
use std.map

fn main():
    let xs = [3, 1, 2, 4]
    print(list.slice(xs, 1, 3))                 # [1, 2]
    print(xs.filter(n => n % 2 == 0))           # [2, 4]
    print(list.median([1.0, 2.0, 3.0, 4.0]))    # Some(2.5)
    let dem = list.frequency(["a", "b", "a"])    # {"a": 2, "b": 1}
    print(dem.get_or("a", 0))
```

Mẫu đầy đủ: [`../vi-du/thong-ke.vis`](../vi-du/thong-ke.vis),
[`../vi-du/danh-sach.vis`](../vi-du/danh-sach.vis).

### 4.3. JSON, TOML, CSV, INI

`json.decode` trả `Result[Json, Error]`; truy cập bằng `get_path` (dot-path) hoặc
`pointer` (RFC 6901). `merge_patch` theo RFC 7386: `Null` trong patch **xoá** khoá.

```python
use std.json

fn main():
    let cfg = match json.decode(r"""{"server":{"port":8080},"bat":false}"""):
        Ok(v): v
        Err(e): panic(e.message)
    let patch = match json.decode(r"""{"server":{"port":9090},"bat":true}"""):
        Ok(v): v
        Err(e): panic(e.message)
    let moi = json.merge_patch(cfg, patch)
    match json.pointer(moi, "/server/port"):
        Some(v): print(json.as_int(v) ?? 0)
        None: print("thiếu")
```

- NDJSON: `json.decode_lines` đọc mỗi dòng một JSON strict, **bỏ dòng trắng nhưng vẫn đếm dòng vật lý** (`"\n\n{...}\nbad"` báo dòng `3`), trả `Err` toàn bộ (không có list một phần); BOM bị từ chối như `json.decode`. `json.encode_lines` là chiều ngược: nhận **`list[Json]`** (giá trị đã qua `json.decode`/`decode_lines` — map/float literal không tự thành `Json`), mỗi phần tử compact, nối `\n`, **không** newline cuối; `[] ⇒ Ok("")`; lỗi phần tử (NaN/±inf) ⇒ `Err` toàn bộ nêu **chỉ số phần tử**.
- CSV: `csv.parse` trả `Result[list[list[str]], Error]`, xử lý quote `""`, dấu phẩy và
  xuống dòng trong ngoặc kép; `csv.encode` xuất CRLF, không thêm CRLF cuối.
- TOML: subset bảng/mảng bảng/dotted key/inline table; **date/time chưa hỗ trợ**.
- INI: biểu diễn phẳng `section.key`, trùng khoá last-wins.

Mẫu: [`../vi-du/json-sua.vis`](../vi-du/json-sua.vis),
[`../vi-du/csv-tong-hop.vis`](../vi-du/csv-tong-hop.vis),
[`../vi-du/toml-config.vis`](../vi-du/toml-config.vis).

### 4.4. Tệp và đường dẫn

`path.*` thuần chuỗi, không chạm đĩa. `fs.*` chạm đĩa và trả `Result`; `fs.write_json`
ghi compact, từ chối `NaN`/`inf`; `fs.read_json` đọc strict.

```python
use std.fs
use std.json
use std.path

fn main():
    let p = path.join(".", "cau-hinh.json")
    match fs.write_json(p, {"ten": "demo"}):
        Ok(_): print("đã ghi {p}")
        Err(e): print("lỗi: " + e.message)
    match fs.read_json(p):
        Ok(v):
            match json.get_path(v, "ten"):
                Some(x):
                    match json.as_str(x):
                        Some(s): print("tên: {s}")
                        None: print("ten không phải str")
                None: print("thiếu ten")
        Err(e): print("lỗi: " + e.message)
    match fs.remove(p):
        Ok(_): print("đã dọn")
        Err(e): print("lỗi dọn: " + e.message)
```

Cần `use std.json` khi dùng `json.get_path`. Mẫu chạy thật:
[`../vi-du/json-cau-hinh.vis`](../vi-du/json-cau-hinh.vis) (chạy `--no-strict-caps`).

### 4.5. Thời gian UTC

`time.now_ms()` là mili-giây từ epoch; `from_utc` dựng mốc; `format_utc`/`parse_utc`
dùng ISO-8601; `parse_duration`/`format_duration` cho `1h30m`, `1h1m1s1ms`.
`sleep_ms` chỉ chạy đồng bộ, frame async trả `Err` thay vì chặn scheduler.

```python
use std.time

fn main():
    let ms = match time.from_utc(2026, 12, 12, 9, 30, 0, 0):
        Ok(n): n
        Err(e): panic(e.message)
    match time.format_utc(ms):
        Ok(s): print(s)
        Err(e): print(e.message)
    match time.parse_duration("1h 30m"):
        Ok(n): print(n)
        Err(e): print(e.message)
```

Mẫu: [`../vi-du/thoi-gian.vis`](../vi-du/thoi-gian.vis).

### 4.6. URL, regex, semver

```python
use std.regex
use std.semver
use std.url

fn main():
    let q = url.parse_query("lang=vi&q=ViScript")
    print(q.get_or("lang", "?"))
    print(url.build_query({"lang": "ja", "q": "型"}))
    print(regex.escape("a.b*"))                    # a\.b\*
    match regex.captures(r"^(\w+)=(\d+)$", "port=8080"):
        Ok(g):
            match g[2]:
                Some(v): print(v)
                None: print("thiếu nhóm")
        Err(e): print(e.message)
    match semver.compare("1.2.3", "1.10.0"):
        Ok(n): print(n)
        Err(e): print(e.message)
```

Mẫu: [`../vi-du/url-truy-van.vis`](../vi-du/url-truy-van.vis),
[`../vi-du/log-analyzer.vis`](../vi-du/log-analyzer.vis).

### 4.7. Bytes, băm, mã hoá

`bytes` là kiểu riêng, không phải `list[int]`; `bytes.to_str` giải mã UTF-8 **nghiêm
ngặt** (lỗi ⇒ `Err`). `crypto.hex_encode` nhận `list[int]` byte; `bytes.hex` trả chuỗi
hex của `bytes`, còn `bytes.from_hex` là nghịch đảo (nhận hoa/thường; lỗi nêu **vị trí byte 0-based trong chuỗi nguồn**: `"0"` ⇒ độ dài lẻ tại vị trí `1`, `"0g"` ⇒ ký tự không hợp lệ tại `1`; `""` ⇒ `Ok` rỗng).
`math.signum` giữ **dấu** `±0.0` (khác `f64::signum`; `NaN`→`NaN`, `±inf`→`±1`);
`math.is_finite` bù `is_inf`/`is_nan` — chỉ `false` cho `±inf`/`NaN`, `-0.0` vẫn `true`.

```python
use std.base64
use std.bytes
use std.crypto
use std.math

fn main():
    let b = bytes.from_str("ViScript ✓")
    print(bytes.len(b))
    print(bytes.hex(b))
    print(crypto.sha256("ViScript ✓"))
    print(base64.encode_str("ViScript ✓"))
    match bytes.from_list([0x56, 0x69]):
        Ok(bs):
            print(bytes.to_str(bs))
        Err(e):
            print(e.show())
    match bytes.from_hex("00ffAB"):
        Ok(bs):
            print(bytes.hex(bs))
        Err(e):
            print(e.show())
    print(math.signum(-0.0))
    print(math.is_finite(1.0))
```

Mẫu: [`../vi-du/bytes-bam.vis`](../vi-du/bytes-bam.vis).

### 4.8. CLI, môi trường, log, tiến trình

`args.parse` nhận spec `"long|short:kind=default"` và trả cây `Json`; `log.*` ghi
stderr, lọc bằng `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT=text|json`; `proc.run` chạy argv trực
tiếp, **không qua shell**, và trả map `stdout/stderr/code/ok`.

```python
use std.args
use std.json
use std.log

fn main(argv: list[str]) -> int:
    let spec = ["port|p:int=8080", "verbose|v:flag"]
    let v = match args.parse(argv, spec):
        Ok(v): v
        Err(e):
            log.error(e.message)
            return 2
    let cong = match json.get_path(v, "values.port"):
        Some(x):
            match json.as_int(x):
                Some(n): n
                None: 8080
        None: 8080
    print("cổng: {cong}")
    print(args.help("demo", spec))
    0
```

Cần `use std.json` cho `json.get_path`. Mẫu đầy đủ:
[`../vi-du/args-log.vis`](../vi-du/args-log.vis), [`../vi-du/cli-chao.vis`](../vi-du/cli-chao.vis).

### 4.9. Toán, hyperbolic và NDJSON tròn vòng

`math` là `f64`/`i64` thuần, không host: `atan`/`cbrt`/`tanh` bù bộ lượng giác, căn và
hyperbolic; `signum` giữ `±0.0`, `is_finite` bù `is_inf`/`is_nan`.

Biên IEEE (đã đo): `atan(±inf)=±π/2`, `atan(NaN)=NaN`, miền `(-π/2, π/2)`;
`atan2` chọn đúng góc phần tư; `cbrt(-0.0)=-0.0` (`1/cbrt(-0.0)=-inf`), `cbrt(NaN)=NaN`;
`tanh(-inf)=-1`, `tanh(+inf)=1`; `signum(NaN)=NaN`, `signum(±inf)=±1`.
Hyperbolic/exp2 (ST-536): `sinh/asinh` giữ dấu `-0.0`, `sinh(±inf)=±inf`; `cosh(0)=1`,
`cosh(±inf)=+inf`; `acosh(x<1)=NaN`, `acosh(1)=+0.0`; `atanh(±1)=±inf`, `atanh(|x|>1)=NaN`;
`exp2(10)=1024`, `exp2(1024)=+inf`, `exp2(-inf)=+0.0`.

```python
use std.json
use std.math

fn main():
    print(math.atan(1.0) > 0.78)
    print(math.cbrt(-8.0) == -2.0)
    print(math.tanh(1.0 / 0.0) == 1.0)
    print(math.signum(-0.0) == 0.0)
    print(math.is_finite(0.0 / 0.0) == false)

    match json.decode_lines(r"""{"a":1}
{"b":true}"""):
        Ok(xs):
            match json.encode_lines(xs):
                Ok(s): print(s)
                Err(e): print(e.message)
        Err(e): print(e.message)
```

`str.is_alphabetic(s)` kiểm **Unicode** (`char::is_alphabetic`; `"a b"` ⇒ `false` vì khoảng trắng không phải chữ), khác
`str.is_ascii_alphabetic` chỉ `A-Z`/`a-z`; lưu ý `str.is_ascii("")` ⇒ `true` còn bốn vị từ ASCII digit/alpha/alnum/whitespace trên `""` ⇒ `false`:

```python
use std.str

fn main():
    print(str.is_alphabetic("Nguyễn"))
    print(str.is_alphabetic("abc123"))
    print(str.is_alphabetic(""))
    print("Việt".is_alphabetic())
```

## 5. Mười công thức thường gặp

| Việc | Công thức | Ví dụ |
|---|---|---|
| Đọc cấu hình JSON | `fs.read_json` + `json.get_path` + `??` | `vi-du/json-cau-hinh.vis` |
| Ghi cấu hình an toàn | `fs.write_json` (compact, từ chối NaN) | `vi-du/json-cau-hinh.vis` |
| Ghép đường dẫn | `path.join_all([...])` | `vi-du/duong-dan.vis` |
| Nhóm và đếm | `list.group_by` / `list.frequency` | `vi-du/thong-ke.vis` |
| Làm sạch/tách chuỗi | `str.trim` + `str.split_once` | `vi-du/chuoi-bao-cao.vis` |
| Chia theo điều kiện | `list.partition(xs, p)` | `vi-du/thong-ke.vis` |
| CSV có ngoặc kép | `csv.parse` / `csv.encode` | `vi-du/csv-tong-hop.vis` |
| URL + query | `url.parse_query` / `url.build_query` | `vi-du/url-truy-van.vis` |
| Băm/mã hoá | `crypto.sha256` / `base64.encode_str` | `vi-du/bytes-bam.vis` |
| Mốc UTC + khoảng | `time.from_utc` / `format_duration` | `vi-du/thoi-gian.vis` |

## 6. Lỗi thường gặp

| Hiện tượng | Nguyên nhân | Cách sửa |
|---|---|---|
| `VS0301` không thấy hàm `std.x` | Thiếu `use std.x` hoặc sai tên hàm | Thêm `use`, đối chiếu `agent/API-STD.txt` |
| `VS0604` thiếu quyền/host | `--strict-caps` chặn, hoặc chạy WASM không có host | Khai `cap` đúng, hoặc `--no-strict-caps` khi học |
| `VS0501` sai kiểu lúc chạy | Lambda chưa chú thích, hoặc `list.sum` nhận không phải `list[int]` | Chú thích lambda/đổi kiểu; đọc thông điệp nêu hàm + kiểu nhận |
| `VS0507` tràn số | `sum`/`product`/`gcd`/`lcm` vượt `i64` | Dùng `float`/chia nhỏ; tràn là trap có chủ đích |
| `json.decode` trả `Err` | JSON hỏng, `01` không hợp lệ, NaN/inf khi encode | In `e.message`, sửa dữ liệu; không dùng `unwrap` |
| `fs.read` trả `Err` | Thiếu tệp/quyền/cap | Kiểm `fs.exists`, khai cap, đọc `e.message` |
| `regex` trả `Err` | Mẫu sai cú pháp | `regex.is_valid` trước, hoặc in `e.message` |
| `str.slice` ra chuỗi rỗng | `start >= end`, hoặc chỉ số âm vượt đầu | Nhớ nửa mở `[start, end)` và clamp |

## 7. Ngôn ngữ chẩn đoán — trả lời câu hỏi "có nên cấu hình?"

**Hiện trạng:**

- 57 mã `VSxxxx` trong `vis-diag` đã có **ba ngôn ngữ** vi/en/ja cho câu mô tả ngắn.
  `vis explain VS0412 --lang en` in `error: type mismatch`; `--list` in cả sổ.
- Chẩn đoán của trình biên dịch (`vis check`, `vis run`) lại mang **câu chi tiết ghép
  tại chỗ** bằng tiếng Việt: `Diagnostic.message` là `String` được tạo ở ~290 điểm
  `self.diag(...)` trong `vis-types`, cộng các literal ở lexer/parser/loader.
- Vì vậy thêm `VIS_LANG=en` chỉ đổi được nhãn mức/câu sổ mã, còn câu chi tiết vẫn tiếng
  Việt — kết quả là **nửa Việt nửa Anh**, tệ hơn để nguyên.

**Kết luận:** mục tiêu đa ngữ là **ổn và nên làm**, nhưng **chưa nên** làm bằng cách dịch
chuỗi rời hoặc thêm cờ `VIS_LANG` nửa vời. Hướng đúng là cấu trúc hoá chẩn đoán:

1. **Pha 1** — `Diagnostic` mang `code + tham số` (hoặc message key) thay vì `String` đã
   ghép; giữ nguyên văn tiếng Việt trong một bảng để test hiện tại không đổi.
2. **Pha 2** — chuyển từng nhóm mã (ưu tiên `VS04xx` kiểu, `VS03xx` tên, `VS02xx` cú
   pháp) sang mẫu có tham số; mỗi nhóm có test ba ngôn ngữ.
3. **Pha 3** — khi đã phủ đủ, mới thêm cấu hình `VIS_LANG`/`vis.toml [diagnostics]` và
   ghi rõ mã nào đã dịch; mã chưa dịch phải báo rõ thay vì lặng lẽ trộn ngôn ngữ.

Trong lúc chờ, `vis explain --lang vi|en|ja` là đường tra cứu **đã có** cho 57 mã; dùng
`vis explain --list --json` khi cần máy đọc. Số liệu tái lập và lộ trình 3 pha:
[`chan-doan-da-ngu.md`](chan-doan-da-ngu.md).

## 8. Tra cứu nhanh

- Chữ ký đầy đủ: [`../agent/API-STD.txt`](../agent/API-STD.txt) (một dòng `tên<TAB>chữ ký`).
- Bảng biên/ngữ nghĩa: [`../CHEAT-SHEET-ViScript.md`](../CHEAT-SHEET-ViScript.md) §9.
- Ví dụ chạy thật: [`../vi-du/README.md`](../vi-du/README.md).
- Đặc tả ngôn ngữ: [`SPEC.md`](SPEC.md); từ vựng/mã lỗi: [`SPEC-lex.md`](SPEC-lex.md).
- Giải thích mã: `vis explain VSxxxx [--lang vi|en|ja]`.
