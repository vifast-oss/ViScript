<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.17.0` lên `v0.18.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.18.0`** (2026-12-25, `VD-1060`, `ST-1485`..`ST-1488`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.18.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.17.0`. Bản phát hành công khai trước là `v0.17.0` (2026-12-25, `VD-1056`/`VD-1058`/`VD-1059`).

## 1. Tóm tắt thay đổi

- **`http.get_resp_bytes`/`http.get_resp_bytes_timeout`** (`ST-1485`, `VD-1060`, `ADR-049`): GET nhị phân trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho **mọi mã HTTP** (kể cả 3xx/4xx/5xx), không tự theo redirect; bổ sung cho `http.get_resp` (bản `str` lossy) và `http.get_bytes` (chỉ 2xx, trả `bytes`, theo redirect ≤5).
  - `http.get_resp_bytes(url: str) -> Result[HttpRespBytes, Error]`
  - `http.get_resp_bytes_timeout(url: str, timeout_ms: int) -> Result[HttpRespBytes, Error]` (mặc định 5000 ms)
  - `HttpRespBytes` là map `{status: int, headers: map[str, str], body: bytes}` (thân byte nguyên vẹn, không lossy UTF-8; giải nén gzip cho 2xx theo `Content-Encoding`; cookie jar cập nhật như các hàm client khác).
  - Lỗi URL/mạng/thời gian/cap ⇒ `Err(Error)` `kind="network"`, `code="http.get_resp_bytes"`/`"http.get_resp_bytes_timeout"`; thiếu `cap[Net]` ⇒ trap `VS0604` (frame async fail-closed, không fallback blocking).
  - Hỗ trợ HTTP/1.1 + HTTP/2 sync (`NetHost::http2_request`) và frame async reactor (`HinhDang::DayDuBytes`, H1/H2). Về ngữ nghĩa tương đương `http.request_bytes("GET", url, bytes.from_list([]), {})` (và bản `_timeout` thêm `ms`), chỉ gọn hơn.
- **Tối ưu giải mã `std/base64`** (`ST-1486`, `VD-1060`): `decode`/`decode_url`/`decode_str`/`decode_bytes` dùng bảng tra 256 byte thay quét tuyến tính 64 ký tự mỗi byte. Quy tắc padding, bit đệm khác 0, thứ tự kiểm lỗi và **nguyên văn thông điệp lỗi** giữ nguyên. A/B benchmark release (16 KB × 1000 lần decode, cùng máy `ps`, 5 mẫu): interp **89 → 21 ms**, VM **85 → 20 ms** (~**−76%**, ~4,2× nhanh hơn). Không đổi API, không thêm dependency.

## 2. Ví dụ trước/sau

Trước `v0.18.0`, muốn có `status` + `headers` + thân nhị phân phải gọi `http.request_bytes("GET", url, ...)` dài dòng, hoặc dùng `http.get_resp` và bị lossy UTF-8 ở thân. Từ `v0.18.0`:

```python
use std/http
use std/bytes

fn main():
    match http.get_resp_bytes_timeout("http://127.0.0.1:8765/du-lieu", 2000):
        Ok(r):
            print(str(r["status"]) + " " + str(r["headers"]["content-type"]) + " " + str(bytes.len(r["body"])))
        Err(e):
            print(e.kind + ":" + e.code + " " + e.message)
```

- Cần lỗi khi non-2xx: tự kiểm `r["status"]` (giống `http.get_resp`/`http.request`).
- Cần theo redirect GET và chỉ 2xx: giữ `http.get_bytes`/`http.get_bytes_timeout` (`v0.16.0`).
- Cần gửi thân request nhị phân hoặc method khác GET: giữ `http.request_bytes`/`http.request_bytes_timeout` (`v0.17.0`).

## 3. Bất biến & tương thích

- `API-STD = 601` hàm / **35 module** (`601 = 266 Result[_, Error] + 64 Option/T? + 271 không kênh`; `v0.17.0`: 599/35, `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hai hàm mới đều trả `Result[HttpRespBytes, Error]` nên chỉ tăng nhóm `Result` (+2).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/http`/`std/base64` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `http.get_resp_bytes*` **không tự theo redirect** (3xx trả `Ok` với `Location` trong `headers`); chưa streaming thân response; chưa thêm `post_bytes`/tiện dụng riêng.
- HTTP/2 phía sync dùng `NetHost::http2_request` (host mặc định `Ok(None)` ⇒ fallback H1); async H2 theo reactor hiện có.
- Các non-goal còn lại của `v0.17.0` giữ nguyên: multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng

- E2E `net_pkg_it/http_bytes`: parity interp ≡ VM sync/async cho `http.get_resp_bytes*` (200 nhị phân, 302 không theo redirect, gzip 2xx, 404 vẫn `Ok`, lỗi cổng đóng `network:code`, thiếu `cap[Net]` ⇒ `VS0604`), `cap_net_audit`.
- `vis-conformance` `host_parity` (199 hàm host, thêm 2 hàm mới); `agent/API-STD.txt` regen `601/35`; `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` (601/35, `266 Result + 64 Option + 271 không kênh`).
- `vis-runtime` unit `dispatch::base64` 6/6 (bảng tra 256 byte, thông điệp lỗi, roundtrip mọi độ dài 0..=96 và pseudo-random), fuzz decoder; A/B release log ngoài repo `/home/ps/vislogs/st1486/` (`base64-before.log`, `base64-after.log`, `base64-ab-summary.log`).
- `vis-state-check`, `vis-docs-check`, `test/web-sync-check.py`, `test/report/check_report.py --all`.
