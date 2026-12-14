<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Ví dụ ViScript - mục lục theo tác vụ

Mỗi tệp `.vis` chạy được ngay, không cần cấu hình:

```sh
vis run web/server/static/content/examples/xin-chao.vis
```

Các ví dụ thuộc bộ smoke `test/web/server/static/content/examples-smoke.sh` được chạy trên **cả hai engine** (interp và VM)
ở mỗi lượt `./vis-dev gate --fast`; ví dụ cần hệ thống tệp ghi rõ `--no-strict-caps`.
Hướng dẫn thư viện chuẩn chi tiết: [`docs/thu-vien-chuan.md`](../docs/thu-vien-chuan.md).

## 1. Bắt đầu

| Tệp | Nội dung |
|---|---|
| [`xin-chao.vis`](xin-chao.vis) | Chương trình đầu tiên: biến + nội suy chuỗi. |
| [`var-vong-lap.vis`](var-vong-lap.vis) | `var`/`const` + vòng lặp khoảng `0..n` / `0..=n`. |
| [`ham.vis`](ham.vis) | Hàm có kiểu rõ ràng (biểu thức cuối là giá trị trả). |
| [`danh-sach.vis`](danh-sach.vis) | `map` / `filter` / `sum` trên danh sách. |
| [`ket-qua-result.vis`](ket-qua-result.vis) | `Result` + `match` thay cho ngoại lệ. |
| [`test.vis`](test.vis) | Viết `test` ngay trong tệp: `vis test web/server/static/content/examples/test.vis`. |

## 2. Kiểu dữ liệu và hành vi

| Tệp | Nội dung |
|---|---|
| [`ban-ghi-with.vis`](ban-ghi-with.vis) | Bản ghi + `with` tạo bản sao đã sửa. |
| [`enum-match.vis`](enum-match.vis) | Enum, `match` có guard và nhánh mặc định. |
| [`trait-impl.vis`](trait-impl.vis) | `trait` + `impl` cho nhiều kiểu. |
| [`dyn-trait.vis`](dyn-trait.vis) | `list[dyn Trait]` + hàm nhận `dyn Trait`: đa hình động. |
| [`don-vi.vis`](don-vi.vis) | Đơn vị đo nằm trong kiểu (`2.02kb`, `2h30m`). |
| [`closure-ham-bac-cao.vis`](closure-ham-bac-cao.vis) | Lambda bắt biến ngoài, truyền hàm. |
| [`ten-tieng-viet.vis`](ten-tieng-viet.vis) | Định danh tiếng Việt có dấu. |

## 3. Chuỗi, số, thời gian, đường dẫn

| Tệp | Nội dung |
|---|---|
| [`chuoi-unicode.vis`](chuoi-unicode.vis) | Tách/ghép scalar Unicode, palindrome. |
| [`chuoi-bao-cao.vis`](chuoi-bao-cao.vis) | `trim` / `split_once` / `parse_int` / canh cột. |
| [`thong-ke.vis`](thong-ke.vis) | `mean` / `median` / `frequency` / `group_by` / `partition`. |
| [`danh-sach-nang-cao.vis`](danh-sach-nang-cao.vis) | `min_by`/`max_by`, `count`, `take_while`/`drop_while`, `remove_at`. |
| [`thoi-gian.vis`](thoi-gian.vis) | Mốc UTC, `format_utc`, `parse_duration`. |
| [`duong-dan.vis`](duong-dan.vis) | `path.join_all` / `normalize` / `relative` / `components`. |
| [`bytes-bam.vis`](bytes-bam.vis) | `bytes` thật, hex, SHA-256, base64. |
| [`crypto-hmac.vis`](crypto-hmac.vis) | `crypto.sha256/hmac_sha256/ct_eq`, hex round-trip; MAC đúng RFC. |
| [`crypto-ngau-nhien.vis`](crypto-ngau-nhien.vis) | `crypto.random_bytes`/`uuid` (CSPRNG) + thứ trong tuần. |
| [`regex-thuc-te.vis`](regex-thuc-te.vis) | `regex.is_match/find/find_all/captures/captures_all/replace_*/split`. |
| [`rand-mo-phong.vis`](rand-mo-phong.vis) | `rand.seeded` + int/float/bool/bytes/choice/shuffle/uuid (PRNG, không CSPRNG). |
| [`math-bo-sung.vis`](math-bo-sung.vis) | `atan2`, `ceil/trunc/round`, `hypot`, `ln/log2/log10`, `pi`, `is_inf`. |
| [`hash-crc32.vis`](hash-crc32.vis) | `hash.crc32` (ISO-HDLC, khớp `zlib.crc32`) cho checksum/cache key. |

## 4. Dữ liệu có cấu trúc

| Tệp | Nội dung |
|---|---|
| [`json-duong-dan.vis`](json-duong-dan.vis) | `json.set_path`/`remove_path` + `set_pointer`/`remove_pointer` (khoá chứa dấu chấm), gốc không đổi. |
| [`json-sua.vis`](json-sua.vis) | `json.merge_patch`, `set_path`/`remove_path` + JSON Pointer, không cần tệp. |
| [`json-cau-hinh.vis`](json-cau-hinh.vis) | Ghi/đọc cấu hình JSON qua tệp tạm, dọn sạch. (cần `--no-strict-caps`) |
| [`toml-config.vis`](toml-config.vis) | TOML nền + JSON Merge Patch ghi đè. |
| [`ini-cau-hinh.vis`](ini-cau-hinh.vis) | INI: `ini.parse` phẳng `section.key`, `ini.encode`, trùng khoá last-wins. |
| [`csv-ban-ghi.vis`](csv-ban-ghi.vis) | `csv.records` (header → map) rồi `csv.encode_records` (schema `cols`) - round-trip. |
| [`csv-cot.vis`](csv-cot.vis) | `csv.parse` + `csv.column`: trích cột, hàng ngắn ⇒ `""`. |
| [`csv-tong-hop.vis`](csv-tong-hop.vis) | CSV có dấu phẩy trong ngoặc kép, cộng theo nhóm. |
| [`tsv-report.vis`](tsv-report.vis) | TSV: `csv.parse_with` / `csv.encode_with`. |
| [`csv-join.vis`](csv-join.vis) | Ghép hai CSV theo cột `id` (demo nghiệp vụ). |
| [`map-duyet.vis`](map-duyet.vis) | `entries()` theo thứ tự chèn, `map.from_entries` dựng lại map, `keys`/`values`. |
| [`etl-sqlite.vis`](etl-sqlite.vis) | CSV → SQLite in-memory → báo cáo. |
| [`url-truy-van.vis`](url-truy-van.vis) | `url.parse` / `parse_query` / `build_query` / `join`. |

## 5. Báo cáo và xử lý log

| Tệp | Nội dung |
|---|---|
| [`bao-cao-lop.vis`](bao-cao-lop.vis) | Pipeline `filter` + `map` + `??` + `match`. |
| [`bao-cao-so.vis`](bao-cao-so.vis) | `group_by`, `frequency`, `math`. |
| [`tong-hop.vis`](tong-hop.vis) | `reduce`, `sort_desc`, `map.invert`. |
| [`log-analyzer.vis`](log-analyzer.vis) | `regex.captures` + `map` + `str.parse_int`. |
| [`loi-da-ngu.vis`](loi-da-ngu.vis) | Mã lỗi **ổn định** + `Error.message` vi/en/ja (`match`, `Result`). |

## 6. CLI, nhập liệu, bất đồng bộ

| Tệp | Nội dung |
|---|---|
| [`cli-chao.vis`](cli-chao.vis) | Tham số sau `--`, cờ `--ten`, `--so-lan`, `--giup`. |
| [`args-log.vis`](args-log.vis) | `std.args` + `std.log` + `std.env`. |
| [`env-moi-truong.vis`](env-moi-truong.vis) | `env.os/arch`, home/temp, `get/get_or/has/require`, `vars`, `parse` dotenv. |
| [`nhap-ban-phim.vis`](nhap-ban-phim.vis) | `io.eprint` hỏi + `io.read_line` đọc một dòng. |
| [`bat-dong-bo-async.vis`](bat-dong-bo-async.vis) | `spawn` / `await`, tổng kết quả. |
| [`kenh-chan.vis`](kenh-chan.vis) | Kênh `chan[int](4)`: `send` / `recv` / `close` giữa các tác vụ. |
| [`version-gate.vis`](version-gate.vis) | So sánh SemVer với mốc tối thiểu. |
| [`proc-chay.vis`](proc-chay.vis) | `proc.run` + `proc.run_with` (cwd/env), exit ≠ 0 vẫn `Ok`; cần `cap[Proc]`. |

## 7. Hệ thống tệp, mạng và cơ sở dữ liệu

| Tệp | Nội dung |
|---|---|
| [`mang-echo.vis`](mang-echo.vis) | TCP loopback một tiến trình: `listen`/`connect`/`accept`/`read`/`write` (chạy `--no-strict-caps`). |
| [`http-server-thu-cong.vis`](http-server-thu-cong.vis) | HTTP/1.1 một yêu cầu **bằng `std.net`** (bản thủ công; đối chiếu `http-server.vis`). |
| [`http-server.vis`](http-server.vis) | Server bằng `http.serve_once` + `http.resp`/`http.json`, một yêu cầu rồi thoát (`--no-strict-caps`). |
| [`webhook-don-gian.vis`](webhook-don-gian.vis) | Nhiều tuyến bằng `http.serve`: `/health` JSON, `/echo` POST, 404 (`--no-strict-caps`, Ctrl-C). |
| [`http-get.vis`](http-get.vis) | `http.get` + `get_resp`/`HttpResp`; cần chạy mock `python3 web/server/static/content/examples/http-mock.py` ở terminal khác. |
| [`fs-copy-all.vis`](fs-copy-all.vis) | `fs.copy_all` chép cả cây, chặn ghi đè đích, dọn bằng `remove_all`. |
| [`tep-walk.vis`](tep-walk.vis) | `fs.walk`/`glob`/`copy`/`size`/`write_bytes` trên cây tạm (`--no-strict-caps`). |
| [`don-thu-muc.vis`](don-thu-muc.vis) | Dọn cây tạm: `mkdir_all` + `write` + `remove_dir` (rỗng) + `remove_all` (đệ quy, `--no-strict-caps`). |
| [`sqlite-giao-dich.vis`](sqlite-giao-dich.vis) | transaction + `RowSet` + `SqlValue.Null()` và pattern `Null:`. |
| [`sqlite-metadata.vis`](sqlite-metadata.vis) | `primary_keys`/`index_columns`/`tables`/`explain` + `schema_version`/`user_version`/`database_list`. |

## Ghi chú

- Ví dụ dùng `std.fs`/`std.proc` cần quyền tương ứng; chạy tạm bằng
  `vis run --no-strict-caps <tệp>` khi học.
- Thêm ví dụ mới: đặt tên không dấu, có SPDX, thêm một dòng vào bảng này và một cặp
  `expect_grep` vào `test/web/server/static/content/examples-smoke.sh` để cổng kiểm cả hai engine.
