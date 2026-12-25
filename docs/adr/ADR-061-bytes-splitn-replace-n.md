<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-061 — `bytes.splitn`/`bytes.replace_n` (v0.30.0)

- **Trạng thái:** chấp nhận (`VD-1084`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`ADR-054` `bytes.split`/`replace`, `ADR-056` `replace_first`/`replace_last`), `str.splitn`/`str.replace_n` (`VD-270`), `ST-1523`..`ST-1525`

## 1. Bối cảnh

`std/bytes` đã có `bytes.split`/`bytes.replace`, `bytes.split_once`/`rsplit_once`, `bytes.replace_first`/`replace_last` (`v0.23.0`–`v0.25.0`) nhưng còn thiếu bản **có giới hạn `n`** tương ứng `str.splitn`/`str.replace_n` (`VD-270`). Người dùng dữ liệu nhị phân (dòng cấu hình `key=value`, header `name: value`, gói bản ghi) thường chỉ muốn tách tối đa `n` phần hoặc thay tối đa `n` lần; `v0.29.0` đã ghi rõ `splitn`/`replace_n` là non-goal còn lại của `std/bytes`.

## 2. Quyết định

Thêm đúng **2 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`), nhị phân thật kể cả `0x00`/`0xFF`, tuyến tính:

- `bytes.splitn(data: bytes, sep: bytes, n: int) -> list[bytes]`
  - `n < 0` ⇒ trap `VS0501` nêu `bytes.splitn` (kiểm trước khi tách, cùng mẫu `str.splitn`/`str.replace_n`).
  - `n == 0` ⇒ `[]`; `n == 1` ⇒ `[data]`; `n` lớn hơn số phần ⇒ toàn bộ phần như `bytes.split` (trừ `sep` rỗng, xem dưới).
  - `sep` khác rỗng: tách trái→phải tại tối đa `n-1` lần khớp **không chồng**; **phần cuối** giữ nguyên phần còn lại kể cả dấu phân cách chưa dùng (`b"a,b,c"`, `b","`, `2` ⇒ `[b"a", b"b,c"]`); dấu phân cách cuối sinh phần rỗng cuối khi `n` đủ lớn (`b"a,b,"`, `b","`, `3` ⇒ `[b"a", b"b", b""]`); `data` rỗng + `sep` khác rỗng ⇒ `[b""]` với `n >= 1`.
  - `sep` rỗng: theo **bảng Rust `str::splitn` trên đơn vị byte** (đồng bộ với `str.splitn`, khác `bytes.split` rỗng tách từng byte không có rỗng đầu/cuối): `b"abc"` × `n=2` ⇒ `[b"", b"abc"]`; `n=3` ⇒ `[b"", b"a", b"bc"]`; `n=1` ⇒ `[b"abc"]`; `n=0` ⇒ `[]`; `b""` × `n=2` ⇒ `[b"", b""]`; `b""` × `n=1` ⇒ `[b""]`; `b"a"` × `n=3` ⇒ `[b"", b"a", b""]`.
  - Kết quả vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên nêu `bytes.splitn`; không cấp phát theo `n` (số phần bị chặn bởi `n`, `len(data)` và trần).
- `bytes.replace_n(data: bytes, old: bytes, new: bytes, n: int) -> bytes`
  - `n < 0` ⇒ trap `VS0501` nêu `bytes.replace_n` (kiểm trước khi thay).
  - `n == 0` ⇒ bản sao nguyên vẹn `data`; thay tối đa `n` lần khớp **không chồng** đầu tiên của `old` bằng `new`, quét trái→phải, tiếp tục **sau** phần `old` vừa khớp (`b"aaaa"`, `b"aa"`, `b"b"`, `2` ⇒ `b"bb"`); `n` lớn hơn số lần khớp ⇒ thay tất cả (như `bytes.replace`); không khớp ⇒ nguyên `data`.
  - `old` rỗng: theo **bảng Rust `replacen` trên đơn vị byte** (đồng bộ `str.replace_n`): chèn `new` tại tối đa `n` biên byte đầu tiên kể cả đầu/cuối (`b"abc"` × `n=0` ⇒ `b"abc"`; `n=1` ⇒ `b"-abc"`; `n=2` ⇒ `b"-a-bc"`; `n=3` ⇒ `b"-a-b-c"`; `n=4`/`9` ⇒ `b"-a-b-c-"`; `b""` × `n=1`/`9` ⇒ `b"-"`).
  - Kết quả vượt `MAX_BYTES` (10^7 byte) ⇒ trap tài nguyên nêu `bytes.replace_n` (như `bytes.replace`); `new` rỗng nghĩa là xoá các lần khớp.

## 3. Hệ quả

- `API-STD`: `630 → 632` hàm, vẫn **35 module**; `632 = 273 Result + 67 Option + 292 không kênh` (+2 hàm không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.29-len-0.30.md` cập nhật `632/35`.
- Test: unit `dispatch::bytes` (mọi nhánh `n=0/1/lớn`, `sep` rỗng, trailing sep, chồng lấn, `old` rỗng, `0x00`/`0xFF`, `n<0` trap `VS0501`), E2E `stdlib_it::bytes` parity interp≡VM + trap cả hai engine, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 632.
