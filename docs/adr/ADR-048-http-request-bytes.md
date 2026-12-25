# ADR-048 — `http.request_bytes`/`http.request_bytes_timeout` (request thân nhị phân, phản hồi `{status, headers, body: bytes}`)

- **Trạng thái**: `ACCEPTED` (2026-12-25, `ST-1482`, `VD-1058` theo `VD-1056`).
- **Bối cảnh**: `std/http` đã có `http.get_bytes`/`http.get_bytes_timeout` (`ADR-047`, chỉ GET, trả
  `bytes`) và `http.request*` (`ADR-021`, thân request `str`, trả map `body: str` lossy UTF-8, không
  theo redirect, `Ok` cho mọi mã HTTP). Thiếu lối gửi request với thân **nhị phân** (upload file,
  multipart nhị phân, CBOR/ảnh) và nhận đồng thời `status` + `headers` + `body: bytes` nguyên vẹn.
- **Quyết định**: thêm hai hàm (additive):
  - `http.request_bytes(method: str, url: str, body: bytes, headers: map[str, str]) -> Result[HttpRespBytes, Error]`
  - `http.request_bytes_timeout(method: str, url: str, body: bytes, headers: map[str, str], timeout_ms: int) -> Result[HttpRespBytes, Error]` (mặc định 5000 ms)
  - `HttpRespBytes` là map `{status: int, headers: map[str, str], body: bytes}`. Trả `Ok` cho **mọi mã
    HTTP** (3xx/4xx/5xx vẫn là phản hồi hợp lệ), **không tự theo redirect** (khớp `http.request`),
    không đổi method; body phản hồi giữ nguyên byte (giải nén gzip/identity cho 2xx theo
    `Content-Encoding`, non-2xx giữ raw như `http.request`); header hạ chữ thường giữ thứ tự; cookie
    jar nhận `Set-Cookie`.
  - Method được trim + chữ hoa, kiểm token như `http.request`; header người dùng kiểm injection/CTL
    như `http.request`; header khung (`host`, `content-length`, `connection`, `transfer-encoding`) do
    client sinh và bị bỏ qua nếu người dùng truyền; `Content-Length` theo độ dài byte thân; thân
    vượt trần `MAX_HTTP` (8 MiB) ⇒ `Err`. Thân rỗng không gửi `Content-Length` (khớp `http.request`).
  - Lỗi URL/method/header/thân/mạng/thời gian ⇒ `Err(Error)` với `kind="network"`,
    `code="http.request_bytes"`/`"http.request_bytes_timeout"`; thiếu `cap[Net]` ⇒ trap `VS0604`.
  - Blocking dùng HTTP/1.1 (`vis_http::http_request_bytes`) và thử HTTP/2 khi host hỗ trợ
    (`NetHost::http2_request`, mặc định `Ok(None)` ⇒ fallback H1). Frame async dùng cùng state
    machine reactor (`HinhDang::DayDuBytes`) cho H1/H2, `check_net` fail-closed trước connect, không
    fallback blocking.
  - Kiểu tĩnh mới `Ty::HttpRespBytes`/`Ty::ResultHttpRespBytesErr`; `API-STD` thành `599/35`
    (`599 = 264 Result + 64 Option + 271 không kênh`), 35 module. Không đổi `API-CODES`, `MsgId`,
    `VBC1`, plugin ABI, lock, `Value` 32B, không `unsafe`, không thêm dependency.
- **Non-goal/giới hạn**: chưa follow redirect cho `request_bytes` (chỉ `get_bytes` theo redirect);
  chưa streaming thân; chưa HTTP/2 đẩy/đa luồng phía sync; chưa thêm hàm `post_bytes` tiện dụng.
- **Kiểm chứng**: unit `vis-http` (H1/H2/mock, method/header/body/giới hạn); E2E `net_pkg_it/http_bytes`
  (byte nhị phân + 0x00/0xff, 404/302 trả `Ok` map, timeout, frame async OK/Err, strict-cap `VS0604`,
  parity interp≡VM); `cap_net_audit`; `stdid_tests`/`stdlib_ty`/`fmt_doc_v13`/`host_parity`/`api_dong_bang`.
