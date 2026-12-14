<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R168: Async v2 phase B/C — `scope:`, `spawn d.m()`, HTTP/2 async thân, `spawn` closure

- **Round:** R168 (nối R167)
- **HEAD nền:** `4897b356` (`[ST-844c]`) trên nhánh `plan/async-v2-phase-b`; nền `c8543911` (`[ST-00]` `VD-877`), `main` = `3dc4e745`
- **Ngày:** 2026-12-14
- **Trạng thái:** `ST-843b`/`ST-844b`/`ST-844c`/`ST-845b` **DONE** (core); `ST-844` **REVIEW** vì nợ tách `ST-844b2`/`ST-844c2`; chờ chủ dự án duyệt trước tag `v0.6.0`

## 1. Kết quả theo lát

| Task | Trạng thái | Nội dung chính |
|---|---|---|
| `ST-845b` | **DONE** | `spawn d.m()` trên `dyn Trait`: tyck `Spawn` đi qua `kiem_call` cho `Field` (chặn `--tên` `VS0412`, method sync báo "phương thức"); codegen `$spawn_dyn(recv, "method", args…)` (0 opcode); `Host::spawn_dyn_method` default + interp (Off/Local/Parallel) + VM (`dyn_methods`/`dyn_async`); frame work `SpawnDyn`/`ApplySpawnDyn` |
| `ST-843b` | **DONE** | `AsyncHttpEnv::h2_send`/`FrameReactorBackend::h2_send`/`H2Core::gui` nhận `body`; `send_request(..., body.is_empty())` + DATA + `end_stream`, lỗi `send_data` ⇒ `RST_STREAM` trước khi ghi sổ stream; header người dùng + `content-length` (lọc `host/connection/transfer-encoding`); sync truyền `&[]` nên HTTP/1.1 không đổi |
| `ST-844b` | **DONE** | `Scheduler.scopes`/`scope_stack` (owner = `frame.current` hoặc 0), ghi con **tập trung** ở `tao`; builtin nội bộ `$scope_enter`/`$scope_exit`/`$scope_abort_one`; interp recursive + frame (`Work::ScopeEnter/Exit`, `CallFrame.scopes`, `LoopState.scope_base`, `DoReturn/DoBreak/DoContinue`); VM `scope_depth` + `Frame.scope_base` + `Return/Try`; cascade `frame_cancel_one` |
| `ST-844c` | **DONE** (core) | `Task.ham: Option<Value>` (`than = u32::MAX`) + `Scheduler::spawn_fn`; `$spawnfn(callee, args…)`; `Host::worker_parallel()` chặn `--workers > 1` ⇒ `VS0508` (interp+VM, frame+phẳng); thực thi `Host::call`, `IFrame::new_than` (frame interp), `task_th_ham` + `prepare_closure_env` (frame VM); tyck callee `Type::Fn` ⇒ `Task[ret]`, chặn `--tên` |
| `ST-844` | **REVIEW** | Phase A/B/C core đã xanh; nợ `ST-844b2` (`--workers > 1` với `scope`), `ST-844c2` (kiểm tĩnh capture chỉ đọc, lambda inline, `--tên` cho closure) |
| `ST-844b2` | **READY** | Mới mở: scope + worker pool (gỡ `exec.pending`, tránh `ap_dung_outcome` đè `Huy`), cascade/transitive cho thân worker |
| `ST-844c2` | **READY** | Mới mở: post-pass tyck "ghi capture của `spawn`" `VS0413`, lambda inline `spawn (fn…)(…)`, `--tên` closure |

## 2. Test & cổng

- `./vis-dev gate --fast`: **PASS** (fmt, clippy, R1..R11, L0, build, doc-examples, web-lessons 145/145).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** (`DIFF tong=100000 ... lech=0 giay=78.0`; seed `3523158054`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `./bin/vis-web-build --apply`: **PASS** (5 ngữ × 108 khóa; wasm gzip 1.714.732 B trong ngân sách 2.097.152 B).
- Test đích:
  - `trait_cli::spawn_dyn_method_*` 2/2 (parity `spawn d.m()` interp ≡ VM; method sync `VS0412`).
  - `trait_cli::scope_*` 2/2 (join theo thứ tự tạo; `return`/`break` huỷ anh em; giá trị khối; trap `VS0506`).
  - `st844c_spawn_closure` 3/3 (Local + frame parity; `--workers 2/4` ⇒ `VS0508` hai engine; closure task là con `scope:`).
  - `vd284_spawn_method` 12/12 (không hồi quy spawn method tĩnh/`self`/worker).
  - `vis-http` unit POST h2 (ST-843b): body + `content-length` + header người dùng.
  - `http2_it`: EchoThan server đọc DATA 3 B và 200 KiB (qua flow-control), production `http.request` parity interp ≡ VM.
- `./bin/vis-targets --wasm`: **PASS** — WASI sem **390/390**, suite 30/30, conformance 404×2. 

## 3. Bất biến

0 `unsafe`; 0 dep Cargo mới; `size_of::<Value>() == 32`; `VBC1 VERSION = 2`; `API-CODES = 57`;
`API-STD = 420/27` (không thêm `std.*`); `R8 = 37/40` (test mới nằm trong thư mục con
`async_api_it/`, `lang_it/`); R1-mềm còn **1** tệp >1.000 dòng: `fast_exec.rs` **1127** (đã hạ
trần 1130 → 1127, thân hàm chuyển sang `fast_ops::push_frame_goi`).

## 4. Nợ mở / việc chờ duyệt

- `ST-844b2`: `scope:` với `--workers > 1` (gỡ `exec.pending` khi huỷ, tránh outcome đè `Huy`,
  cascade scope trong thân worker). Hiện scope đúng ở W=1/Off/Local.
- `ST-844c2`: kiểm tĩnh "ghi vào capture của `spawn`" (`VS0413`), lambda inline, `--tên` cho
  closure. Runtime đã cách ly bằng snapshot nên ghi trong task **không** xuyên ra ngoài.
- Graceful shutdown `SIGINT`/`SIGTERM` cho `http.serve` vẫn là nợ `ADR-020` (0 unsafe/0 dep).
- **Không tạo tag `v0.6.0`** và không mở Pha 4 trước xác nhận của chủ dự án.

## 5. Log

- `/home/ps/vislogs/st842-845/` (log phase A cũ).
- Gate/vis-diff/Web của sóng B/C: log hiện trường phiên Agent 0 (gate lặp sau từng lát;
  lần cuối PASS tại HEAD `4897b356`), `VIS_DIFF_N=100000` lệch 0.
- WASI smoke (`./bin/vis-targets --wasm`) tại HEAD `4897b356`: **PASS** — `vis-wasm-sem` 390/390,
  `vis-wasm-suite` 30 ca 0 hỏng, `vis-wasm-conformance` 404×2 0 hỏng; x86_64-apple-darwin cross-build PASS.

## 6. Kết luận & chờ duyệt

Async v2 đã đóng **phase B và phase C (core)**: `scope:` join/huỷ đúng ở W=1/Off/Local,
`spawn d.m()` trên `dyn Trait`, HTTP/2 async có thân request, và `spawn <closure>` với
`VS0508` khi `--workers > 1`. Toàn bộ có test parity interp ≡ VM và không đổi `VBC1`,
`Value` 32 B, `API-STD`, `API-CODES`. `ST-844` giữ **REVIEW** vì hai nợ đã tách hàng
(`ST-844b2`, `ST-844c2`); **không tag `v0.6.0`**, không mở Pha 4 cho tới khi chủ dự án duyệt.
