<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-029 — Bổ sung mô-đun `std/bit` và các phép đọc/ghi số nguyên theo thứ tự byte trên `std/bytes`

| Trường | Giá trị |
|---|---|
| **Mã quyết định** | ADR-029 |
| **Trạng thái** | **`ACCEPTED`** — được chốt bởi `VD-899` (Agent 0, 2026-12-15); phạm vi thi công gắn với `ST-875` |
| **Căn cứ** | `VD-892` §Pha 4B (`ST-875`); `docs/SPEC.md` §4.6/§12 (`bit_and`/`bit_or`/`bit_xor`/`bit_not`/`shl`/`shr`/`ushr`); `VD-528` (`std.bytes`) |
| **Phạm vi thay đổi** | Bổ sung tương thích ngược (additive): `API-STD` **427 → 446** (+19 hàm), số mô-đun **27 → 28** (thêm `std/bit`); **0** mã lỗi `API-CODES` mới (vẫn `59`); **0** gói Cargo mới, **0** `unsafe`; giữ nguyên `VBC1 VERSION = 2`, `Value = 32 B` |

## Tóm tắt

Văn bản này ghi nhận quyết định mở rộng thư viện chuẩn ViScript theo hướng bổ sung mô-đun `std/bit` với 7 phép toán bit trên kiểu `int` 64-bit, đồng thời bổ sung 12 hàm đọc/ghi số nguyên không dấu/có dấu theo thứ tự byte little-endian và big-endian trên `std/bytes`. Quyết định có tính chất bổ sung (additive), không làm thay đổi định dạng bytecode VBC1, không thêm mã lỗi mới, không thêm gói Cargo mới và không sử dụng `unsafe`.

## Bối cảnh

Đặc tả ngôn ngữ (`docs/SPEC.md` §4.6/§12) đã xác định nhu cầu đối với nhóm phép toán bit mức ngôn ngữ/thư viện chuẩn, gồm `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `shl`, `shr` và `ushr`. Trong khi đó, mô-đun `std/bytes` (được thiết lập theo `VD-528`) đã cung cấp nền tảng thao tác dữ liệu byte nhưng chưa có giao diện đọc/ghi số nguyên đa byte theo thứ tự endian rõ ràng.

Khoảng trống này gây bất tiện cho các tác vụ xử lý dữ liệu nhị phân, mã hóa/giải mã định dạng, và tương tác với biểu diễn byte có quy ước endian. Quyết định ADR-029 được đặt trong pha 4B của `VD-892` (`ST-875`) nhằm hoàn thiện năng lực thao tác bit và thao tác byte ở mức thư viện chuẩn, trong khi vẫn giữ các ràng buộc tương thích và an toàn của hệ thống hiện hành.

## Quyết định

### 1. Bổ sung mô-đun `std/bit` (7 hàm)

Thêm mô-đun `std/bit` gồm 7 hàm thao tác bit trên `int` 64-bit (biểu diễn bù hai). Ngữ nghĩa chuẩn tắc như sau:

| Hàm (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|
| `bit.band(int, int) -> int` | Thực hiện phép AND bit 64-bit (bù hai). |
| `bit.bor(int, int) -> int` | Thực hiện phép OR bit 64-bit. |
| `bit.bxor(int, int) -> int` | Thực hiện phép XOR bit 64-bit. |
| `bit.bnot(int) -> int` | Đảo toàn bộ 64 bit (`bit.bnot(0) == -1`). |
| `bit.shl(int, int) -> Result[int, Error]` | Dịch trái `n` bit trên mẫu `u64` (các bit tràn bị cắt bỏ); nếu `n` nằm ngoài miền `0..=63` thì trả về `Err` dữ liệu (bản 0.8, `ST-1203`). |
| `bit.shr(int, int) -> Result[int, Error]` | Dịch phải **số học** (bảo toàn bit dấu); nếu `n` nằm ngoài miền `0..=63` thì trả về `Err` dữ liệu (bản 0.8, `ST-1203`). |
| `bit.ushr(int, int) -> Result[int, Error]` | Dịch phải **logic** trên mẫu `u64` (`bit.ushr(-1, 1) == 9223372036854775807`); nếu `n` nằm ngoài miền `0..=63` thì trả về `Err` dữ liệu (bản 0.8, `ST-1203`). |

### 2. Bổ sung phép đọc/ghi endian trên `std/bytes` (12 hàm)

Bổ sung 12 hàm đọc/ghi giá trị `u16`/`u32`/`u64` theo thứ tự byte little-endian (`_le`) và big-endian (`_be`):

- **Đọc**: `bytes.read_u16_le/be(b, off) -> int?`, `read_u32_le/be(b, off) -> int?`, `read_u64_le/be(b, off) -> int?`.
  - Trả về `Some(int)` nếu `0 <= off` và `off + width <= len`.
  - Trả về `None` trong trường hợp ngược lại (không gây trap).
  - `u16`/`u32` luôn cho kết quả dương.
  - `u64` được đọc thành mẫu bit `i64` bù hai (bit 63 là bit dấu), do ngôn ngữ chỉ có kiểu `int` 64-bit có dấu.
- **Ghi**: `bytes.write_u16_le/be(b, off, v) -> Result[bytes, Error]`, `write_u32_le/be`, `write_u64_le/be`.
  - Trả về **bytes mới** (không sửa đổi `b` tại chỗ).
  - Offset vượt biên hoặc giá trị `v` nằm ngoài miền không dấu của `u16` (`0..=65535`) / `u32` (`0..=4294967295`) thì trả về `Err(Error)` dữ liệu.
  - `u64` chấp nhận mọi `int` (ghi 64-bit theo biểu diễn bù hai).

Các hàm này được thực hiện bằng tính toán thuần túy, không thêm package/syscall mới, và phải bảo đảm tính tương đương ngữ nghĩa giữa trình thông dịch và VM (parity interp ≡ VM).

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Đáp ứng yêu cầu đặc tả**: nhóm phép bit được liệt kê trong `docs/SPEC.md` §4.6/§12 cần có hiện thực chuẩn tắc ở mức thư viện chuẩn.
2. **Bổ sung năng lực thao tác dữ liệu nhị phân**: các hàm endian trên `std/bytes` cung cấp giao diện rõ ràng, có kiểm soát biên/miền giá trị cho việc đọc ghi số nguyên đa byte, phù hợp với nhu cầu tương tác dữ liệu nhị phân.
3. **Giữ tính tương thích và bề mặt rủi ro thấp**: quyết định chỉ mở rộng API theo hướng additive, không thêm mã lỗi, không thêm gói Cargo, không dùng `unsafe`, và không thay đổi `VBC1 VERSION = 2` hay bố cục `Value = 32 B`.
4. **Ngữ nghĩa có thể kiểm chứng**: hành vi biên (dịch bit ngoài `0..=63`, offset vượt biên, giá trị ngoài miền `u16`/`u32`, mẫu bit `u64`) được quy định rõ, tạo cơ sở cho kiểm thử parity interp ≡ VM.

### Phương án thay thế được cân nhắc trong phạm vi ràng buộc

- **Không bổ sung API mới**: không được chọn vì không đáp ứng yêu cầu đã nêu trong đặc tả và không giải quyết nhu cầu đọc/ghi endian trên `std/bytes`.
- **Mở rộng ở mức opcode/định dạng bytecode hoặc thay đổi biểu diễn giá trị**: không phù hợp với ràng buộc đã ghi nhận là giữ nguyên `VBC1 VERSION = 2` và `Value = 32 B`; đồng thời làm tăng chi phí tương thích.
- **Đưa chức năng vào gói/crate bên ngoài**: không phù hợp với ràng buộc `0` gói Cargo mới và làm phân tán năng lực cơ bản vốn thuộc thư viện chuẩn.

## Hệ quả

### Tác động tích cực

- Người dùng có bộ phép bit chuẩn tắc trên `int` 64-bit và bộ hàm endian đối xứng cho `u16`/`u32`/`u64`.
- API mở rộng theo hướng tương thích ngược, không phá vỡ bề mặt hiện có.
- Việc kiểm thử có thể bao phủ cả trường hợp hợp lệ, trường hợp biên và tính tương đương interp/VM.

### Tác động và lưu ý

- Bề mặt `API-STD` tăng từ 427 lên 446 và số mô-đun tăng từ 27 lên 28; tài liệu `agent/API-STD.txt` cần được cập nhật đồng bộ sau quyết định chốt.
- Các phép dịch bit chấp nhận tham số dịch chỉ trong miền `0..=63`; ngoài miền này trả về `Err` dữ liệu (theo bản 0.8, `ST-1203`).
- Hàm đọc endian trả về `None` khi offset/biên không hợp lệ (không trap), trong khi hàm ghi trả về `Err(Error)` dữ liệu khi offset/miền giá trị không hợp lệ; sự khác biệt này cần được giữ nhất quán trong tài liệu và kiểm thử.
- `u64` được biểu diễn thông qua mẫu bit `i64` bù hai khi đọc/ghi ở mức kiểu `int` của ngôn ngữ; đây là hệ quả của mô hình kiểu số hiện hành.

### Kiểm chứng được ghi nhận

- `crates/vis-cli/tests/stdlib_it/st875_bit_bytes.rs`: kiểm tra 7 phép bit (bao gồm `shr`/`ushr` với số âm), bẫy `shl(1,64)` ⇒ `VS0501`; kiểm tra đọc/ghi 6 độ rộng/endian, offset vượt biên ⇒ `None`/`Err`, giá trị tràn `u16`/`u32` ⇒ `Err`, và parity interp ≡ VM.
- Bản ghi `[ST-00]` cập nhật `agent/API-STD.txt` (446/28) sau `VD-899`; cổng `gate --fast`, `vis-diff 100k` (`lech=0`), clippy workspace, `vis-targets --wasm` được ghi nhận trong quá trình nghiệm thu.

## Trạng thái

Quyết định này có trạng thái **`ACCEPTED`**. Quyết định được chốt bởi `VD-899` (Agent 0, 2026-12-15) và được thi công trong phạm vi `ST-875`.

## Tham chiếu

- `VD-899` — quyết định chốt ADR-029.
- `VD-892` §Pha 4B (`ST-875`) — bối cảnh pha triển khai.
- `docs/SPEC.md` §4.6/§12 — yêu cầu phép bit (`bit_and`/`bit_or`/`bit_xor`/`bit_not`/`shl`/`shr`/`ushr`).
- `VD-528` — nền tảng `std.bytes`.
- `agent/API-STD.txt` — bề mặt API chuẩn (427 → 446, 27 → 28 mô-đun).
- `crates/vis-cli/tests/stdlib_it/st875_bit_bytes.rs` — kiểm chứng chức năng và parity interp ≡ VM.
- `ST-1203` — ghi chú ngữ nghĩa miền tham số dịch bit (bản 0.8).
- `VS0501` — mã lỗi được ghi nhận trong ca kiểm thử bẫy dịch bit ngoài miền.