<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-029 — `std/bit` (7 phép bit) & đọc/ghi `u16`/`u32`/`u64` LE/BE trên `std/bytes`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-899` (Agent 0, 2026-12-15); thi công `ST-875` |
| **Căn cứ** | `VD-892` §Pha 4B (`ST-875`); `docs/SPEC.md` §4.6/§12 (`bit_and/bit_or/bit_xor/bit_not/shl/shr/ushr`); `VD-528` (`std.bytes`) |
| **Phạm vi** | **Additive**: `API-STD` **427 → 446** (thêm 19 hàm), **module 27 → 28** (thêm `std/bit`); **0** `API-CODES` mới (`59`); **0** package Cargo mới, **0** `unsafe`; giữ `VBC1 VERSION = 2`, `Value = 32 B` |

---

## 1. `std/bit` — 7 phép bit trên `int` 64-bit

| Hàm (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|
| `bit.band(int, int) -> int` | AND bit 64-bit (bù hai). |
| `bit.bor(int, int) -> int` | OR bit 64-bit. |
| `bit.bxor(int, int) -> int` | XOR bit 64-bit. |
| `bit.bnot(int) -> int` | Đảo toàn bộ 64 bit (`bit.bnot(0) == -1`). |
| `bit.shl(int, int) -> Result[int, Error]` | Dịch trái `n` bit trên mẫu `u64` (bit tràn bị cắt); `n` ngoài `0..=63` ⇒ `Err` dữ liệu (bản 0.8, ST-1203). |
| `bit.shr(int, int) -> Result[int, Error]` | Dịch phải **số học** (giữ dấu); `n` ngoài `0..=63` ⇒ `Err` dữ liệu (bản 0.8, ST-1203). |
| `bit.ushr(int, int) -> Result[int, Error]` | Dịch phải **logic** trên mẫu `u64` (`bit.ushr(-1, 1) == 9223372036854775807`); `n` ngoài `0..=63` ⇒ `Err` dữ liệu (bản 0.8, ST-1203). |

## 2. `std/bytes` — endian đọc/ghi (12 hàm)

- **Đọc** `bytes.read_u16_le/be(b, off) -> int?`, `read_u32_le/be(b, off) -> int?`,
  `read_u64_le/be(b, off) -> int?`: trả `Some(int)` nếu `0 <= off` và `off + width <= len`, ngược
  lại `None` (không trap). `u16`/`u32` luôn dương; `u64` đọc thành bit pattern `i64` bù hai (bit 63
  là dấu) vì ngôn ngữ chỉ có `int` 64-bit có dấu.
- **Ghi** `bytes.write_u16_le/be(b, off, v) -> Result[bytes, Error]`,
  `write_u32_le/be`, `write_u64_le/be`: trả **bytes mới** (không sửa `b`); offset/vượt biên hoặc
  `v` ngoài miền không dấu của `u16` (`0..=65535`) / `u32` (`0..=4294967295`) ⇒ `Err(Error)` dữ liệu;
  `u64` nhận mọi `int` (ghi 64-bit bù hai).
- Không thêm package/syscall; thuần tính toán, parity interp ≡ VM.

## 3. Kiểm chứng

- `crates/vis-cli/tests/stdlib_it/st875_bit_bytes.rs`: 7 phép bit (kể cả `shr`/`ushr` âm), trap
  `shl(1,64)` ⇒ `VS0501`; đọc/ghi 6 độ rộng/endian, offset vượt biên ⇒ `None`/`Err`, giá trị tràn
  `u16`/`u32` ⇒ `Err`, parity interp ≡ VM.
- `[ST-00]` cập nhật `agent/API-STD.txt` (446/28) sau `VD-899`; cổng `gate --fast`, `vis-diff 100k`
  (`lech=0`), clippy workspace, `vis-targets --wasm`.
