<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R100 — Báo cáo ViScript (Sóng 166 · dọn dead-code đã audit)

- **Round:** R100
- **HEAD:** `b7ae17fb`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-480a..b` trên `plan/std-dead-code` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Audit dead-code (subq) chỉ ra 5 item 0 tham chiếu toàn repo nhưng bị `#[allow(dead_code)]` hoặc
tên `_` che. Sóng 166 xoá cả 5:

| Item | Vị trí | Ghi chú |
|---|---|---|
| `code_budget` | `vis-vm/src/vm/worker.rs` | chỉ trả `RUNTIME_CODES[9]` — magic index |
| `_frame_touch` | `vis-vm/src/vm_frame.rs` | chỉ đọc `f.pc` để "giữ" `Frame` |
| `_giu` | `vis-types/src/tyck/expr/mod.rs` | giữ `HPat`/`HStmt` khỏi import thừa |
| `_mode` | `vis-cli/src/vistest.rs` | giữ `Mode` |
| `nap_co_phi` | `vis-loader/src/cache.rs` | bản cũ **bỏ qua** `source_hash`; bản dùng thật `nap_co_phi_kiem` |

Bỏ `HPat` khỏi import `tyck/expr/mod.rs`. 0 đổi hành vi (không item nào được gọi).

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `cargo check --workspace` | **0 warning** |
| `cargo test -p vis-vm -p vis-types -p vis-loader` | PASS |
| `vis test` vistest (`cli_it`) | 39 PASS |
| `./vis-dev gate --fast` | PASS |

## 3. Thay đổi

- `crates/vis-vm/src/vm/worker.rs` — xoá `code_budget`.
- `crates/vis-vm/src/vm_frame.rs` — xoá `_frame_touch`.
- `crates/vis-types/src/tyck/expr/mod.rs` — xoá `_giu`, bỏ `HPat`.
- `crates/vis-cli/src/vistest.rs` — xoá `_mode`.
- `crates/vis-loader/src/cache.rs` — xoá `nap_co_phi`.
- `agent/DECISIONS.md` — `VD-564`; `QUEUE` **903**; index **553**.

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

- **Subq dead code** `ses_da32b7379...`: liệt kê đúng 5 item trên + các nhóm P2/P3 khác.
  Sóng này chỉ lấy nhóm **0 tham chiếu, xoá không đổi hành vi**; phần `allow(dead_code)` còn lại
  cần kiểm từng cái (`#[cfg(test)]`/feature) nên để sóng sau.

## 6. Việc tiếp theo

- **Sóng 167**: `FsGuard::list_entries` đồng nhất đường openat; `AsyncNet` embedder docs;
  gỡ `#[allow(dead_code)]` thừa từng cái có kiểm chứng.
- **Sóng 168**: gom `same_top_val`/`worker_tick`, `MapIndex`/`SetIndex`,
  `bind_pat_env` ↔ `bind_pat_bool`.
