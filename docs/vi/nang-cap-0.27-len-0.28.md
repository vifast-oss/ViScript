<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.27.0` lên `v0.28.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.28.0`** (2026-12-25, `VD-1080`, `ST-1517`..`ST-1519`, theo chuỗi phát hành `0.x` của `VD-1056`; chưa tag cho tới bước phát hành). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.28.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.27.0`. Bản phát hành công khai trước là `v0.27.0` (2026-12-25, `VD-1056`/`VD-1078`/`VD-1079`).

## 1. Tóm tắt thay đổi

- **`bytes.trim_start_matches(bytes, bytes) -> bytes`** (`ST-1517`, `VD-1080`, `ADR-059`) — bỏ **lặp lại** `pattern` ở **đầu** `data` cho tới khi không còn khớp: `b"ababx"` với `b"ab"` ⇒ `b"x"`; `pattern` rỗng ⇒ nguyên `data`; `pattern` không khớp đầu/`pattern` dài hơn `data` ⇒ nguyên `data`; toàn bộ `data` ghép từ các `pattern` ⇒ `b""`.
- **`bytes.trim_end_matches(bytes, bytes) -> bytes`** (`ST-1517`, `VD-1080`, `ADR-059`) — bỏ **lặp lại** `pattern` ở **cuối** `data`: `b"xabab"` với `b"ab"` ⇒ `b"x"`; `pattern` rỗng ⇒ nguyên `data`.
- **`bytes.trim_matches(bytes, bytes) -> bytes`** (`ST-1517`, `VD-1080`, `ADR-059`) — bỏ `pattern` lặp lại ở **đầu** trước, rồi bỏ `pattern` lặp lại ở **cuối** phần còn lại; không bao giờ cắt chồng qua nhau (`b"aaa"` với `b"aa"` ⇒ `b"a"`, `b"ababa"` với `b"aba"` ⇒ `b"ba"`); `pattern` rỗng ⇒ nguyên `data`.
- Không đổi hành vi các hàm `bytes.*` cũ; không cấp phát theo số lần khớp (chỉ `Vec` kết quả), thời gian tuyến tính, nhị phân thật kể cả `0x00`/`0xFF`, không thêm dependency Cargo mới, không cần trần tài nguyên mới.

## 2. Ví dụ

```python
use std/bytes

fn main():
    print(bytes.hex(bytes.trim_matches(b"ababhelloabab", b"ab")))
    print(bytes.hex(bytes.trim_start_matches(b"ababx", b"ab")))
    print(bytes.hex(bytes.trim_end_matches(b"xabab", b"ab")))
    print(bytes.hex(bytes.trim_matches(b"aaa", b"aa")))
    print(bytes.hex(bytes.trim_matches(b"ababa", b"aba")))
```

Kết quả: `68656c6c6f`, `78`, `78`, `61`, `6261`.

- Cần cắt theo **tập byte** (mọi byte thuộc tập): giữ `bytes.trim`/`trim_start`/`trim_end` (từ `v0.26.0`).
- Cần tìm/đếm: giữ `bytes.last_index_of`/`contains`/`count` (từ `v0.27.0`).
- Cần tách/thay: giữ `bytes.split`/`rsplit`/`join`/`replace*` (từ `v0.23.0`..`v0.25.0`).

## 3. Bất biến & tương thích

- `API-STD = 627` hàm / **35 module** (`627 = 273 Result[_, Error] + 67 Option/T? + 287 không kênh`; lịch sử `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Ba hàm mới đều không kênh lỗi (`284 → 287` không kênh so với `v0.27.0`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` không thêm `splitn`/`replace_n` trong bản này.
- `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.27.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1517`)

- Unit `dispatch::bytes` 14/14 (bỏ lặp đầu/cuối/cả hai, pattern rỗng, không khớp, pattern dài hơn, chồng lấn `aaa`/`aa`, `ababa`/`aba`, byte nhị phân `0x00`/`0xFF`, toàn bộ bị cắt).
- E2E `stdlib_it::bytes` `st1517_bytes_trim_matches_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`627 = 273 Result + 67 Option + 287 không kênh`); `types_it` 233/233; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.28.0`; ghi trong báo cáo R218 và journal.
