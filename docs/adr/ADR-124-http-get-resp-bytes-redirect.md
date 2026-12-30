<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-124 — GET bytes theo redirect (`v0.91.0`)

- **Trạng thái:** chấp nhận (`VD-1208`, 2026-12-30, Agent 0/2 theo `VD-1056`; `ST-1708`)
- **Liên quan:** `crates/vis-http/src/bytes_follow.rs`, `crates/vis-http/src/async_http/{mod,client,server}.rs`, `crates/vis-runtime/src/stdlib/fs_net/dispatch.rs`, `crates/vis-runtime/src/net/mod.rs`, `crates/vis-runtime/src/stdlib.rs`, `crates/vis-runtime/src/stdlib/dispatch/fsnet.rs`

## 1. Bối cảnh

`http.get_bytes*` theo redirect tối đa 5 nhưng chỉ 2xx ⇒ `Ok(bytes)`, mất status/header; `http.get_resp_bytes*` trả đủ status/header/body cho mọi mã nhưng **không** theo redirect. Thực tế tải tệp/API thường cần vừa theo redirect vừa xem mã/header cuối.

## 2. Quyết định

- Thêm `http.get_resp_bytes_redirect(url)`/`http.get_resp_bytes_redirect_timeout(url, ms) -> Result[HttpRespBytes, Error]`.
- Hành vi: GET idempotent; theo tối đa 5 redirect 301/302/303/307/308 (cùng chuẩn `get_bytes*`), cập nhật cookie jar; trả phản hồi **cuối** dưới dạng map `{status, headers, body: bytes}` cho mọi mã (kể cả 4xx/5xx/304, 3xx thiếu `Location` trả mã gốc); gzip chỉ giải nén 2xx; quá 5 redirect ⇒ `Err`; trần 8 MiB/header 64 KiB; H1/H2 sync + frame async qua biến thể `DayDuBytes.theo_huong`; kiểm `cap[Net]` fail-closed, không fallback blocking.
- Không đổi `get_resp_bytes*`/`request_bytes*`/`get_bytes*`.

## 3. Hệ quả

- Thêm 2 hàm Result (685/36); test sync mock 3 ca trong `bytes_follow_tests.rs` (redirect 302→200 đủ header/body; 404 trả mã cuối; quá 5 vòng ⇒ Err) + 1 test async `async_http_tests.rs`; parity ngữ nghĩa giữa sync/async.
