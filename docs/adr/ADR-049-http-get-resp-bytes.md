<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-049 — `http.get_resp_bytes`/`http.get_resp_bytes_timeout` (v0.18.0)

- **Trạng thái:** chấp nhận (`VD-1060`, 2026-12-25, Agent 0/2 theo `VD-1056`)
- **Liên quan:** `ADR-047` (`http.get_bytes*`), `ADR-048` (`http.request_bytes*`), `ST-1485`, `ST-1487`

## 1. Bối cảnh

`http.get_bytes(url)`/`http.get_bytes_timeout(url, ms)` (`ST-1452`, `ADR-047`) trả `Ok(bytes)`
chỉ với 2xx, theo redirect tối đa 5, không cho bên gọi thấy `status`/`headers`. Muốn đọc
`status`/`headers` kèm thân **nhị phân** hiện phải gọi `http.request_bytes("GET", url, b"", {})`
dài dòng hoặc `http.get_resp` (thân `str` lossy, làm hỏng byte nhị phân). `http.get_resp`
(`GET`, trả `HttpResp {status, headers, body: str}`, `Ok` với mọi mã HTTP, không tự theo
redirect) đã có tiền lệ; thiếu biến thể `bytes` tương ứng.

## 2. Quyết định

Thêm đúng **2 hàm** vào `std/http` (additive, không đổi/xoá hàm cũ, không `vis migrate`):

- `http.get_resp_bytes(url) -> Result[HttpRespBytes, Error]`
- `http.get_resp_bytes_timeout(url, ms) -> Result[HttpRespBytes, Error]`

Ngữ nghĩa:

1. Gửi `GET` tới `url`; **trả `Ok(map {status, headers, body: bytes})` cho mọi mã HTTP**
   (kể cả 3xx/4xx/5xx), **không tự theo redirect** — nhất quán `http.get_resp`/`http.request_bytes`.
2. Thân phản hồi giữ nguyên byte nhị phân; giải nén `Content-Encoding: gzip` cho phản hồi 2xx
   như `http.request_bytes*`; trần thân 8 MiB (`MAX_HTTP`), vượt trần ⇒ `Err`.
3. Cookie jar được cập nhật như các hàm HTTP client khác; header `status`/`headers` giữ
   last-wins như `http.get_resp`/`http.request_bytes`.
4. Timeout mặc định 5000 ms; `ms <= 0` kẹp 1 ms (cùng quy tắc hiện hành).
5. Lỗi URL/mạng/cap là `Err(Error)` `kind="network"`/`code=<tên hàm>` hoặc trap `VS0604`
   khi thiếu `cap[Net]`/host; thông điệp sync ≡ async (dùng chung `http_request_bytes*`).
6. Sync HTTP/1.1 + HTTP/2 (`NetHost::http2_request`); frame async dùng reactor
   `HinhDang::DayDuBytes` (H1/H2, `cap[Net]` fail-closed, không fallback blocking) — đúng
   đường của `http.request_bytes("GET", ...)`. Về ngữ nghĩa tương đương
   `http.request_bytes("GET", url, b"", {})` (và bản `_timeout` thêm `ms`), chỉ gọn hơn.

## 3. Hệ quả

- `API-STD`: `599 → 601` hàm, vẫn **35 module**; `601 = 266 Result + 64 Option + 271 không kênh`.
- Không đổi `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4,
  `size_of::<Value>() == 32`; 0 `unsafe`; không thêm dependency Cargo.
- Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG + upgrade guide
  `docs/vi/nang-cap-0.17-len-0.18.md` cập nhật `601/35`.
- Test: unit `vis-http` (nếu thêm helper), E2E `net_pkg_it/http_bytes.rs` parity interp≡VM
  sync/async (200, 404, 302 không theo redirect, gzip, nhị phân, cap), `host_parity` 199 hàm,
  `stdid_tests`/`stdlib_ty`/`fmt_doc_v13` đếm 601.
