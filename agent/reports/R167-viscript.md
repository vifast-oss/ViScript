<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R167: Pha 3 mới Async v2 — phase A (`ST-842..845`)

- **Round:** R167 (nối R166)
- **HEAD nền:** `e64789fe` (`[ST-00]` nghiệm thu, nền `9a268971` `[ST-842..845]`) trên nhánh `plan/phase3-async-v2`, nền `b2d248d2` (`[ST-00]` mở `VD-875`)
- **Ngày:** 2026-12-14
- **Trạng thái:** `ST-842`/`ST-843`/`ST-845` **DONE**; `ST-844` **REVIEW** (phase A xong, `ST-844b/c` chưa làm); chờ chủ dự án duyệt trước tag `v0.6.0`

## 1. Kết quả theo lát

| Task | Trạng thái | Nội dung chính |
|---|---|---|
| `ST-842` | **DONE** | `http.resp_bytes(status, headers, body: bytes)` + `StdId::HttpRespBytes`; `NetHost::thu_accept/thu_doc/thu_ghi`; `http.serve` event loop một luồng `MAX_CONN=64`, hạn 5 s header/5 s thân/30 s ghi, handler tuần tự; `web/server/main.vis` trả ảnh/font/wasm byte gốc (bỏ base64); `API-STD 419→420` |
| `ST-843` | **DONE** | `HinhDang::DayDu` + `http_request_async` cho `get_resp/request/post/post_json/put/patch/delete`; validate/header/thân khớp sync, không redirect, trả map mọi mã; `frame_reactor_sleep` timer hợp tác; `time.sleep_ms` trong frame `Ok`, không chặn task khác |
| `ST-844` | **REVIEW** | Phase A: `t.cancel()` idempotent (Moi/Pending, dọn waiter/timer/ready), `t.await_timeout(ms)` giữ hạn gốc (0 thăm dò, >0 chỉ frame), `task_all` giữ thứ tự/fail-fast/rỗng, `task_race` first-wins không huỷ loser, named args cho `async fn` + `spawn` (interp materialize, VM codegen reorder). Phase B `scope:` = `ST-844b`, phase C `spawn` closure = `ST-844c` |
| `ST-845` | **DONE** | Parser `trait_item` ăn `async`; `TraitMethodSig.is_async`; bỏ `VS0415` cho `TraitMethod`; lệch async trait↔impl `VS0412`; interp `call_dyn_method` tạo `Task`; VM hậu tố `$async` trong `Func.name` + bảng `dyn_async`, `VBC1 = 2` không đổi; `async trait T:` vẫn `VS0415`; cache label mới |

## 2. Test & cổng

- `./vis-dev gate --fast`: **PASS** (fmt, clippy, R1..R11, L0, build, doc-examples, web-lessons 145/145).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** (100.000 ca; 5.389 lỗi tĩnh, 94.611 chạy; 77,8 s).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `./bin/vis-targets --wasm`: WASI sem **390/390**, suite 30/30, conformance 404×2.
- `./bin/vis-web-build --apply`: **PASS** (5 ngữ × 108 khóa; wasm gzip trong ngân sách).
- `worker_leak_it stress_dai_5x10k`: **PASS** (50.000 task, 9,45 s, thread 2→2, RSS hwm 28.560 KB).
- Test đích: `net_pkg_it::http_server` 7/7; `net_pkg_it::st843_async_http` 2/2; `trait_cli` 16/16; `dyn_v20` 31/31; `builtin::task` 4/4; `vis-http` 21/21.

## 3. Bất biến

0 `unsafe`; 0 dep Cargo mới; `size_of::<Value>() == 32`; `VBC1 VERSION = 2`; `API-CODES = 57`;
`R8 = 37/40` (test mới nằm trong aggregator/thư mục con); R1-mềm còn **1** tệp >1.000 dòng
(`crates/vis-vm/src/vm/fast_exec.rs` 1130; `vis-http/src/async_http.rs` đã tách còn 927);
`API-STD = 420/27` (regen trong commit `[ST-00]`).

## 4. Nợ mở / việc chờ duyệt

- `ST-844b` (`scope:`), `ST-844c` (`spawn` closure + `VS0508`), `ST-845b` (`spawn d.m()`),
  `ST-843b` (HTTP/2 async có thân).
- Graceful shutdown `SIGINT`/`SIGTERM` cho `http.serve` vẫn không khả thi dưới 0 unsafe/0 dep —
  dùng `http.serve_once` trong test, ghi nợ ở `ADR-020`.
- **Không tạo tag `v0.6.0`** và không mở Pha 4 trước xác nhận của chủ dự án.

## 5. Log

`/home/ps/vislogs/st842-845/` (`gate-fast-final.log`, `vis-diff-100k.log`, baseline).

## 6. Kết luận & chờ duyệt

Phase A của Async v2 đã xanh cổng máy: HTTP server sản xuất, HTTP async đủ method + timer,
task API cơ bản và `async trait` đều có test interp ≡ VM. `ST-844` giữ **REVIEW** vì phase B
`scope:` và phase C `spawn` closure chưa làm; các nợ còn lại đã thành hàng QUEUE riêng.
**Không tag `v0.6.0`** và không mở Pha 4 cho tới khi chủ dự án duyệt.
