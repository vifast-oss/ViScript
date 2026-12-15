<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hợp đồng ổn định & tương thích — ViScript `v0.6.0` (phát hành 2026-12-14; SemVer `0.x`)

> **Trạng thái**: bản phát hành công khai hiện hành là `v0.6.0` (2026-12-14, `VD-887`); trước đó `v0.5.1` (2026-12-14, `VD-874`), `v0.5.0` (2026-12-13, `VD-862`), `v0.4.0` (2026-12-10, `VD-596`). Lịch sử: `v0.3.0` (2026-12-10, `VD-594`), `v0.2.0` (2026-12-09, `VD-526`), `v0.1.1` (2026-12-09, `VD-507`), `v0.1.0` (2026-12-08, `VD-493`).
> **Phạm vi**: dòng phát hành `0.x` của ViScript (`.vis`, lệnh `vis`). ViShell (`.vish`) dùng chung hợp đồng này khi cùng phiên bản.
> **Nguyên tắc nguồn sự thật**: code + test là nguồn số 1; `SPEC-lex`/`SPEC` là nguồn số 2; `agent/DECISIONS.md` là nguồn số 3. Tệp này ghi rõ hợp đồng công khai của `v0.6.0`; `0.x` có thể tiến hoá giữa các mốc nhỏ nhưng mọi thay đổi phá vỡ phải được ghi rõ trong `CHANGELOG.md`.

## 1. Bất biến phát hành `v0.6.0`

| Hạng mục | Giá trị |
|---|---|
| API thư viện chuẩn (`agent/API-STD.txt`) | `API-STD = 457` (`main` hiện hành 457; bản `v0.6.0` phát hành 2026-12-14 có 420 sau `ST-842/VD-875` thêm `http.resp_bytes`; `main` sau `ST-873/VD-897` thêm `fs.read_raw`, `fs.write_raw`, `proc.run_out`, `proc.run_with_out`/`ProcOut`; `ST-874/VD-898` thêm `fs.read_lines_stream`, `csv.stream`, `json.decode_lines_stream`; `ST-875/VD-899` thêm 7 phép `std/bit` + 12 hàm `bytes` endian, module 28; `ST-876/VD-900` thêm `sqlite.transaction`, `sqlite.as_bool`, `sqlite.row_map`; `ST-877/VD-901` thêm module 29 `std/term` (4 hàm), `fs.temp_dir`/`temp_file`, `proc.spawn`; `ST-878/VD-904` thêm `time.monotonic_ns`; `v0.5.1` trước đó có 419; 27 module) (`std.fs` (kèm read_raw/write_raw dùng `bytes` thật; read_bytes/write_bytes legacy `list[int]`), `std.path`, `std.str`, `std.list`, `std.map`, `std.json`, `std.time`, `std.crypto` (CSPRNG Unix `/dev/urandom`; Windows `ring` qua feature `windows-csprng`; WASI `VS0604`), `std.net`, `std.http`, `std.sqlite`, `std.math`, `std.base64`, `std.env`, `std.io`, `std.rand`, `std.url`, `std.csv`, `std.regex`, `std.proc` (run; run_with đặt cwd + env; run_out/run_with_out trả `ProcOut`; pid/exit), `std.hash`, `std.bytes`, `std.toml`, `std.args`, `std.log`, `std.ini`, `std.semver`) |
| Mã chẩn đoán (`agent/API-CODES.txt` ↔ `docs/SPEC.md` §7.2) | `API-CODES = 59` |

> **Trên `main` sau `ST-873` (2026-12-15, `VD-897`, [`ADR-027`](adr/ADR-027-fs-raw-procout-csprng-windows.md))**:
> `API-STD = 457` (module **29**: thêm `std/bit`, `std/term`) do thêm `ST-878/VD-904` (`time.monotonic_ns`), `ST-877/VD-901` (`fs.temp_dir`/`temp_file`, `proc.spawn`, `term.*`), `ST-876/VD-900` (`sqlite.transaction`, `sqlite.as_bool`, `sqlite.row_map`), `ST-875/VD-899` (`bit.*`, `bytes.read/write_u16/32/64_le/be`), `fs.read_lines_stream`, `csv.stream`, `json.decode_lines_stream` (`ST-874/VD-898`), `fs.read_raw`/`fs.write_raw`, `proc.run_out`/`proc.run_with_out`
> + bản ghi `ProcOut`, và CSPRNG Windows qua `ring::rand::SystemRandom` (feature `windows-csprng`).
>
> **Trong `v0.6.0` (2026-12-14)**: `API-STD = 420` do thêm `http.resp_bytes` (`ST-842`, `VD-875`),
> kèm Async v2: HTTP server sản xuất nhiều kết nối, HTTP async đủ method, timer hợp tác,
> `scope:` có cấu trúc, `spawn` closure, `async trait`, `spawn d.m()` trên `dyn Trait`;
> Pha 7 hiệu năng VM/Runtime (`ST-857..861`, 7/12 bài benchmark thắng Python runtime).
> **Trong `v0.5.1`/`v0.5.0` (2026-12-14/2026-12-13)**: `API-STD = 419` do thêm
> `list.min_max`/`map.values_sorted` (`ST-793`, `VD-827`),
> `list.dedup` (`ST-774`, `VD-808`), `fs.replace` (`ST-762`, `VD-796`), `str.escape_html` (`ST-759`, `VD-793`), `http.json` (`ST-745`, `VD-779`), `time.parse_with` (`ST-734`, `VD-768`), `http.serve`/`serve_once`/`resp` (`ST-732`, `VD-766`),
> `crypto.random_bytes`/`random_token`/`uuid_v4`/`proc.pid`/`proc.exit`/`time.weekday`/`add_days`/`parts`
> (`ST-731`, `VD-765`), `map.from_entries` (`ST-706`, `VD-757`) — module 27; trước đó `hash.crc32` (`ST-702`, `VD-753`),
> `math.sinh`/`math.cosh`/`math.asinh`/`math.acosh`/`math.atanh`/`math.exp2` (`ST-536`, `VD-627`),
> `str.slice`/`list.slice` (`ST-518a`, `VD-611`), `regex.escape`/`json.decode_lines`
> (`ST-519a`, `VD-612`), `bytes.from_list` (`ST-521c`, `VD-614`),
> `math.signum`/`math.is_finite`/`bytes.from_hex` (`ST-525a`, `VD-619`),
> `math.atan`/`math.cbrt`/`math.tanh`/`json.encode_lines`/`str.is_alphabetic`
> (`ST-528a`, `VD-622`), `list.first`/`list.last`/`map.get` (`ST-553`, `VD-632`),
> `str.parse_int_or`/`list.sum_by`/`list.insert`/`math.{min,max,clamp,signum}_int`
> (`ST-575`, `VD-650`), `json.get_path_str/int/bool/float`/`str.parse_float_or`
> (`ST-579`, `VD-651`), `json.pointer_str/int/bool/float`/`str.parse_bool_or`
> (`ST-580`, `VD-652`), `fs.write_lines`/`csv.column_index`/`regex.group`/
> `sqlite.as_int`/`list.take_last` (`ST-583`, `VD-654`),
> `list.drop_last`/`list.split_at`/`list.repeat`/`sqlite.as_str`/`sqlite.as_float`
> (`ST-585`, `VD-656`), `json.get_path_list`/`json.get_path_map`/`csv.column`/
> `fs.copy_all`/`sqlite.row_maps` (`ST-594`, `VD-663`), `json.set_path`
> (`ST-597`, `VD-664`), `json.remove_path` (`ST-600`, `VD-667`),
> `http.get_json` (`ST-601`, `VD-668`), `csv.records` (`ST-607`, `VD-674`), `csv.encode_records` (`ST-609`, `VD-676`), `http.get_json_timeout` (`ST-608`, `VD-675`), cùng `fs.remove_dir`/`remove_all`
> (`ST-557`, `VD-637`) và 12 hàm list/map/str/time/fs (`ST-560/564..569`,
> `VD-641..647`); `ST-570` chỉ FastOp, không đổi API; các bất biến khác giữ nguyên.

| Bytecode VBC1 (`agent/API-VBC1.txt`) | `VERSION = 2`, 55 thẻ (`0..54`), `TEN_THE`/`SO_THE = 55` |
| ABI plugin (`crates/vis-plugin-abi`) | `VIS_PLUGIN_ABI_V2 = 2`, tương thích ngược `V1 = 1` |
| Khoá gói `vis.lock` (`crates/vis-loader/src/lock_meta.rs`) | `LOCK_PHIEN_BAN = 3` (trường `manifest_hash`, `sig`, `checksum_db`, `deps`) |
| Giá trị lõi | `size_of::<Value>() == 32` |
| Mã thoát CLI | `0` (thành công) / `1` (lỗi chẩn đoán/thất bại) / `2` (dùng sai) / `3`/`4` (sandbox không cưỡng chế/đọc được) / `101` (panic) / `130` (ngắt) |

## 2. Hợp đồng ngôn ngữ & an toàn

- **Kiểu/cú pháp lõi**: `int`/`float`/`bool`/`str`/`()`/`list[T]`/`map[K,V]`/`set[T]`/`Option`/`Result`/`Error`/`Span`/`chan[T]`/`stream[T]`/`dyn Trait` theo `SPEC.md`/`SPEC-lex.md`.
- **`set[T]`**: literal `set{...}`, 13 phương thức lõi (`len`, `is_empty`, `has`, `add`, `remove`, `union`, `intersect`, `diff`, `symmetric_diff`, `is_subset`, `is_superset`, `to_list`, `stream`).
- **`stream[T]`**: 8 phương thức lõi (`map`, `filter_map`, `filter`, `take`, `skip`, `collect`, `count`, `first`), kiểu giá trị kéo lười (không có `std.stream.*` trong `API-STD`).
- **`dyn Trait`**: dispatch tra theo tên kiểu runtime + tên method, 0 `unsafe`; chỉ phương thức đối tượng an toàn.
- **`Error.span`** là `Span?` (Option), `AnyError` là alias của bản ghi `Error`.
- **`chan(0)`**: rendezvous; `chan(n>0)`: đệm hữu hạn. Mô hình chạy M:N `StealPool` (biến `VIS_WORKERS`), `CycleTracker` thu hồi chu trình cục bộ (0 `unsafe`).
- **An ninh mặc định**: `--strict-caps` bật mặc định (cờ tắt tường minh `--no-strict-caps`); `NamePolicy::Strict` mặc định cho định danh.
- **`unsafe`**: 0 trong mã nguồn sản phẩm workspace.

## 3. Hợp đồng gói & phân phối

- **Manifest**: `vis.toml` (parser thuần Rust, 0 dep ngoài mới), SemVer chặt 3 thành phần.
- **Khoá**: `vis.lock` v3 (`LOCK_PHIEN_BAN = 3`), bộ giải MVS, `manifest_hash` SHA-256; xác minh Ed25519 + Checksum DB (`sumdb.rs`) fail-closed (`VS0708`).
- **Công cụ**: `vis pkg add|install|update|list|remove|gc|lock|tree|verify|migrate`, `visup` quản lý toolchain.
- **Gói một tệp**: `vis bundle <entry> [-o ra.visb]` tạo container `VISB` v1 (`kind = 1`: nguồn cả đồ thị
  module + `vis.lock`/`.vis/pkg/…` khi dùng gói) có `sha256` toàn khối; `vis run <gói>.visb` chạy lại
  với nguyên cờ/argv; `--verify`/`--list` để CI kiểm/liệt kê mà không chạy.
- **Plugin**: WASI/WASM, ABI V2 tương thích V1, kiểm ABI bắt buộc.
- **Thư viện thực dụng `v0.2.0`**: thêm `std.math` (26), `std.base64` (6), `std.env` (10), `std.io` (3 + `read_stdin`), `std.http` v2 (9), `std.rand` (8, Xoshiro256** seed tường minh), `std.url` (6), `std.csv` (4, RFC 4180 + delimiter tuỳ chỉnh), `std.regex` (9, `regex-lite` + captures), `std.proc` (2: run, run_with), `time.parse_duration`/`format_duration`, `crypto.sha512`/`sha512_bytes`/`hmac_sha512`; `std.bytes` (10 hàm trên kiểu `bytes` thật), 10 helper `std.json` (`get_path/as_str/as_int/as_float/as_bool/as_list/as_map/is_null/pointer/merge_patch`), `std.toml` (2 hàm decode/encode subset), `std.args` (2 hàm parse/help), `std.log` (5 hàm debug/info/warn/error/with_fields), `std.ini` (2 hàm parse/encode), `std.list` (+3 hàm frequency/group_by/partition), `std.str` (+4 hàm parse_bool/to_fixed/chars/from_chars), `std.semver` (2 hàm is_valid/compare), `std.math` (+3 hàm gcd/lcm/is_prime), `std.list` (+3 hàm sort_desc/sort_by_desc/reduce), `std.fs` (+2 hàm read_json/write_json), `std.map` (+3 hàm insert/invert/filter).

### 3.1 CLI `v0.6.0`

- `vis run`/`vis test` mặc định chạy **VM (+cache)**; `--interp` chọn engine thông dịch HIR (tham chiếu/debug), `--vm` vẫn tương thích.
- `vis run -e '<mã>'` chạy mã nguồn inline (không dùng cache bytecode).
- Tự định tuyến `vis <tệp.vis|.vish|.visb> [-- args…]` tương đương `vis run <tệp> [-- args…]`.
- Dòng đầu `#!...` trong script mode là chú thích `#` (shebang được bỏ qua).
- `vis repl` giữ engine interp.

## 4. Không thuộc hợp đồng ổn định (có thể đổi trong `0.x`)

- Chuỗi thông điệp chẩn đoán (chỉ mã `VSxxyy`/mức là hợp đồng).
- Định dạng container `.visb`/`VISB` v1 và các trường của nó — còn trong `0.x`, có thể đổi khi thêm
  `kind = 2` (bytecode); chỉ hành vi `vis bundle`/`vis run <gói>` là hợp đồng.
- Định dạng văn bản con người của `vis fmt`/`vis doc` (trừ khi được ghi là hợp đồng).
- Chi tiết hiệu năng/chiến lược lập lịch, miễn là bất biến ngữ nghĩa và giới hạn an toàn giữ nguyên.
- API nội bộ crate (chỉ CLI/hành vi ngôn ngữ/bất biến trên là hợp đồng công khai).

## 5. Nguồn kiểm chứng

- Kiểm bất biến: `./vis-dev rules`, `./bin/vis-dag-check`, `./bin/vis-vscode-check`.
- Cổng nhanh: `./vis-dev gate --fast` (gồm doc-examples `BLOCK_COUNT = 31`, `ALLOW_COUNT = 5`).
- Bằng chứng đa nền: `./bin/vis-gate-windows`, `./bin/vis-gate-macos`. `./bin/vis-targets --wasm`
  đạt 390/390, `rc=0` kể từ ST-828 (patch 5 dòng oracle + `ORACLE_SHA` mới, `VD-860`).
- Windows host: từ `ST-873` (`main`) `crypto.random_bytes/random_token/uuid_v4` dùng
  `ring::rand::SystemRandom` (feature `windows-csprng` bật mặc định ở `vis-cli`); bản release `v0.6.0`
  cũ vẫn trap `VS0604`. WASI runtime chưa được đo trên Windows trong bằng chứng 3-OS hiện hành.
