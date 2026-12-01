<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-004 — HTTP keep-alive/gzip/TLS & Landlock `ABI::V5` cho `v1.2.0` (`#83`, `#127`)

**Trạng thái**: **`REWRITE REQUIRED` (`VD-451`, Agent 0, 2026-12-01 — giao `ST-393f` Sóng 82b viết lại có kiểm chứng `tệp:dòng` thật; KHÔNG triển khai trước khi A0 ký `ACCEPTED`)**.
- **Lý do bác bản nháp 24 dòng (`8da0edf9`)**: (1) thiếu dẫn chứng `tệp:dòng` thật; (2) sai hiện trạng mã nguồn — **TLS (`rustls` + `webpki-roots`), HTTP/1.1 keep-alive pool (`connect_http`/`tra_http`) và spike HTTP/2 (`h2_async.rs`) ĐÃ CÓ SẴN** tại `crates/vis-host-native/src/net/{tls.rs,h2_async.rs,quyen.rs}` và `crates/vis-http/src/{lib.rs,request.rs,header.rs,client.rs}`; (3) phần còn thiếu thật của `#83` là **`Content-Encoding: gzip` giải nén có trần chống zip-bomb** + **async HTTP/1.1 keep-alive** (`crates/vis-http/src/async_http.rs:669` đang cứng `Connection: close`), **không** bịa cú pháp `cap[Net]` mới (`http.keep_alive`/`http.gzip`) và không thêm mã lỗi tuỳ tiện; (4) `vis-host-linux/src/sandbox.rs:146` đang cố định **`ABI::V3`** (`Truncate` + `Refer` đã có) — phần còn thiếu thật của `#127` (`SO-NO.md:215`) là **đàm phán mềm `ABI::V5` (`IOCTL_DEV`)** trên Linux ≥ 6.10, tự lùi duyên dáng về `ABI::V3` (fail-closed `< V3`) và hiển thị mức ABI trong `--sandbox-check` (`crates/vis-cli/src/cli/run.rs:110-140`).
**Căn cứ**: `VD-451`, `VD-450` §2 (W4), `VD-449` §3 (Sóng 84–88), `docs/ROADMAP-LONG-TERM.md` §3.
**Phạm vi**: chỉ thiết kế, không chạm mã sản phẩm/SPEC cho `v1.2.0` trước khi A0 ký `ACCEPTED`.

## 1. Bối cảnh

- `#83`: HTTP hiện chỉ loopback, chunked, redirect, HEAD, deadline tổng (ST-265). TLS/HTTP2/keep-alive còn thiếu.
- `#127`: Landlock hiện ABI V1–V4; chưa tận dụng V5 (truncate/append finer) và audit capabilities.

## 2. Quyết định đề xuất (additive, SemVer `1.x`)

1. **HTTP keep-alive/gzip** là opt-in qua `cap[Net]` mới (`http.keep_alive`, `http.gzip`), không đổi default (mặc định đóng kết nối sau mỗi request). Không thêm opcode VBC1.
2. **TLS** là feature tùy chọn (`tls`), phụ thuộc `rustls`, không bật default; handshake lỗi ⇒ mã lỗi mới phải qua A0 cấp số (không tái dùng 56 mã hiện có).
3. **Landlock V5** chỉ nâng khi kernel hỗ trợ; fallback V4/V1 giữ nguyên hành vi (không phá #190/#194/#195). Thêm audit `cap[Dir]` chi tiết theo ABI.

## 3. Tương thích

Additive-only: chương trình `v1.1.0` giữ nguyên 100% hành vi (default tắt keep-alive/TLS/V5). Không đụng `API-STD` (167), `API-CODES` (56), VBC1, `LOCK_PHIEN_BAN = 2`.

## 4. Tiêu chí nghiệm thu (Sóng 84+)

- `gate --fast` + `vis-diff 100k lech=0` trên 3 OS; TLS handshake loopback smoke; Landlock V5 fallback test; `R45` PASS.