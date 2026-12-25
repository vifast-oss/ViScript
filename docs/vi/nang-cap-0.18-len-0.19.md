<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.18.0` lên `v0.19.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.19.0`** (2026-12-25, `VD-1062`, `ST-1489`..`ST-1492`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.19.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.18.0`. Bản phát hành công khai trước là `v0.18.0` (2026-12-25, `VD-1056`/`VD-1060`/`VD-1061`).

## 1. Tóm tắt thay đổi

- **`base64.encode_url_bytes`/`decode_url_bytes`** (`ST-1489`, `VD-1062`, `ADR-050`): biến thể URL-safe RFC 4648 §5 (bảng `A-Za-z0-9-_`, **không padding**) cho kiểu `bytes`, đồng nhất với `base64.encode_url`/`decode_url` (bản `list[int]`) nhưng không cần chuyển đổi qua `list[int]`.
  - `base64.encode_url_bytes(b: bytes) -> str`
  - `base64.decode_url_bytes(s: str) -> Result[bytes, Error]`
  - Quy tắc padding/bit đệm/ký tự không hợp lệ và thông điệp lỗi giữ nguyên như `decode_url`; `decode_url_bytes("!!")` ⇒ `Err(Error)` với `message` `base64: ký tự không hợp lệ \`!\``.
- **Tối ưu mã hoá `std/base64` và `std/crypto` hex** (`ST-1490`, `VD-1062`):
  - `base64.encode*` ghi trực tiếp `Vec<u8>` (ASCII) rồi `String::from_utf8` một lần, xử lý khối 3 byte chính + phần dư 1/2 byte; giữ nguyên từng byte đầu ra (kể cả `=` padding và URL-safe không padding).
  - `crypto.hex_lower` (`bytes.hex`/`crypto.hex_encode`/digest) ghi `Vec<u8>`/`from_utf8`; `hex_parse` (`crypto.hex_decode`/`bytes.from_hex`) dùng bảng tra 256 byte, giữ nguyên thứ tự kiểm và vị trí lỗi `tại vị trí byte N`.
  - A/B release 5 mẫu median: `base64.encode_bytes` 12 KB × 1000: interp **20 → 13 ms** (~−35%), VM **18 → 11 ms** (~−39%); `bytes.hex` + `bytes.from_hex` 12 KB × 1000: interp **44 → 35 ms** (~−20%), VM **33 → 30 ms** (~−9%).

## 2. Ví dụ trước/sau

Trước `v0.19.0`, muốn mã hoá URL-safe cho `bytes` phải chuyển `bytes` sang `list[int]` (`bytes.list`) rồi gọi `base64.encode_url`, và giải mã phải đổi ngược `list[int]` sang `bytes`. Từ `v0.19.0`:

```python
use std/base64
use std/bytes

fn main():
    match bytes.from_list([251, 255, 0, 1, 254]):
        Ok(token):
            let s = base64.encode_url_bytes(token)
            print(s)
            match base64.decode_url_bytes(s):
                Ok(b): print(bytes.hex(b))
                Err(e): print(e.message)
        Err(e): print(e.message)
```

- Cần bảng chuẩn có padding: giữ `base64.encode_bytes`/`decode_bytes` (`ST-975`).
- Cần `list[int]` hoặc chuỗi `str`: giữ `encode`/`encode_url`/`encode_str`/`decode_str`.
- Không đổi hành vi `decode*`/`decode_bytes` (`ST-1486` bảng tra 256 byte vẫn giữ).

## 3. Bất biến & tương thích

- `API-STD = 603` hàm / **35 module** (`603 = 267 Result[_, Error] + 64 Option/T? + 272 không kênh`; `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hai hàm mới: `decode_url_bytes` thêm 1 `Result`, `encode_url_bytes` thêm 1 hàm không kênh lỗi.
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/base64`/`std/crypto`/`std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/base64` không thêm streaming; vẫn không có hàm băm/mã hoá khác ngoài các hàm hiện có.
- Các non-goal còn lại của `v0.18.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng

- Unit `dispatch::base64` 8/8 (URL-safe bytes khớp `encode_url`/`decode_url`, lỗi padding/ký tự/bit đệm; encode khớp tham chiếu cho mọi độ dài 0..=64 + biên), `dispatch::crypto` 8/8 (bảng tra hex 22 ký tự hợp lệ, roundtrip 0..=255, lỗi vị trí), `dispatch::fuzz_decode` 2/2.
- E2E `stdlib_it::bytes` `st1489_base64_url_bytes_parity` parity interp ≡ VM; `stdid_tests` 5/5 (`603 = 267 Result + 64 Option + 272 không kênh`); `types_it` 233/233; `fmt_doc_v13` 603; A/B log `/home/ps/vislogs/st1489/`.
- `vis-state-check`, `vis-docs-check`, `test/web-sync-check.py` (reference 5 ngữ 603), `test/report/check_report.py --all`.
