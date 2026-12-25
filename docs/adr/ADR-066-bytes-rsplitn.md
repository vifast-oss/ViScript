<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-066 — `bytes.rsplitn` (v0.35.0)

- **Trạng thái:** chấp nhận (`VD-1094`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`bytes.splitn`, `bytes.rsplit`), `ST-1538`..`ST-1540`

## 1. Bối cảnh

`std/bytes` đã có `splitn(data, sep, n) -> list[bytes]` (tách trái→phải tối đa `n` phần, phần cuối giữ phần còn lại) và `rsplit(data, sep) -> list[bytes]` (tách phải→trái thứ tự ngược, không giới hạn). Thiếu biến thể có giới hạn `n` tách từ phải sang trái để lấy tối đa `n` phần đuôi/mảnh cuối mà không phải tách toàn bộ hoặc cắt thủ công.

## 2. Quyết định

Thêm đúng **1 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.rsplitn(data: bytes, sep: bytes, n: int) -> list[bytes]` — tách `data` từ **phải sang trái** thành tối đa `n` phần theo `sep`, trả danh sách **theo thứ tự phải→trái** (giống Rust `str::rsplitn` trên đơn vị byte): phần đầu là đoạn sau lần khớp ngoài cùng bên phải, phần cuối là phần còn lại bên trái; `sep` rỗng theo bảng Rust `str::rsplitn` trên byte (`b"abc"`/`b""`/`n=3` ⇒ `[b"", b"c", b"ab"]`, tối đa `len(data)+2` phần, `b""`/`b""`/`n=2` ⇒ `[b"", b""]`); `n < 0` trap `VS0501` nêu tên hàm; `n == 0` ⇒ `[]`; `n == 1` ⇒ `[data]`; vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên như `bytes.splitn`/`bytes.rsplit`.

Không cấp phát thừa ngoài các phần kết quả, không kênh lỗi, không trần mới, nhị phân thật kể cả `0x00`/`0x80..=0xFF`; độ phức tạp tuyến tính `O(n·m)` tệ nhất với `m = sep.len()`.

## 3. Hệ quả

- `API-STD`: `640 → 641` hàm, vẫn **35 module**; `641 = 273 Result + 68 Option + 300 không kênh` (+1 không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.34-len-0.35.md` cập nhật `641/35`.
- Test: unit `dispatch::bytes` (tách phải→trái cơ bản `b"a--b--"`/`b"--"`: `n=1` `[data]`, `n=2` `[b"", b"a--b"]`, `n=3` `[b"", b"b", b"a"]`, `n=0` `[]`, `n` lớn hơn số phần; `sep` rỗng `b"abc"`/`b""` `n=2,3,4,5`; không khớp; `data` rỗng; nhị phân `0x00`/`0xFF`; `n < 0` trap `VS0501`), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 641.
