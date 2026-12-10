<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R101 — Báo cáo ViScript (Sóng 167 · dead-code worker part 2)

- **Round:** R101
- **HEAD:** `fdfe7808`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-481a..b` trên `plan/std-dead-code-2` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Tiếp Sóng 166, xoá nhóm dead-code worker (0 tham chiếu toàn repo, di sản ADR-002/test cũ):

| Item | Vị trí |
|---|---|
| `FastChunk` | `vis-runtime/src/worker/fast.rs` |
| `WorkerCtx::locals`, `get_local`, `set_local` | `worker/ctx.rs` |
| `WorkerPool::get_env` | `worker/pool.rs` |
| `WorkerPool::spawn_cancelled` | `worker/pool.rs` |
| `WorkerPool::spawn_shared_cancelled` | `worker/pool.rs` |

Giữ nguyên `spawn_inner` (spawn/`spawn_shared_with_cancel` dùng) và `spawn_shared_with_cancel`
(đang dùng). 0 đổi hành vi.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `cargo check --workspace` | **0 warning** |
| `cargo test -p vis-runtime` | **359 PASS** |
| `cargo test -p vis-cli --test async_it` | **108 PASS** |
| `./vis-dev gate --fast` | PASS |

## 3. Thay đổi

- `crates/vis-runtime/src/worker/fast.rs` — xoá `FastChunk`.
- `crates/vis-runtime/src/worker/ctx.rs` — xoá `locals` + getter/setter.
- `crates/vis-runtime/src/worker/pool.rs` — xoá `get_env`/`spawn_cancelled`/`spawn_shared_cancelled`.
- `agent/DECISIONS.md` — `VD-565`; `QUEUE` **905**; index **554**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4349/4349; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Subq dead code** `ses_da32b7379...`: liệt kê `FastChunk`/`locals`/`get_env`/`spawn_*_cancelled`
  0 refs — sóng này xoá đúng nhóm, giữ các hàm còn dùng.
- **Iceman security recheck**: S159 sạch; không có thay đổi bảo mật trong S166–S167.

## 6. Việc tiếp theo

- **Sóng 168**: gỡ `#[allow(dead_code)]` thừa từng cái có kiểm chứng (interp set_*, loader items);
  gom `same_top_val`/`worker_tick` về runtime.
- **Backlog**: `FsGuard::list_entries` openat; `MapIndex`/`SetIndex` trùng;
  `bind_pat_env` ↔ `bind_pat_bool`; `AsyncNet` embedder docs.
