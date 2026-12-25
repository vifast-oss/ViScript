<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.34.0` lên `v0.35.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.35.0`** (2026-12-25, `VD-1094`, `ST-1538`..`ST-1540`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.35.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.34.0`. Bản phát hành công khai trước là `v0.34.0` (2026-12-25, `VD-1056`/`VD-1092`/`VD-1093`).

## 1. Tóm tắt thay đổi

Thêm **1 hàm tách phải→trái có giới hạn** vào `std/bytes` (`ST-1538`, `VD-1094`, `ADR-066`):

- **`bytes.rsplitn(data: bytes, sep: bytes, n: int) -> list[bytes]`** — tách `data` từ **phải sang trái** thành tối đa `n` phần theo `sep`, trả danh sách **theo thứ tự phải→trái** (giống Rust `str::rsplitn` trên đơn vị byte): phần đầu là đoạn sau lần khớp ngoài cùng bên phải, phần cuối là phần còn lại bên trái; `sep` rỗng theo bảng Rust `str::rsplitn` trên byte (`b"abc"`/`b""`/`n=3` ⇒ `[b"", b"c", b"ab"]`, tối đa `len(data)+2` phần, `b""`/`b""`/`n=2` ⇒ `[b"", b""]`); `n < 0` trap `VS0501` nêu tên hàm; `n == 0` ⇒ `[]`; `n == 1` ⇒ `[data]`; vượt `MAX_LIST_ELEMS` (10^7 phần tử) ⇒ trap tài nguyên như `bytes.splitn`/`bytes.rsplit`.
- Nhị phân thật kể cả `0x00`/`0x80..=0xFF`, không kênh lỗi, không trần mới, không thêm dependency Cargo mới; duyệt phải→trái (`O(n·m)` tệ nhất với `m = sep.len()`).

## 2. Ví dụ

```python
use std/bytes

fn in_hex(parts: list[bytes]):
    var out = ""
    var i = 0
    for x in parts:
        if i > 0:
            out = out + "|"
        out = out + bytes.hex(x)
        i = i + 1
    print(out)

fn main():
    in_hex(bytes.rsplitn(b"a--b--", b"--", 2))
    in_hex(bytes.rsplitn(b"a--b--", b"--", 3))
    in_hex(bytes.rsplitn(b"abc", b"", 3))
```

Kết quả: `|612d2d62`, `|62|61`, `|63|6162`.

## 3. Bất biến & tương thích

- `API-STD = 641` hàm / **35 module** (`641 = 273 Result[_, Error] + 68 Option/T? + 300 không kênh`; lịch sử `v0.34.0`: 640/35, `v0.33.0`: 639/35, `v0.32.0`: 637/35, `v0.31.0`: 635/35, `v0.30.0`: 632/35, `v0.29.0`: 630/35, `v0.28.0`: 627/35, `v0.27.0`: 624/35, `v0.26.0`: 621/35, `v0.25.0`: 618/35, `v0.24.0`: 615/35, `v0.23.0`: 612/35, `v0.22.0`: 610/35, `v0.21.0`: 608/35, `v0.20.0`: 605/35, `v0.19.0`: 603/35, `v0.18.0`: 601/35, `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hàm mới: +1 không kênh (`rsplitn`).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/bytes` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `std/bytes` chưa có `split_inclusive`/`split_terminator`/charset/chuẩn hoá Unicode (chỉ ASCII hoa-thường; byte ≥ `0x80` giữ nguyên); `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`.
- Các non-goal còn lại của `v0.34.0` giữ nguyên: `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1538`)

- Unit `dispatch::bytes` 21/21 (`st1538_rsplitn`: `n=1/2/3/4/0`, không khớp, `sep` rỗng `b"abc"`/`b""` `n=1..9`, `b""`/`b""`, nhị phân `0x00`/`0xFF`, `n < 0` ⇒ `Err`).
- E2E `stdlib_it::bytes` `st1538_bytes_rsplitn_parity` + `st1538_bytes_rsplitn_trap` (VS0501 nêu `bytes.rsplitn`, exit 101 interp & VM); `stdid_tests` 5/5 (`641 = 273 Result + 68 Option + 300 không kênh`); `types_it` 66/66; `fmt_doc_v13` 23/23; `api_dong_bang` 3/3.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.35.0`; ghi trong báo cáo R225 và journal.
