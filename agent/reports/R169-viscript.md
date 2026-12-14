<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R169: Async v2 phase B2/C2 — `scope:` + `--workers > 1`, async closure đầy đủ

- **Round:** R169 (nối R168)
- **HEAD nền:** `eea9c310` (`[ST-844c2]`); `[ST-00]` chốt SPEC/QUEUE tại `630d2a0a`; nhánh `plan/async-v2-c2-b2`
- **Ngày:** 2026-12-14
- **Trạng thái:** `ST-844b2`/`ST-844c2` **DONE**, `ST-844` **DONE** (phase A/B/C đầy đủ); chờ chủ dự án duyệt trước tag `v0.6.0`

## 1. Kết quả theo lát

| Task | Trạng thái | Nội dung chính |
|---|---|---|
| `ST-844b2` | **DONE** | `Scheduler.scope_huy` đánh dấu task do `scope:` huỷ; `ap_dung_huy` flush output, `cancelled=false`, `kq=None` nên final join **không** surface `VS0506`; `flush_jobs` bỏ job `Huy` chưa gửi; `frame_final_join`/`final_join` chỉ surface lỗi ngoài scope. `Frame.scope_base` của lời gọi lồng giữ scope caller (`Th::goi_ham_bytecode*`) — sửa `scope:` trong thân task worker. Interp frame dispatch `Value::Task` cho `t.cancel()` |
| `ST-844c2` | **DONE** | `capture_tinh` báo `VS0413` khi thân `spawn <closure>` ghi vào biến không khai trong closure (quét cả `spawn f(…)` lẫn lambda inline; biến khai trong closure/for/if-let vẫn gán được). `vis_hir::lambda_params` (`gom`/`xep_tham_so`) dùng chung tyck/codegen/interp: parser mở `spawn (fn…)(…)`, `--tên` closure xếp theo tham số khai báo, sai/thiếu/thừa/trùng ⇒ `VS0412` tĩnh. Closure spawn trong thân task worker chạy W=1/2/4 (không `VS0508` vì cục bộ task) |
| `ST-844` | **DONE** | Phase A (`cancel`/`await_timeout`/`task_all`/`task_race`/named async) + B (`scope:`) + C (`spawn` closure) đầy đủ; `VD-880` đóng |
| `ST-844b`/`ST-844c` | **DONE** | Giữ nguyên từ R168, không hồi quy |

## 2. Test & cổng

- `./vis-dev gate --fast`: **PASS** tại `eea9c310`/`630d2a0a` (fmt, clippy, R1..R11, L0, build, doc-examples, web-lessons 145/145).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=79.0 toc_do=1265/s seed=3523158054`.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- WASI smoke: `bin/vis-wasm-sem --build` **390/390** (coverage 100%); `bin/vis-wasm-suite --build --runtime node` **30/30**; `bin/vis-wasm-conformance` **404 ca × 2 engine, 0 hỏng**.
- `bin/vis-web-build --apply`: **PASS** (wasm gzip-9 1.737.190 B trong ngân sách 2.097.152 B; 5 ngữ × 108 khóa; link/nội bộ sạch).
- Test đích:
  - `st844b2_scope_worker` 4/4: join W=2/4, `return`/`break`/`cancel` không lỗi final join, con trap vẫn `VS0506`, `scope:` trong thân worker; parity interp ≡ VM.
  - `st844c2_spawn_closure_ten` 2/2: lambda inline + `--tên` closure parity phẳng/frame; closure trong task worker W=1/2/4.
  - `trait_cli::spawn_closure_capture_chi_doc_vs0413` + `spawn_closure_ten_va_lambda_inline`: `VS0413`/`VS0412` tĩnh và chạy đúng interp ≡ VM.
  - Giữ `vm_p4b_cancel_worker_qua_trigger_frame` (cancel qua trigger frame vẫn exit 1).

## 3. Bất biến

0 `unsafe`; 0 dep Cargo mới; `size_of::<Value>() == 32`; `VBC1 VERSION = 2`; `API-CODES = 57`;
`API-STD = 420/27` (không thêm `std.*`); `R8 = 37/40` (test mới nằm trong `async_api_it/`,
`lang_it/`); R1-mềm còn **1** tệp >1.000 dòng: `fast_exec.rs` **1127**.

## 4. Nợ mở / việc chờ duyệt

- Graceful shutdown `SIGINT`/`SIGTERM` cho `http.serve` vẫn là nợ `ADR-020` (0 unsafe/0 dep).
- `task_race` không huỷ loser (giữ phase A; muốn race-and-cancel phải ADR mới).
- **Không tạo tag `v0.6.0`** và không mở Pha 4 trước xác nhận của chủ dự án.
- Không dùng subagent trong sóng B2/C2: phiên chính làm trực tiếp vì lát sửa nhỏ, đã có thiết kế chốt từ `VD-879` và test parity interp ≡ VM; cổng máy thay cho đối chiếu cặp.

## 5. Log

- `[ST-844b2]` `b50faef7`; `[ST-844c2]` `eea9c310`; `[ST-00]` `630d2a0a` (SPEC/QUEUE/ADR-022).
- Gate/vis-diff/WASI/web log hiện trường phiên Agent 0 ngày 2026-12-14 (xem mục 2).
- Test đích chạy lại sau mỗi lát: `cargo test -p vis-conformance --test lib_api_it st844`, `cargo test -p vis-cli --test lang_it spawn_closure`.

## 6. Kết luận & chờ duyệt

Async v2 đã đóng **phase B2 và C2**: `scope:` đúng với `--workers > 1`, `spawn` closure đầy đủ
(capture tĩnh chỉ đọc, lambda inline, `--tên`, closure trong task worker). Toàn bộ có test parity
interp ≡ VM, không đổi `VBC1`, `Value` 32 B, `API-STD`, `API-CODES`. `ST-844` chốt **DONE**;
**không tag `v0.6.0`**, không mở Pha 4 cho tới khi chủ dự án duyệt.
