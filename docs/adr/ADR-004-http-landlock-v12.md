# ADR-004 — HTTP keep-alive/gzip/TLS & Landlock `ABI::V5` cho `v1.2.0` (`#83`, `#127`)

**Trạng thái**: `PROPOSED` (soạn bởi Builder `ST-392d`, Sóng 82 — chờ Agent 0 phê duyệt trước Sóng 84).
**Căn cứ**: `VD-450` §2 (W4), `VD-449` §3 (Sóng 84–88), `docs/ROADMAP-LONG-TERM.md` §3.
**Phạm vi**: chỉ thiết kế, không chạm mã sản phẩm/SPEC ở Sóng 82.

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