<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-055 — `bytes.join`/`bytes.split_once`/`bytes.rsplit_once` (v0.24.0)

- **Trạng thái:** chấp nhận (`VD-1072`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `std/bytes` (`bytes.split`/`bytes.replace` `ADR-054`), `str.join`/`str.split_once`/`str.rsplit_once`, `ST-1505`..`ST-1507`

## 1. Bối cảnh

`v0.23.0` đã thêm `bytes.split`/`bytes.replace` nhưng `std/bytes` vẫn thiếu phép nối ngược `join` và tách một lần `split_once`/`rsplit_once` (trong khi `std/str` đã có `str.join`/`str.split_once`/`str.rsplit_once`). Chương trình xử lý dữ liệu nhị phân phải tự ghép/tách thủ công hoặc đổi qua `list[int]`, làm mất kiểu `bytes` và tốn bộ nhớ.

## 2. Quyết định

Thêm đúng **3 hàm** vào `std/bytes` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `bytes.join(list[bytes], bytes) -> bytes` — nối các phần tử `bytes` bằng dấu phân cách `sep`: danh sách rỗng ⇒ `b""`; một phần tử ⇒ bản sao phần tử; từ hai phần tử trở lên chèn `sep` giữa các phần; tổng độ dài tính bão hoà, vượt `MAX_BYTES` (10^7 byte) ⇒ trap tài nguyên như `bytes.concat`, không panic. Vượt kiểu động (phần tử không phải `bytes`) ⇒ trap rõ ràng như `bytes.from_list`, không panic.
- `bytes.split_once(bytes, bytes) -> list[bytes]?` — tách tại lần xuất hiện **không chồng đầu tiên** của `sep`, trả `Some([prefix, suffix])` đúng 2 phần (giữ phần rỗng ở đầu/cuối); không khớp ⇒ `None`; `sep` rỗng ⇒ `Some([b"", data])`; `data` rỗng + `sep` khác rỗng ⇒ `None` (đúng nghĩa Rust `slice::split_once`/`str::split_once`).
- `bytes.rsplit_once(bytes, bytes) -> list[bytes]?` — tách tại lần xuất hiện **không chồng cuối cùng** của `sep`: `Some([prefix, suffix])`, không khớp ⇒ `None`; `sep` rỗng ⇒ `Some([data, b""])`; `data` rỗng + `sep` khác rỗng ⇒ `None` (đúng nghĩa Rust `slice::rsplit_once`/`str::rsplit_once`).

Không thêm `bytes.rsplit`, `bytes.replace_first` hay `bytes.trim` trong bản này.

## 3. Hệ quả

- `API-STD`: `612 → 615` hàm, vẫn **35 module**; `615 = 273 Result + 66 Option + 276 không kênh` (`split_once`/`rsplit_once` thêm 2 `Option`, `join` thêm 1 hàm không kênh).
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP + upgrade guide `docs/vi/nang-cap-0.23-len-0.24.md` cập nhật `615/35`.
- Test: unit `dispatch::bytes` (join rỗng/1/nhiều/byte nhị phân/trần; split_once/rsplit_once khớp đầu/cuối/giữa/không khớp/sep rỗng/data rỗng), E2E `stdlib_it::bytes` parity interp≡VM, `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 615.
