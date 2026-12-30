<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.90.0` lên `v0.91.0` (bản chuẩn bị phát hành 2026-12-30) — bốn tính năng lớn: `std/decimal`, HTTP multipart nhị phân, GET bytes theo redirect, nhãn vòng lặp

> **Trạng thái**: bản **chuẩn bị phát hành `v0.91.0`** (2026-12-30, `VD-1207`..`VD-1210`, `ST-1706`..`ST-1710`, `ADR-122`..`ADR-125`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **bổ sung additive** (không phá vỡ tương thích, không `vis migrate`): `API-STD = 685/36` (`685 = 286 Result + 70 Option + 329 không kênh`), thêm 20 hàm (16 `std/decimal` + 4 `std/http`), đồng thời mở rộng cú pháp nhãn vòng lặp tương thích ngược. Chỉ tag `v0.91.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.90.0`. Bản trước là `v0.90.0` (2026-12-26, `VD-1204`/`VD-1205`).

## 1. Tóm tắt thay đổi

- **`std/decimal` — số thập phân chính xác** (`ST-1706`, `VD-1207`, `ADR-122`): module thứ 36 gồm 16 hàm `decimal.parse`, `from_int`, `from_parts`, `to_str`, `to_float`, `add`, `sub`, `mul`, `div`, `round`, `neg`, `abs`, `cmp`, `is_zero`, `scale`, `mantissa`. Giá trị là bản ghi dựng sẵn `Decimal { mantissa: int, scale: int }` biểu diễn `mantissa / 10^scale`; `scale` trong `0..=18`; chuẩn hoá bỏ số 0 thừa ở phần thập phân (`1.2300` ⇒ `1.23`, `0` luôn `(0, 0)`); làm tròn **nửa ra xa 0** (`1.25` ⇒ `1.3` ở 1 chữ số, `-1.25` ⇒ `-1.3`). Mọi lỗi dữ liệu (chuỗi sai, scale ngoài khoảng, tràn `int` 64-bit, chia 0) trả `Err(Error)` dữ liệu — không trap/panic. `Decimal` là bản ghi thường, chưa phải literal/operator hạng nhất và `json.encode` không tự hỗ trợ. Hữu ích cho tiền tệ/kế toán mà không sai số nhị phân của `float`.
- **HTTP multipart nhị phân** (`ST-1707`, `VD-1208`, `ADR-123`): `http.parse_multipart_bytes(content_type, body: bytes) -> Result[list[MultipartPart], Error]` và `http.multipart_encode(parts: list[MultipartPart], boundary: str) -> Result[bytes, Error]`; bản ghi `MultipartPart { name: str, filename: str, content_type: str, body: bytes }`. Parser/encoder giữ nguyên byte kể cả NUL/không-UTF-8; cùng quy tắc boundary RFC 2046, preamble/epilogue, `Content-Disposition: form-data`, `filename*` RFC 5987/obs-fold như `parse_multipart` văn bản; trần 8 MiB thân, 64 KiB/100 header mỗi phần, 1024 phần; tên/filename/content_type chứa NUL/CR/LF hoặc boundary không hợp lệ ⇒ `Err`. `parse_multipart` cũ (trả map `str`) giữ nguyên.
- **GET bytes theo redirect** (`ST-1708`, `VD-1208`, `ADR-124`): `http.get_resp_bytes_redirect(url)`/`http.get_resp_bytes_redirect_timeout(url, ms) -> Result[HttpRespBytes, Error]`. Khác `get_bytes*` (chỉ 2xx ⇒ `Ok(bytes)`) và `get_resp_bytes*` (không theo redirect), hàm này theo tối đa **5** redirect (301/302/303/307/308, GET idempotent), trả phản hồi **cuối** cho mọi mã (kể cả 4xx/5xx/304) dưới dạng map `{status, headers, body: bytes}`, gzip chỉ giải nén cho 2xx, cookie jar, thiếu `Location` trả mã gốc, quá 5 redirect ⇒ `Err`; hỗ trợ H1/H2 sync + frame async `DayDuBytes.theo_huong`, kiểm `cap[Net]` fail-closed.
- **Nhãn vòng lặp** (`ST-1709`, `VD-1209`, `ADR-125`): cú pháp `ten: for ...`, `ten: while ...`, `ten: loop:` kèm `break ten` / `continue ten`. Tyck kiểm tĩnh nhãn phải đang mở trong cùng hàm (nhãn lạ/lồng ngoài hàm ⇒ lỗi tĩnh), lower/tyck/bytecode/interpreter/VM đều mang nhãn; `defer`/`scope` trong vòng bị thoát chạy đúng LIFO; VM lưu `loop_ends: HashMap<usize, (usize, bool)>` để `continue <nhãn>` cắt đúng iterator của vòng trong; parity interp ≡ VM có test.

## 2. Tương thích & bất biến

- **Additive**: 20 API mới; 665 hàm cũ giữ nguyên chữ ký/ngữ nghĩa; `parse_multipart` cũ giữ nguyên; cú pháp cũ không dùng nhãn parse/y y như trước. Không `vis migrate`.
- `API-STD = 685` hàm / **36 module** (`685 = 286 Result + 70 Option + 329 không kênh`), `API-CODES = 59`, `MsgId::Catalog` 631, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` + `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`.
- Cache bytecode đổi nhãn `0.91.0+v091-2026-12-30-0.91-decimal-multipart-redirect-labels` ⇒ cache bản `0.90.0` tự vô hiệu (đúng `VD-129`).
- Tài liệu 5 ngữ (`vi/en/ja/zh/ko`) + `docs/vi/thu-vien-chuan.md` + 5 trang `web/.../guide/reference.html` đồng bộ 685 hàm / 36 module; upgrade guide này thay bản `0.89→0.90` ở vị trí mới nhất.

## 3. Non-goal / giới hạn trung thực

- `Decimal` chưa phải literal/operator hạng nhất, chưa tự `Show`/JSON/`json.encode`; mantissa 64-bit nên tối đa ~19 chữ số có nghĩa và scale `0..=18`, không `NaN`/`Infinity`.
- HTTP: `request_bytes*`/`get_resp_bytes*` không tự redirect (dùng biến thể redirect mới); multipart chưa streaming/upload dòng lớn; `get_bytes*` chỉ GET; chưa TLS/HTTP2 server.
- Ngôn ngữ/tooling giữ non-goal trước: `Future[T]`/`Iterator[T]`/`for await`, `@cfg`/`@json`, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage lcov, ViShell job control; chưa chạy soak 24h/fuzz 8h cho bản này (chạy soak 10 vòng + fuzz ngắn theo Pre-Freeze).

## 4. Kiểm chứng lát mã

- `crates/vis-cli/tests/stdlib_it/st1706_tinh_nang_v091.rs`: `st1706_decimal_parity` (16 hàm, chuẩn hoá, làm tròn, lỗi dữ liệu, parity interp ≡ VM), `st1707_multipart_bytes_parity` (byte NUL/UTF-8, round-trip encode/parse, boundary/CT lỗi, parity interp ≡ VM).
- `crates/vis-cli/tests/lang_it/st1709_nhan_vong.rs`: `st1709_nhan_vong_break_continue_parity` (break/continue nhãn qua for/while/loop, `defer`, parity interp ≡ VM), `st1709_nhan_khong_ton_tai_bao_loi_tinh` (nhãn lạ bị chặn tĩnh).
- `crates/vis-http/src/bytes_follow_tests.rs` (3 test sync mock redirect) + `crates/vis-http/src/async_http_tests.rs` (1 test async redirect); `vis-runtime --lib` 503/503, `vis-interp --lib` 36/36, `vis-vm --lib` 49/49, `vis-types --test types_it` 233/233 PASS; cổng đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.91.0`.
