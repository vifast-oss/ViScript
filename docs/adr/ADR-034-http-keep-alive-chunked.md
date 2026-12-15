# ADR-034 — HTTP/1.1 keep-alive, chunked request và pipelining có trần

- Trạng thái: **Chấp nhận** (VD-927, sóng 0.8-B, ST-972).
- Thay thế một phần: [ADR-018](ADR-018-http-serve.md) §3 (chunked 501, luôn `Connection: close`)
  và ADR-020 §3.3 (giới hạn vòng lặp sự kiện giữ nguyên; handler vẫn tuần tự một luồng).

## 1. Quyết định

| Hạng mục | Hành vi |
|---|---|
| Keep-alive | HTTP/1.1 giữ kết nối mặc định trừ `Connection: close`; HTTP/1.0 chỉ giữ khi `Connection: keep-alive`; đáp mang `Connection: keep-alive`/`close` tương ứng |
| `Transfer-Encoding` | Chỉ nhận **đúng token `chunked` đứng một mình**; TE rỗng/gộp/lạ/lặp/tham số ⇒ `501` và đóng (fail-closed) |
| HTTP/1.0 + chunked | Giải mã thân rồi đóng (`giu_ket_noi = false`) |
| Chunked request | Giải mã tăng dần (`DocChunked`); thân > 8 MiB ⇒ `413` tại dòng size; trailer > 64 KiB ⇒ `431`; dòng size > 8192 B/hex sai/CRLF sai/trailer obs-fold ⇒ `400`; EOF giữa thân ⇒ `400` |
| Pipelining | Có trần: giữ byte dư sau thân/chunk 0 làm `du_lai` cho request kế tiếp, xét buffer trước khi đọc; header vượt `MAX_HEADER + 4` ⇒ `431` |
| Hạn kết nối | Header 5 s; thân 5 s (kể cả chunked); ghi 30 s; idle keep-alive **20 s** (đóng im lặng nếu chưa có byte kế tiếp); tối đa **1000** request/kết nối |
| 204/304/HEAD | Khung không-thân giữ `keep-alive` khi client cho phép; mọi 1xx (kể cả 101/103) buộc đóng |
| `serve_once` | Ép `Connection: close` và đóng sau đáp đầu kể cả khi client xin keep-alive |
| Non-goal | TLS server native, chunked response (đáp luôn `Content-Length`), handler song song nhiều luồng, `Expect: 100-continue`, `101` nâng cấp giao thức |

## 2. Hệ quả

- Client/proxy tái dùng được kết nối → giảm handshake; vẫn phải đặt reverse proxy TLS/giới hạn
  tài nguyên phía trước vì server chưa có TLS và chống DDoS phân tán.
- Hành vi thay đổi so với 0.7: chunked hợp lệ không còn `501`; 204/304 không còn buộc
  `Connection: close`; `serve_once` vẫn đóng sau một đáp. Ghi release-note 0.8.0.
- `API-STD`/`API-CODES` **không đổi** (400/408/413/431/501 là status HTTP).
