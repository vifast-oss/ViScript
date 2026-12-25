<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-059 — `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` (v0.28.0)

- **Trạng thái:** chấp nhận (`VD-1080`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-057` `bytes.trim*`), `str.trim_start_matches`/`trim_end_matches`/`trim_matches`, `ST-1517`..`ST-1519`

## 1. Bối cảnh

`std/bytes` đã có `bytes.trim`/`trim_start`/`trim_end` theo **tập byte** (`cutset`), nhưng chưa có cắt lặp theo **mẫu dãy byte** ở đầu/cuối (ví dụ bỏ các tiền tố `b"\x00\xff"` lặp lại, hậu tố `b"\r\n"` lặp lại hoặc cả hai). Người dùng phải tự quét `bytes.slice`/`starts_with`/`ends_with` trong vòng lặp.

## 2. Quyết định

Thêm đúng **3 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.trim_start_matches(data: bytes, pattern: bytes) -> bytes` — bỏ **lặp lại** `pattern` ở **đầu** `data` cho tới khi không còn khớp; `pattern` rỗng ⇒ nguyên `data` (không lặp vô hạn); `pattern` không khớp đầu/`pattern` dài hơn `data` ⇒ nguyên `data`; toàn bộ `data` ghép từ các `pattern` ⇒ `b""`.
- `bytes.trim_end_matches(data: bytes, pattern: bytes) -> bytes` — bỏ **lặp lại** `pattern` ở **cuối** `data`; `pattern` rỗng ⇒ nguyên `data`; cùng quy tắc biên còn lại.
- `bytes.trim_matches(data: bytes, pattern: bytes) -> bytes` — bỏ `pattern` lặp lại ở **đầu** trước, rồi bỏ `pattern` lặp lại ở **cuối** phần còn lại; không bao giờ cắt chồng qua nhau (`b"aaa"` với `b"aa"` ⇒ `b"a"`, `b"ababa"` với `b"aba"` ⇒ `b"ba"`); `pattern` rỗng ⇒ nguyên `data`.

Ba hàm không có kênh lỗi, không cấp phát theo số lần khớp (chỉ `Vec` kết quả), thời gian tuyến tính, xử lý nhị phân thật kể cả `0x00`/`0xFF`; không cần trần tài nguyên mới.

## 3. Hệ quả

- `API-STD`: `624 → 627` hàm, vẫn **35 module**; `627 = 273 Result + 67 Option + 287 không kênh` (+3 hàm không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.27-len-0.28.md` cập nhật `627/35`.
- Test: unit `dispatch::bytes` (bỏ lặp đầu/cuối/cả hai, pattern rỗng, không khớp, pattern dài hơn, chồng lấn `aaa`/`aa`, `ababa`/`aba`, byte nhị phân `0x00`/`0xFF`, toàn bộ bị cắt), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 627.
