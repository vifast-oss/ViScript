<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-008 — Mở rộng Thư viện Chuẩn Thuần Cộng (`std.time` UTC & `std.crypto`) cho `v1.3.0`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-462`, Agent 0, 2026-12-01)** — phê duyệt đích danh 9 hàm `std.*` mở rộng (`167 → 176`, `MODULES` `10 → 11`) theo đúng hợp đồng [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY-v1.md) §1.8 cho **Track `v1.3.0` (Sóng 90)** trên nhánh cách ly **`track/v1.3`**. |
| **Căn cứ** | `VD-462`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY-v1.md) §1.8, [`docs/ROADMAP-LONG-TERM.md`](../ROADMAP-LONG-TERM.md) §3 |
| **Phạm vi SemVer** | **100% `1.x` Additive-Only** — **0 phụ thuộc Cargo bên ngoài mới** (dùng lại `sha2 = { workspace = true }` đã ghim sẵn trong `Cargo.lock` và `vis-host-wasm/Cargo.lock`), **0 `unsafe`**, **0 thêm biến thể `Ty`**, **0 đổi 167 hàm nền `v1.0.0`**, **0 đổi `API-CODES` (56) / `VBC1` / `LOCK_PHIEN_BAN` / `VIS_PLUGIN_ABI_V1`**. |

---

## 1. Đối chiếu Hiện trạng Mã nguồn Thật

| Thành phần | Hiện trạng | Dẫn chứng `tệp:dòng` |
|---|---|---|
| **Nguồn duy nhất bảng hàm `std.*`** | Macro `std_registry!` định nghĩa đồng thời `StdId`, `COUNT`, `ALL`, `FUNCS`, `as_str`, `from_name`, `module`, kèm `pub const MODULES: [&str; 10]`. | `crates/vis-hir/src/stdlib/registry.rs:21-267` |
| **Biểu diễn kiểu chữ ký `Ty`** | Đã có sẵn `Ty::Int`, `Ty::Str`, `Ty::Bool`, `Ty::List(&Ty::Int)`, `Ty::ResultStrErr`, `Ty::ResultIntErr`, `Ty::ResultListIntErr` (giống `fs.read_bytes`/`fs.write_bytes`). **Không** cần thêm biến thể `Ty` mới. | `crates/vis-hir/src/stdlib/ty.rs:10-100` |
| **Dispatcher runtime chung interp ≡ VM** | `vis-runtime::stdlib::call_by_id` dùng `match` vét cạn compile-time (cấm `_ =>`, khoá bởi `stdid_tests.rs`), tách thành `dispatch/{str,list,map,time_json,fsnet,sqlite}.rs`. | `crates/vis-runtime/src/stdlib.rs:115-177`, `crates/vis-runtime/src/stdlib/stdid_tests.rs:100-125` |
| **Mặt đồng bộ API-STD & kiểm khoá** | 3 điểm khoá số lượng 167 + bảng chữ ký: `agent/API-STD.txt` (`api_dong_bang.rs` dùng `VIS_FREEZE_REGEN=1`), `stdid_tests.rs:103-105`, `stdlib_ty.rs:58`; và `host_parity/mod.rs:305-321` gom mọi `time.*` vào `HOST_66`. | `agent/API-STD.txt`, `crates/vis-conformance/tests/misc_api_it/api_dong_bang.rs:71-199`, `crates/vis-conformance/tests/misc_api_it/host_parity/mod.rs:305-321` |
| **Crate `sha2` sẵn có trong workspace** | `sha2 = "0.10"` (`MIT OR Apache-2.0`, đã duyệt từ ST-30 / VD-54) đã tồn tại trong `[workspace.dependencies]` (`Cargo.toml:55`), `Cargo.lock` và **`vis-host-wasm/Cargo.lock`**. `vis-runtime` nằm Tầng 2 DAG (`bin/vis-dag-check`) không bị cấm dùng `sha2`. | `Cargo.toml:55`, `Cargo.lock:487`, `vis-host-wasm/Cargo.lock:186`, `bin/vis-dag-check` |

---

## 2. Danh sách Đích danh 9 Hàm Cộng thêm (`167 → 176`, theo `VD-462`)

Toàn bộ 9 hàm dưới đây đều là **hàm thuần tất định** (không phụ thuộc timezone OS, không FFI C, chạy giống hệt nhau theo từng byte trên Linux, Windows, macOS và `wasm32-wasip1`):

### 2.1 Mở rộng `std.time` (**+3 hàm**, `ST-400a`)

| Biến thể `StdId` | Tên & Chữ ký `API-STD.txt` | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `TimeFormatUtc` | `time.format_utc	(int) -> Result[str, Error]` | Định dạng Unix epoch milliseconds `ms` trong dải năm Gregorian `0000..=9999` (`-62_167_219_200_000..=253_402_300_799_999`) thành chuỗi ISO-8601 UTC chuẩn `"YYYY-MM-DDTHH:MM:SS.sssZ"` bằng chia Euclidean (`div_euclid`/`rem_euclid`) + thuật toán Howard Hinnant `civil_from_days` (xử lý chính xác cả mốc âm trước `1970-01-01`). Ngoài dải ⇒ `Err(Error)`. |
| `TimeParseUtc` | `time.parse_utc	(str) -> Result[int, Error]` | Phân tích chuỗi ISO-8601: `YYYY-MM-DDTHH:MM:SS` + phần thập phân tuỳ chọn `.f` / `.ff` / `.fff` (1..3 chữ số, đệm phải `0` thành ms; tối đa 9 chữ số thì lấy 3 chữ số đầu phần ms, từ chối rỗng sau `.`) + múi giờ bắt buộc `Z` (hoặc `z`) hay `±HH:MM` (`00..=23`, `00..=59`). Kiểm chặt tháng `1..=12`, ngày theo lịch Gregorian (năm nhuận `y%4==0 && (y%100!=0 || y%400==0)`), giờ `0..=23`, phút `0..=59`, giây `0..=59`. Sai ⇒ `Err(Error)`. Round-trip: `time.parse_utc(time.format_utc(ms)?) == Ok(ms)`. |
| `TimeFromUtc` | `time.from_utc	(int, int, int, int, int, int, int) -> Result[int, Error]` | Dựng Unix epoch milliseconds từ `(year, month, day, hour, minute, second, ms)` UTC; kiểm chặt `year in 0..=9999`, `month in 1..=12`, `day in 1..=days_in_month(y, m)`, `hour in 0..=23`, `minute in 0..=59`, `second in 0..=59`, `ms in 0..=999`. Ngoài biên ⇒ `Err(Error)`. |

### 2.2 Module mới `std.crypto` (**+6 hàm**, `MODULES`: `10 → 11`, `ST-400b`)

| Biến thể `StdId` | Tên & Chữ ký `API-STD.txt` | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `CryptoSha256` | `crypto.sha256	(str) -> str` | Băm SHA-256 trên byte UTF-8 của chuỗi, trả 64 ký tự hex chữ thường (`""` ⇒ `"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"`). |
| `CryptoSha256Bytes` | `crypto.sha256_bytes	(list[int]) -> Result[str, Error]` | Kiểm mọi phần tử trong `0..=255` (ngoài biên ⇒ `Err(Error)`, không trap), tính SHA-256 trả 64 ký tự hex chữ thường. |
| `CryptoHmacSha256` | `crypto.hmac_sha256	(str, str) -> str` | RFC 2104 `HMAC-SHA256(key, message)` trên byte UTF-8 (nếu `key.len() > 64` thì băm `SHA256(key)` trước; đệm 0 tới 64 byte; `ipad = 0x36`, `opad = 0x5c`), trả 64 ký tự hex chữ thường; đối chiếu RFC 4231 Test Case 1 & 2. |
| `CryptoCtEq` | `crypto.ct_eq	(str, str) -> bool` | So sánh hằng thời gian trên độ dài tương ứng: tích luỹ `diff |= a[i] ^ b[i]` không đoản mạch vòng lặp trên toàn bộ byte chung (kết hợp `a.len() == b.len()` ở bước cuối), dùng so sánh chữ ký/HMAC chống timing side-channel. |
| `CryptoHexEncode` | `crypto.hex_encode	(list[int]) -> Result[str, Error]` | Kiểm mọi phần tử trong `0..=255` (ngoài biên ⇒ `Err(Error)`), trả chuỗi hex chữ thường độ dài `2 * n`. |
| `CryptoHexDecode` | `crypto.hex_decode	(str) -> Result[list[int], Error]` | Giải mã chuỗi hex (chấp nhận `[0-9a-fA-F]`; độ dài lẻ hoặc ký tự lạ ⇒ `Err(Error)`), trả `Ok(list[int])` với từng byte `0..=255`. |

---

## 3. Chiến lược Đóng gói, Tương thích & Kiểm chứng

1. **Vị trí khai báo trong `std_registry!`**: nối tiếp 3 biến thể `Time*` và 6 biến thể `Crypto*` (không đổi tên/chữ ký 167 hàm cũ). VBC1 lưu lời gọi `std.*` theo chuỗi tên nên mọi bytecode cũ không bị phá tương thích nhị phân.
2. **Quản lý `host_parity`**: `crates/vis-conformance/tests/misc_api_it/host_parity/mod.rs` gom mọi hàm bắt đầu bằng `"time."` ⇒ nâng `HOST_66` (`66`) lên `HOST_69` (`69`) và bổ sung lời gọi thật cho `time.format_utc`, `time.parse_utc`, `time.from_utc` trong `SRC_TIME` để tự động khoá parity interp ≡ VM.
3. **Đồng bộ LSP**: `crates/vis-lsp/src/features/code_action.rs` dùng trực tiếp `vis_hir::stdlib::MODULES` (thay danh sách hardcode) ⇒ `use std.crypto` tự động nhận quickfix `Thêm \`use std.crypto\`` ngay lập tức!
4. **Cổng nghiệm thu Sóng 90**:
   - `VIS_FREEZE_REGEN=1 cargo test -p vis-conformance --test lib_api_it api_dong_bang` sinh đúng 176 hàng `agent/API-STD.txt` (+9 hàng đúng bảng §2, 0 sửa 167 hàng cũ).
   - `stdid_tests.rs:103-105` & `stdlib_ty.rs:58` cập nhật `167 → 176`.
   - Test E2E interp ≡ VM tại `crates/vis-cli/tests/cli_it/stdlib_v13.rs` (`#[path]` trong `cli_it.rs`, giữ **R8 = 39/40**).
   - `./bin/vis-targets --wasm` (`vis-wasm-sem 390/390`, `suite 28/28`, `conformance 400×2`, đồng bộ `vis-host-wasm/Cargo.lock`), `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`), `ps` + `psvn` Windows gate PASS (`DIRTY=0`).

## 4. Hạng mục Hoãn ngoài Phạm vi `ADR-008`

- CSPRNG qua host (`crypto.random_bytes` cần thiết kế mở rộng `Host` trait + năng lực `cap` / WASI `random_get` ⇒ tách sang ADR riêng nếu cần).
- `std.csv` / `std.toml` (giữ trong `ADR-008` pha 2 hoặc `ADR-009` sau khi Sóng 90 xanh 100%).
