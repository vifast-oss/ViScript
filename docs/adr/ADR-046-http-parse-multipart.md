# ADR-046 — `http.parse_multipart` cho `multipart/form-data`

- **Trạng thái**: `ACCEPTED` (2026-12-21, `ST-1449`, `VD-1043` theo `VD-1014`/`VD-1042`).
- **Bối cảnh**: `http.serve`/`serve_once` đưa handler map `{method, path, query, headers, body}`
  với `body: str` UTF-8 lossy; trước đây form HTML `multipart/form-data` không có parser chuẩn,
  buộc người dùng tự tách boundary. Đây là non-goal của `v0.15.0` (P1 của `KE-HOACH-0.16.0`).
- **Quyết định**: thêm hàm additive `http.parse_multipart(content_type: str, body: str) ->
  Result[list[map[str, str]], Error]` (không host, không mạng, không trap với dữ liệu sai).
  Mỗi phần trả map đủ 4 khoá `{name, filename, content_type, body}` đều `str` (`filename`/
  `content_type` rỗng nếu vắng; `Content-Disposition` phải là `form-data` và có `name`).
  Parser chấp nhận boundary RFC 2046 (1..=70 byte, không kết thúc khoảng trắng, tham số có thể
  trích dẫn), bỏ qua preamble trước boundary đầu và epilogue sau boundary đóng, hỗ trợ escape
  `\"`/`\\` trong `name`/`filename`. Trần: body ≤ 8 MiB, header mỗi phần ≤ 64 KiB/100 header,
  tối đa 1024 phần, tối đa 64 tham số mỗi header (`Content-Type`/`Content-Disposition`), boundary không trùng phần nội dung không phải dòng boundary hợp lệ. **ST-1461 (tiếp `VD-1043`)**: hỗ trợ `filename*` RFC 5987 charset UTF-8 (percent-decode attr-char, ưu tiên hơn `filename` theo RFC 6266; charset khác/percent hỏng/ký tự ngoài attr-char/UTF-8 hỏng/NUL-CR-LF sau giải mã ⇒ `Err` dữ liệu) và obs-fold gấp dòng header (dòng đầu SP/HTAB nối vào giá trị trước bằng một khoảng trắng; không có header trước ⇒ `Err`; tổng header vẫn ≤ 64 KiB/100 header logic).
  Lỗi Content-Type/boundary/header/thiếu boundary đóng/thiếu `name`/nội dung không UTF-8 ⇒
  `Err(Error)` (`kind="network"`, `code="http.parse_multipart"`).
- **Non-goal/giới hạn**: chưa hỗ trợ phần nhị phân (body vào hàm là `str`, nên chỉ dùng cho
  field/file văn bản UTF-8); nhiều delimiter lồng; chưa tự đọc `req`/streaming multipart (người dùng truyền `content-type`
  và `body` đã có). Không đổi `Value` 32B, `VBC1`, `API-CODES`, `MsgId`.
- **Kiểm chứng**: unit `http_multipart` 5/5 (parse 2 phần + escape, preamble/epilogue/boundary
  giả trong nội dung, lỗi Content-Type/boundary/khung, giới hạn 64 tham số + 400 ca rác PRNG không panic,
  `ST-1461`: `filename*`/obs-fold + ca lỗi; `ST-1468`: header CTL bị từ chối, thân NUL/CTL vẫn giữ); CLI E2E `net_pkg_it/http_multipart` 2/2 parity interp≡VM;
  `stdid_tests` 5/5, `stdlib_ty` 66/66, `host_parity` 15/15; `API-STD` regen 595/35.
