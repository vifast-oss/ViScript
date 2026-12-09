<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R53 — Báo cáo ViScript (Sóng 119 · `std.http` v2)

- **Round:** R53
- **HEAD:** `a6d0f9b5`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-433a..b` trên `plan/std-http-v2` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 119 mở rộng `std.http` từ GET/HEAD thành client thực dụng: `HttpResp`
(`{status, headers, body}`), `get_resp`, `request`, `post`, `post_json`, `put`,
`patch`, `delete` + hai hàm timeout tường minh. Tất cả trả `Result[HttpResp, Error]`,
`Ok` cho **mọi** mã HTTP (3xx/4xx/5xx vẫn đọc được), chỉ `Err` khi mạng/URL/timeout/cap.
Khác `http.get`, API mới **không tự theo redirect** — an toàn cho method có thân; người
gọi đọc `Location` và quyết định. API-STD 218 → **227 hàm**.

## 2. Kết quả A/B

Không đo hiệu năng (thêm API + type alias, không chạm FastOp/VM/VBC1). `vis-diff 100k
lech=0` xác nhận hai engine vẫn tương đương; 7 ca E2E mock TCP so interp ≡ VM từng byte.

## 3. Thay đổi

- **`vis-http`**:
  - `request::yeu_cau_http_than`: request HTTP/1.1 có thân, `Content-Length` theo **byte**,
    `Accept-Encoding: gzip`, header người dùng; `kiem_header_nguoi_dung` chặn CR/LF/tên
    không token, bỏ header khung (`Host`/`Content-Length`/`Connection`/`Transfer-Encoding`).
  - `client::http_request` + `PhanHoiHttp`: H1 sync, pool/retry idempotent, trả
    `status/headers/body`; body request ≤ 8 MiB; response vẫn cap 8 MiB + chống zip-bomb.
- **`std.*`**: 9 hàm mới; `Ty::HttpResp`/`Ty::ResultHttpRespErr` (biểu diễn dưới là
  `map[str, {error}]`, không thêm `RecId`); dispatch `fs_net` route + response map.
- **Async**: method mới trả `Err(Error)` "không fallback blocking" (state machine hiện
  chỉ GET/HEAD); `http.get/head` async giữ nguyên.
- **Test**: unit builder (Content-Length 10 byte UTF-8, chặn header xấu, bỏ `Host` người
  dùng); 7 ca E2E mock TCP (POST body/header, post_json Content-Type, 404 `Ok`, PUT/PATCH/
  DELETE, chunked, không theo 302, header injection bị chặn **trước khi nối**); host_parity
  phủ 78 hàm host.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS** (gồm `fuzz_mutate`, `worker_leak_it`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 67,4 s).
- `./bin/vis-targets --wasm`: **PASS** (WASI conformance 400×2, 0 hỏng).
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS lượt 3** (exit 0). Hai lượt trước đỏ vì
  `host_parity` còn khoá 69 hàm host trong khi HTTP v2 thêm 9; đã cập nhật 78 + call harness.

## 5. Ghi chú

- Header response vào `Value::map` là **last-wins**: header trùng tên (ngoài `Set-Cookie`)
  chỉ còn một giá trị — giới hạn có ghi, không phải bug im lặng.
- `http.request` không tự redirect; 301/302/307/308 trả nguyên status + `Location`.
  `http.get` cũ vẫn theo redirect GET tối đa 5 như trước.
- Body response là UTF-8 **lossy** (API bytes để sóng sau); request body là `str` UTF-8.
- Async POST/PUT/PATCH/DELETE trả `Err` rõ, không block frame.

## 6. Việc tiếp theo

- **Sóng 120 `plan/std-rand`**: `std.rand` 8 hàm (`seeded/int/float/bool/bytes/uuid/
  choice/shuffle`) qua `RandHost` Xoshiro256**, seed cố định cho parity; PRNG **không
  phải CSPRNG**.
- Sau đó: `std.proc`/`read_stdin`/`time.sleep_ms`, rồi cân nhắc mốc **`v0.2.0`**.
