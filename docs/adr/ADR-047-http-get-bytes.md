# ADR-047 — `http.get_bytes`/`http.get_bytes_timeout` (GET nhị phân)

- **Trạng thái**: `ACCEPTED` (2026-12-21, `ST-1452`, `VD-1045` theo `VD-1014`/`VD-1042`).
- **Bối cảnh**: `std/http` client hiện chỉ trả thân dạng `str` UTF-8 lossy (`http.get`/`get_resp`/…);
  không có lối chuẩn để tải byte nhị phân (ảnh, wasm, `.tar.gz`, chữ ký) dù tầng `vis-http` đã có
  `http_get_bytes` (dùng nội bộ cho `vis-pkg`). Đây là hạng mục additive P1 (`KE-HOACH-0.16.0`,
  nhóm thư viện/HTTP).
- **Quyết định**: thêm `http.get_bytes(url: str) -> Result[bytes, Error]` và
  `http.get_bytes_timeout(url: str, ms: int) -> Result[bytes, Error]` (mặc định 5000 ms), hạ xuống
  `vis_http::http_get_bytes` sẵn có: GET theo redirect tối đa 5, cookie jar, giải nén gzip, trần
  thân 8 MiB, giữ nguyên byte (không lossy). Chỉ mã 2xx ⇒ `Ok(bytes)`; non-2xx/redirect lỗi/mạng ⇒
  `Err(Error)` với `kind="network"`, `code="http.get_bytes"`/`"http.get_bytes_timeout"`. Thiếu
  `cap[Net]` ⇒ trap `VS0604` như mọi lối mạng (kiểm qua `NetHost::connect_http` hoặc `check_net`).
  Trong frame async chưa có reactor bytes: vẫn kiểm `cap[Net]` fail-closed bằng
  `vis_http::http_url_authority` + `NetHost::check_net`, rồi trả `Err` rõ
  (`chưa hỗ trợ trong frame async (không fallback blocking)`) — không chặn scheduler. Không đổi
  `Value` 32B, `VBC1`, `API-CODES`, `MsgId`; `API-STD` trên `main` thành `597/35` (`597 = 262
  Result + 64 Option + 271 không kênh`).
- **Non-goal/giới hạn**: chưa có async bytes trên reactor (frame async trả `Err`), chưa hỗ trợ
  method/body tuỳ ý cho bytes (chỉ GET), chưa trả `status`/`headers` kèm bytes (`get_resp` vẫn
  dạng `str` lossy) — các mục này có thể bổ sung sau bằng ADR riêng.
- **Kiểm chứng**: `net_pkg_it/http_bytes` 2/2 (byte nhị phân 0x00/0xff, timeout, 404 ⇒ `Err
  network:http.get_bytes`, parity interp≡VM; frame async `Err` + strict-cap `VS0604`); cap audit
  thêm ca `http-get-bytes*`; `stdid_tests`/`stdlib_ty`/`fmt_doc_v13`/`host_parity`/`api_dong_bang`
  PASS; `API-STD` regen 597/35.
