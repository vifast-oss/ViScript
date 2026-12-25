<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.29.0` lên `v0.30.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.30.0`** (2026-12-25, `VD-1084`, `ST-1523`..`ST-1525`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.30.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.29.0`. Bản phát hành công khai trước là `v0.29.0` (2026-12-25, `VD-1056`/`VD-1082`/`VD-1083`).

## 1. Tóm tắt thay đổi

Thêm **2 hàm có giới hạn `n`** vào `std/bytes` (`ST-1523`, `VD-1084`, `ADR-061`), bổ sung nốt phần còn thiếu của `std/bytes` so với `str.splitn`/`str.replace_n`:

- **`bytes.splitn(data: bytes, sep: bytes, n: int) -> list[bytes]`** — tách **trái → phải**, tối đa `n` phần; **phần cuối** giữ nguyên phần còn lại kể cả dấu phân cách chưa dùng:
  - `n == 0` ⇒ `[]`; `n == 1` ⇒ `[data]`; `n` lớn hơn số phần ⇒ toàn bộ phần như `bytes.split` (trừ `sep` rỗng).
  - `sep` khác rỗng: `b"a,b,c"` với `b","` và `n=2` ⇒ `[b"a", b"b,c"]`; dấu phân cách cuối sinh phần rỗng cuối khi `n` đủ lớn: `b"a,b,"` với `b","` và `n=3` ⇒ `[b"a", b"b", b""]`; `data` rỗng + `sep` khác rỗng ⇒ `[b""]` với `n >= 1`.
  - `sep` rỗng: theo bảng Rust `str::splitn` trên đơn vị byte (đồng bộ `str.splitn`, khác `bytes.split` rỗng tách từng byte không có rỗng đầu/cuối): `b"abc"` × `n=2` ⇒ `[b"", b"abc"]`; `n=3` ⇒ `[b"", b"a", b"bc"]`; `n=1` ⇒ `[b"abc"]`; `n=0` ⇒ `[]`; `b""` × `n=2` ⇒ `[b"", b""]`; `b""` × `n=1` ⇒ `[b""]`; `b"a"` × `n=3` ⇒ `[b"", b"a", b""]`.
  - `n < 0` ⇒ trap `VS0501` nêu `bytes.splitn` (kiểm trước khi tách); kết quả vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên nêu `bytes.splitn`; không cấp phát theo `n`.
- **`bytes.replace_n(data: bytes, old: bytes, new: bytes, n: int) -> bytes`** — thay tối đa `n` lần khớp **không chồng** đầu tiên, quét trái → phải, tiếp tục sau phần `old` vừa khớp:
  - `n == 0` ⇒ bản sao nguyên vẹn `data`; `n` lớn hơn số lần khớp ⇒ thay tất cả (như `bytes.replace`); không khớp ⇒ nguyên `data`; chồng lấn: `b"aaaa"` với `b"aa"` → `b"b"` × `n=2` ⇒ `b"bb"`.
  - `old` rỗng: theo bảng Rust `replacen` trên đơn vị byte (đồng bộ `str.replace_n`): `b"abc"` × `n=0` ⇒ `b"abc"`; `n=1` ⇒ `b"-abc"`; `n=2` ⇒ `b"-a-bc"`; `n=3` ⇒ `b"-a-b-c"`; `n=4`/`9` ⇒ `b"-a-b-c-"`; `b""` × `n=1`/`9` ⇒ `b"-"`.
  - `n < 0` ⇒ trap `VS0501` nêu `bytes.replace_n` (kiểm trước khi thay); kết quả vượt `MAX_BYTES` (10^7 byte) ⇒ trap tài nguyên nêu `bytes.replace_n` (như `bytes.replace`); `new` rỗng nghĩa là xoá các lần khớp.
- Cả hai xử lý nhị phân thật kể cả `0x00`/`0xFF`, tuyến tính, không thêm dependency Cargo mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    let parts = bytes.splitn(b"a,b,c", b",", 2)
    for x in parts:
        print(bytes.hex(x))
    print(bytes.hex(bytes.replace_n(b"aaaa", b"a", b"b", 2)))
    print(bytes.hex(bytes.replace_n(b"abc", b"", b"-", 2)))
```

Kết quả: `61`, `622c63`, `62626161`, `2d612d6263`.

- Cần tách **không giới hạn**: giữ `bytes.split`/`bytes.rsplit` (từ `v0.23.0`/`v0.25.0`) và `bytes.split_once`/`rsplit_once` (từ `v0.24.0`).
- Cần thay đúng **một lần đầu/cuối**: giữ `bytes.replace_first`/`replace_last` (từ `v0.25.0`).

## 3. Bất biến & tương thích

- `API-STD = 632` hàm / **35 module** (`632 = 273 Result[_, Error] + 67 Option/T? + 292 không kênh`; lịch sử `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hai hàm mới đều không kênh lỗi (`290 → 292` không kênh so với `v0.29.0`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.29.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1523`)

- Unit `dispatch::bytes` 16/16 (mọi nhánh `n=0/1/lớn`, `sep` rỗng, trailing sep, chồng lấn, `old` rỗng, `0x00`/`0xFF`, `n<0` trap).
- E2E `stdlib_it::bytes` `st1523_bytes_splitn_replace_n_parity` parity interp ≡ VM và `st1523_bytes_splitn_replace_n_trap` trap `VS0501` exit 101 cả hai engine; `stdid_tests` 5/5 (`632 = 273 Result + 67 Option + 292 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.30.0`; ghi trong báo cáo R220 và journal.
