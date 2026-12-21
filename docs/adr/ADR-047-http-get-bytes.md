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
  Trên frame async, `ST-1453` thêm hình `HinhDang::ThanBytes` vào cùng state machine reactor
  (`AsyncNet` + `check_net` fail-closed, không fallback blocking): `http.get_bytes*` chạy hợp tác
  như `http.get*` và trả `Ok(bytes)`/`Err(Error)` `kind="network"`. Không đổi
  `Value` 32B, `VBC1`, `API-CODES`, `MsgId`; `API-STD` trên `main` thành `597/35` (`597 = 262
  Result + 64 Option + 271 không kênh`).
- **Non-goal/giới hạn**: chưa hỗ trợ method/body tuỳ ý cho bytes (chỉ GET), chưa trả
  `status`/`headers` kèm bytes (`get_resp` vẫn dạng `str` lossy) — có thể bổ sung sau bằng ADR riêng.
- **Kiểm chứng**: `net_pkg_it/http_bytes` 2/2 (byte nhị phân 0x00/0xff, timeout, 404 ⇒ `Err
  network:http.get_bytes`, parity interp≡VM; frame async OK/404 + strict-cap `VS0604` (exit 101)); cap audit
  thêm ca `http-get-bytes*`; `stdid_tests`/`stdlib_ty`/`fmt_doc_v13`/`host_parity`/`api_dong_bang`
  PASS; `API-STD` regen 597/35.
- **Bổ sung `ST-1456`**: thông điệp lỗi sync được chuẩn hoá không tiền tố tên hàm để sync ≡ frame async ≡
  `http.get` (`HTTP 404`, `quá 5 lần chuyển hướng HTTP (tối đa 5)`), vẫn giữ `kind="network"`/`code`; test
  E2E bổ sung redirect tương đối, gzip và trần 5 chuyển hướng trên sync/async × interp/VM (`http_bytes` 3/3).
