<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-057 — `bytes.trim`/`trim_start`/`trim_end` (v0.26.0)

- **Trạng thái:** chấp nhận (`VD-1076`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-054`..`ADR-056`), `str.trim_start_matches`/`str.trim_end_matches`, `ST-1511`..`ST-1513`

## 1. Bối cảnh

`std/bytes` đã có tách/nối/thay nhị phân nhưng chưa có cắt hai đầu theo tập byte (ASCII whitespace, NUL, dấu ngoặc…). Chương trình xử lý dữ liệu nhị phân phải quét thủ công bằng `bytes.get`/`bytes.slice` hoặc đổi qua `list[int]`.

## 2. Quyết định

Thêm đúng **3 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.trim(bytes, bytes) -> bytes` — bỏ mọi byte ở **đầu và cuối** `data` có mặt trong tập `cutset`; `cutset` rỗng ⇒ nguyên `data`; mọi byte đều thuộc `cutset` ⇒ `b""`. Tra cứu tập bằng bảng 256 phần tử, thời gian tuyến tính, không panic.
- `bytes.trim_start(bytes, bytes) -> bytes` — chỉ bỏ ở **đầu**; `cutset` rỗng ⇒ nguyên `data`.
- `bytes.trim_end(bytes, bytes) -> bytes` — chỉ bỏ ở **cuối**; `cutset` rỗng ⇒ nguyên `data`.

Ba hàm không có kênh lỗi, không đổi kích thước (`kết quả.len() <= data.len()`), không cần trần tài nguyên mới.

## 3. Hệ quả

- `API-STD`: `618 → 621` hàm, vẫn **35 module**; `621 = 273 Result + 66 Option + 282 không kênh` (+3 hàm không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.25-len-0.26.md` cập nhật `621/35`.
- Test: unit `dispatch::bytes` (trim hai đầu/đầu/cuối, cutset rỗng, byte nhị phân 0x00/0xFF, toàn bộ bị cắt), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 621.
