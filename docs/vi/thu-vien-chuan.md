<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Thư viện chuẩn ViScript — hướng dẫn sử dụng

**Tiếng Việt** · [English](../en/stdlib-overview.md) · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

Tài liệu này hướng dẫn **dùng** thư viện chuẩn theo tác vụ thường gặp. Chữ ký đầy đủ
từng hàm nằm ở [`../agent/API-STD.txt`](../../agent/API-STD.txt); bảng tra nhanh ViScript ↔
Python ↔ Rust ở [`../CHEAT-SHEET-ViScript.md`](../../CHEAT-SHEET-ViScript.md) §9.

Mốc hiện tại trên `main` (`v0.91.0` phát hành 2026-12-30: **685 hàm / 36 module**; lịch sử `v0.91.0` 665/35, `v0.89.0` 665/35, `v0.88.0` 665/35, `v0.87.0` 665/35, `v0.86.0` 665/35, `v0.85.0` 665/35, `v0.84.0` 665/35, `v0.83.0` 665/35, `v0.82.0` 665/35, `v0.81.0` 665/35, `v0.80.0` 665/35, `v0.79.0` 665/35, `v0.78.0` 665/35, `v0.77.0` 665/35, `v0.76.0` 665/35, `v0.75.0` 665/35, `v0.74.0` 665/35, `v0.73.0` 665/35, `v0.72.0` 665/35, `v0.71.0` 665/35, `v0.70.0` 665/35, `v0.69.0` 665/35, `v0.68.0` 665/35, `v0.67.0` 665/35, `v0.66.0` 665/35, `v0.65.0` 665/35, `v0.64.0` 665/35, `v0.63.0` 665/35, `v0.62.0` 665/35, `v0.61.0` 665/35, `v0.60.0` 665/35, `v0.59.0` 665/35, `v0.58.0` 665/35, `v0.57.0` 665/35, `v0.56.0` 665/35, `v0.55.0` 665/35, `v0.54.0` 665/35, `v0.53.0` 665/35, `v0.52.0` 665/35, `v0.51.0` 665/35, `v0.50.0` 665/35, `v0.49.0` 665/35, `v0.48.0` 665/35, `v0.47.0` 665/35, `v0.46.0` 665/35, `v0.45.0` 665/35, `v0.44.0` 665/35, `v0.43.0` 665/35, `v0.42.0` 663/35, `v0.41.0` 661/35, `v0.40.0` 657/35, `v0.39.0` 654/35, `v0.38.0` 648/35, `v0.37.0` 643/35, `v0.36.0` 642/35, `v0.35.0` 641/35, `v0.34.0` 640/35, `v0.33.0` 639/35, `v0.32.0` 637/35, `v0.31.0` 635/35, `v0.30.0` 632/35, `v0.29.0` 630/35, `v0.28.0` 627/35, `v0.27.0` 624/35, `v0.26.0` 621/35, `v0.25.0` 618/35, `v0.24.0` 615/35, `v0.23.0` 612/35, `v0.22.0` 610/35, `v0.21.0` 608/35, `v0.20.0` 605/35, `v0.19.0` 603/35, `v0.18.0` 601/35, `v0.17.0` 599/35, `v0.16.0` 597/35, `v0.15.0` 594/35, `v0.14.0` 565/34, `v0.13.0` 502/34, `v0.12.0` 461/29): **685 hàm / 36 module** (`API-STD = 685`, `ST-1562` thêm `bytes.chunks_exact`/`bytes.rchunks`; `ST-1559` thêm `bytes.chunks`/`bytes.windows`; `ST-1556` thêm 4 hàm tiền tố/hậu tố; `ST-1544` thêm `bytes.split_terminator`; `ST-1541` thêm `bytes.split_inclusive`; `ST-1538` thêm `bytes.rsplitn`; `ST-1535` thêm `bytes.count_ignore_ascii_case`; `ST-1532` thêm `bytes.find_ignore_ascii_case`/`bytes.contains_ignore_ascii_case`; `ST-1529` thêm `bytes.starts_with_ignore_ascii_case`/`bytes.ends_with_ignore_ascii_case`; `ST-1526` thêm `bytes.eq_ignore_ascii_case`/`bytes.to_ascii_lowercase`/`bytes.to_ascii_uppercase`; `ST-1523` thêm `bytes.splitn`/`bytes.replace_n`; `ST-1520` thêm `bytes.trim_ascii`/`bytes.trim_ascii_start`/`bytes.trim_ascii_end`; `ST-1517` thêm `bytes.trim_matches`/`bytes.trim_start_matches`/`bytes.trim_end_matches`; `ST-1514` thêm `bytes.last_index_of`/`bytes.contains`/`bytes.count`; `ST-1511` thêm `bytes.trim`/`bytes.trim_start`/`bytes.trim_end`; `ST-1508` thêm `bytes.rsplit`/`bytes.replace_first`/`bytes.replace_last`; `ST-1505` thêm `bytes.join`/`bytes.split_once`/`bytes.rsplit_once`; `ST-1502` thêm `bytes.split`/`bytes.replace`; `ST-1499` thêm `base64.encode_url_str`/`base64.decode_url_str`; `ST-1496` thêm `compress.gzip_encode_level`/`compress.zlib_encode_level`/`compress.deflate_encode_level`; `ST-1493` thêm `compress.deflate_encode`/`compress.deflate_decode`; `ST-1489` thêm `base64.encode_url_bytes`/`base64.decode_url_bytes`; `ST-1485` thêm `http.get_resp_bytes`/`http.get_resp_bytes_timeout`; `ST-1482` thêm `http.request_bytes`/`http.request_bytes_timeout`; `ST-1452` thêm `http.get_bytes`/`http.get_bytes_timeout`; `ST-1449` thêm `http.parse_multipart`; `ST-1433` thêm `http.sse`; `ST-1429` thêm 2 hàm `crypto.blake3_keyed`/`blake3_keyed_bytes`; `ST-1418`..`ST-1424` thêm 26 hàm `std/sync`: 12 atomic + `mutex_*`/`rwlock_*`/`once_*`/`waitgroup_*`/`semaphore_*`; `ST-1393` thêm 63 hàm kiểu thời gian hạng nhất vào `std/time` — `std/time` có 85 hàm: 22 hàm cũ + 6 `Instant` + 10 `DateTime` + 6 `TimeZone` + 13 `ZonedDateTime` + 9 `PlainDate` + 8 `PlainTime` + 11 `PlainDateTime`; `std/toml` thêm local date/time/local date-time; lịch sử `v0.13.0` thêm `std/text` 4 hàm, `std/compress` 4 hàm, `std/coll` 5 hàm, `std/testing` 6 hàm, `std/shell` 6 hàm, `time` 6 hàm RFC 3339 + 2 hàm IANA/DST `zone_offset`/`format_rfc3339_zone`, `net` 6 hàm UDP/DNS, `crypto` `blake3`/`blake3_bytes`, `toml` offset date-time; trước đó `ST-1373/VD-1007` thêm `std/text`/`std/compress`; `ST-950b` thêm `proc.spawn_with`; `ST-975/VD-922` thêm `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes`; `ST-878/VD-904` thêm `time.monotonic_ns`; `ST-877/VD-901` thêm `std/term` 4 hàm, `fs.temp_dir`/`fs.temp_file`, `proc.spawn`; `ST-876/VD-900` thêm `sqlite.transaction`/`as_bool`/`row_map`; `ST-875/VD-899` thêm `std/bit` 7 phép bit và 12 hàm `bytes.read/write_u16/32/64_le/be`; `ST-874/VD-898` thêm `fs.read_lines_stream`, `csv.stream`, `json.decode_lines_stream`; `ST-873/VD-897` thêm `fs.read_raw`, `fs.write_raw`, `proc.run_out`, `proc.run_with_out` + `ProcOut`; `ST-842/VD-875` thêm `http.resp_bytes`; bản phát hành `v0.4.0` đóng băng 318 hàm; mọi hàm mới đều có test trong `test/std`/`test/conformance` và case smoke ở `test/examples-smoke.sh`.
`ST-774/VD-808` thêm `list.dedup`, `ST-762/VD-796` thêm `fs.replace`; trước đó `ST-759/VD-793` thêm `str.escape_html`, `ST-745/VD-779` thêm `http.json`; `ST-734/VD-768` thêm `time.parse_with`; `ST-732/VD-766` thêm `http.serve`/`serve_once`/`resp`;
`ST-731/VD-765` thêm `crypto.random_bytes`/`random_token`/`uuid_v4`, `proc.pid`/`proc.exit`,
`time.weekday`/`add_days`/`parts`; trước đó `ST-706/VD-757`
thêm `map.from_entries`; trước đó `ST-702/VD-753` thêm `hash.crc32`, `ST-553/VD-632`
thêm `list.first`/`list.last`/`map.get`; trước đó `ST-536/VD-627` thêm
`math.sinh/cosh/asinh/acosh/atanh/exp2`, tiếp nối `ST-528a/VD-622`
(`math.atan`/`math.cbrt`/`math.tanh`/`json.encode_lines`/`str.is_alphabetic`), tiếp nối
`ST-525a/VD-619` (`math.signum`/`math.is_finite`/`bytes.from_hex`), `bytes.from_list` ở
`ST-521c/VD-614`, `regex.escape`/`json.decode_lines` ở `ST-519a` và `str.slice`/`list.slice`
ở `ST-518a`). Bản phát hành `v0.4.0` đóng băng 318 hàm; mọi hàm mới đều
có test trong `test/std`/`test/conformance` và case smoke ở `test/examples-smoke.sh`.

## 1. Dùng thư viện trong 30 giây

Mỗi module phải `use` trước khi gọi:

```python
use std/json
use std/str

fn main():
    let s = str.trim("  ViScript  ")
    let j = json.encode({ten: s, phien_ban: 2})
    match j:
        Ok(text): print(text)
        Err(e): print("lỗi mã hoá: " + e.message)
```

Quy ước:

- Tên đầy đủ là `module.hàm` (`json.encode`, `path.join`), không phải `std/json.encode`.
- Nhiều hàm có **method sugar** trên giá trị: `s.trim()` ≡ `str.trim(s)`,
  `xs.sort()` ≡ `list.sort(xs)`, `m.get_or(k, 0)` ≡ `map.get_or(m, k, 0)`.
- Tra chữ ký ngay trong REPL: `vis repl` rồi `:doc str.split`, `:doc map.entries` (method lõi, không thuộc API-STD) (không cần
  rời phiên); ngoài shell dùng `vis explain`/`agent/API-STD.txt`.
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
use std/json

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

`Error` là bản ghi dựng sẵn `{ message: str, source: Error?, span: Span?, kind: str, code: str }`
(từ `ST-1417`; `kind` mặc định `"error"`, `code` mặc định `""`, 3 trường cũ vẫn hợp lệ; `Result.context`
kế thừa `kind`/`code` của `Error` gốc); in lỗi bằng `e.message`, không nối chuỗi `e` trực tiếp.

Khi viết `test fn`/`bench fn`: `assert_eq(a, b[, msg])` và `assert_ne(a, b[, msg])` so `==` ngữ
nghĩa và khi sai trap `VS0501` kèm diff cấu trúc theo đường dẫn (`$`, `[i]`, `["k"]`, `.field`,
`::Variant.i`, bytes); `assert_err(r[, msg])` đòi `Result.Err` (gặp `Ok`/không phải `Result` ⇒
trap); `assert cond[, msg]` vẫn là dạng ngắn. `bench fn tên():` khai báo micro-benchmark, chạy
bằng `vis bench` (đo trong tiến trình, `--warmup`/`--iters`/`--samples`, báo min/median/p95/max/mean ns/vòng; `--list`/`--json`/`--filter`).

Kiểm toán 0.9-B (`ST-1245`) trên 461 hàm `API-STD` của `v0.12.0`: **181** hàm trả `Result[_, Error]`,
**64** hàm trả `Option`/`T?`, **216** hàm còn lại không có kênh lỗi; `ST-1373/VD-1007` thêm 5 hàm
`Result[_, Error]` (`text.normalize`, 4 hàm `compress`) và 3 hàm không kênh lỗi (`text.casefold`,
`text.graphemes`, `text.word_count`); tiếp đó `ST-1375` thêm 6 `Result` (`time.*`), `ST-1376` thêm 3 `Result`
(`coll.sorted_*`/`merge_sorted`) + 6 `Result` (`testing.*`) + 2 không kênh (`coll.rotate_*`), `ST-1379` thêm
6 `Result` (`net.*` UDP/DNS), `ST-1380` thêm 6 `Result` (`shell.*`), `ST-1382` thêm 1 `Result`
(`crypto.blake3_bytes`) + 1 không kênh (`crypto.blake3`), `ST-1385` thêm 2 `Result` (`time.zone_offset`/`format_rfc3339_zone`), `ST-1393` thêm 32 `Result` + 31 không kênh (`std/time` kiểu thời gian) ⇒ hiện hành **565** hàm = **248** `Result` + **64** `Option` + **253** không kênh (`v0.13.0`: 502 = 216 + 64 + 222). Mọi lỗi dữ liệu/parse/I-O
của hàm `Result` đều trả `Err(Error)`; 13 hàm đã siết lỗi kiểu phần tử/khoá/giá trị
(`args.parse`, `csv.column`, `csv.encode_with`, `http.request`, `http.request_timeout`,
`log.with_fields`, `proc.run`, `proc.run_out`, `proc.run_with`, `proc.run_with_out`, `proc.spawn`,
`proc.spawn_with`, `str.from_chars`) từ trap `VS0501` sang `Err` dữ liệu, `kiem_sig` hoãn kiểm
phần tử container cho mọi hàm `Result` (mở đường `Err` cho `base64.encode`/`encode_url`,
`sqlite.execute`/`query`/`query_one`/`explain`), và `sqlite.transaction` trả `Err` sau rollback
khi callback trả không phải `Result`. `list.repeat([], n)` rỗng trả ngay (không treo). Trap còn
lại chỉ cho bất biến kiểu/ngôn ngữ (`VS0501` sai kiểu/tiền điều kiện đã ghi rõ cho hàm không
`Result`, kể cả **6** ngoại lệ `Option`), thiếu host/cap (`VS0604`), tràn số (`VS0507`), `panic`,
các trần tài nguyên có chủ đích trong bảng bên dưới và lỗi giữa luồng khi kéo `stream` (hợp đồng
stream chưa có kênh lỗi). Tổng cộng **56** hàm không `Result` + **6** hàm `Option` vẫn trap
`VS0501`/`VS0507` (ngoại lệ đã đóng băng ở `v0.12.0`, ghi rõ theo tài liệu từng hàm).

## 3. Bản đồ 36 module

| Module | Nhóm | Số hàm | Hàm tiêu biểu |
|---|---|---|---|
| `std/str` | Chuỗi Unicode | 61 | `split`, `split_once`, `split_inclusive`, `split_terminator`, `split_whitespace`, `trim`, `reverse`, `remove_prefix`, `remove_suffix`, `replace`, `pad_left`, `pad_right`, `center`, `parse_int`, `parse_float`, `parse_bool`, `chars`, `from_chars`, `lines`, `matches`, `rfind`, `slice`, `to_fixed`, `is_alphabetic`, `escape_html` |
| `std/list` | Danh sách | 55 | `sort`, `sort_by`, `min_by`/`max_by`, `remove_at`, `map`/`filter` (method), `slice`, `take`, `drop`, `first`, `last`, `find`, `position`, `stdev`, `count`, `take_while`, `drop_while`, `any`, `all`, `chunk`, `chunks_exact`, `flatten`, `unique`, `dedup`, `zip`, `reduce`, `mean`, `take_last`, `frequency`, `get_or`, `group_by`, `partition` |
| `std/map` | Ánh xạ | 14 | `keys`, `keys_sorted`, `values`, `get`, `get_or`, `insert`, `remove`, `merge`, `invert`, `filter`, `contains_key`, `from_entries` |
| `std/path` | Đường dẫn thuần chuỗi | 16 | `join`, `join_all`, `ancestors`, `components`, `basename`, `dirname`, `ext`, `stem`, `is_absolute`, `is_relative`, `normalize`, `relative`, `strip_prefix`, `with_extension`, `with_file_name`, `with_stem` |
| `std/fs` | Tệp/thư mục | 35 | `exists`, `size`, `modified`, `read_json`, `write_json`, `is_file`, `is_dir`, `is_symlink`, `read_link`, `canonicalize`, `current_dir`, `list`, `read`, `read_lines`, `read_lines_stream`, `read_bytes`, `read_raw`, `walk`, `glob`, `write`, `write_bytes`, `write_raw`, `append`, `mkdir`, `mkdir_all`, `remove`, `remove_dir`, `remove_all`, `copy`, `copy_all`, `rename`, `replace`, `write_lines`, `temp_dir`, `temp_file` |
| `std/json` | JSON (cột tên là danh sách chọn lọc; đầy đủ theo `vis doc --std`) | 30 | `encode`, `encode_lines`, `encode_pretty`, `decode`, `decode_lines`, `decode_lines_stream`, `get_path`, `get_path_str`, `get_path_list`, `get_path_map`, `pointer_str`, `set_path`, `remove_path`, `set_pointer`, `remove_pointer`, `pointer`, `merge_patch`, `as_int`, `as_str`, `as_list`, `as_map` |
| `std/csv` | CSV RFC 4180 | 9 | `parse`, `encode`, `parse_with`, `encode_with`, `column_index`, `column`, `records`, `encode_records`, `stream` |
| `std/decimal` | `ST-1706`: số thập phân chính xác `Decimal { mantissa, scale }` — `parse`/`from_int`/`from_parts`/`to_str`/`to_float`/`add`/`sub`/`mul`/`div`/`round`/`neg`/`abs`/`cmp`/`is_zero`/`scale`/`mantissa` (16 hàm, scale `0..=18`, chuẩn hoá, làm tròn nửa ra xa 0, `Err` khi tràn/chia 0/sai dữ liệu) |
| `std/toml` | TOML subset + offset/local date-time | 2 | `decode`, `encode` |
| `std/ini` | INI phẳng | 2 | `parse`, `encode` |
| `std/time` | Thời gian UTC + RFC 3339 + IANA/DST + 7 kiểu hạng nhất | 85 | `now_ms`, `monotonic_ms`, `monotonic_ns`, `from_utc`, `format`, `format_utc`, `parse_utc`, `parse_with`, `parse_rfc3339`, `format_rfc3339`, `format_rfc3339_offset`, `zone_offset`, `format_rfc3339_zone`, `add_ms`, `start_of_day`, `now_rfc3339`, `parse_duration`, `format_duration`, `sleep_ms`, `weekday`, `add_days`, `parts`, `instant_now`/`instant_from_ms`/`instant_ms`/`instant_add_ms`/`instant_diff_ms`/`instant_format_utc`, `datetime_now`/`datetime_from_ms`/`datetime_parse`/`datetime_format`/`datetime_instant`/`datetime_ms`/`datetime_offset`/`datetime_plain`/`datetime_add_ms`/`datetime_weekday`, `zone`/`zone_utc`/`zone_fixed`/`zone_name`/`zone_is_fixed`/`zone_offset_at`, `in_zone`/`zoned_from_ms`/`zoned_from_plain`/`zoned_instant`/`zoned_ms`/`zoned_zone`/`zoned_offset`/`zoned_format`/`zoned_plain`/`zoned_datetime`/`zoned_with_zone`/`zoned_add_ms`/`zoned_start_of_day`, `date`/`date_parse`/`date_year`/`date_month`/`date_day`/`date_weekday`/`date_format`/`date_add_days`/`date_diff_days`, `plain_time`/`plain_time_parse`/`plain_time_hour`/`plain_time_minute`/`plain_time_second`/`plain_time_ms`/`plain_time_format`/`plain_time_add_ms`, `plain_datetime`/`plain_datetime_parts`/`plain_datetime_parse`/`plain_datetime_date`/`plain_datetime_time`/`plain_datetime_weekday`/`plain_datetime_format`/`plain_datetime_add_ms`/`plain_datetime_at_offset`/`plain_datetime_ms`/`plain_datetime_from_ms` |
| `std/url` | URL/query | 6 | `parse`, `parse_query`, `build_query`, `encode`, `decode`, `join` |
| `std/regex` | Regex (`regex-lite`) | 11 | `is_match`, `find`, `find_all`, `replace_first`, `replace_all`, `split`, `captures`, `captures_all`, `group`, `is_valid`, `escape` |
| `std/math` | Toán | 44 | `abs`, `sqrt`, `pow`, `round`, `signum`, `atan`, `atan2`, `sin`, `cos`, `tan`, `asin`, `acos`, `exp`, `exp2`, `ln`, `log2`, `log10`, `cbrt`, `tanh`, `sinh`, `cosh`, `asinh`, `acosh`, `atanh`, `floor`, `ceil`, `min`, `max`, `clamp`, `gcd`, `lcm`, `is_prime`, `is_finite`, `pi`, `e` |
| `std/bytes` | Byte thô | 80 | `from_str`, `get`, `from_list`, `from_hex`, `to_str`, `list`, `len`, `slice`, `hex`, `concat`, `starts_with`, `ends_with`, `starts_with_ignore_ascii_case`, `ends_with_ignore_ascii_case`, `find_ignore_ascii_case`, `contains_ignore_ascii_case`, `eq_ignore_ascii_case`, `to_ascii_lowercase`, `to_ascii_uppercase`, `index_of`, `last_index_of`, `contains`, `count`, `count_ignore_ascii_case`, `split`, `split_inclusive`, `split_terminator`, `is_ascii`, `is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`, `is_ascii_whitespace`, `is_ascii_hexdigit`, `is_ascii_lowercase`, `is_ascii_uppercase`, `is_ascii_control`, `is_ascii_graphic`, `is_ascii_punctuation`, `is_empty`, `repeat`, `reverse`, `remove_prefix`, `remove_suffix`, `strip_prefix`, `strip_suffix`, `chunks`, `windows`, `chunks_exact`, `rchunks`, `replace`, `splitn`, `replace_n`, `join`, `split_once`, `rsplit_once`, `rsplit`, `rsplitn`, `replace_first`, `replace_last`, `trim`, `trim_start`, `trim_end`, `trim_matches`, `trim_start_matches`, `trim_end_matches`, `trim_ascii`, `trim_ascii_start`, `trim_ascii_end`, `read_u16_le/be`, `read_u32_le/be`, `read_u64_le/be`, `write_u16_le/be`, `write_u32_le/be`, `write_u64_le/be` |
| `std/bit` | Phép bit 64-bit bù hai (`shl`/`shr`/`ushr` trả `Result[int, Error]`; số đếm ngoài `0..=63` ⇒ `Err`) | 7 | `band`, `bor`, `bxor`, `bnot`, `shl`, `shr`, `ushr` |
| `std/crypto` | Băm/HMAC + CSPRNG + BLAKE3 (kể cả keyed) | 16 | `sha256`, `sha512`, `sha256_bytes`, `sha512_bytes`, `hmac_sha256`, `hmac_sha512`, `ct_eq`, `hex_encode`, `hex_decode`, `random_bytes`, `random_token`, `uuid_v4`, `blake3`, `blake3_bytes`, `blake3_keyed`, `blake3_keyed_bytes` |
| `std/hash` | Checksum (không mật mã) | 1 | `crc32` (CRC-32 IEEE, cùng giá trị Python `zlib.crc32`) |
| `std/base64` | Base64 | 12 | `encode`, `decode`, `encode_url`, `decode_url`, `encode_str`, `decode_str`, `encode_bytes`, `decode_bytes`, `encode_url_bytes`, `decode_url_bytes`, `encode_url_str`, `decode_url_str` |
| `std/env` | Môi trường (cần `cap[Env]` dưới chế độ quyền từ `v0.13.0`) | 10 | `get`, `get_or`, `require`, `has`, `vars`, `os`, `arch`, `home_dir`, `temp_dir`, `parse` |
| `std/io` | Vào/ra (`is_tty`/`read_line`/`read_stdin` cần `cap[Term]` từ `v0.13.0`) | 5 | `eprint`, `eprintln`, `read_line`, `read_stdin`, `is_tty` |
| `std/args` | Tham số CLI | 2 | `parse`, `help` |
| `std/log` | Log stderr (không cần `cap[Term]`) | 5 | `debug`, `info`, `warn`, `error`, `with_fields` |
| `std/proc` | Tiến trình ngoài | 8 | `run`, `run_with`, `run_out`, `run_with_out`, `spawn`, `spawn_with`, `pid`, `exit` |
| `std/net` | TCP + UDP + DNS | 16 | `listen`, `accept`, `accept_timeout`, `connect`, `connect_timeout`, `read`, `write`, `close`, `close_listen`, `local_addr`, `udp_bind`, `udp_local_addr`, `udp_send_to`, `udp_recv_from`, `udp_close`, `resolve` |
| `std/http` | HTTP client + server | 28 | `get`, `get_bytes`, `get_bytes_timeout`, `get_json`, `get_json_timeout`, `get_resp`, `get_resp_bytes`, `get_resp_bytes_timeout`, `get_resp_timeout`, `get_timeout`, `head`, `head_timeout`, `post`, `post_json`, `request`, `request_timeout`, `request_bytes`, `request_bytes_timeout`, `put`, `patch`, `delete`, `serve`, `serve_once`, `resp`, `resp_bytes`, `sse`, `json`, `parse_multipart` |
| `std/sqlite` | SQLite | 35 | `open`, `open_with`, `close`, `execute`, `execute_batch`, `query`, `query_one`, `explain`, `tables`, `table_exists`, `index_exists`, `columns`, `indexes`, `index_columns`, `primary_keys`, `schema_sql`, `data_version`, `schema_version`, `user_version`, `application_id`, `journal_mode`, `database_list`, `last_insert_rowid`, `changes`, `begin`, `commit`, `rollback`, `in_transaction`, `transaction`, `as_int`, `as_str`, `as_float`, `as_bool`, `row_maps`, `row_map` |
| `std/rand` | Ngẫu nhiên | 8 | `seeded`, `int`, `float`, `bool`, `bytes`, `uuid`, `choice`, `shuffle` |
| `std/semver` | SemVer 2.0.0 | 2 | `is_valid`, `compare` |
| `std/term` | Terminal/màu/bảng (cần `cap[Term]` dưới chế độ quyền từ `v0.13.0`) | 4 | `supports_color`, `paint`, `table`, `width` |
| `std/text` | Unicode thực dụng (NFC/NFD/NFKC/NFKD, casefold xấp xỉ, grapheme xấp xỉ, đếm từ) | 4 | `normalize`, `casefold`, `graphemes`, `word_count` |
| `std/compress` | gzip/zlib/deflate trên `bytes`, `encode_level` mức 0..=9 (trần giải nén 64 MiB chống zip-bomb) | 9 | `deflate_encode`, `deflate_decode`, `deflate_encode_level`, `gzip_encode`, `gzip_decode`, `gzip_encode_level`, `zlib_encode`, `zlib_decode`, `zlib_encode_level` |
| `std/coll` | Thuật toán bộ sưu tập thuần (sắp/trộn/xoay) | 5 | `sorted_insert`, `sorted_remove`, `merge_sorted`, `rotate_left`, `rotate_right` |
| `std/testing` | Assertion trả `Result`, không panic | 6 | `assert_eq`, `assert_ne`, `assert_true`, `assert_false`, `assert_ok`, `assert_err` |
| `std/shell` | Quote/join/split argv POSIX & Windows (thuần) | 6 | `quote_posix`, `quote_windows`, `join_posix`, `join_windows`, `split_posix`, `split_windows` |
| `std/sync` | Đồng bộ MVP: `AtomicInt`/`AtomicBool`/`Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore` closure-scoped (không poison, tái nhập ⇒ `Err`, `Pending` ⇒ trap) | 26 | `atomic_int_new/load/store/add/sub/swap/cas`, `atomic_bool_new/load/store/swap/cas`, `mutex_new`, `mutex_with`, `rwlock_new/read/write`, `once_new`, `once_with`, `waitgroup_new/add/done/wait`, `semaphore_new/available/with` |
| **Tổng** | **36 module** | **685** | `vis doc --std` in toàn bộ chữ ký |

Từ `v0.12.0` (`ST-1297`/`VD-952`), các **đối số đường dẫn** của `std/fs` và `std/path` nhận
`PathLike = str | path` (truyền `path(...)`/`p"..."` hoặc `str`); đuôi/tên/stem, mẫu
`fs.glob`, tiền tố `fs.temp_*` và nội dung ghi vẫn là `str`; `path.join_all` nhận
`list[str | path]` (`ST-1304`). `csv.stream` và `json.decode_lines_stream` cũng nhận `PathLike` cho đối số đường dẫn
(`ST-1302`/`VD-952`); `sqlite.open`/`open_with` nhận `PathLike` cho đường dẫn DB (`ST-1306`/`VD-953`),
`cwd` của `proc.run_with`/`run_with_out` nhận `PathLike` (`ST-1309`/`VD-954`); `cmd` của mọi hàm
`proc.run*`/`proc.spawn*` cũng nhận `PathLike` (`ST-1319`/`VD-960`).
Sai kiểu (`int`/`bool`, hoặc `path` vào tham số chuỗi thường) báo `VS0412`;
tại lịch sử `v0.12.0` số hàm giữ nguyên 461, `v0.13.0` là **502 hàm/34 module** (`std/text`, `std/compress`, `std/coll`, `std/testing`, `std/shell`; `time` RFC 3339 + IANA/DST; `net` UDP/DNS; `crypto.blake3*`; `toml` offset date-time), còn `v0.14.0` là **565 hàm/34 module**, `v0.15.0` là **594 hàm/35 module**, `v0.16.0` là **597 hàm/35 module**, `v0.17.0` là **599 hàm/35 module**, `v0.18.0` là **601 hàm/35 module**, `v0.19.0` là **603 hàm/35 module**, `v0.20.0` là **605 hàm/35 module**, `v0.21.0` là **608 hàm/35 module**, `v0.22.0` là **610 hàm/35 module** (`ST-1482` thêm `http.request_bytes`/`http.request_bytes_timeout`, `ST-1485` thêm `http.get_resp_bytes`/`http.get_resp_bytes_timeout`, `ST-1489` thêm `base64.encode_url_bytes`/`base64.decode_url_bytes`, `ST-1493` thêm `compress.deflate_encode`/`compress.deflate_decode`, `ST-1496` thêm `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`, `ST-1499` thêm `base64.encode_url_str`/`decode_url_str`, `v0.23.0` là **612 hàm/35 module** (`ST-1502` thêm `bytes.split`/`bytes.replace`), `v0.24.0` là **615 hàm/35 module** (`ST-1505` thêm `bytes.join`/`split_once`/`rsplit_once`), `v0.25.0` là **618 hàm/35 module** (`ST-1508` thêm `bytes.rsplit`/`replace_first`/`replace_last`), `v0.26.0` là **621 hàm/35 module** (`ST-1511` thêm `bytes.trim`/`trim_start`/`trim_end`), `v0.27.0` là **624 hàm/35 module** (`ST-1514` thêm `bytes.last_index_of`/`contains`/`count`), `v0.28.0` là **627 hàm/35 module** (`ST-1517` thêm `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches`), `v0.29.0` là **630 hàm/35 module** (`ST-1520` thêm `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`), `v0.30.0` là **632 hàm/35 module** (`ST-1523` thêm `bytes.splitn`/`bytes.replace_n`), `v0.31.0` là **635 hàm/35 module** (`ST-1526` thêm `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`), `v0.32.0` là **637 hàm/35 module** (`ST-1529` thêm `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`), `v0.33.0` là **639 hàm/35 module** (`ST-1532` thêm `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`), `v0.34.0` là **640 hàm/35 module** (`ST-1535` thêm `bytes.count_ignore_ascii_case`), `v0.35.0` là **641 hàm/35 module** (`ST-1538` thêm `bytes.rsplitn`), `v0.36.0` là **642 hàm/35 module** (`ST-1541` thêm `bytes.split_inclusive`), `v0.37.0` là **643 hàm/35 module** (`ST-1544` thêm `bytes.split_terminator`), `v0.38.0` là **648 hàm/35 module** (`ST-1547` thêm `bytes.is_ascii*` 5 vị từ), `v0.39.0` là **654 hàm/35 module** (`ST-1550` thêm 6 vị từ phân loại ASCII), `v0.40.0` là **657 hàm/35 module** (`ST-1553` thêm `bytes.is_empty`/`repeat`/`reverse`), `v0.41.0` là **661 hàm/35 module** (`ST-1556` thêm 4 hàm tiền tố/hậu tố), `v0.42.0` là **663 hàm/35 module** (`ST-1559` thêm `bytes.chunks`/`bytes.windows`), `v0.43.0` là **665 hàm/35 module** (`ST-1562` thêm `bytes.chunks_exact`/`bytes.rchunks`), `v0.44.0` giữ **665 hàm/35 module** (refactor kiến trúc & hiệu năng `stream_pull`, không đổi API), `v0.45.0` giữ **665 hàm/35 module** (nội suy ghi trực tiếp buffer `show_into`, không đổi API), `v0.46.0` giữ **665 hàm/35 module** (định dạng `Show`/JSON không cấp phát tạm, không đổi API), `v0.47.0` giữ **665 hàm/35 module** (băm FNV cho `EnvMap` interpreter, không đổi API), `v0.48.0` giữ **665 hàm/35 module** (fast-path ngân sách tắt, không đổi API), `v0.49.0` giữ **665 hàm/35 module** (đường nóng interpreter, không đổi API), `v0.50.0` giữ **665 hàm/35 module** (FNV bảng ký hiệu nội bộ interpreter, không đổi API), `v0.51.0` giữ **665 hàm/35 module** (assign_depth nhanh cho `xs[i] = v`, không đổi API), `v0.52.0` giữ **665 hàm/35 module** (int op int trong `HExpr::Bin`, không đổi API), `v0.53.0` giữ **665 hàm/35 module** (assign-var fast path + inline value-ops, không đổi API), `v0.54.0` giữ **665 hàm/35 module** (`x = x + rhs`, không đổi API), `v0.55.0` giữ **665 hàm/35 module** (bỏ `charge` khi ngân sách tắt, không đổi API), `v0.56.0` giữ **665 hàm/35 module** (tách charge inline fast path, không đổi API); `std/time` 85 hàm — 7 kiểu thời gian hạng nhất + IANA/DST gap/fold; `std/toml` local date/time/local date-time).

Giá trị `path` dùng được **method sugar** của `std/path` (`ST-1300`/`VD-952`):
`p.basename()`, `p.dirname()`, `p.ext()`, `p.stem()`, `p.normalize()`, `p.is_absolute()`,
`p.is_relative()`, `p.join("b")`, `p.relative(p"a/b")`, `p.strip_prefix("a")`,
`p.with_extension("md")`, `p.with_file_name("x")`, `p.with_stem("y")`, `p.ancestors()`,
`p.components()` — cùng ngữ nghĩa `path.<tên>(p, ...)`, đối số phụ nhận `PathLike`.

**Quyền `cap[Env]`/`cap[Term]` (từ `v0.13.0`, `ST-1387`, `ADR-039`)**: dưới chế độ
quyền (`--strict-caps` mặc định hoặc chương trình khai ít nhất một cap), `std/env` cần `cap[Env]` theo tên
biến (`cap[Env] @ "NAME"`, nhiều tham số hợp allowlist; `cap[Env]` trần/`@ "*"` cho mọi biến) và
`std/term.*` + `io.is_tty`/`io.read_line`/`io.read_stdin` cần `cap[Term]`; thiếu ⇒ trap `VS0604` (exit 2).
`env.parse`, `io.eprint`/`io.eprintln`, `print`/stdout, `std/log` không cần `cap[Term]`. Chi tiết đặc tả:
[`../SPEC.md`](../SPEC.md) §6.2/§6.3, §4.12 bên dưới, [`nang-cap-0.12-len-0.13.md`](nang-cap-0.12-len-0.13.md) §1.10.

Tra cứu nhanh toàn bộ chữ ký: `vis doc --std` (hoặc `--format html --out api/` để có trang
tĩnh). Chi tiết biên của từng hàm (âm/clamp/rỗng/tràn) nằm ở bảng hàm `std/<module>` trong
[`../CHEAT-SHEET-ViScript.md`](../../CHEAT-SHEET-ViScript.md) §9.

## 4. Hướng dẫn theo tác vụ

### 4.1. Chuỗi và Unicode

Unicode/tiếng Việt thực hành (byte vs scalar, NFD, sort, emoji): [`xu-ly-unicode.md`](xu-ly-unicode.md).

ViScript đếm **scalar Unicode**, không phải byte: `str.byte_len("ế")` = 3 nhưng
`str.char_count("ế")` = 1. `str.slice` cũng theo scalar.

```python
use std/str

fn main():
    let dong = "  an:12  "
    let sach = str.trim(dong)
    match str.split_once(sach, ":"):
        Some(parts):
            print(str.title(str.trim(parts[0])))
            # parse_int_or: cùng cú pháp chặt, sai/tràn ⇒ giá trị mặc định (không trap).
            print(str.parse_int_or(str.trim(parts[1]), 0))
            print(str.parse_float_or(str.trim(parts[1]), 0.0))  # 12.0
            print(str.parse_bool_or(str.trim(parts[0]), false))  # cờ "true"/"false"
        None:
            print("dòng sai định dạng")
    print(str.remove_prefix("abc", "ab"))    # c
    print(str.remove_suffix("abc", "bc"))    # a
    print(str.reverse("aế"))                 # ếa (đảo scalar, không byte)
    print(str.slice("ViScript", 2, 7))       # Scrip
    print(str.slice("ViScript", -4, 99))    # ript
```

Các hàm cùng họ (không trap trừ khi ghi rõ):

| Hàm | Nghĩa |
|---|---|
| `str.starts_with(s, p)` / `str.ends_with(s, p)` | tiền tố/hậu tố, so theo **chuỗi con** (không phải scalar). |
| `str.is_ascii_alphanumeric(s)` | `A-Z a-z 0-9`; chuỗi rỗng ⇒ `false`. |
| `str.is_ascii_digit(s)` | chỉ `0-9`; rỗng ⇒ `false`. |
| `str.is_ascii_whitespace(s)` | khoảng trắng ASCII; rỗng ⇒ `false`. |
| `str.is_blank(s)` | rỗng **hoặc** mọi scalar là khoảng trắng Unicode ⇒ `true` (`""` ⇒ `true`). |
| `str.replace_last(s, from, to)` | thay **lần cuối**; `from` không có ⇒ nguyên văn. |
| `str.rsplit(s, sep)` | tách từ phải; kết quả **đảo** so với `str.split` (`"a,b,c"` ⇒ `["c","b","a"]`). |
| `str.rsplit_once(s, sep)` | `Some([trước, sau])` tại dấu **cuối** (`"a=b=c"` ⇒ `["a=b","c"]`); không có ⇒ `None`. |
| `str.strip_suffix(s, p)` | bỏ hậu tố một lần ⇒ `str?`; không khớp ⇒ `None`. |
| `str.trim_start/trim_end(s)` | bỏ khoảng trắng Unicode một phía. |
| `str.trim_matches(s, p)` | bỏ lặp `p` ở **cả hai** phía (`"xxabcxx"` ⇒ `"abc"`). |
| `str.trim_start_matches`/`str.trim_end_matches(s, p)` | như trên, một phía. |

Mẫu đầy đủ: [`../web/server/static/content/examples/chuoi-bao-cao.vis`](../../web/server/static/content/examples/chuoi-bao-cao.vis),
[`../web/server/static/content/examples/chuoi-unicode.vis`](../../web/server/static/content/examples/chuoi-unicode.vis). Hướng dẫn thực hành: [`xu-ly-chuoi.md`](xu-ly-chuoi.md).

#### `std/text` và `std/compress` (từ `v0.13.0`)

`use std/text` (`ST-1373/VD-1007`, `ADR-039`):

| Hàm | Chữ ký | Ngữ nghĩa và giới hạn |
|---|---|---|
| `text.normalize` | `(str, str) -> Result[str, Error]` | Chuẩn hoá đầy đủ NFC/NFD/NFKC/NFKD (qua `unicode-normalization`); `form` khác 4 giá trị ⇒ `Err(Error)` dữ liệu, không trap. |
| `text.casefold` | `(str) -> str` | **Xấp xỉ** full casefold: hạ chữ thường Unicode (`char::to_lowercase`) cộng `ß`/`ẞ` → `ss`, `ς` → `σ`. **Không** phải Unicode CaseFolding đầy đủ: chưa gộp ligature `ﬁ`/`ﬀ`, một số ký hiệu tương thích và lớp tương đương hiếm; đủ cho so khớp không phân biệt hoa/thường Việt/Anh/Đức cơ bản. |
| `text.graphemes` | `(str) -> list[str]` | Tách cụm grapheme **xấp xỉ** UAX #29: base + combining mark, variation selector, emoji modifier (skin tone), tag sequence, ZWJ, cặp regional indicator (cờ), CRLF. **Giới hạn đã biết**: không triển khai đầy đủ Hangul jamo, Indic conjunct viết lại, keycap tổ hợp lạ hay quy tắc GB9c — chuỗi đó có thể bị tách nhiều cụm hơn UAX #29 chuẩn. |
| `text.word_count` | `(str) -> int` | Đếm từ theo khoảng trắng Unicode (`split_whitespace`), không dùng từ điển hình thái học/word-break; phù hợp tiếng Việt (từ cách bằng khoảng trắng). |

`use std/compress` (`ST-1373/VD-1007`, `ADR-039`, `flate2` `rust_backend`):

| Hàm | Chữ ký | Ngữ nghĩa và giới hạn |
|---|---|---|
| `compress.gzip_encode` | `(bytes) -> Result[bytes, Error]` | Nén gzip (RFC 1952) trên `bytes`. |
| `compress.gzip_decode` | `(bytes) -> Result[bytes, Error]` | Giải nén gzip bằng `MultiGzDecoder` (nhận nhiều member nối tiếp). |
| `compress.zlib_encode` | `(bytes) -> Result[bytes, Error]` | Nén zlib (RFC 1950) trên `bytes`. |
| `compress.zlib_decode` | `(bytes) -> Result[bytes, Error]` | Giải nén zlib. |
| `compress.deflate_encode` | `(bytes) -> Result[bytes, Error]` | Từ `v0.20.0` (`ST-1493/VD-1064`): nén DEFLATE thô RFC 1951 (không header zlib/gzip, không checksum). |
| `compress.deflate_decode` | `(bytes) -> Result[bytes, Error]` | Từ `v0.20.0`: giải nén DEFLATE thô RFC 1951; dữ liệu hỏng/vượt trần 64 MiB ⇒ `Err(Error)` dữ liệu. |
| `compress.gzip_encode_level` | `(bytes, int) -> Result[bytes, Error]` | Từ `v0.21.0` (`ST-1496/VD-1066`): nén gzip với mức `0..=9` (`0` stored, `9` tối đa, `6` = mặc định); ngoài khoảng ⇒ `Err(Error)` dữ liệu. |
| `compress.zlib_encode_level` | `(bytes, int) -> Result[bytes, Error]` | Từ `v0.21.0`: nén zlib với mức `0..=9`; ngoài khoảng ⇒ `Err(Error)` dữ liệu. |
| `compress.deflate_encode_level` | `(bytes, int) -> Result[bytes, Error]` | Từ `v0.21.0`: nén DEFLATE thô RFC 1951 với mức `0..=9`; ngoài khoảng ⇒ `Err(Error)` dữ liệu. |

Cả 9 hàm `std/compress` giới hạn đầu ra giải nén ở **64 MiB** (`COMPRESS_MAX_OUTPUT_BYTES`) để chống zip-bomb; dữ liệu hỏng hoặc vượt trần trả `Err(Error)` dữ liệu (không panic/trap), đọc từng khối 8 KiB nên RAM tạm không phụ thuộc kích thước khai báo trong luồng nén. Ba định dạng gzip/zlib/deflate phân biệt, không tự nhận dạng chéo; các hàm `*_encode_level` chỉ đổi mức nén encoder (`Compression::new(level)`), `*_decode` không đổi. Hai module thêm 8 hàm (lịch sử `v0.13.0`): 5 hàm `Result[_, Error]` (`text.normalize` + 4 hàm `compress`) và 3 hàm không kênh lỗi (`text.casefold`, `text.graphemes`, `text.word_count`), góp phần đưa `API-STD` lên **502 hàm / 34 module** tại `v0.13.0`; `ST-1493` thêm 2 hàm `compress.deflate_*` (`Result[bytes, Error]`, `v0.20.0` 605/35) và `ST-1496` thêm 3 hàm `compress.*_encode_level` đưa `main` hướng `v0.21.0` lên **608/35**.

#### `std/coll`, `std/testing`, `std/shell` (từ `v0.13.0`)

`use std/coll` (`ST-1376/ADR-039`, thuần trên `list[T]`):

| Hàm | Chữ ký | Ngữ nghĩa và giới hạn |
|---|---|---|
| `coll.sorted_insert` | `(list[T], T) -> Result[list[T], Error]` | Chèn tại **biên dưới** (trước phần tử so bằng) trong list đã sắp tăng; list không sắp tăng/`NaN`/không so được/tràn `LIST_MAX_ELEMS` ⇒ `Err(Error)` (kiểm trước khi dựng kết quả). |
| `coll.sorted_remove` | `(list[T], T) -> Result[list[T], Error]` | Xoá **một lần xuất hiện đầu** (theo `cmp_value`); không có ⇒ trả list y hệt; cùng điều kiện `Err` như trên. |
| `coll.merge_sorted` | `(list[T], list[T]) -> Result[list[T], Error]` | Trộn **ổn định** hai list đã sắp tăng (bằng nhau lấy từ `a` trước); không sắp/`NaN`/tràn ⇒ `Err(Error)`. |
| `coll.rotate_left` / `coll.rotate_right` | `(list[T], int) -> list[T]` | Xoay vòng theo modulo độ dài; `n` âm đảo chiều; rỗng ⇒ `[]`; không panic kể cả `n = i64::MIN`; không đổi list gốc. |

`use std/testing` (`ST-1376/ADR-039`): `assert_eq`, `assert_ne`, `assert_true`, `assert_false`, `assert_ok`,
`assert_err` — mọi hàm trả `Result[(), Error]`; đạt ⇒ `Ok(())`, sai ⇒ `Err(Error)` dữ liệu **không
panic/trap**; `assert_eq`/`assert_ne` so bằng `==` ngữ nghĩa; `assert_ok`/`assert_err` kiểm biến thể
`Result[T, Error]`; thông điệp định dạng giá trị gọn có trần an toàn (độ sâu 6, khoảng 240 ký tự).

`use std/shell` (`ST-1380/ADR-039`): `quote_posix`, `quote_windows`, `join_posix`, `join_windows`,
`split_posix`, `split_windows` — thuần Rust, **không chạy shell**, tất cả trả `Result[..., Error]`, gặp
NUL ⇒ `Err`; `quote_posix` giữ nguyên tập an toàn `[A-Za-z0-9_@%+=:,./-]`, rỗng ⇒ `''`, còn lại bọc nháy
đơn (`'` ⇒ `'\''`); `quote_windows` theo `CommandLineToArgvW`/MSVCRT (không phải escaping của `cmd.exe`);
`join_*` quote từng phần tử rồi nối bằng một dấu cách, rỗng ⇒ `""`; `split_posix` tokenize nhẹ `'...'`/
`"..."`/backslash, tách theo space/tab/newline/CR, **không** expansion/command substitution (giữ nguyên
`$x`, backtick, `;|&`), không xử lý line-continuation/glob/`~`; `split_windows` chỉ tách space/tab;
trần kết quả `STR_MAX_BYTES` (10^7 byte).

```python
use std/coll
use std/testing
use std/shell

fn main():
    match coll.sorted_insert([1, 3, 5], 4):
        Ok(xs): print(xs)               # [1, 3, 4, 5]
        Err(e): print(e.message)
    print(coll.rotate_left([1, 2, 3, 4], 1))   # [2, 3, 4, 1]
    print(coll.rotate_right([1, 2, 3, 4], -1)) # [2, 3, 4, 1]
    match testing.assert_eq(1 + 1, 2):
        Ok(_): print("dat")
        Err(e): print(e.message)
    match shell.quote_posix("a b"):
        Ok(s): print(s)                 # 'a b'
        Err(e): print(e.message)
```

### 4.2. Danh sách, map, set

Hàm, closure, HOF và pipe `|>` thực hành: [`xu-ly-ham.md`](xu-ly-ham.md).
Generic nâng cao (record/enum, method, bound chưa enforce): [`xu-ly-generic.md`](xu-ly-generic.md).
Map/set chuyên sâu: [`xu-ly-map-va-set.md`](xu-ly-map-va-set.md). Biến đổi dãy nâng cao (zip, chunk,
group_by, binary_search, thống kê): [`xu-ly-bien-doi-day.md`](xu-ly-bien-doi-day.md).

`map`/`filter`/`each` là **method** trả list ngay (eager). `list.*` là hàm thư viện cho
sort/chunk/analytics. `slice` cắt theo phần tử, âm tính từ cuối, **không trap**; `take`/
`drop` vẫn trap khi `n < 0` (quy ước cũ).

**`stream[T]` adapter lười** (`ST-1386`, từ `v0.13.0`; `ST-1415` thêm `try_collect`/`try_for_each`): `stream[T]` có **22**
phương thức lõi — 8 gốc (`map`, `filter_map`, `filter`, `take`, `skip`, `collect`, `count`, `first`) + 12
adapter/tiêu thụ: lười `flat_map(fn(T) -> list[U] | stream[U])` (stream lồng bung lười từng phần tử, `ST-1423`), `take_while(fn(T) -> bool)`,
`drop_while(fn(T) -> bool)`, `enumerate()` (cặp `tuple[int, T]` như `list.enumerate`), `chain(stream[T] |
list[T])`, `zip(stream[T] | list[T])`; tiêu thụ `fold(init, fn(acc, x) -> U)`, `any(fn(T) -> bool)`,
`all(fn(T) -> bool)`, `find(fn(T) -> bool) -> T?`, `last() -> T?`, `nth(int) -> T?` (âm/ngoài biên ⇒
`None`), `try_collect()` (trên `stream[Result[T,E]]` ⇒ `Result[list[T], E]`), `try_for_each(fn(T) -> ())`
(trên `stream[Result[T,E]]` ⇒ `Result[(), E]`; dừng sớm ở `Err`, không kéo thừa). Tyck kiểm callback/arity/kiểu (`VS0412`/`VS0401`); parity interp≡VM; `Value` vẫn 32B.
**Giới hạn:** chưa có `Iterator[T]`/`.lazy()`/`for await`;
`try_collect`/`try_for_each` chỉ bắt `Err` phần tử, lỗi nguồn vẫn trap; `zip` kéo phía ngắn hơn trước nên không kéo thừa phía dài khi ước lượng được độ dài (List/Set/Range…, `ST-1409`; không ước lượng được vẫn có thể kéo thừa 1 phần tử); `vis doc --std
--methods` hiện xuất **99** phương thức lõi (98 hàng `METHODS` + `SHOW_UNIVERSAL`).

```python
use std/list
use std/map

fn main():
    let xs = [3, 1, 2, 4]
    print(list.slice(xs, 1, 3))                 # [1, 2]
    print(xs.filter(n => n % 2 == 0))           # [2, 4]
    print(list.median([1.0, 2.0, 3.0, 4.0]))    # Some(2.5)
    let dem = list.frequency(["a", "b", "a"])    # {"a": 2, "b": 1}
    print(dem.get_or("a", 0))                    # 2
    print(xs.get(9))                             # None (method lõi, âm/ngoài biên)
    print(list.stdev([2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]))  # Some(2)
    print(list.find(xs, n => n > 2))             # Some(3)
    print(list.position(xs, n => n == 1))        # Some(1)
    print(list.min_by(xs, n => n))                # Some(1)
    print(list.max_by(xs, n => n))                # Some(4)
    print(list.remove_at(xs, 1))                  # [3, 2, 4]
    print(list.insert(xs, 1, 9))                  # [3, 9, 1, 2, 4] — chèn trước i, i == len ⇒ nối cuối
    print(list.drop_last(xs, 1))                  # [3, 1, 2]
    print(list.split_at(xs, 2))                   # [[3, 1], [2, 4]]
    print(list.repeat([1, 2], 2))                 # [1, 2, 1, 2] — cap 10^7 phần tử
    print(list.sum_by(xs, n => n * 2))            # 20 — cộng khoá int; khoá khác ⇒ VS0412; tràn ⇒ VS0507
    print(list.count(xs, n => n > 1))            # 2
    print(list.take_while(xs, n => n < 4))       # [3, 1]
    print(list.drop_while(xs, n => n < 4))       # [4]
    print(list.any(xs, n => n == 4))             # true
    print(list.all(xs, n => n > 0))              # true
    print(xs.first())                            # Some(3) — rỗng ⇒ None
    print(xs.last())                             # Some(4)
    print(dem.get("a"))                          # Some(2)
    print(dem.get("z"))                          # None (không trap)
    print(map.keys_sorted(dem))                  # ["a", "b"]
    print(map.values_sorted(dem))                # [2, 1] — giá trị xếp theo khoá
    print(list.min_max(xs))                      # Some([1, 4]) — rỗng ⇒ None
    print(dem.entries())                         # [["a", 2], ["b", 1]] — method, thứ tự chèn
    for (k, v) in dem.entries():
        print(k, v)                              # a 2 / b 1
    print(map.from_entries([("x", 1), ("x", 2)]))  # {"x": 2} — tuple → map, last-wins
```

Bảng bổ sung (cùng họ, đều trả list/map **mới**, không sửa tại chỗ):

| Hàm | Nghĩa |
|---|---|
| `list.contains(xs, v)` / `list.index_of` / `list.last_index_of` | tìm theo `==` của ngôn ngữ; `index_of`/`last_index_of` trả `int?`, `contains` = `index_of(...).is_some()`. `NaN` không bằng chính nó nên không bao giờ khớp. |
| `list.reverse(xs)` | đảo thứ tự, trả list mới. |
| `list.product(xs)` | tích `int` trái→phải; rỗng ⇒ `1`; tràn ⇒ `VS0507`. |
| `list.sort_desc(xs)` / `list.sort_by_desc(xs, khoa)` | sắp **giảm**, **ổn định**; `sort_by_desc` nhận hàm khoá `int|str`; phần tử/khoá không so được hoặc `NaN` ⇒ trap. |
| `list.min(xs)` / `list.max(xs)` | `T?`; rỗng ⇒ `None`; phần tử không so được/NaN ⇒ trap; bằng nhau giữ phần tử đầu. |
| `list.min_float(xs)` / `list.max_float(xs)` | `float?`; rỗng ⇒ `None`; có `NaN` ở **bất kỳ** vị trí ⇒ `None`; bằng nhau giữ phần tử **đầu**. |
| `map.filter(m, f)` | giữ cặp khi `f(k, v) == true`; trả map mới **giữ thứ tự chèn**; predicate trả không phải `bool` ⇒ trap. |

Mẫu đầy đủ: [`../web/server/static/content/examples/danh-sach-nang-cao.vis`](../../web/server/static/content/examples/danh-sach-nang-cao.vis),
[`../web/server/static/content/examples/thong-ke.vis`](../../web/server/static/content/examples/thong-ke.vis), [`../web/server/static/content/examples/danh-sach.vis`](../../web/server/static/content/examples/danh-sach.vis).
Hướng dẫn thực hành list/map/set (pipeline, sort_by, group_by/frequency, biên, COW, set): [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md).

### 4.3. JSON, TOML, CSV, INI

`json.decode` trả `Result[Json, Error]`; truy cập bằng `get_path` (dot-path) hoặc
`pointer` (RFC 6901). `merge_patch` theo RFC 7386: `Null` trong patch **xoá** khoá.

```python
use std/json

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
    # get_path_* gộp get_path + as_*: thiếu khoá/sai kiểu ⇒ None, không trap.
    match json.get_path_int(moi, "server.port"):
        Some(port): print("port {port}")
        None: print("port ?")
    # pointer_* tương tự nhưng theo RFC 6901.
    match json.pointer_int(moi, "/server/port"):
        Some(port): print("pointer port {port}")
        None: print("pointer port ?")
```

```python
use std/json

fn main():
    let v = match json.decode(r"""{"a":{"b":1},"arr":[1]}"""):
        Ok(v): v
        Err(e): panic(e.message)
    let x = Json.Str("x")
    # set_path: dot-path; tạo Obj trung gian; Arr chỉ idx < len; Null được ĐẶT (không xoá).
    match json.set_path(v, "a.b", x):
        Ok(j):
            match json.encode(j):
                Ok(s): print(s)
                Err(e): print("encode loi: " + e.message)
        Err(e): print("set loi: " + e.message)
    # remove_path: xoá nút; strict (thiếu khoá/OOB/root "" ⇒ Err), Arr dịch trái.
    match json.remove_path(v, "arr.0"):
        Ok(j):
            match json.encode(j):
                Ok(s): print(s)
                Err(e): print("encode loi: " + e.message)
        Err(e): print("remove loi: " + e.message)
    # set_pointer/remove_pointer: RFC 6901 — khoá chứa `.`/`/`/`~` viết `~0`/`~1`;
    # `-` (append) KHÔNG hỗ trợ (Err); `""` set = thay gốc, remove = Err.
    match json.set_pointer(v, "/a.b", x):
        Ok(j):
            match json.encode(j):
                Ok(s): print(s)
                Err(e): print("encode loi: " + e.message)
        Err(e): print("set ptr loi: " + e.message)
    match json.remove_pointer(v, "/a.b"):
        Ok(j):
            match json.encode(j):
                Ok(s): print(s)
                Err(e): print("encode loi: " + e.message)
        Err(e): print("remove ptr loi: " + e.message)
    # get_path_list/map: thiếu khoá hoặc sai kiểu ⇒ None.
    print(json.get_path_list(v, "arr"))
    print(json.get_path_map(v, "a"))
```

Xem thêm hướng dẫn thực hành: [`xu-ly-json.md`](xu-ly-json.md). CSV: [`xu-ly-csv.md`](xu-ly-csv.md).

Bảng bóc kiểu còn lại (đều **không trap**, sai kiểu/thiếu ⇒ `None`):

| Hàm | Nghĩa |
|---|---|
| `json.as_bool(v)` | chỉ `Bool` ⇒ `bool?`. |
| `json.as_float(v)` | `Num(Int)` hoặc `Num(Float)` hữu hạn ⇒ `float?`. |
| `json.as_list(v)` | chỉ `Arr` ⇒ `list[Json]?`. |
| `json.is_null(v)` | `v` là `Null` ⇒ `true` (khác `as_*` trả `None`). |
| `json.get_path_bool/get_path_float(v, "a.b")` | gộp `get_path` + `as_*` theo dot-path. |
| `json.pointer_bool(v, "/a/0")` | như `get_path_bool` nhưng theo **JSON Pointer** RFC 6901 (`~0`/`~1`). |
| `json.pointer_float(v, "/a/0")` | như `get_path_float` nhưng theo JSON Pointer. |

- `json.set_path`/`remove_path` dùng **dot-path** (`a.b.0`) nên khoá chứa dấu chấm không
  sửa được; `json.set_pointer`/`remove_pointer` nhận **JSON Pointer** RFC 6901
  (`/a.b`, `/x~1y`, `/t~0u`), strict như bản dot-path: thiếu khoá/OOB/`-`/scalar ⇒ `Err`,
  `Arr` xoá dịch trái, `""` set thay gốc còn remove là `Err`.
- `json.encode`/`encode_pretty` là **nghiêm**: NaN/±inf và **handle** (`chan`/`stream`/
  `task`) ⇒ `Err` nêu rõ, không ghi `null` im lặng. Bản **không nghiêm** dùng cho LSP/CLI
  vẫn best-effort ghi `null`; `cap` **luôn** `null` có chủ đích (không lộ kind/root); hàm/closure
  vẫn `null` ở cả hai (không phải dữ liệu).
- NDJSON: `json.decode_lines` đọc mỗi dòng một JSON strict, **bỏ dòng trắng nhưng vẫn đếm dòng vật lý** (`"\n\n{...}\nbad"` báo dòng `3`), trả `Err` toàn bộ (không có list một phần); BOM bị từ chối như `json.decode`. `json.encode_lines` là chiều ngược: nhận **`list[Json]`** (giá trị đã qua `json.decode`/`decode_lines` — map/float literal không tự thành `Json`), mỗi phần tử compact, nối `\n`, **không** newline cuối; `[] ⇒ Ok("")`; lỗi phần tử (NaN/±inf) ⇒ `Err` toàn bộ nêu **chỉ số phần tử**.
- CSV: `csv.parse` trả `Result[list[list[str]], Error]`, xử lý quote `""`, dấu phẩy và
  xuống dòng trong ngoặc kép; `csv.encode` xuất CRLF, không thêm CRLF cuối.
  `csv.column(rows, i)`: trả `Result[list[str], Error]`; `i < 0` ⇒ `Err` dữ liệu; hàng ngắn hơn `i` ⇒ `""`; rỗng ⇒ `Ok([])`. `csv.column_index(header, tên)` so **trim + lower** (khác `records` giữ khoá nguyên văn).
- `csv.records(rows)` biến `list[list[str]]` có **dòng tiêu đề** thành
  `list[map[str, str]]`: khoá **nguyên văn** (không trim/lowercase); header trùng tên ⇒
  **last-wins tại vị trí đầu**; hàng ngắn pad `""`; cột thừa ngoài header bị bỏ; `[]`/chỉ-header ⇒ `[]`.

- `csv.encode_records(recs, cols)` là chiều ngược: luôn ghi header `cols`, mỗi bản ghi lấy
  `cols` theo thứ tự (thiếu khoá ⇒ `""`, khoá thừa bỏ), `cols` rỗng ⇒ `Err`, `recs` rỗng ⇒
  chỉ header; dùng CRLF giữa hàng, không CRLF cuối.

```python
use std/csv

fn main():
    let recs: list[map[str, str]] = [{"ten": "An", "diem": "8"}, {"ten": "Bình", "diem": "9"}]
    match csv.encode_records(recs, ["ten", "diem"]):
        Ok(s): print(s)
        Err(e): print("lỗi: " + e.message)
```

```python
use std/csv
use std/json

fn main():
    let rows = match csv.parse("ten,diem\nAn,8\nBinh,9\n"):
        Ok(r): r
        Err(e): panic(e.message)
    for rec in csv.records(rows):
        match json.encode(rec):
            Ok(s): print(s)
            Err(e): print("lỗi: " + e.message)
```

```python
use std/csv

fn main():
    let rows = match csv.parse("ten,diem\nAn,8\nBinh,9"):
        Ok(r): r
        Err(e): panic(e.message)
    let cot0 = match csv.column(rows, 0):
        Ok(c): c
        Err(e): panic(e.message)
    print(cot0)
    match csv.column(rows, 1):
        Ok(c): print(c)
        Err(e): panic(e.message)
```

- TOML: subset bảng/mảng bảng/dotted key/inline table; từ `ST-1375` (`v0.13.0`) decode/encode **offset date-time RFC 3339** (dạng chuỗi chuẩn hoá `YYYY-MM-DDTHH:MM:SS[.frac](Z|±HH:MM)`), encode chuỗi RFC 3339 hợp lệ thành date-time không quote; từ `v0.14.0` (`ST-1393`) thêm **local date** (`1979-05-27`), **local time** (`07:32:00`), **local date-time** (`1979-05-27T07:32:00[.frac]`, dấu cách chuẩn hoá thành `T`, giữ tới 9 chữ số phân số) dạng chuỗi canonical trong `Json.Str`, encode hợp lệ không quote; ở lịch sử `v0.13.0`, local date/time/local date-time chưa hỗ trợ và trả `Err`.
- INI: biểu diễn phẳng `section.key`, trùng khoá last-wins.

Ví dụ INI parse/encode: [`../web/server/static/content/examples/ini-cau-hinh.vis`](../../web/server/static/content/examples/ini-cau-hinh.vis).

Mẫu: [`../web/server/static/content/examples/json-sua.vis`](../../web/server/static/content/examples/json-sua.vis),
[`../web/server/static/content/examples/csv-tong-hop.vis`](../../web/server/static/content/examples/csv-tong-hop.vis),
[`../web/server/static/content/examples/toml-config.vis`](../../web/server/static/content/examples/toml-config.vis).

Hướng dẫn thực hành cấu hình (TOML/INI/dotenv, merge, precedence, validate): [`xu-ly-cau-hinh.md`](xu-ly-cau-hinh.md).

### 4.4. Tệp và đường dẫn

`path.*` thuần chuỗi, không chạm đĩa. `fs.*` chạm đĩa và trả `Result`; `fs.write_json`
ghi compact, từ chối `NaN`/`inf`; `fs.read_json` đọc strict.

```python
use std/fs
use std/json
use std/path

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
    match fs.modified(p):
        Ok(ms): print("mốc sửa: {ms}")
        Err(e): print("lỗi mốc sửa: " + e.message)
    match fs.remove(p):
        Ok(_): print("đã dọn")
        Err(e): print("lỗi dọn: " + e.message)
    # Xoá thư mục: remove_dir chỉ thư mục RỖNG, remove_all xoá đệ quy.
    match fs.remove_dir("demo-fs/rong"):
        Ok(_): print("đã xoá thư mục rỗng")
        Err(e): print("lỗi: " + e.message)
    match fs.remove_all("demo-fs"):
        Ok(_): print("đã dọn cả cây")
        Err(e): print("lỗi: " + e.message)
```

Cần `use std/json` khi dùng `json.get_path`. Mẫu chạy thật cho walk/glob/copy/size/write_bytes:
[`../web/server/static/content/examples/tep-walk.vis`](../../web/server/static/content/examples/tep-walk.vis). Ví dụ JSON:
[`../web/server/static/content/examples/json-cau-hinh.vis`](../../web/server/static/content/examples/json-cau-hinh.vis) (chạy `--no-strict-caps`).

`fs.modified(p)` trả mốc sửa **epoch ms** cho tệp/thư mục thường (symlink/FIFO ⇒ `Err`; trước 1970 trả số âm). `fs.*` trả `Result` — in thẳng để thấy `Ok`/`Err` (chương trình thật match như đoạn trên): `fs.walk(root)` duyệt đệ quy tương đối so root (thư mục kèm `/`, DFS, mỗi cấp sắp theo byte, mục ẩn vẫn gồm), **bỏ symlink bên trong** nhưng **chính root thì theo** (`walk("link")` với `link -> dir` vẫn liệt kê nội dung đích); `fs.glob(root, mau)` lọc danh sách `walk`, sắp theo byte, mẫu không `/` khớp **basename** mọi tầng (`**/` gồm 0 thư mục; `"sub/"` chỉ chọn thư mục; `"sub/**"` gồm cả `sub/`; `"a**b"` ⇒ `Err`). Ví dụ tự tạo cây `demo-fs/`:

```python
use std/fs

fn main():
    fs.mkdir_all("demo-fs/sub")
    fs.write("demo-fs/a.txt", "hello\n")
    fs.write("demo-fs/sub/c.txt", "x\n")
    fs.write("demo-fs/sub/d.md", "md\n")
    print(fs.walk("demo-fs"))                          # Ok([a.txt, sub/, sub/c.txt, sub/d.md])
    print(fs.glob("demo-fs", "**/*.txt"))              # Ok([a.txt, sub/c.txt]) — `**/` gồm 0 thư mục
    print(fs.glob("demo-fs", "*.txt"))                 # Ok([a.txt, sub/c.txt]) — khớp basename mọi tầng
    print(fs.copy("demo-fs/a.txt", "demo-fs/b.txt"))   # Ok(())
    print(fs.copy("demo-fs/a.txt", "demo-fs/b.txt"))   # Err(…: đích đã tồn tại) — không ghi đè
    print(fs.size("demo-fs/a.txt"))                    # Ok(6) — số byte
    print(fs.write_bytes("demo-fs/raw.bin", [0, 255])) # Ok(())
    print(fs.write_bytes("demo-fs/raw.bin", [0, 256])) # Err(… phần tử thứ 1 = 256 …) — kiểm hết, không cắt tệp
    print(fs.size("demo-fs/raw.bin"))                  # Ok(2)
```

`path.*` thuần chuỗi (không chạm đĩa): `components` tách thành phần, `ancestors` gồm cả chính `p`, `relative` từ vựng, `strip_prefix` theo **thành phần**, `with_stem` giữ đuôi, `is_relative` là bù của `is_absolute` (`""` ⇒ `true`):

```python
use std/path

fn main():
    print(path.components("/a//b/./c/.."))   # [/, a, b, ., c, ..]
    print(path.ancestors("/a/b"))            # [/a/b, /a, /]
    print(path.relative("a/b", "a/c"))       # ../c
    print(path.strip_prefix("a/b/c", "a"))   # Some(b/c)
    print(path.strip_prefix("abc", "ab"))    # None — không phải thành phần đầy đủ
    print(path.with_stem("a/b.txt", "c"))    # a/c.txt
    print(path.is_relative("a/b"))           # true
    print(path.is_relative(""))              # true
    print(path.is_relative("/a"))            # false
```

Bảng bổ sung cho đường dẫn (thuần chuỗi, không chạm đĩa):

| Hàm | Nghĩa |
|---|---|
| `path.dirname(p)` | thư mục cha; `"/a"` ⇒ `"/"`, `"a"`/`""` ⇒ `"."`. |
| `path.ext(p)` | phần mở rộng **không** dấu chấm; `"a.tar.gz"` ⇒ `"gz"`, `".bashrc"`/`"a"` ⇒ `""`. |
| `path.stem(p)` | tên tệp bỏ phần mở rộng; `".bashrc"` ⇒ `".bashrc"` (tệp ẩn không có ext). |
| `path.with_file_name(p, ten)` | thay **thành phần cuối** bằng `ten` (không chuẩn hoá `..`/`//`). |
| `path.is_absolute(p)` | đường dẫn tuyệt đối theo từ vựng; `""` ⇒ `false`; tên cũ `path.is_abs` đã xoá ở 0.8 (ST-1214). |

`fs.is_symlink(p)` kiểm **chính** `p` (không đi theo link) ⇒ `Result[bool, Error]`;
`fs.read_link(p)` đọc đích của symlink ⇒ `Result[str, Error]` (không phải symlink ⇒ `Err`).

`fs.copy_all(src, dst)`: tệp ⇒ như `fs.copy`; thư mục ⇒ chép cả cây, **từ chối đích đã tồn tại**
(không ghi đè), bỏ qua symlink; lỗi giữa chừng trả `Err`, không rollback.

```python
use std/fs
use std/path

fn main():
    let dich = path.join(".", "ban-sao")
    match fs.copy_all("nguon", dich):
        Ok(_): print("đã chép vào {dich}")
        Err(e): print("lỗi: " + e.message)
```

Hướng dẫn thực hành tệp/đường dẫn/quyền: [`xu-ly-tep.md`](xu-ly-tep.md).

### 4.5. Thời gian UTC

`time.now_ms()` là mili-giây từ epoch; `time.monotonic_ms()` chỉ tăng để đo khoảng (không nhảy khi chỉnh giờ), `time.monotonic_ns()` cùng mốc đơn điệu đơn vị nano-giây (đo micro-benchmark); `from_utc` dựng mốc; `format_utc`/`parse_utc`
dùng ISO-8601; `format(ms, fmt)` in tuỳ biến (`%Y %m %d %H %M %S %f %%`); `parse_duration`/`format_duration` cho `1h30m`, `1h1m1s1ms`.
`sleep_ms` chạy đồng bộ ngoài frame async; trong frame async được bật, hàm nhường lịch hợp tác theo timer (không chặn scheduler). Giá trị âm hoặc vượt trần trả `Err`.

```python
use std/time

fn main():
    let ms = match time.from_utc(2026, 12, 12, 9, 30, 0, 0):
        Ok(n): n
        Err(e): panic(e.message)
    match time.format_utc(ms):
        Ok(s): print(s)
        Err(e): print(e.message)
    match time.format(ms, "%d/%m/%Y %H:%M"):
        Ok(s): print(s)
        Err(e): print(e.message)
    match time.parse_duration("1h 30m"):
        Ok(n): print(n)
        Err(e): print(e.message)
```

Từ `ST-1375` (`v0.13.0`), `std/time` thêm 6 hàm RFC 3339/số học:
`time.parse_rfc3339(s)` (offset bắt buộc `Z`/`z`/`±HH:MM` tới `±23:59`; phân số giây 1–9 chữ số lấy 3
chữ số đầu, cắt ms không làm tròn; năm `0000..=9999`), `time.format_rfc3339(ms)` (`YYYY-MM-DDTHH:MM:SS.mmmZ`),
`time.format_rfc3339_offset(ms, offset_minutes)` (`±HH:MM`, offset `0` in `+00:00`, biên `±23:59`, giờ
địa phương phải còn trong dải năm), `time.add_ms(ms, delta_ms)` (kiểm tràn `i64`/dải năm),
`time.start_of_day(ms)` (00:00 UTC của ngày chứa `ms`, chia Euclid cho mốc âm), `time.now_rfc3339()`
(`format_rfc3339(now_ms())`). (Ở lịch sử `v0.13.0` chưa có kiểu hạng nhất `datetime`/`instant`/`timezone`/`PlainDate`/
`ZonedDateTime`; các kiểu này đã có từ `v0.14.0` ở §4.5b.) Ví dụ:

```python
use std/time

fn main():
    match time.parse_rfc3339("2026-12-01T07:00:00+07:00"):
        Ok(ms): print(time.format_rfc3339(ms))
        Err(e): print(e.message)
    match time.format_rfc3339_offset(0, 420):
        Ok(s): print(s)                 # 1970-01-01T07:00:00.000+07:00
        Err(e): print(e.message)
    print(time.add_ms(0, 1500))        # Ok(1500)
    print(time.start_of_day(-1))       # Ok(-86400000)
```

Từ `ST-1385` (`v0.13.0`), `std/time` thêm **IANA timezone/DST** (2 hàm):
`time.zone_offset(ms, tz) -> Result[int, Error]` trả offset **phút** (dương = đông UTC: `Asia/Tokyo` =
540, `America/New_York` = -300 mùa đông / -240 mùa hè, `"UTC"`/`"utc"` = 0) và
`time.format_rfc3339_zone(ms, tz) -> Result[str, Error]` in `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` (`UTC` in
`+00:00`, không in `Z`; đổi ngày/nhuận đúng, vượt dải năm `0000..=9999` ⇒ `Err`). Provider đọc TZif v1–v4
trong `/usr/share/zoneinfo`, override `VIS_TZDIR` rồi `TZDIR` (bắt buộc đường dẫn tuyệt đối); ưu tiên
khối 64-bit, footer POSIX TZ cơ bản; chặn traversal/symlink/>1 MiB, cache 32 mục theo luồng; thiếu
tzdb/Windows/WASI ⇒ `Err` dữ liệu, `UTC`/`utc` luôn chạy; `--interp`≡VM. (Lịch sử `v0.13.0` chưa có kiểu hạng nhất
`datetime`/`instant`/`timezone`/`PlainDate`/`ZonedDateTime` và `std/toml` chưa hỗ trợ local
date/time/local date-time; nay đã có từ `v0.14.0`.)

```python
use std/time

fn main():
    match time.zone_offset(0, "Asia/Tokyo"):
        Ok(v): print(v)                         # 540
        Err(e): print(e.message)
    match time.format_rfc3339_zone(0, "UTC"):
        Ok(s): print(s)                         # 1970-01-01T00:00:00.000+00:00
        Err(e): print(e.message)
```

#### 4.5b. Kiểu thời gian hạng nhất + DST + TOML local (`v0.14.0`, `ST-1393`)

Từ `v0.14.0`, `std/time` có **7 kiểu hạng nhất** (giá trị bất biến, `Value::Time`, `Value` vẫn 32B):
`Instant` (mốc UTC ms), `DateTime` (instant + offset cố định ±23:59), `TimeZone` (`Utc`/offset cố định/tên
IANA), `ZonedDateTime` (instant + `TimeZone` + offset hiện tại), `PlainDate`, `PlainTime`,
`PlainDateTime` (lịch dân sự không múi giờ). Độ chính xác mili-giây, lịch proleptic Gregorian năm
`0000..=9999`, `==`/`!=`, `cmp`/`hash`, `show`/`str` canonical, gửi worker qua `SendValue::Time`;
`PlainDateTime.epoch_ms()`/`from_ms()` hiểu là giờ dân sự giả định UTC; `DateTime` không giữ dấu `-00:00`.

63 hàm mới (tổng `std/time` 85): `Instant` (`instant_now`/`instant_from_ms`/`instant_ms`/`instant_add_ms`/
`instant_diff_ms`/`instant_format_utc`), `DateTime` (`datetime_now`/`datetime_from_ms`/`datetime_parse`/
`datetime_format`/`datetime_instant`/`datetime_ms`/`datetime_offset`/`datetime_plain`/`datetime_add_ms`/
`datetime_weekday`), `TimeZone` (`zone`/`zone_utc`/`zone_fixed`/`zone_name`/`zone_is_fixed`/
`zone_offset_at`), `ZonedDateTime` (`in_zone`/`zoned_from_ms`/`zoned_from_plain`/`zoned_instant`/
`zoned_ms`/`zoned_zone`/`zoned_offset`/`zoned_format`/`zoned_plain`/`zoned_datetime`/`zoned_with_zone`/
`zoned_add_ms`/`zoned_start_of_day`), `PlainDate` (`date`/`date_parse`/`date_year`/`date_month`/`date_day`/
`date_weekday`/`date_format`/`date_add_days`/`date_diff_days`), `PlainTime` (`plain_time`/
`plain_time_parse`/`plain_time_hour`/`plain_time_minute`/`plain_time_second`/`plain_time_ms`/
`plain_time_format`/`plain_time_add_ms`), `PlainDateTime` (`plain_datetime`/`plain_datetime_parts`/
`plain_datetime_parse`/`plain_datetime_date`/`plain_datetime_time`/`plain_datetime_weekday`/
`plain_datetime_format`/`plain_datetime_add_ms`/`plain_datetime_at_offset`/`plain_datetime_ms`/
`plain_datetime_from_ms`). Method sugar ngắn qua `time_method_alias` (tyck ≡ runtime): `d.format()`,
`i.epoch_ms()`, `d.instant()`, `d.plain()`, `z.name()`, `zdt.format()`, `zdt.start_of_day()`,
`pd.add_days(1)`, `p.in_zone(z, "reject")`, …

**DST gap/fold tường minh**: `zoned_from_plain(pdt, zone, policy)` nhận `reject|earlier|later|compatible`.
Gap (giờ không tồn tại): `reject` ⇒ `Err`, `earlier` = mốc sớm nhất, `later`/`compatible` = mốc muộn nhất.
Fold (giờ lặp): `reject` ⇒ `Err`, `earlier`/`compatible` = mốc sớm nhất, `later` = mốc muộn nhất.
`zoned_start_of_day` dùng `compatible`.

**Provider tzdb**: ưu tiên `/usr/share/zoneinfo` hoặc `VIS_TZDIR`/`TZDIR` (tuyệt đối), TZif v1–v4; trên
target native có **fallback nhúng 33 múi giờ IANA phổ biến** khi thiếu/lỗi tzdb hệ thống; WASM không nhúng
bảng tzdb (dùng UTC/offset cố định/`VIS_TZDIR`). **TOML local** (`std/toml`): local date-time
(`1979-05-27T07:32:00`, dấu cách ⇒ `T`), local date (`1979-05-27`), local time (`07:32:00`) dạng chuỗi
canonical trong `Json.Str`; encode hợp lệ không quote.

```python
use std/time

fn chay() -> Result[(), Error]:
    let d: DateTime = time.datetime_parse("2026-12-19T14:54:00.123+07:00")?
    print(d.format()?)
    let i: Instant = d.instant()
    print(i.format_utc()?)
    let z: TimeZone = time.zone("+07:00")?
    let zdt: ZonedDateTime = time.in_zone(i, z)?
    print(zdt.format()?)
    let p: PlainDateTime = d.plain()?
    print(p.format())
    Ok(())

fn main():
    match chay():
        Ok(_): print("ok")
        Err(e): print(e.message)
```

Mẫu: [`../web/server/static/content/examples/thoi-gian.vis`](../../web/server/static/content/examples/thoi-gian.vis). Hướng dẫn thực hành: [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md).

### 4.6. URL, regex, semver

```python
use std/regex
use std/semver
use std/url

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

`semver.is_valid(s)` chỉ kiểm cú pháp SemVer 2.0.0 (`bool`, **không** trap/không `Err`);
`semver.compare(a, b)` trả `-1/0/1` hoặc `Err` khi một chuỗi sai. `url.encode(s)` percent-encode
giữ `A-Z a-z 0-9 - . _ ~`; `url.decode(s)` giải mã `%XX` (**không** đổi `+` thành space) và
`Err` khi `%` hỏng; `url.join(base, rel)` theo RFC 3986 (base không tuyệt đối ⇒ `Err`).

Mẫu: [`../web/server/static/content/examples/url-truy-van.vis`](../../web/server/static/content/examples/url-truy-van.vis),
[`../web/server/static/content/examples/log-analyzer.vis`](../../web/server/static/content/examples/log-analyzer.vis).
Ví dụ chạy được: [`../web/server/static/content/examples/regex-thuc-te.vis`](../../web/server/static/content/examples/regex-thuc-te.vis). Hướng dẫn thực hành regex (validate, nhóm bắt, thay `$1`, cờ inline, bẫy ASCII): [`xu-ly-regex.md`](xu-ly-regex.md).

Hướng dẫn thực hành URL/query + TCP loopback (parse/join, query, echo, timeout): [`xu-ly-url-va-tcp.md`](xu-ly-url-va-tcp.md).

### 4.7. Bytes, băm, mã hoá

Bytes/mã hoá thực hành (hex, base64, SHA/HMAC, bẫy JSON): [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md).
Bảo mật thực hành (cap, path traversal, SQL `?`, TLS, secret): [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md).
Dữ liệu lớn (eager I/O, lô, CSV/NDJSON, SQLite transaction): [`xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md).

`bytes` là kiểu riêng, không phải `list[int]`; `bytes.to_str` giải mã UTF-8 **nghiêm
ngặt** (lỗi ⇒ `Err`). `crypto.hex_encode` nhận `list[int]` byte; `bytes.hex` trả chuỗi
hex của `bytes`, còn `bytes.from_hex` là nghịch đảo (nhận hoa/thường; lỗi nêu **vị trí byte 0-based trong chuỗi nguồn**: `"0"` ⇒ độ dài lẻ tại vị trí `1`, `"0g"` ⇒ ký tự không hợp lệ tại `1`; `""` ⇒ `Ok` rỗng).
`math.signum` giữ **dấu** `±0.0` (khác `f64::signum`; `NaN`→`NaN`, `±inf`→`±1`);
`math.is_finite` bù `is_inf`/`is_nan` — chỉ `false` cho `±inf`/`NaN`, `-0.0` vẫn `true`.

```python
use std/base64
use std/bytes
use std/crypto
use std/math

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

`crypto.sha256_bytes`/`crypto.sha512_bytes` nhận `list[int]` byte (0..=255) và trả **hex
chữ thường**; khác `crypto.sha256/sha512` nhận `str`. `rand.bool()` trả 50/50;
`rand.float()` trả `[0.0, 1.0)` (53 bit mantissa, **không bao giờ** `1.0`) — cả hai vẫn là PRNG
phi mã hoá, xem cảnh báo ở [`xu-ly-rand-va-bam.md`](xu-ly-rand-va-bam.md).

Mẫu: [`../web/server/static/content/examples/bytes-bam.vis`](../../web/server/static/content/examples/bytes-bam.vis).
CRC-32 chạy được: [`../web/server/static/content/examples/hash-crc32.vis`](../../web/server/static/content/examples/hash-crc32.vis).
Ví dụ chạy được: [`../web/server/static/content/examples/crypto-hmac.vis`](../../web/server/static/content/examples/crypto-hmac.vis) (MAC đúng RFC) và [`../web/server/static/content/examples/rand-mo-phong.vis`](../../web/server/static/content/examples/rand-mo-phong.vis). Hướng dẫn thực hành ngẫu nhiên/băm/base64 (seed tất định, HMAC, `ct_eq`, URL-safe): [`xu-ly-rand-va-bam.md`](xu-ly-rand-va-bam.md).

**BLAKE3** (`ST-1382`, từ `v0.13.0`): `crypto.blake3(s) -> str`, `crypto.blake3_bytes(list[int]) -> Result[str, Error]`, và từ `ST-1429`
`crypto.blake3_keyed(key: str, msg: str) -> Result[str, Error]` / `crypto.blake3_keyed_bytes(key: str, list[int]) -> Result[str, Error]` (khóa đúng 32 byte; sai độ dài/byte ⇒ `Err` kind `crypto`) — hash 32 byte dạng **hex chữ thường**, cài đặt
thuần Rust (đủ cây Merkle chunk 1024 byte, 0 `unsafe`, 0 dependency mới); byte ngoài `0..=255` hoặc không
phải `int` ⇒ `Err(Error)` dữ liệu. **Chưa có** keyed/derive/XOF/SIMD.

**CSPRNG** (ADR-015, `VD-765`): `crypto.random_bytes(n)` → `Result[bytes, Error]`,
`crypto.random_token(n)` → `Result[str, Error]` (base64url không padding, `n` byte ngẫu nhiên),
`crypto.uuid_v4()` → `Result[str, Error]`; `n` phải trong `1..=65536`, ngoài miền là `Err`
**dữ liệu**. Nguồn là `/dev/urandom` (Unix, 0 dep, 0 `unsafe`); Windows dùng `ring::rand::SystemRandom` qua
feature `windows-csprng` (`ST-873`/`ADR-027`); WASI/không bật feature trả trap `VS0604`. Khác `rand.*` (PRNG tất định, hợp mô phỏng/test): **không** dùng `rand.*` cho
token/khoá/nonce. Ví dụ: [`../web/server/static/content/examples/crypto-ngau-nhien.vis`](../../web/server/static/content/examples/crypto-ngau-nhien.vis).

### 4.8. CLI, môi trường, log, tiến trình

`args.parse` nhận spec `"long|short:kind=default"` và trả cây `Json`; `log.*` ghi
stderr, lọc bằng `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT=text|json`; `proc.run` chạy argv trực
tiếp, **không qua shell**, và trả map `stdout/stderr/code/ok`; `proc.spawn_with(cmd, args, stdin,
timeout_ms, idle_timeout_ms, stderr)` (ST-950b) là bản có hạn tổng + hạn idle mỗi lần kéo
(`0` = không hạn) và `stderr` = `"inherit"`/`"discard"`/`"pipe"` (pipe chỉ đưa stderr vào
thông điệp lỗi khi trap; sai tham số ⇒ `Err` dữ liệu `[proc.spawn.bad-arg]`; hết hạn tổng ⇒ trap nhãn `[proc.spawn.timeout]`, hết hạn idle ⇒ `[proc.spawn.idle-timeout]`, vượt trần 8 MiB ⇒ `[proc.spawn.output-limit]`); `proc.run_out`/`proc.run_with_out`
(**ST-873**) trả bản ghi `ProcOut { code: int, stdout: str, stderr: str }` (chặt kiểu hơn, `code == 0`
tương đương `ok`; giữ hai hàm map cũ). `proc.pid()` trả PID hiện tại
(`int`, WASI trả `0`); `proc.exit(code)` xả stdout đã đệm rồi dừng **ngay** với mã `0..=255`
(ngoài miền là trap `VS0501`) — dùng cho CLI cần mã thoát chính xác, không thay `return` của
`main` khi chỉ cần 0/1.

```python
use std/args
use std/json
use std/log
use std/proc

fn main(argv: list[str]) -> int:
    let spec = ["port|p:int=8080", "verbose|v:flag"]
    let v = match args.parse(argv, spec):
        Ok(v): v
        Err(e):
            log.error(e.message)
            proc.exit(2)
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

**`std/shell` — quote/join/split argv thuần** (`ST-1380`, từ `v0.13.0`): `use std/shell` rồi gọi
`shell.quote_posix(s)`, `shell.quote_windows(s)`, `shell.join_posix(xs)`, `shell.join_windows(xs)`,
`shell.split_posix(s)`, `shell.split_windows(s)` — đều trả `Result[..., Error]`, gặp NUL ⇒ `Err`.
POSIX: tập an toàn `[A-Za-z0-9_@%+=:,./-]`, rỗng ⇒ `''`, single-quote escape; split xử lý `'...'`, `"..."`,
backslash ngoài quote, tách space/tab/newline/CR, **không** expansion/command substitution (giữ nguyên `$x`,
backtick, `;|&`), không line-continuation/glob/`~`. Windows: `quote_windows` theo
`CommandLineToArgvW`/MSVCRT (không phải escaping của `cmd.exe`); `split_windows` là nghịch đảo, chỉ tách
space/tab. Các hàm này **không chạy shell**; `proc.run*` vẫn nhận argv riêng.

```python
use std/shell

fn main():
    match shell.join_posix(["git", "commit", "-m", "xin chào"]):
        Ok(s): print(s)                # git commit -m 'xin chào'
        Err(e): print(e.message)
    match shell.split_posix("a 'b c' \"d e\""):
        Ok(xs): print(xs)
        Err(e): print(e.message)
```

Nhập bàn phím: không có `io.prompt`; ghép `io.eprint` (stderr) + `io.read_line`
(EOF ⇒ `Ok("")`). Cả hai bị chặn trong frame async như `io.read_line` hiện hành.

Trên `main` (`ST-1387`), `io.is_tty`/`io.read_line`/`io.read_stdin` cần `cap[Term]`; `io.eprint`/`io.eprintln`
thì không, nên `main` có thể chỉ khai `cap[Term]` cho phần đọc nhập:

```python
use std/io

fn main(t: cap[Term]):
    match io.eprint("Tên: "):
        Ok(_): ()
        Err(e): print("lỗi nhắc: " + e.message)
    match io.read_line():
        Ok(s): print("Chào " + s)
        Err(e): print("lỗi đọc: " + e.message)
```

`env.os()`/`env.arch()` trả hằng chuỗi của nền (`"linux"`/`"macos"`/`"windows"`,
`"x86_64"`/`"aarch64"`…). `env.home_dir()` ⇒ `str?` (`HOME` hoặc `USERPROFILE`; thiếu/không
UTF-8 ⇒ `None`), `env.temp_dir()` ⇒ `Result[str, Error]` (đường dẫn tạm có thể lỗi),
`env.vars()` ⇒ **bản chụp** toàn bộ biến môi trường dạng `map[str, str]` sắp theo tên.
`env.parse(chuỗi)` đọc nội dung `.env` ⇒ `Result[map[str, str], Error]`, **không** đọc môi
trường tiến trình. Trên `main` (`ST-1387`), dưới chế độ quyền: `env.get`/`has`/`get_or`/`require` kiểm đúng
tên biến (`cap[Env]` trần/`@ "*"` cho mọi biến; `cap[Env] @ "NAME"` allowlist khớp chính xác), thiếu ⇒ trap
`VS0604` chỉ nêu tên biến, không lộ giá trị; `env.vars` cần ít nhất một `cap[Env]` và chỉ trả biến được phép;
`env.os`/`env.arch` cần một `cap[Env]` bất kỳ; `env.home_dir` cần toàn quyền hoặc allowlist khớp
`HOME`/`USERPROFILE`; `env.temp_dir` cần toàn quyền hoặc allowlist khớp `TMPDIR`/`TMP`/`TEMP`; `env.parse`
thuần nên không cần cap. `std/log` không cần `cap[Term]` và đọc `VIS_LOG_LEVEL`/`VIS_LOG_FORMAT` qua
`EnvHost::get_cau_hinh` (không phá hành vi). `io.eprintln(s)` như `io.eprint` nhưng thêm `\n` và xả stderr.

Cần `use std/json` cho `json.get_path`. Mẫu đầy đủ:
[`../web/server/static/content/examples/args-log.vis`](../../web/server/static/content/examples/args-log.vis), [`../web/server/static/content/examples/cli-chao.vis`](../../web/server/static/content/examples/cli-chao.vis).
Ví dụ tiến trình con (cwd/env, exit ≠ 0): [`../web/server/static/content/examples/proc-chay.vis`](../../web/server/static/content/examples/proc-chay.vis).

Ví dụ môi trường: [`../web/server/static/content/examples/env-moi-truong.vis`](../../web/server/static/content/examples/env-moi-truong.vis). Hướng dẫn thực hành CLI/môi trường/log (`main(argv)`, `args.parse`, `env`, `io`, `proc.run`): [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md).

### 4.9. Toán, hyperbolic và NDJSON tròn vòng

`math` là `f64`/`i64` thuần, không host: `atan`/`cbrt`/`tanh` bù bộ lượng giác, căn và
hyperbolic; `signum` giữ `±0.0`, `is_finite` bù `is_inf`/`is_nan`.

Biên IEEE (đã đo): `atan(±inf)=±π/2`, `atan(NaN)=NaN`, miền `(-π/2, π/2)`;
`atan2` chọn đúng góc phần tư; `cbrt(-0.0)=-0.0` (`1/cbrt(-0.0)=-inf`), `cbrt(NaN)=NaN`;
`tanh(-inf)=-1`, `tanh(+inf)=1`; `signum(NaN)=NaN`, `signum(±inf)=±1`.
Hyperbolic/exp2 (ST-536): `sinh/asinh` giữ dấu `-0.0`, `sinh(±inf)=±inf`; `cosh(0)=1`,
`cosh(±inf)=+inf`; `acosh(x<1)=NaN`, `acosh(1)=+0.0`; `atanh(±1)=±inf`, `atanh(|x|>1)=NaN`;
`exp2(10)=1024`, `exp2(1024)=+inf`, `exp2(-inf)=+0.0`.

Bảng bổ sung (IEEE-754, **không trap** trừ `math.abs_int(i64::MIN)`):

| Hàm | Nghĩa |
|---|---|
| `math.abs_int(n)` | trị tuyệt đối `int`; `i64::MIN` ⇒ trap `VS0501` (không biểu diễn được). |
| `math.atan2(y, x)` | góc `atan(y/x)` đúng góc phần tư (tham số **y trước**, như C/Rust). |
| `math.ceil(x)` | trần ⇒ `float`. |
| `math.trunc(x)` | bỏ phần lẻ về 0 ⇒ `float`. |
| `math.round(x)` | làm tròn nửa ra xa 0 (`2.5` ⇒ `3`, `-2.5` ⇒ `-3`). |
| `math.hypot(x, y)` | `sqrt(x² + y²)` chống tràn/underflow (`hypot(3,4) = 5`). |
| `math.ln(x)` | log tự nhiên; `x < 0` ⇒ `NaN`, `x == 0` ⇒ `-inf`. |
| `math.log2(x)` | log cơ số 2; miền như `ln`. |
| `math.log10(x)` | log cơ số 10; miền như `ln`. |
| `math.pi()` | hằng số π (`float`). |
| `math.is_inf(x)` | `true` cho `±inf` (bù `is_nan`/`is_finite`). |

```python
use std/json
use std/math

fn main():
    print(math.atan(1.0) > 0.78)
    print(math.cbrt(-8.0) == -2.0)
    print(math.tanh(1.0 / 0.0) == 1.0)
    print(math.signum(-0.0) == 0.0)
    print(math.is_finite(0.0 / 0.0) == false)
    # Bản int: không trap; clamp_int lo > hi kẹp theo lo trước (đối xứng float).
    print(math.min_int(3, 5), math.max_int(3, 5))          # 3 5
    print(math.clamp_int(130, 0, 120))                    # 120
    print(math.signum_int(-7))                            # -1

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
use std/str

fn main():
    print(str.is_alphabetic("Nguyễn"))
    print(str.is_alphabetic("abc123"))
    print(str.is_alphabetic(""))
    print("Việt".is_alphabetic())
```

Ví dụ toán bổ sung: [`../web/server/static/content/examples/math-bo-sung.vis`](../../web/server/static/content/examples/math-bo-sung.vis). Hướng dẫn thực hành số/tiền (chọn int đồng, làm tròn, %, parse, thống kê, tràn): [`xu-ly-so-va-tien.md`](xu-ly-so-va-tien.md).

### 4.10. SQLite

`sqlite.open(path)` trả `Result[str, Error]` gồm một handle chuỗi; `":memory:"` cho database riêng theo từng connection, còn `open_with(path, tạo_mới, thời_gian_chờ_ms)` chỉnh hai mặc định của `open` (tạo tệp mới và chờ khoá 5 giây). Đường dẫn DB nhận `PathLike = str | path` (`ST-1306`/`VD-953`).
`execute(h, sql, params)` chạy DDL/DML và trả **số hàng bị thay đổi** (`CREATE` ⇒ `0`, `INSERT`/`UPDATE`/`DELETE` ⇒ số hàng khớp, không khớp ⇒ `0`); `query(h, sql, params)` trả `RowSet` với `columns` và `rows`, mỗi ô là một `SqlValue` (`Integer`/`Real`/`Text`/`Blob`/`Null`).
Tham số đặt bằng dấu `?` và truyền theo đúng thứ tự trong `list[SqlValue]` — thiếu hoặc thừa tham số đều là `Err(Error)`; đừng nối chuỗi SQL bằng tay.
Mẫu đầy đủ (transaction + NULL): [`../web/server/static/content/examples/sqlite-giao-dich.vis`](../../web/server/static/content/examples/sqlite-giao-dich.vis).
Metadata/chẩn đoán chạy được: [`../web/server/static/content/examples/sqlite-metadata.vis`](../../web/server/static/content/examples/sqlite-metadata.vis).
`journal_mode(h)` **chỉ đọc** chế độ hiện tại của connection (`memory` với `:memory:`, `delete` với tệp mới) — hàm này không đặt được mode, và ghi `PRAGMA journal_mode = …` cũng bị chặn.
**Bảng metadata & chẩn đoán** (đều chỉ **đọc**, trả `Result`, không trap):

| Hàm | Nghĩa |
|---|---|
| `sqlite.open_with(path, tao_moi, cho_ms)` | như `sqlite.open` nhưng đặt `create_if_missing` và thời gian chờ khoá (ms); `path` nhận `str \| path`. |
| `sqlite.explain(h, sql, params)` | `EXPLAIN QUERY PLAN` cho `SELECT`/`WITH` ⇒ `RowSet` kế hoạch; loại câu khác ⇒ `Err`. |
| `sqlite.index_columns(h, index)` | cột của index theo `seqno` ⇒ `list[str]`; thiếu/autoindex ⇒ `[]`. |
| `sqlite.primary_keys(h, table)` | cột khoá chính theo thứ tự `pk` ⇒ `list[str]`; không PK/view ⇒ `[]`. |
| `sqlite.schema_version(h)` / `sqlite.user_version(h)` / `sqlite.application_id(h)` | `PRAGMA` tương ứng ⇒ `int`; DDL/ghi dữ liệu không đổi `user_version`/`application_id` (lưu theo tệp). |
| `sqlite.data_version(h)` | bộ đếm thay đổi **do connection khác** commit vào cùng DB ⇒ `int`; ghi của chính connection không đổi. |
| `sqlite.database_list(h)` | `PRAGMA database_list` ⇒ `list[RowSet]` (`seq`, `name`, `file`), sắp theo `seq`. |

**Bẫy NULL:** dựng giá trị NULL bằng `SqlValue.Null()` (**có ngoặc**), nhưng pattern trong `match` viết trần `Null:` (dạng có tiền tố `SqlValue.Null:` cũng được) — hai phía là hai cú pháp khác nhau.

```python
use std/sqlite
from std/sqlite use SqlValue

fn main():
    match sqlite.open(":memory:"):
        Err(e): print("lỗi mở: " + e.message)
        Ok(h):
            match sqlite.execute(h, "CREATE TABLE t (id INTEGER, ten TEXT, diem REAL)", []):
                Ok(n): print("create: {n} hàng")
                Err(e): print("lỗi tạo bảng: " + e.message)
            match sqlite.execute(h, "INSERT INTO t VALUES (?, ?, ?)", [SqlValue.Integer(1), SqlValue.Text("An"), SqlValue.Real(9.5)]):
                Ok(n): print("insert An: {n} hàng")
                Err(e): print("lỗi insert: " + e.message)
            match sqlite.execute(h, "INSERT INTO t VALUES (?, ?, ?)", [SqlValue.Integer(2), SqlValue.Text("Bình"), SqlValue.Null()]):
                Ok(n): print("insert Bình: {n} hàng")
                Err(e): print("lỗi insert: " + e.message)
            match sqlite.execute(h, "UPDATE t SET diem = ? WHERE id = ?", [SqlValue.Real(8.0), SqlValue.Integer(1)]):
                Ok(n): print("update: {n} hàng")
                Err(e): print("lỗi update: " + e.message)
            match sqlite.query(h, "SELECT id, ten, diem FROM t ORDER BY id", []):
                Ok(rs):
                    print("cột: {rs.columns}")
                    for row in rs.rows:
                        print(row)
                        match row[2]:
                            Null: print("  -> diem NULL")
                            SqlValue.Real(d): print("  -> diem {d}")
                            _: print("  -> diem ?")
                Err(e): print("lỗi query: " + e.message)
            match sqlite.journal_mode(h):
                Ok(m): print("journal_mode: {m}")
                Err(e): print("lỗi journal: " + e.message)
            match sqlite.execute(h, "INSERT INTO bang_khong_co VALUES (?)", [SqlValue.Integer(1)]):
                Ok(n): print("insert lậu: {n}")
                Err(e): print("lỗi SQL: " + e.message)
            match sqlite.close(h):
                Ok(_): print("đã đóng")
                Err(e): print("lỗi đóng: " + e.message)
```

`sqlite.row_maps(rs)` đổi `RowSet` thành `list[map[str, SqlValue]]` (mỗi hàng một map);
hàng ngắn được pad `SqlValue.Null()`. Dùng `sqlite.as_int/as_str/as_float` để bóc giá trị.

```python
use std/sqlite
from std/sqlite use SqlValue

fn main():
    let h = match sqlite.open(":memory:"):
        Ok(h): h
        Err(e): panic(e.message)
    match sqlite.execute(h, "CREATE TABLE t(x INTEGER, ten TEXT)", []):
        Ok(_): ()
        Err(e): print("lỗi: " + e.message)
    match sqlite.execute(h, "INSERT INTO t VALUES (?, ?)", [SqlValue.Integer(7), SqlValue.Text("An")]):
        Ok(_): ()
        Err(e): print("lỗi: " + e.message)
    match sqlite.query(h, "SELECT x, ten FROM t", []):
        Ok(rs):
            for m in sqlite.row_maps(rs):
                let x = sqlite.as_int(m["x"]) ?? -1
                let ten = sqlite.as_str(m["ten"]) ?? "?"
                print("{x}:{ten}")
        Err(e): print("lỗi: " + e.message)
    match sqlite.close(h):
        Ok(_): ()
        Err(_): ()
```

Hướng dẫn thực hành SQLite (in-memory, transaction, RowSet, metadata, tệp/cap): [`xu-ly-sqlite.md`](xu-ly-sqlite.md).

### 4.11. Net & HTTP — TCP loopback và HTTP client

Mẫu đầy đủ: [`../web/server/static/content/examples/mang-echo.vis`](../../web/server/static/content/examples/mang-echo.vis) (echo) và
[`../web/server/static/content/examples/http-get.vis`](../../web/server/static/content/examples/http-get.vis) + [`../web/server/static/content/examples/http-mock.py`](../../web/server/static/content/examples/http-mock.py) (HTTP + mock). Hướng dẫn thực hành HTTP client: [`xu-ly-http.md`](xu-ly-http.md).

`std/net` là TCP thô **chỉ loopback** (`localhost`, `127.0.0.0/8`, `::1`) qua `cap[Net]`; thiếu
host/cap ⇒ trap `VS0604`, lỗi mạng ⇒ `Err(Error)`. Tay cầm là chuỗi mờ `"C<n>"` (kết nối) /
`"L<n>"` (listener) — đừng tự chế. `listen("127.0.0.1:0")` chọn cổng trống, `local_addr` đọc cổng
thật. `connect` mặc định **1000 ms**, `accept` mặc định **chặn tới khi có kết nối** (hai bản
`*_timeout` đổi hạn); `read(h, max_bytes, timeout_ms)` trả `str` UTF-8 lossy, trần **8 MiB** mỗi
lần đọc, **EOF ⇒ `Ok("")`**; hết giờ/peer đóng bất hợp lệ ⇒ `Err`. `close` đóng cả kết nối lẫn
listener; `close_listen` đóng riêng listener.

```python
use std/net

fn phuc_vu() -> Result[(), Error]:
    let l = net.listen("127.0.0.1:0")?
    let a = net.local_addr(l)?
    let c = net.connect(a)?                    # xếp hàng chờ accept nhờ backlog
    let s = net.accept_timeout(l, 2000)?
    net.write(c, "ping")?
    print("server: " + net.read(s, 64, 2000)?)   # server: ping
    net.write(s, "pong")?
    net.close(s)?
    print("client: " + net.read(c, 64, 2000)?)   # client: pong
    print("eof: [" + net.read(c, 64, 2000)? + "]")  # eof: []
    net.close(c)?
    net.close_listen(l)

fn main():
    match phuc_vu():
        Ok(_): print("xong")
        Err(e): print("lỗi: " + e.message)
```

**UDP và DNS** (`ST-1379`, từ `v0.13.0`; host native, WASI ⇒ `VS0604`): `use std/net` thêm 6 hàm:

| Hàm | Chữ ký | Ngữ nghĩa và giới hạn |
|---|---|---|
| `net.udp_bind(addr)` | `(str) -> Result[str, Error]` | Bind UDP (vd `"127.0.0.1:0"`), trả handle mờ `U<n>`; cần `cap[Net]` cho địa chỉ bind. |
| `net.udp_local_addr(h)` | `(str) -> Result[str, Error]` | Địa chỉ cục bộ thực tế (`ip:cổng`). |
| `net.udp_send_to(h, addr, data)` | `(str, str, str) -> Result[int, Error]` | Gửi datagram UTF-8, trả số byte; payload ≤ **65507** byte; cần `cap[Net]` cho **đích**. |
| `net.udp_recv_from(h, max_bytes, timeout_ms)` | `(str, int, int) -> Result[map[str, str], Error]` | Chờ datagram; `max_bytes` trong `1..=65507` (phần dư bị cắt), `timeout_ms = 0` là chặn, âm ⇒ `Err`; trả map `{data, from, bytes}` đều `str`; dữ liệu non-UTF-8 ⇒ `Err`. |
| `net.udp_close(h)` | `(str) -> Result[(), Error]` | Đóng handle UDP; `net.close(h)` cũng đóng được `U<n>`. |
| `net.resolve(host)` | `(str) -> Result[list[str], Error]` | IP literal ⇒ 1 phần tử; tên miền ⇒ resolver OS, lọc trùng, sắp IPv4 trước; rỗng/khoảng trắng/có cổng (`host:port`) ⇒ `Err`; cần `cap[Net]` cho host. |

Frame async trả `Err` dữ liệu rõ thay vì chặn scheduler. Ví dụ ngắn (loopback, cần `--no-strict-caps` hoặc
`cap[Net] @ "127.0.0.1"`):

```python
use std/net

fn main():
    match net.udp_bind("127.0.0.1:0"):
        Ok(a):
            match net.udp_local_addr(a):
                Ok(d): print(d)
                Err(e): print(e.message)
        Err(e): print(e.message)
```

Khi học, chạy bằng `vis run --no-strict-caps <tệp>` (hoặc khai `cap[Net]` đúng host); mặc định
`--strict-caps` sẽ chặn bằng `VS0604`.

`std/http`: `get` trả **thân `str`** khi 2xx (mã khác ⇒ `Err`) và theo redirect GET tối đa 5 lần;
`head` chỉ lấy header, không theo redirect. Họ đầy đủ `get_resp`/`request`/`post`/`post_json`/
`put`/`patch`/`delete` trả `Ok` cho **mọi** mã HTTP, **không tự theo redirect**, dưới dạng
`HttpResp = {status: int, headers: map[str, str], body: str}` (khoá header thường, truy cập
`r["status"]` / `r["headers"]["content-type"]` / `r["body"]`). Mọi hàm mặc định **5000 ms**
(`*_timeout(url, ms)`). `http://` đồng bộ **chỉ loopback**; `https://` qua TLS (rustls +
webpki-roots) tới host bất kỳ, vẫn qua `cap[Net]`. Trần: phản hồi **8 MiB**, header **64 KiB** —
vượt ⇒ `Err`, không OOM. `post_json` đặt `Content-Type: application/json`. HTTP đồng bộ chiếm
luồng nên server phải là **tiến trình khác**; ví dụ dưới cần một mock nhỏ ở `127.0.0.1:8765`
(`/x` → `200`, `/redir` → `302` + `Location: /x`).

Tên đầy đủ của các biến thể timeout/ghi đè:

| Hàm | Nghĩa |
|---|---|
| `http.get_resp_timeout(url, ms)` | `get_resp` với hạn `ms` (không theo redirect). |
| `http.get_resp_bytes(url)` | GET nhị phân, trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` (`Ok` mọi mã, không redirect, gzip 2xx, xem `ADR-049`). |
| `http.get_resp_bytes_timeout(url, ms)` | `get_resp_bytes` với hạn `ms`. |
| `http.head_timeout(url, ms)` | `head` với hạn `ms`. |
| `http.request_timeout(url, method, body, headers, ms)` | `request` đủ method/body/header + hạn. |
| `http.request_bytes(method, url, body, headers)` | Gửi method/body nhị phân `bytes`/header; trả `Result[HttpRespBytes, Error]` (`Ok` mọi mã, không redirect, xem `ADR-048`). |
| `http.request_bytes_timeout(method, url, body, headers, ms)` | `request_bytes` với hạn `ms`. |
| `http.patch(url, body)` | `PATCH` body `str`, trả `HttpResp` cho mọi mã (không theo redirect). |
| `net.connect_timeout(addr, ms)` | `net.connect` với hạn riêng (mặc định `connect` là 1000 ms). |

**Server HTTP/1.1** (`VD-766`, ADR-018): `http.serve(addr, xu_ly)` lặp vô hạn, `http.serve_once`
(như trên, đúng một kết nối), `http.json(status, value)` cho đáp JSON compact (`VD-779`); `http.serve_once`
đúng một kết nối rồi `Ok(())`; `xu_ly` nhận map `{method, path, query, headers, body}` (path đã
percent-decode, header khoá thường) và trả `HttpResp` dựng bằng `http.resp`/`http.resp_bytes(status, headers, body)`/`http.sse(events: stream[str])` (SSE streaming: `Content-Type: text/event-stream`, chunked, kéo lười từng sự kiện `data: …\\n\\n`, xong stream ghi chunk `0` rồi đóng; `HEAD` không kéo stream). `http.parse_multipart(content_type, body) -> Result[list[map[str, str]], Error]` (`ST-1449`/`ST-1451`): parse `multipart/form-data` văn bản — mỗi phần map `{name, filename, content_type, body}` (đều `str`), boundary RFC 2046, `Content-Disposition: form-data` (cần `name`), bỏ qua preamble/epilogue; trần 8 MiB body, 64 KiB/100 header mỗi phần, 1024 phần, 64 tham số mỗi header; chỉ phần UTF-8 (**ST-1461**: hỗ trợ `filename*` RFC 5987 UTF-8 ưu tiên hơn `filename` + obs-fold gấp dòng nối bằng khoảng trắng; chưa hỗ trợ nhị phân). `http.get_bytes(url)`/`http.get_bytes_timeout(url, ms)` (`ST-1452`, `ADR-047`): GET nhị phân trả `Ok(bytes)` giữ nguyên byte (không lossy), chỉ 2xx, theo redirect tối đa 5, cookie jar + gzip + trần 8 MiB; lỗi HTTP/mạng/cap là `Err`/`VS0604`; hỗ trợ cả đồng bộ lẫn frame async (cùng state machine reactor, kiểm `cap[Net]` fail-closed, không fallback blocking). `http.request_bytes(method, url, body: bytes, headers)`/`http.request_bytes_timeout(..., ms)` (`ST-1482`, `ADR-048`): gửi một request với thân nhị phân `bytes` (trần 8 MiB), trả `Ok(map {status, headers, body: bytes})` cho **mọi mã HTTP**, không tự theo redirect, không giải nén ngoài quy tắc 2xx; H1 + H2 sync, frame async `DayDuBytes` H1/H2; thiếu `cap[Net]` ⇒ `VS0604`. `http.get_resp_bytes(url)`/`http.get_resp_bytes_timeout(url, ms)` (`ST-1485`, `ADR-049`): GET nhị phân trả map cùng dạng `HttpRespBytes` cho **mọi mã HTTP** (không tự theo redirect), gzip 2xx, cookie jar, H1/H2 sync + async `DayDuBytes` cap fail-closed; tương đương `http.request_bytes("GET", url, b"", {})`. `http.get_resp_bytes_redirect(url)`/`http.get_resp_bytes_redirect_timeout(url, ms)` (`ST-1708`, `ADR-124`): GET nhị phân theo redirect tối đa 5, trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho mã cuối (kể cả 4xx/5xx/304), gzip chỉ 2xx, cookie jar, H1/H2 sync + async `DayDuBytes.theo_huong`; thiếu `Location` trả mã gốc; quá 5 redirect ⇒ `Err`. `http.parse_multipart_bytes(content_type, bytes)`/`http.multipart_encode(list[MultipartPart], boundary)` (`ST-1707`, `ADR-123`): multipart `multipart/form-data` nhị phân — `MultipartPart { name: str, filename: str, content_type: str, body: bytes }`; parser giữ nguyên byte, encoder xuất byte, boundary/CTL/trần 8 MiB/1024 phần ⇒ `Err`.

Keep-alive nhiều yêu cầu tuần tự + chunked request đứng một mình (ST-972/ADR-034), không TLS; trần header
64 KiB (431), body 8 MiB (413), timeout đọc 5 s (408), idle keep-alive 20 s, tối đa 1000 yêu cầu/kết nối;
handler trap ⇒ 500 rồi tiếp tục (`serve_once` luôn đóng sau một đáp). Cần `cap[Net]`; WASI ⇒ `VS0604`. Ví dụ:
[`../web/server/static/content/examples/http-server.vis`](../../web/server/static/content/examples/http-server.vis); hướng dẫn:
[`xu-ly-http.md`](xu-ly-http.md) §8.

`http.get_json(url)` ghép `http.get` + `json.decode` một bước: 2xx ⇒ decode **strict** ⇒
`Result[Json, Error]`; lỗi HTTP/mạng/JSON đều là `Err` (dữ liệu, không trap). Chạy được cả
**sync** lẫn `await spawn` (cùng một đường). Cần timeout riêng ⇒
`json.decode(http.get_timeout(url, ms)?)`.

```python
use std/http
use std/json

fn main():
    match http.get_json("http://127.0.0.1:8765/data.json"):
        Ok(v):
            match json.get_path_int(v, "server.port"):
                Some(n): print("port {n}")
                None: print("port ?")
        Err(e): print("lỗi: " + e.message)
```

```python
use std/http

fn main():
    match http.get_resp("http://127.0.0.1:8765/x"):
        Ok(r):
            print(r["status"])                          # 200
            print(r["body"])                            # xin chao
            print(r["headers"]["content-type"] ?? "?")  # text/plain; charset=utf-8
        Err(e): print("lỗi: " + e.message)
    match http.get_resp("http://127.0.0.1:8765/redir"):
        Ok(r): print(r["status"])     # 302: get_resp không tự theo redirect
        Err(e): print("lỗi: " + e.message)
```

### 4.12. Terminal, nhập liệu và cưỡng chế `cap[Env]`/`cap[Term]`

`std/term` gồm 4 hàm `supports_color`, `width`, `paint(text, spec)`, `table(headers, rows)`. Trên `main`
(`ST-1387`/`ADR-039`, từ `v0.13.0`), dưới chế độ quyền (`--strict-caps` mặc định hoặc chương
trình có khai cap), **toàn bộ** `std/term.*` và `io.is_tty`/`io.read_line`/`io.read_stdin` cần một tham số
`cap[Term]` trong `v0.13.0`; thiếu ⇒ trap `VS0604` (exit 2). `cap[Term]` không có root con và **không nhận**
`@` (`cap[Term] @ "x"` ⇒ `VS0412`, mẫu `t0044`). Ngược lại, `io.eprint`/`io.eprintln`, `print`/stdout và
`std/log` (ghi stderr) **không** cần `cap[Term]`.

`std/term` và `std/log` đọc 6 biến cấu hình nội bộ cố định (`NO_COLOR`, `CLICOLOR`, `TERM`, `COLORTERM`
cho `term`; `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT` cho `log`) qua `EnvHost::get_cau_hinh` để giữ hành vi cũ; gọi
trực tiếp `env.get("TERM")` trong mã người dùng vẫn cần `cap[Env]` cho `TERM`. Với `cap[Env]`:
`cap[Env]` trần hoặc `cap[Env] @ "*"` cho phép mọi biến; `cap[Env] @ "NAME"` (str literal; `@ p"…"` ⇒
`VS0412`, mẫu `t0627`) cho phép đúng tên đó; nhiều tham số `cap[Env]` hợp thành allowlist; `env.vars` cần
ít nhất một `cap[Env]` và chỉ trả các biến được phép; `env.os`/`env.arch` cần cap bất kỳ; `env.home_dir`/
`env.temp_dir` cần toàn quyền hoặc allowlist khớp `HOME`/`USERPROFILE`/`TMPDIR`/`TMP`/`TEMP`; `env.parse`
thuần không cần cap. Thông điệp thiếu quyền chỉ nêu tên biến, không in giá trị.

```python
use std/env
use std/io
use std/term

fn main(t: cap[Term], e: cap[Env] @ "TERM"):
    print(term.supports_color())
    print(term.width("Việt"))
    print(term.paint("xin chào", "bold"))
    print(env.get("TERM"))
    match io.eprintln("sẵn sàng"):
        Ok(_): ()
        Err(e): print(e.message)
```

Chương trình cũ chưa khai cap có thể chạy rà bằng `vis run --audit-caps <tệp>` (ghi
`[audit-caps] thiếu cap[Env]`/`cap[Term]` ra stderr, không chặn); `--no-strict-caps` chỉ nới khi chương
trình không khai cap nào khác, còn nếu đã khai cap (kể cả `Dir`) thì mọi truy cập thiếu cap chuyên biệt vẫn
fail-closed `VS0604`. Xem thêm: [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) §6, [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md) §3–§4.

### 4.13. Derives `Default` / `Ord` / `Hash` (`ST-1388`, từ `v0.13.0`)

`type`/`enum` cụ thể và generic nhận thêm `derives Default, Ord, Hash` (cùng `Eq`, `Show`, `Json`; derive
lạ vẫn bị từ chối `VS0403`). Trait chuẩn `Default`/`Ord`/`Hash` cũng `impl` tay được và dùng làm ràng buộc
generic `[T: Default]`/`[T: Ord]`/`[T: Hash]`; `impl` người dùng ưu tiên hơn derives.

- **`Default`**: `T.default()` hoặc `T.default[int]()` (generic theo instantiation concrete) dựng giá trị
  mặc định: `int` 0, `float` 0.0, `bool` false, `str` `""`, `bytes` `b""`, `path` `p""`, `char` `'\0'`,
  `size` 0b, `duration` 0ms, `percent` 0pct, `()`; `list`/`set`/`map` rỗng; `Option` `None`; `Result` ưu
  tiên `Ok(default T)` nếu không thì `Err(default E)`; record dựng đủ trường; enum chọn **biến thể đầu
  tiên** khai báo dựng được; hỗ trợ record/enum/container lồng nhau. Chối trường/biến thể kiểu hàm,
  `cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait`, đệ quy vô hạn hoặc enum không dựng được ⇒
  `VS0403` (`t0630` trường, `t0631` enum). **Chưa có** `#[default]`; trường là instantiation generic lồng
  chưa dò sâu.
- **`Ord`**: sinh `cmp(self, other) -> int` trả `-1/0/1`; lexicographic theo thứ tự trường/variant khai báo;
  hỗ trợ lồng `list`/`set`/`map`/`Option`/`Result`/record/enum (set/map không phụ thuộc thứ tự chèn). Chối
  `float`/hàm/`cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait` ở mọi độ sâu ⇒ `VS0403` (`t0628`).
- **`Hash`**: sinh `hash(self) -> int` FNV-1a 64-bit, trả `int` 63-bit không âm, ổn định; set/map băm không
  phụ thuộc thứ tự chèn; hỗ trợ lồng như `Ord`; chối `float`/hàm/kiểu không băm ổn định ⇒ `VS0403`
  (`t0629`).
- Phương thức phổ quát `x.cmp(y)` / `x.hash()` và bound `[T: Ord]`/`[T: Hash]` dùng cùng ngữ nghĩa; gọi
  `cmp`/`hash` trên kiểu không phù hợp ⇒ `VS0412`. `t0627` là thông điệp `cap[Env] @` của `ST-1387`,
  không dùng cho derive.

```python
type Diem derives Default, Ord, Hash:
    x: int
    y: str

fn main():
    let d: Diem = Diem.default()
    print(d)                         # Diem(x: 0, y: )
    let a: Diem = {x: 1, y: "a"}
    let b: Diem = {x: 2, y: "a"}
    print(a.cmp(b))                  # -1
    print(a.hash() == a.hash())      # true
```

## 5. Mười hai công thức thường gặp

| Việc | Công thức | Ví dụ |
|---|---|---|
| Đọc cấu hình JSON | `fs.read_json` + `json.get_path` + `??` | `web/server/static/content/examples/json-cau-hinh.vis` |
| Ghi cấu hình an toàn | `fs.write_json` (compact, từ chối NaN) | `web/server/static/content/examples/json-cau-hinh.vis` |
| Sửa JSON theo đường dẫn | `json.set_path`/`remove_path`; khoá chứa `.` ⇒ `set_pointer`/`remove_pointer` | `web/server/static/content/examples/json-duong-dan.vis` |
| Ghép đường dẫn | `path.join_all([...])` | `web/server/static/content/examples/duong-dan.vis` |
| Nhóm và đếm | `list.group_by` / `list.frequency` / `map.get` | `web/server/static/content/examples/thong-ke.vis` |
| Làm sạch/tách chuỗi | `str.trim` + `str.split_once` | `web/server/static/content/examples/chuoi-bao-cao.vis` |
| Chia theo điều kiện | `list.partition(xs, p)` | `web/server/static/content/examples/thong-ke.vis` |
| CSV có ngoặc kép | `csv.parse` / `csv.encode` | `web/server/static/content/examples/csv-tong-hop.vis` |
| URL + query | `url.parse_query` / `url.build_query` | `web/server/static/content/examples/url-truy-van.vis` |
| Băm/mã hoá | `crypto.sha256` / `base64.encode_str` | `web/server/static/content/examples/bytes-bam.vis` |
| Mốc UTC + khoảng | `time.from_utc` / `format_duration` | `web/server/static/content/examples/thoi-gian.vis` |
| Đọc map an toàn | `map.get(m, k)` → `V?` (vắng ⇒ `None`), hoặc `?? mặc-định` | `web/server/static/content/examples/thong-ke.vis` |
| Dọn thư mục tạm | `fs.mkdir_all` + `fs.remove_dir` (rỗng) / `fs.remove_all` (đệ quy) | `web/server/static/content/examples/don-thu-muc.vis` |

## 6. Lỗi thường gặp

| Hiện tượng | Nguyên nhân | Cách sửa |
|---|---|---|
| `VS0301` không thấy hàm `std.x` | Thiếu `use std/x` hoặc sai tên hàm | Thêm `use`, đối chiếu `agent/API-STD.txt` |
| `VS0604` thiếu quyền/host | `--strict-caps` chặn, hoặc chạy WASM không có host | Khai `cap` đúng, hoặc `--no-strict-caps` khi học |
| `VS0414` `str` + `int` | Ghép chuỗi với số bằng `+` | Dùng f-string `"{x}"` hoặc `str(x)`; thông điệp đã kèm gợi ý |
| `VS0414` toán tử cùng kiểu không hỗ trợ | `bool + bool`, `"a" - "b"`, `1.5 % 2.0`, `1.5 // 2.0` | Đổi phép/kiểu; `//`/`%` float có gợi ý `math.floor(a/b)` / `a - math.floor(a/b)*b` |
| `VS0412` so sánh thứ tự không hỗ trợ | `true < false` | Chỉ so được kiểu sắp được (số/`str`/`char`…); bool không sắp được |
| `VS0416` range không phải `int` | `1.5..3.0`, `for … in 1mb..2mb` | Dùng range `int`; `let r = 1mb..2mb` qua check nhưng trap `VS0501` — kiểm đơn vị trước |
| `VS0201` `import`/`def`/`class`/`f"..."` | Viết theo cú pháp Python | Dùng `use std/<module>`, `fn tên(...):`, `type`/`enum`, chuỗi nội suy trực tiếp |
| `VS0301` `sorted`/`sum`/`min`/`max`/`zip`/`enumerate` | Gọi hàm dựng sẵn kiểu Python | `list.sort`/`list.sum`/`math.min`/`math.max`/`list.zip`; `enumerate` dùng method `xs.enumerate()` |
| `VS0301` `println`/`null`/`range` | Tên quen từ Python/JS/Rust | Dùng `print(...)`, `None`, range `0..n`; thông điệp đã kèm gợi ý |
| `VS0201` `!x` | Viết phủ định kiểu C/Rust/JS | Dùng `not x`; thông điệp đã kèm gợi ý |
| `VS0201` `else if` | Viết `else if` | Dùng `elif <điều kiện>:` (cả if câu lệnh và if biểu thức) |
| `VS0201` thiếu `:` / thừa `;` / `//` | Quen cú pháp C/Python | Thêm `:` cuối dòng, bỏ `;`, chú thích dùng `#`; khối ViScript không bọc `{}` |
| `VS0201` `switch` / `case` | Viết theo C/JS | Dùng `match x:` với nhánh `pattern:` trực tiếp |
| `VS0201` `try`/`catch`/`throw`/`raise` | Ném bắt ngoại lệ kiểu Python/JS | Dùng `Result[T, str]`, `?`, `match`/`else` |
| `VS0201` `lambda x: …` | Viết lambda kiểu Python | Dùng `fn(x): expr` hoặc `x => expr` |
| `VS0301` `True`/`False`/`nil` | Viết hoa/kiểu ngôn ngữ khác | Dùng `true`, `false`, `None` |
| `VS0201` `x++` / `x--` | Toán tử tăng/giảm kiểu C/JS | Dùng `x = x + 1` / `x -= 1`; thông điệp đã kèm gợi ý |
| `VS0201` `&&` / `||` | Viết logic kiểu C/JS | Dùng `and` / `or` |
| `VS0201` `let mut` / `let x` / `elif` lạc / tham số thiếu kiểu | Thói quen Rust/JS | `var x = …`; `let x = …`; `elif` ngay sau `if`; `fn f(x: int)` |
| `VS0303` `dict`/`Dict`/`Map`/`List`/`array`/`Set` | Tên container kiểu Python/Java/C#/JS | Dùng `map`, `list`, `set`; thông điệp đã kèm gợi ý |
| `VS0303` `String`/`Int`/`Float`/`Bool` | Viết hoa tên kiểu kiểu Rust/C# | Dùng `str`/`int`/`float`/`bool` (chữ thường); thông điệp đã kèm gợi ý |
| `VS0303` `void` | Viết `fn f() -> void` | Dùng `-> ()` hoặc bỏ `->` khi hàm không trả về |
| `VS0412` so sánh `Option` với giá trị trần | `x == 1` khi `x: int?` | Bóc bằng `Some(…)`, `(x ?? …) == …`, hoặc `match`; thông điệp nêu vế `Option` |
| `VS0401` sai số đối số | Gọi hàm thiếu/thừa đối số | Đối chiếu chữ ký in trong thông điệp: `tên(kiểu, …) -> ret` |
| `VS0402` `match` thiếu nhánh | Bỏ `None`/`Err`/`_` | Thêm nhánh `None: …`, `Err(e): …`, hoặc `_: …`; thông điệp nêu ví dụ |
| `VS0412` `assert` cần `bool` | Viết `assert 1` / `assert true, 1` | Điều kiện phải `bool`, thông điệp (tuỳ chọn) phải `str`; viết `x != 0` thay vì `x` |
| `VS0412` `s[i]` trên `str` | Viết chỉ số như list | Dùng `.chars()`, `.char_at(i)` hoặc `.slice(start, end)`; gợi ý trong thông điệp đã đúng |
| `VS0412` `for` không duyệt được `int` | Viết `for i in n` thay vì range/list | Dùng `for i in 0..n:` (hoặc `list`/`str`/`map`/`set`/`stream`); thông điệp nêu kiểu duyệt được |
| `VS0403` str `strip`/`length`/`size`/`isEmpty`/`len` | Method/thuộc tính kiểu Python/JS/Java | `trim`, `len()`/`char_count()` (scalar), `byte_len()` (byte), `is_empty()`; gợi ý trong thông điệp |
| `VS0403` str `startsWith`/`endsWith`/`indexOf`/`substring` | CamelCase kiểu Java/JS | `starts_with`, `ends_with`, `find`, `slice` |
| `VS0403` str `toUpperCase`/`toLowerCase` | CamelCase kiểu Java | `upper()`/`lower()`; `equals` ⇒ `==` |
| `VS0401` `s.replace(a, b, n)` | Kiểu Python (3 đối số) | Dùng `str.replace_n(s, a, b, n)` |
| `VS0401` `s.split(sep, n)` | Kiểu Python (maxsplit) | Dùng `str.splitn(s, sep, n)` |
| `VS0401` `s.find(sub, start)` | Kiểu Python (start) | Cắt trước bằng `str.slice(s, start, s.len())` rồi `find` |
| `VS0401` `m.get(k, mặc_định)` | Kiểu Python (2 đối số) | Map dùng `get_or(k, mặc_định)`; list dùng `xs.get(i) ?? mặc_định` |
| `VS0412` `1 in "abc"` | Vế trái sai kiểu cho `in` | `in` nhận `list`/`set`/`map`/`str`/`range`; so khớp kiểu phần tử/khoá (ST-821) |
| `VS0201` `x is None` | Toán tử `is` kiểu Python | Dùng `==`/`!=`, hoặc `match`/`??` cho `Option` |
| `VS0201` `for i, v in xs` | Thiếu ngoặc quanh mẫu | Viết `for (i, v) in ...`; thông điệp nhắc sẵn |
| `VS0403` str/list/map `.length`/`.size` | Đọc thuộc tính kiểu JS/Java | Gọi `len()`; thông điệp gợi ý sẵn |
| `VS0403` list `.first`/`.last` | Đọc thuộc tính | Gọi `first()`/`last()` |
| `VS0403` map `.keys`/`.values` | Đọc thuộc tính | Gọi `keys()`/`values()`; không gợi ý `["keys"]` sai |
| `VS0412` set `contains` | Quen kiểu Java/JS | Dùng `has`; gợi ý nằm trong thông điệp |
| `VS0403` list `append`/`extend`/`remove`/`pop` | Method kiểu Python/JS | `push`, `list.concat`, `list.remove_at`/`filter`, `last()`; gợi ý nằm trong thông điệp |
| `VS0403` list `indexOf`/`removeAt` | CamelCase kiểu Java/JS | Dùng `index_of`/`remove_at` (snake_case) |
| `VS0403` map `isEmpty`/`containsKey`/`put`/`getOrDefault` | Tên method kiểu Java/JS | Dùng `is_empty()`/`has` hoặc `contains_key`/`insert`/`get_or`; gợi ý trong thông điệp |
| `VS0403` map `items`/`update` | Method kiểu Python | Dùng `m.entries()` (cặp `(k, v)` theo thứ tự chèn); `map.merge(m, khác)` |
| `VS0403` `map` không có trường `a` | Dùng `.a` cho map (chỉ bản ghi mới có trường) | Dùng `m["a"]`; thông điệp đã kèm gợi ý |
| `VS0201` mong `:`, thật `=` trong `if`/`while` | Viết `=` thay vì `==` | So sánh dùng `==`; `=` chỉ dùng khi gán |
| `VS0501` sai kiểu lúc chạy | Lambda truyền qua biến (chưa chú thích) trả sai kiểu | Chú thích lambda/đổi kiểu; đọc thông điệp nêu hàm + kiểu nhận |
| `VS0412` `list.sum` nhận không phải `list[int]` | `list.sum([1.5, 2.5])` | Method `xs.sum()` chạy với float; hoặc `list.sum_float(xs)` |
| `VS0412` predicate/khoá sai kiểu | Lambda `partition/find/any/all/count/take_while/drop_while` trả ≠ `bool`; khoá `sort_by/min_by/max_by` là `bool`/list | Sửa lambda trả `bool` hoặc khoá so sánh được; thông điệp kèm gợi ý |
| `VS0412` `group_by`/`sum_by` sai khoá | `group_by` khoá ≠ `str`; `sum_by` khoá ≠ `int` | Đổi khoá `str(x)`/`int`; tổng float dùng `list.sum_float(xs.map(f))` |
| `VS0413` gán cho `let` | `let x = 1` rồi `x = 2` | Khai `var x` nếu cần gán lại |
| `VS0502` chia/lấy dư cho 0 | `1 / 0`, `1 // 0`, `1 % 0` | Kiểm 0 trước; float dùng `1.0 / 0.0` (inf/NaN) |
| `VS0507` tràn số | `sum`/`product`/`gcd`/`lcm` vượt `i64` | Dùng `float`/chia nhỏ; tràn là trap có chủ đích |
| `json.decode` trả `Err` | JSON hỏng, `01` không hợp lệ, NaN/inf khi encode | In `e.message`, sửa dữ liệu; không dùng `unwrap` |
| `fs.read` trả `Err` | Thiếu tệp/quyền/cap | Kiểm `fs.exists`, khai cap, đọc `e.message` |
| `regex` trả `Err` | Mẫu sai cú pháp | `regex.is_valid` trước, hoặc in `e.message` |
| `str.slice` ra chuỗi rỗng | `start >= end`, hoặc chỉ số âm vượt đầu | Nhớ nửa mở `[start, end)` và clamp |
| `sqlite.execute`/`query` trả `Err` (SQL sai, bảng thiếu, sai số tham số `?`, handle đã đóng) | Lỗi dữ liệu `Error` của host, không phải trap | In `e.message`; kiểm đủ tham số theo thứ tự, bảng đã tạo chưa, và handle còn mở chưa |

Hướng dẫn thực hành xử lý lỗi (`?`, `else`, `??`, trap vs `Err`): [`xu-ly-loi.md`](xu-ly-loi.md).

## 7. Ngôn ngữ chẩn đoán — trả lời câu hỏi "có nên cấu hình?"

**Hiện trạng:**

- 59 mã `VSxxxx` trong `vis-diag` đã có **năm ngôn ngữ** vi/en/ja/zh/ko cho câu mô tả ngắn.
  `vis explain VS0412 --lang en` in `error: type mismatch`; `--list` in cả sổ.
- Từ `ST-825`, `Diagnostic` có `msg_id`/`args` (`MsgId` **45 mẫu** cấu trúc); `ST-1242` thêm
  `MsgId::Catalog(u16)` + **631 mẫu** chi tiết Tier-1 (syntax/types/loader → trap runtime →
  stdlib; renderer CLI/LSP dùng chung qua `msg_id`) đủ 5 ngữ; audit raw-string Tier-1 = 0.
- Renderer phủ `check`/`run`/`repl`/`bundle`/`doc`/`fmt` và LSP; `vis fmt` (ST-1294) mang
  `msg_id`/`args` qua `FmtError` nên dịch chi tiết parser theo catalog 5 ngữ, còn chẩn đoán từ vựng
  chưa có mẫu dùng câu ngắn sổ mã. `--lang`/`VIS_LANG`/`[diagnostics] lang` áp cho các mẫu trên +
  `cause`/`fix` của `check --json --with-help`; mặc định `vi` byte-identical. Biến thể chưa có mẫu:
  non-Vi dùng câu ngắn sổ mã, `vi` giữ nguyên câu gốc (`VD-858`).

**Kết luận:** mục tiêu đa ngữ là **ổn và nên làm**, nhưng **chưa nên** làm bằng cách dịch
chuỗi rời hoặc thêm cờ `VIS_LANG` nửa vời. Hướng đúng là cấu trúc hoá chẩn đoán:

1. **Pha 1** — `Diagnostic` mang `code + tham số` (hoặc message key) thay vì `String` đã
   ghép; giữ nguyên văn tiếng Việt trong một bảng để test hiện tại không đổi.
2. **Pha 2** — chuyển từng nhóm mã (ưu tiên `VS04xx` kiểu, `VS03xx` tên, `VS02xx` cú
   pháp) sang mẫu có tham số; mỗi nhóm có test năm ngôn ngữ.
3. **Pha 3** — cấu hình `VIS_LANG`/`vis.toml [diagnostics]` đã phủ `vis explain`,
   `cause`/`fix` của `vis check --with-help` và `message` của 45 mẫu `MsgId` cấu trúc +
   catalog 631 mẫu Tier-1 (ST-825/ST-1242) ở `check`/`run`/`repl`/`bundle`/`doc`/`fmt`;
   chẩn đoán từ vựng của `fmt` (chưa có mẫu catalog) dùng câu ngắn sổ mã; phần emitter còn lại ngoài Tier-1
   dùng câu ngắn sổ mã (non-Vi) / câu gốc (`vi`) theo `VD-858`.

Trong lúc chờ, `vis explain --lang vi|en|ja|zh|ko` là đường tra cứu **đã có** cho 59 mã; dùng
`vis explain --list --json` khi cần máy đọc. Số liệu tái lập và lộ trình 3 pha:
[`chan-doan-da-ngu.md`](chan-doan-da-ngu.md).

## 8. Tra cứu nhanh

- Chữ ký đầy đủ: [`../agent/API-STD.txt`](../../agent/API-STD.txt) (một dòng `tên<TAB>chữ ký`).
- Bảng biên/ngữ nghĩa: [`../CHEAT-SHEET-ViScript.md`](../../CHEAT-SHEET-ViScript.md) §9.
- Ví dụ chạy thật: [`../web/server/static/content/examples/README.md`](../../web/server/static/content/examples/README.md).
- Đặc tả ngôn ngữ: [`SPEC.md`](../SPEC.md); từ vựng/mã lỗi: [`SPEC-lex.md`](../SPEC-lex.md).
- Giải thích mã: `vis explain VSxxxx [--lang vi|en|ja|zh|ko]`.
