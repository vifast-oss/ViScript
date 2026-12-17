<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-008 — Mở rộng Thư viện Chuẩn Thuần Cộng (`std/time` UTC và `std/crypto`) cho `v1.3.0`

## Tóm tắt

Văn bản này ghi nhận quyết định kiến trúc nhằm mở rộng Thư viện Chuẩn của ViScript trong phạm vi phát hành `v1.3.0` (Sóng 90) bằng việc bổ sung **9 hàm `std.*` thuần, tất định** (nâng tổng số từ `167` lên `176`, đồng thời nâng hằng `MODULES` từ `10` lên `11`). Cụ thể, quyết định bổ sung 3 hàm cho `std/time` (xử lý thời điểm UTC theo epoch milliseconds) và 6 hàm cho mô-đun mới `std/crypto` (băm SHA-256, HMAC-SHA-256, so sánh hằng thời gian và mã hóa/giải mã hex). Quyết định này có tính chất **cộng thêm thuần túy (additive-only)** trong dòng tương thích `1.x`, được thực hiện trên nhánh cách ly `track/v1.3`, và không làm thay đổi hành vi của 167 hàm nền `v1.0.0`.

## Bối cảnh

### 1. Hiện trạng kỹ thuật làm căn cứ

Đối chiếu mã nguồn tại thời điểm lập quyết định cho thấy các điều kiện tiền đề sau:

| Thành phần | Hiện trạng | Dẫn chứng `tệp:dòng` |
|---|---|---|
| Nguồn duy nhất của bảng hàm `std.*` | Macro `std_registry!` định nghĩa đồng thời `StdId`, `COUNT`, `ALL`, `FUNCS`, `as_str`, `from_name`, `module`, kèm `pub const MODULES: [&str; 10]`. | `crates/vis-hir/src/stdlib/registry.rs:21-267` |
| Biểu diễn kiểu chữ ký (`Ty`) | Đã có sẵn `Ty::Int`, `Ty::Str`, `Ty::Bool`, `Ty::List(&Ty::Int)`, `Ty::ResultStrErr`, `Ty::ResultIntErr`, `Ty::ResultListIntErr` (tương tự `fs.read_bytes`/`fs.write_bytes`); không cần bổ sung biến thể `Ty` mới. | `crates/vis-hir/src/stdlib/ty.rs:10-100` |
| Bộ phân phối runtime chung (interp ≡ VM) | `vis-runtime::stdlib::call_by_id` dùng `match` vét cạn tại thời điểm biên dịch (cấm nhánh `_ =>`, được khóa bởi `stdid_tests.rs`), tách theo `dispatch/{str,list,map,time_json,fsnet,sqlite}.rs`. | `crates/vis-runtime/src/stdlib.rs:115-177`, `crates/vis-runtime/src/stdlib/stdid_tests.rs:100-125` |
| Mặt đồng bộ API-STD và cơ chế khóa kiểm chứng | Ba điểm khóa số lượng 167 và bảng chữ ký: `agent/API-STD.txt` (`api_dong_bang.rs` dùng `VIS_FREEZE_REGEN=1`), `stdid_tests.rs:103-105`, `stdlib_ty.rs:58`; đồng thời `host_parity/mod.rs:305-321` gom mọi `time.*` vào `HOST_66`. | `agent/API-STD.txt`, `crates/vis-conformance/tests/misc_api_it/api_dong_bang.rs:71-199`, `crates/vis-conformance/tests/misc_api_it/host_parity/mod.rs:305-321` |
| Phụ thuộc `sha2` trong workspace | `sha2 = "0.10"` (`MIT OR Apache-2.0`, đã được duyệt từ ST-30 / VD-54) đã có trong `[workspace.dependencies]` (`Cargo.toml:55`), `Cargo.lock` và `vis-host-wasm/Cargo.lock`. `vis-runtime` thuộc Tầng 2 DAG (`bin/vis-dag-check`) và không bị cấm sử dụng `sha2`. | `Cargo.toml:55`, `Cargo.lock:487`, `vis-host-wasm/Cargo.lock:186`, `bin/vis-dag-check` |

### 2. Vấn đề cần giải quyết

Thư viện Chuẩn `v1.0.0` (167 hàm) chưa cung cấp các nguyên thủy tối thiểu nhưng phổ dụng cho hai nhu cầu: (i) biểu diễn và phân tích thời điểm UTC theo chuẩn ISO-8601 một cách tất định, độc lập múi giờ hệ điều hành; và (ii) các phép băm/mã hóa mật mã học cơ bản (SHA-256, HMAC-SHA-256, so sánh hằng thời gian, hex) phục vụ kiểm tra tính toàn vẹn và xác thực thông điệp. Việc bổ sung các nguyên thủy này cần được thực hiện mà không phá vỡ tương thích `1.x`, không mở rộng bề mặt phụ thuộc, và không làm phát sinh khác biệt ngữ nghĩa giữa các nền tảng (Linux, Windows, macOS, `wasm32-wasip1`).

### 3. Ràng buộc tương thích

Quyết định phải tuân thủ [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1.8 và định hướng [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3. Các bất biến bắt buộc: không thêm phụ thuộc Cargo bên ngoài mới; không dùng `unsafe`; không thêm biến thể `Ty`; không đổi 167 hàm nền `v1.0.0`; không đổi `API-CODES` (56), `VBC1`, `LOCK_PHIEN_BAN`, `VIS_PLUGIN_ABI_V1`.

## Quyết định

### 1. Phạm vi bổ sung hàm (đích danh, `167 → 176`)

Chấp thuận bổ sung 9 hàm sau đây. Toàn bộ đều là hàm thuần, tất định, không phụ thuộc múi giờ hệ điều hành, không dùng FFI C, và cho kết quả đồng nhất theo từng byte trên Linux, Windows, macOS và `wasm32-wasip1`.

#### 1.1. Mở rộng `std/time` (+3 hàm, ST-400a)

| Biến thể `StdId` | Tên & chữ ký `API-STD.txt` | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `TimeFormatUtc` | `time.format_utc	(int) -> Result[str, Error]` | Định dạng Unix epoch milliseconds `ms` trong dải năm Gregorian `0000..=9999` (`-62_167_219_200_000..=253_402_300_799_999`) thành chuỗi ISO-8601 UTC chuẩn `"YYYY-MM-DDTHH:MM:SS.sssZ"` bằng chia Euclidean (`div_euclid`/`rem_euclid`) và thuật toán Howard Hinnant `civil_from_days` (xử lý chính xác cả mốc âm trước `1970-01-01`). Ngoài dải trả về `Err(Error)`. |
| `TimeParseUtc` | `time.parse_utc	(str) -> Result[int, Error]` | Phân tích chuỗi ISO-8601: `YYYY-MM-DDTHH:MM:SS` + phần thập phân tùy chọn `.f` / `.ff` / `.fff` (1..3 chữ số, đệm phải `0` thành ms; tối đa 9 chữ số thì lấy 3 chữ số đầu phần ms, từ chối trường hợp rỗng sau `.`) + múi giờ bắt buộc `Z` (hoặc `z`) hay `±HH:MM` (`00..=23`, `00..=59`). Kiểm tra chặt: tháng `1..=12`, ngày theo lịch Gregorian (năm nhuận `y%4==0 && (y%100!=0 || y%400==0)`), giờ `0..=23`, phút `0..=59`, giây `0..=59`. Sai định dạng hoặc ngoài miền giá trị trả về `Err(Error)`. Bất biến khứ hồi: `time.parse_utc(time.format_utc(ms)?) == Ok(ms)`. |
| `TimeFromUtc` | `time.from_utc	(int, int, int, int, int, int, int) -> Result[int, Error]` | Dựng Unix epoch milliseconds từ `(year, month, day, hour, minute, second, ms)` UTC; kiểm tra chặt `year in 0..=9999`, `month in 1..=12`, `day in 1..=days_in_month(y, m)`, `hour in 0..=23`, `minute in 0..=59`, `second in 0..=59`, `ms in 0..=999`. Ngoài biên trả về `Err(Error)`. |

#### 1.2. Mô-đun mới `std/crypto` (+6 hàm, `MODULES`: `10 → 11`, ST-400b)

| Biến thể `StdId` | Tên & chữ ký `API-STD.txt` | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `CryptoSha256` | `crypto.sha256	(str) -> str` | Băm SHA-256 trên byte UTF-8 của chuỗi, trả về 64 ký tự hex chữ thường (chuỗi rỗng `""` cho `"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"`). |
| `CryptoSha256Bytes` | `crypto.sha256_bytes	(list[int]) -> Result[str, Error]` | Kiểm tra mọi phần tử thuộc `0..=255` (ngoài biên trả về `Err(Error)`, không gây trap), tính SHA-256 và trả về 64 ký tự hex chữ thường. |
| `CryptoHmacSha256` | `crypto.hmac_sha256	(str, str) -> str` | Tính `HMAC-SHA256(key, message)` theo RFC 2104 trên byte UTF-8 (nếu `key.len() > 64` thì băm `SHA256(key)` trước; đệm `0` tới 64 byte; `ipad = 0x36`, `opad = 0x5c`), trả về 64 ký tự hex chữ thường; đối chiếu với RFC 4231 Test Case 1 và 2. |
| `CryptoCtEq` | `crypto.ct_eq	(str, str) -> bool` | So sánh hằng thời gian trên độ dài tương ứng: tích lũy `diff |= a[i] ^ b[i]`, không đoản mạch vòng lặp trên toàn bộ byte chung (kết hợp điều kiện `a.len() == b.len()` ở bước cuối), nhằm phục vụ so sánh chữ ký/HMAC và giảm rủi ro kênh kề thời gian. |
| `CryptoHexEncode` | `crypto.hex_encode	(list[int]) -> Result[str, Error]` | Kiểm tra mọi phần tử thuộc `0..=255` (ngoài biên trả về `Err(Error)`), trả về chuỗi hex chữ thường có độ dài `2 * n`. |
| `CryptoHexDecode` | `crypto.hex_decode	(str) -> Result[list[int], Error]` | Giải mã chuỗi hex (chấp nhận `[0-9a-fA-F]`; độ dài lẻ hoặc ký tự không hợp lệ trả về `Err(Error)`), trả về `Ok(list[int])` với mỗi phần tử là một byte `0..=255`. |

### 2. Chiến lược đóng gói và tích hợp

1. **Vị trí khai báo trong `std_registry!`**: nối tiếp 3 biến thể `Time*` và 6 biến thể `Crypto*`; không đổi tên và không đổi chữ ký của 167 hàm hiện hữu. Do VBC1 lưu lời gọi `std.*` theo chuỗi tên, mọi bytecode cũ không bị phá vỡ tương thích nhị phân.
2. **Quản lý `host_parity`**: `crates/vis-conformance/tests/misc_api_it/host_parity/mod.rs` gom mọi hàm có tiền tố `"time."`; vì vậy nâng `HOST_66` (`66`) lên `HOST_69` (`69`) và bổ sung lời gọi thực cho `time.format_utc`, `time.parse_utc`, `time.from_utc` trong `SRC_TIME` để tự động khóa tính tương đương interp ≡ VM.
3. **Đồng bộ LSP**: `crates/vis-lsp/src/features/code_action.rs` sử dụng trực tiếp `vis_hir::stdlib::MODULES` (thay cho danh sách mã hóa cứng), do đó `use std/crypto` tự động nhận quickfix `Thêm \`use std/crypto\``.
4. **Kiểm soát phụ thuộc**: tái sử dụng `sha2 = "0.10"` đã có trong workspace; không đưa thêm phụ thuộc Cargo bên ngoài mới.

### 3. Cổng nghiệm thu

Việc hoàn tất quyết định này gắn với các điều kiện nghiệm thu sau (được ghi nhận như cổng kiểm chứng của Sóng 90):

- `VIS_FREEZE_REGEN=1 cargo test -p vis-conformance --test lib_api_it api_dong_bang` sinh đúng 176 hàng trong `agent/API-STD.txt` (+9 hàng đúng bảng mục 1, không sửa 167 hàng cũ).
- `stdid_tests.rs:103-105` và `stdlib_ty.rs:58` cập nhật ngưỡng `167 → 176`.
- Kiểm thử E2E interp ≡ VM tại `crates/vis-cli/tests/cli_it/stdlib_v13.rs` (`#[path]` trong `cli_it.rs`, giữ trần R8 = 39/40).
- `./bin/vis-targets --wasm` (`vis-wasm-sem 390/390`, `suite 28/28`, `conformance 400×2`, đồng bộ `vis-host-wasm/Cargo.lock`), `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`), cổng `ps` + `psvn` Windows PASS (`DIRTY=0`).

## Lý do và phương án thay thế

### 1. Lý do lựa chọn

- **Tính tất định và khả chuyển**: các hàm được chọn đều thuần, không phụ thuộc múi giờ hệ điều hành, không FFI C, và có ngữ nghĩa xác định theo từng byte trên các nền tảng mục tiêu, phù hợp yêu cầu tương đương interp ≡ VM và tái lập kết quả.
- **Tính tương thích ngược**: cách mở rộng bằng cách nối thêm biến thể trong `std_registry!` và giữ nguyên định danh/chữ ký 167 hàm cũ, kết hợp với cơ chế VBC1 lưu lời gọi theo chuỗi tên, bảo toàn tương thích nhị phân của bytecode hiện hữu.
- **Tối thiểu hóa rủi ro bề mặt hệ thống**: không thêm biến thể `Ty`, không thêm phụ thuộc Cargo mới, và tái sử dụng `sha2` đã được duyệt trong workspace giúp giảm rủi ro chuỗi cung ứng và chi phí thẩm định.
- **Khả năng kiểm chứng**: ngữ nghĩa hàm có vector chuẩn (ISO-8601 Gregorian, RFC 2104/4231, giá trị băm SHA-256 đã biết), thuận lợi cho khóa hồi quy và kiểm tra parity.

### 2. Phương án thay thế đã cân nhắc và lý do không chọn

- **Bổ sung CSPRNG qua host (`crypto.random_bytes`)**: không được đưa vào ADR này vì đòi hỏi thiết kế mở rộng `Host` trait cùng mô hình năng lực (`cap`) và/hoặc tích hợp WASI `random_get`; phạm vi này cần một ADR riêng để đánh giá an toàn và tương thích.
- **Bổ sung `std/csv` / `std/toml` trong cùng đợt**: bị hoãn (giữ ở pha 2 của `ADR-008` hoặc chuyển sang `ADR-009`) nhằm giữ phạm vi Sóng 90 nhỏ gọn, dễ nghiệm thu và không làm phát sinh bề mặt API ngoài nhu cầu tối thiểu đã chốt.
- **Dùng phụ thuộc mật mã/băm bên ngoài mới**: không chọn, do `sha2` đã có sẵn trong workspace và đáp ứng yêu cầu; việc thêm phụ thuộc mới không mang lợi ích tương ứng với chi phí thẩm định.
- **Thiết kế lại kiểu dữ liệu (`Ty`) hoặc thay đổi hàm nền**: không chọn, vì vi phạm nguyên tắc additive-only của `1.x` và làm tăng nguy cơ phá vỡ tương thích.

## Hệ quả

### 1. Hệ quả tích cực

- Người dùng ViScript có bộ nguyên thủy chuẩn cho xử lý thời gian UTC và băm/mã hóa cơ bản mà không cần phụ thuộc bên ngoài ở tầng ngôn ngữ.
- Hành vi tất định xuyên nền tảng giúp kết quả chương trình ổn định giữa interp/VM và giữa các hệ điều hành/WASI.
- LSP tự động nhận diện mô-đun `std/crypto` thông qua `vis_hir::stdlib::MODULES`, giảm sai lệch giữa registry và công cụ hỗ trợ.

### 2. Hệ quả và nghĩa vụ kỹ thuật

- Bề mặt API `std.*` tăng từ 167 lên 176; các cơ chế khóa số lượng/chữ ký (`agent/API-STD.txt`, `stdid_tests.rs`, `stdlib_ty.rs`) và parity (`host_parity`) phải được cập nhật đồng bộ.
- Nhánh triển khai được tách biệt (`track/v1.3`) để cô lập rủi ro đối với dòng ổn định.
- Cần duy trì các kiểm chứng đã nêu (API-STD regen/khóa, E2E interp ≡ VM, mục tiêu WASM, `vis-diff`, cổng `ps` + `psvn` Windows) như điều kiện chấp nhận thay đổi.

### 3. Ngoài phạm vi

Các hạng mục sau không thuộc phạm vi hiệu lực của ADR-008 và bị hoãn:

- CSPRNG qua host (`crypto.random_bytes`), do cần thiết kế mở rộng `Host` trait và năng lực `cap` / WASI `random_get` (cần ADR riêng nếu tiếp tục).
- `std/csv` / `std/toml` (hoãn sang pha 2 của `ADR-008` hoặc `ADR-009` sau khi Sóng 90 đạt trạng thái xanh 100%).

## Trạng thái

**ACCEPTED** (`VD-462`, Agent 0, 2026-12-01).

Quyết định được phê duyệt đích danh cho 9 hàm `std.*` mở rộng (`167 → 176`, `MODULES` `10 → 11`) theo đúng hợp đồng [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1.8, áp dụng cho **Track `v1.3.0` (Sóng 90)** trên nhánh cách ly **`track/v1.3`**. Phạm vi SemVer: **100% `1.x` additive-only** — 0 phụ thuộc Cargo bên ngoài mới (tái sử dụng `sha2 = { workspace = true }` đã ghim sẵn trong `Cargo.lock` và `vis-host-wasm/Cargo.lock`), 0 `unsafe`, 0 thêm biến thể `Ty`, 0 đổi 167 hàm nền `v1.0.0`, 0 đổi `API-CODES` (56) / `VBC1` / `LOCK_PHIEN_BAN` / `VIS_PLUGIN_ABI_V1`.

## Tham chiếu

- `VD-462`, `VD-449` (căn cứ quyết định/quản trị trong kho).
- [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1.8 — hợp đồng tương thích cho mở rộng `std.*` dòng `1.x`.
- [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3 — định hướng lộ trình dài hạn.
- `agent/API-STD.txt` — bảng khóa bề mặt API `std.*`.
- `crates/vis-hir/src/stdlib/registry.rs` — registry `std_registry!` (`StdId`, `MODULES`, `FUNCS`, ...).
- `crates/vis-hir/src/stdlib/ty.rs` — biểu diễn kiểu chữ ký `Ty`.
- `crates/vis-runtime/src/stdlib.rs` và `crates/vis-runtime/src/stdlib/dispatch/*` — bộ phân phối runtime.
- `crates/vis-runtime/src/stdlib/stdid_tests.rs` — khóa vét cạn/đếm `StdId`.
- `crates/vis-conformance/tests/misc_api_it/api_dong_bang.rs` — đồng bộ/regen `agent/API-STD.txt`.
- `crates/vis-conformance/tests/misc_api_it/host_parity/mod.rs` — parity interp ≡ VM cho nhóm `time.*`.
- `crates/vis-lsp/src/features/code_action.rs` — quickfix dựa trên `vis_hir::stdlib::MODULES`.
- `crates/vis-cli/tests/cli_it/stdlib_v13.rs` — kiểm thử E2E interp ≡ VM cho mở rộng v1.3.
- `Cargo.toml`, `Cargo.lock`, `vis-host-wasm/Cargo.lock`, `bin/vis-dag-check` — dẫn chứng phụ thuộc `sha2` và ràng buộc DAG.
- RFC 2104 (HMAC), RFC 4231 (HMAC-SHA-256 test vectors) — căn cứ ngữ nghĩa được nêu trong quyết định.
- Thuật toán Howard Hinnant `civil_from_days` — căn cứ tính lịch Gregorian được nêu trong quyết định.