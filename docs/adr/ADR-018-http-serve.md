<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-018 — HTTP server trong `std.http`: `http.serve` và `http.serve_once`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` + đã triển khai** — duyệt PA-A qua **`VD-765`**; thi công ở **`ST-732a/b`** theo **`VD-766`** (thêm `http.resp`; `API-STD` `409 → 412`) |
| **Căn cứ** | `VD-764` §Pha B (B1: `std.http.serve` + `serve_once`, `HttpReq`, dùng lại `HttpResp`); `agent/KE-HOACH-v0.5-v1.0.md:58,116`; bài học `#25` (trần header); `ADR-008` (dải UTC chỉ liên quan ví dụ) |
| **Phạm vi** | **Additive**: `API-STD` `401 → 404`; module giữ **27**; **0** dep; **0** `unsafe`; **0** đổi `VBC1`/`Value`/`API-CODES`; thêm **2** biến thể `Ty` (`HttpReq`, `FnHttpReqResp`) |

---

## 1. Vấn đề

`std.http` có **15 hàm client** (`get`, `get_resp`, `request`, `post_json`, …) nhưng **không có server**:
người dùng muốn webhook/healthcheck/serve JSON phải dựng bằng `std.net.listen/accept/read/write`
(tự parse HTTP — dễ sai, xem [`web/server/static/content/examples/http-server-thu-cong.vis`](../../web/server/static/content/examples/http-server-thu-cong.vis))
hoặc gọi tiến trình ngoài. `KE-HOACH` B1 đã chốt nhu cầu này.

Không làm TLS/HTTP/2/keep-alive ở bản này: TLS cần dep ngoài/ADR riêng; HTTP/1.1 một-yêu-cầu-một-kết-nối
đã đủ cho webhook/healthcheck và giữ bề mặt tấn công nhỏ.

## 2. Hợp đồng đề xuất

| `StdId` | Tên & chữ ký | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `HttpServe` | `http.serve(addr: str, xu_ly: fn(HttpReq) -> HttpResp) -> Result[(), Error]` | `net.listen(addr)` rồi **vòng lặp vô hạn**: mỗi kết nối đọc **một** yêu cầu, gọi `xu_ly`, ghi đáp, đóng. Chỉ trả `Err` khi bind/listen hỏng; lỗi từng kết nối ⇒ đáp 4xx/5xx rồi tiếp tục. Cần `cap[Net]`; WASI ⇒ `VS0604`. |
| `HttpServeOnce` | `http.serve_once(addr: str, xu_ly: fn(HttpReq) -> HttpResp) -> Result[(), Error]` | Như `serve` nhưng **đúng một** kết nối rồi trả `Ok(())` — dùng cho test/E2E và cho người dùng tự viết vòng `while` của mình. |
| `HttpReq` (kiểu) | map `{method: str, path: str, query: map[str, str], headers: map[str, str], body: str}` | `path` **đã tách** query và **đã percent-decode**; `method` giữ nguyên chữ hoa như yêu cầu; `headers` khoá **chữ thường**; `body` là UTF-8 lossy (byte sai thay `U+FFFD`) — dữ liệu nhị phân phải base64. |
| `HttpResp` (tái dùng) | map `{status: int, headers: map[str, str], body: str}` | Như `get_resp`; runtime **tự tính** `Content-Length` từ `body` và **bỏ** `Content-Length`/`Transfer-Encoding` do handler đặt (chống response splitting). |

**Vì sao 2 hàm**: `serve` là đường chạy thật; `serve_once` cho test không cần kill tiến trình và cho
người dùng tự kiểm soát vòng lặp (kết nối luân phiên, giới hạn số yêu cầu). `serve` không có tham số
"dừng" vì chưa cần: dừng bằng tín hiệu HĐH (Ctrl-C) hoặc `proc.exit` (ADR-016, đã có từ `VD-765`).

**Vì sao `HttpReq` là map, không `RecId`**: cùng lý do `HttpResp` (`crates/vis-hir/src/stdlib/ty.rs:54`):
không đụng bảng record dựng sẵn / `Value` 32 B; `Ty::HttpReq => Type::Map(Str, Error)` và
`Ty::FnHttpReqResp => Type::Error` (kiểm số đối số ở tầng chạy như `list.sort_by`/`map`).

## 3. Giới hạn an toàn (fail-closed)

| Hạng mục | Trần | Khi vượt |
|---|---|---|
| Dòng yêu cầu + toàn bộ header | **64 KiB** | đáp `431 Request Header Fields Too Large`, đóng |
| Thân yêu cầu (`Content-Length`) | **8 MiB** | đáp `413 Payload Too Large`, đóng, **không** đọc tiếp |
| Thời gian đọc header/thân | **5 000 ms** mỗi lần `read` | đáp `408 Request Timeout`, đóng (chống Slowloris) |
| Số header | **100** | `431` |
| `Content-Length` | chỉ chữ số, khớp `body.len()`; **cấm** đồng thời `Transfer-Encoding` | `400` (chống request smuggling) |
| `Transfer-Encoding: chunked` | **chưa hỗ trợ** | `501 Not Implemented`, đóng |
| Kết nối đồng thời | **1** (tuần tự, PA-A) | backlog của `listen` giữ phần còn lại; PA-B mới mở pool |

Header lạ/trùng: khoá hạ chữ thường, trùng thì nối `", "` theo RFC 9110 §5.3; header không có `:` ⇒ `400`.
`Connection: keep-alive` bị bỏ qua ở bản PA-A; **từ 0.8 xem [ADR-034](ADR-034-http-keep-alive-chunked.md)** (keep-alive + chunked thay thế các dòng §3/§4 liên quan).

## 4. Xử lý lỗi và trap

- Handler trả `HttpResp` bất kỳ (`status` ngoài `100..=599` ⇒ `500`).
- Handler **trap** (`assert`, chia 0, `VS05xx`): runtime bắt `Abort`, ghi log một dòng ra `stderr`,
  đáp `500 text/plain`, **tiếp tục** vòng lặp — một request hỏng không giết server.
- Handler trả `Err`? Không: chữ ký trả `HttpResp`; muốn báo lỗi thì đặt `status` + `body`.
- Lỗi accept tạm thời (`EINTR`) ⇒ thử lại; lỗi listener chết ⇒ trả `Err`.

## 5. Phương án

### PA-A (khuyến nghị) — tuần tự, một kết nối một lúc

Dùng lại `NetHost` (`listen/accept_timeout/read/write/close_listen`) trong `vis-host-native`; parse
trong `crates/vis-runtime/src/stdlib/dispatch/`; gọi handler qua `Host::call`. **0 dep, 0 `unsafe`**,
không đụng `Value`/`Abort`. Ước lượng **3–4 ngày** (parse + giới hạn + 12 ca + docs).

- Đúng nhu cầu webhook/healthcheck; hiệu năng đủ (mỗi kết nối vài chục µs parse).
- Đánh đổi: một client chậm giữ kết nối tới 5 s (đã có timeout) và chặn client kế tiếp.

### PA-B — pool `StealPool` + N worker

Mở nhiều kết nối song song; cần `Value`/closure `Send` hoặc đóng gói handler thành `Arc` + khoá —
`Value` chứa `Rc`, nên phải đổi sâu trong `vis-core`/worker (như `W1..W4`). **Không** làm trong sóng này;
nếu cần, ADR riêng sau khi PA-A ổn định. (Backlog của `listen` vẫn giữ kết nối chờ.)

### PA-C — chỉ tài liệu mẫu

Giữ `web/server/static/content/examples/http-server-thu-cong.vis`, không thêm API. Rẻ nhưng không đáp ứng B1 và người dùng vẫn
phải tự parse/sinh lỗi.

**Đề xuất**: **PA-A** cho `v0.5.0`; PA-B để sóng sau.

## 6. Ảnh hưởng API freeze

- `agent/API-STD.txt`: **401 → 404** (`http.serve`, `http.serve_once`; `HttpReq` là kiểu, không phải
  dòng hàm — nếu A0 muốn đếm cả kiểu thì 405); `MODULES` giữ **27**.
- `Ty`: +`HttpReq`, +`FnHttpReqResp`; `stdid_tests.rs`/`stdlib_ty.rs` cập nhật cùng commit code.
- `API-CODES` **không đổi** (400/413/431/501 là **status HTTP**, không phải mã chẩn đoán ViScript).
- Sinh lại `API-STD.txt` vẫn **chỉ Agent 0** (`VD-129`).

## 7. Kế hoạch test (đỏ-trước)

1. **E2E loopback**: `spawn http.serve_once(...)` + client `net.connect` gửi `GET /a?x=1`; assert
   method/path/query/header/body trong handler; client đọc đúng status + body; đóng sạch.
2. **Parity interp ≡ VM**: cùng chương trình, cùng stdout trên hai engine (`web/server/static/content/examples/http-server.vis`).
3. **Giới hạn**: header 64 KiB + 1 ⇒ `431`; `Content-Length: 8388609` ⇒ `413` (không đọc thân);
   thiếu dòng trống quá 5 s ⇒ `408`; `Transfer-Encoding: chunked` ⇒ `501`;
   `Content-Length` + `Transfer-Encoding` cùng lúc ⇒ `400`.
4. **Parse**: query percent-decode (`%20` ⇒ space, `+` ⇒ space), header trùng nối `", "`,
   header khoá hoa ⇒ hạ chữ thường, body UTF-8 lossy.
5. **Handler trap** ⇒ `500`, server còn sống (gọi request thứ hai vẫn `200`).
6. **Response splitting**: handler đặt `Content-Length: 999`/`Transfer-Encoding` ⇒ runtime ghi đè/bỏ.
7. **Nền thiếu**: WASI ⇒ `VS0604`; thiếu `cap[Net]` ⇒ lỗi quyền như `net.listen`.
8. **Docs**: `docs/xu-ly-http.md` §8 server; `web/server/static/content/examples/http-server.vis` + smoke 2 engine;
   `docs/thu-vien-chuan.md` bảng http.

## 8. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Request smuggling (CL+TE, TE lạ) | từ chối cả hai; chỉ nhận `Content-Length` số; test 3 ca |
| Slowloris giữ kết nối | timeout 5 s mỗi lần đọc + trần header; PA-B mới cần thêm |
| Handler trap giết server | bắt `Abort`, đáp 500, log stderr, tiếp tục |
| `Content-Length` sai do handler | runtime tự tính từ `body`, bỏ header do handler đặt |
| Người dùng tưởng có HTTPS/HTTP2 | tài liệu ghi rõ "HTTP/1.1, không TLS, một request/kết nối" |
| Tuần tự chậm với nhiều client | ghi rõ; PA-B sau; backlog vẫn nhận kết nối |

## 9. Việc Agent 2 làm ngay sau khi A0 duyệt

1. `[ST-726a]` `Ty::HttpReq`/`FnHttpReqResp` + registry + parse/limit trong dispatch + `stdid_tests`.
2. `[ST-726b]` E2E loopback + 7 ca giới hạn/trap/response-splitting + parity hai engine.
3. `[ST-726c]` `web/server/static/content/examples/http-server.vis` + `docs/xu-ly-http.md` §8 + `thu-vien-chuan`; smoke 2 engine.
4. `[ST-00]` API-STD regen (A0), QUEUE/R151, `gate --fast` + `vis-diff lech=0`.
