<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R105 — Báo cáo ViScript (Sóng 171 · một nguồn `same_top_val`/`worker_tick`)

- **Round:** R105
- **HEAD:** `ed71c3d3`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-485a..b` trên `plan/std-worker-dedup` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Audit dead-code P1: `same_top_val` trùng nguyên văn giữa interp và VM; `worker_tick` trùng logic,
chỉ khác nguồn field (`worker_cancel/deadline` vs `worker.task_cancel/task_deadline`).

Sóng 171 gom về một nguồn:

1. `vis_runtime::value_ops::same_top_val` — `Chan` so danh tính (`Rc`/`Arc`), còn lại `eq_value`.
2. `vis_runtime::worker::worker_tick` (`#[inline]`) — `steps & 1023`, ưu tiên deadline rồi cờ,
   trap `RT` "tác vụ bị huỷ".
3. Interp/VM chỉ còn lớp mỏng gọi helper; xoá 2 bản `same_top_val` + 2 thân `worker_tick`.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `worker_tick` bước lẻ | `None` (chưa tới mốc 1024) |
| bước 1024 + cờ true | `Trap` "tác vụ bị huỷ" |
| deadline quá khứ | `Trap` dù không có cờ |
| cờ false / `None` | `None` |
| `vis-runtime`/`vis-interp`/`vis-vm` unit | PASS |
| `async_it` | 108 PASS |
| `cargo check --workspace` | 0 warning |

## 3. Thay đổi

- `crates/vis-runtime/src/value_ops.rs` — `same_top_val`.
- `crates/vis-runtime/src/worker/orchestrate.rs` — `worker_tick` + unit test `s171_tests`.
- `crates/vis-interp/src/interp/worker.rs`, `crates/vis-vm/src/vm/worker.rs` — lớp mỏng.
- `agent/DECISIONS.md` — `VD-569`; `QUEUE` **913**; index **558**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4350/4350; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Subq** `ses_da286937d...`: xác nhận `same_top_val` trùng nguyên văn; `worker_tick` chỉ khác
  nguồn field; đề xuất `#[inline]` cho hot path — đã áp dụng.
- **Iceman** `ses_da286937b...`: thiết kế `HashIndex` cho S172 (giữ `MapIndex`/`SetIndex` API,
  `get_str` cần accessor bucket) — dùng ở sóng sau.

## 6. Việc tiếp theo

- **Sóng 172**: `HashIndex` dùng chung cho `MapIndex`/`SetIndex` (giữ nguyên ngữ nghĩa
  oldest-match, `co`/`co_cap`, `Clone` memcpy chỉ mục).
- **Sóng 173**: `bind_pat_env` ↔ `bind_pat_bool`; đọc kết quả fuzz mutate cao điểm.
