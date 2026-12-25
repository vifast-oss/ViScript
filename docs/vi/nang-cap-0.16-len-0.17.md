<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.16.0` lên `v0.17.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái**: **bản chuẩn bị phát hành `v0.17.0`** (2026-12-25, `VD-1058`, `ST-1482`..`ST-1484`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **additive**, không phá vỡ tương thích, **không có `vis migrate`**; chỉ tag `v0.17.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.16.0`. Bản phát hành công khai trước là `v0.16.0` (2026-12-25, `VD-1056`/`VD-1057`).

## 1. Tóm tắt thay đổi

- **`http.request_bytes`/`http.request_bytes_timeout`** (`ST-1482`, `VD-1058`, `ADR-048`): gửi một request HTTP với thân **nhị phân `bytes`** và nhận đầy đủ `status` + `headers` + `body: bytes` cho **mọi mã HTTP** (kể cả 3xx/4xx/5xx), không tự theo redirect.
  - `http.request_bytes(method: str, url: str, body: bytes, headers: map[str, str]) -> Result[HttpRespBytes, Error]`
  - `http.request_bytes_timeout(method, url, body, headers, timeout_ms: int) -> Result[HttpRespBytes, Error]` (mặc định 5000 ms)
  - `HttpRespBytes` là map `{status: int, headers: map[str, str], body: bytes}` (thân byte nguyên vẹn, không lossy UTF-8; giải nén gzip/identity cho 2xx theo `Content-Encoding`, non-2xx giữ raw như `http.request`).
  - Method được trim + chữ hoa, kiểm token; header kiểm CR/LF/CTL như `http.request`; header khung (`host`, `content-length`, `connection`, `transfer-encoding`) do client sinh nên bị bỏ qua nếu truyền; thân tối đa **8 MiB**; thân rỗng không gửi `Content-Length`.
  - Lỗi URL/method/header/thân/mạng/thời gian ⇒ `Err(Error)` với `kind="network"`, `code="http.request_bytes"`/`"http.request_bytes_timeout"`; thiếu `cap[Net]` ⇒ trap `VS0604` (frame async fail-closed, không fallback blocking).
  - Hỗ trợ HTTP/1.1 và HTTP/2 (sync thử `NetHost::http2_request`, host không hỗ trợ ⇒ H1; frame async dùng `HinhDang::DayDuBytes` cho H1/H2) và cookie jar.

## 2. Ví dụ trước/sau

Trước `v0.17.0`, muốn gửi thân nhị phân phải mã hoá/giả lập thành chuỗi (dễ hỏng byte không UTF-8) và `http.request` trả `body` dạng `str` lossy. Từ `v0.17.0`:

```python
use std/http
use std/bytes

fn main():
    match bytes.from_list([137, 80, 78, 71, 0, 255]):
        Ok(png):
            match http.request_bytes("POST", "http://127.0.0.1:8765/upload", png, {"X-Test": "1"}):
                Ok(r):
                    print(str(r["status"]) + " " + str(bytes.len(r["body"])))
                Err(e):
                    print(e.kind + ":" + e.code + " " + e.message)
        Err(e):
            print("bytes: " + e.message)
```

- `http.request_bytes("GET", url, bytes.from_list([]), {})` tương đương gửi GET không thân; nếu cần lỗi khi non-2xx hãy tự kiểm `r["status"]` (giống `http.get_resp`/`http.request`).
- Với tải nhị phân cần theo redirect GET, giữ dùng `http.get_bytes`/`http.get_bytes_timeout` (`v0.16.0`).
- Với `POST`/`PUT`/`PATCH`/`DELETE` thân văn bản, `http.request`/`post`/`put`/… vẫn giữ nguyên hành vi cũ.

## 3. Bất biến & tương thích

- `API-STD = 599` hàm / **35 module** (`599 = 264 Result[_, Error] + 64 Option/T? + 271 không kênh`; `v0.16.0`: 597/35, `v0.15.0`: 594/35). Hai hàm mới đều trả `Result[HttpRespBytes, Error]` nên chỉ tăng nhóm `Result` (+2).
- `API-CODES = 59`, `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2` (không thêm opcode), `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`).
- Không đổi hành vi các hàm `std/http` cũ; không cần sửa mã nguồn ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- `http.request_bytes*` **không tự theo redirect** (3xx trả `Ok` với `Location` trong `headers`); chưa có `post_bytes`/tiện dụng riêng, chưa streaming thân request/response.
- HTTP/2 phía sync dùng `NetHost::http2_request` (host mặc định `Ok(None)` ⇒ fallback H1); async H2 theo reactor hiện có.
- Các non-goal còn lại của `v0.16.0` giữ nguyên: multipart nhị phân, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool; soak 24h chưa chạy, chưa fuzz HTTP/2 server/TLS.

## 5. Kiểm chứng

- Unit `vis-http` async H1/H2 (map bytes, thân nhị phân, 302 không redirect); `vis-host-native` HTTP/2 sync (`http_request_bytes` POST 201/302/404).
- E2E `net_pkg_it/http_bytes`: parity interp ≡ VM sync/async, byte `0x00/0xff`, 201 echo, 302 không theo redirect, gzip 2xx, 404 vẫn `Ok`, HEAD không thân, lỗi method/header/thiếu cap (`VS0604`) và `cap_net_audit`.
- `agent/API-STD.txt` regen `599/35`; `stdid_tests`/`stdlib_ty`/`fmt_doc_v13`/`host_parity`/`api_dong_bang`; `vis-state-check`, `vis-docs-check`, `test/web-sync-check.py`, `test/report/check_report.py --all`.
