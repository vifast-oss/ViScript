<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.25.0` lên `v0.26.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.26.0`** (2026-12-25, `VD-1076`, `ST-1511`..`ST-1513`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.26.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.25.0`. Bản phát hành công khai trước là `v0.25.0` (2026-12-25, `VD-1056`/`VD-1074`/`VD-1075`).

## 1. Tóm tắt thay đổi

- **`bytes.trim(bytes, bytes) -> bytes`** (`ST-1511`, `VD-1076`, `ADR-057`) — bỏ mọi byte ở **đầu và cuối** `data` có mặt trong tập byte `cutset` (tập hợp, không phải chuỗi con):
  - `cutset` rỗng ⇒ nguyên `data`; mọi byte của `data` thuộc `cutset` ⇒ `b""`; `data` rỗng ⇒ `b""`;
  - xử lý nhị phân thật kể cả `0x00`/`0xFF`; bảng tra 256 phần tử, thời gian tuyến tính, không panic, không cần trần tài nguyên mới.
- **`bytes.trim_start(bytes, bytes) -> bytes`** (`ST-1511`, `VD-1076`, `ADR-057`) — chỉ bỏ ở **đầu** `data`; `cutset` rỗng ⇒ nguyên `data`.
- **`bytes.trim_end(bytes, bytes) -> bytes`** (`ST-1511`, `VD-1076`, `ADR-057`) — chỉ bỏ ở **cuối** `data`; `cutset` rỗng ⇒ nguyên `data`.
- Không đổi hành vi các hàm `bytes.*` cũ; không thêm dependency Cargo mới; không đổi kích thước kết quả (`kết quả.len() <= data.len()`).

## 2. Ví dụ

```python
use std/bytes

fn main():
    let cut = b" \x09\x0d\x0a\x00"
    print(bytes.hex(bytes.trim(b" \x09\x00ab\xff\x0d\x0a ", cut)))
    print(bytes.hex(bytes.trim_start(b"\x00\xffab\xff\x00", b"\x00\xff")))
    print(bytes.hex(bytes.trim_end(b"xbanana", b"na")))
```

Kết quả: `6162ff`, `6162ff00`, `7862`.

- Cần cắt theo tiền tố/hậu tố chuỗi con: giữ `bytes.starts_with`/`bytes.ends_with` + `bytes.slice`, hoặc xử lý bằng `str` nếu dữ liệu là UTF-8.
- Cần tách/nối/thay: giữ `bytes.split`/`bytes.rsplit`/`bytes.join`/`bytes.replace*` (từ `v0.23.0`..`v0.25.0`).

## 3. Bất biến & tương thích

- `API-STD = 621` hàm / **35 module** (`621 = 273 Result[_, Error] + 66 Option/T? + 282 không kênh`; lịch sử `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Ba hàm mới đều không kênh lỗi (`279 → 282` không kênh so với `v0.25.0`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` không thêm `trim_matches` theo mẫu/`splitn`/`replace_n` trong bản này.
- `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.25.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1511`)

- Unit `dispatch::bytes` 12/12 (trim hai đầu/đầu/cuối, cutset rỗng, byte nhị phân `0x00`/`0xFF`, toàn bộ bị cắt, chuỗi dài hơn tập).
- E2E `stdlib_it::bytes` `st1511_bytes_trim_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`621 = 273 Result + 66 Option + 282 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.26.0`; ghi trong báo cáo R216 và journal.
