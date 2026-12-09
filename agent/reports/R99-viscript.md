<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R99 — Báo cáo ViScript (Sóng 165 · `explain VS0204` khớp emitter)

- **Round:** R99
- **HEAD:** `f23c02a9`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-479a..b` trên `plan/std-explain-vs0204` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

ST-315d đổi emitter `VS0204` thành "`const` cần ghi kiểu tường minh — gợi ý:
`const A: int = 1`" (literal `1` vẫn bị từ chối), nhưng sổ `books.rs` vẫn câu cũ "khi vế phải
không phải literal" ⇒ `vis explain VS0204` nói sai điều kiện. Nợ được ghi ở
`agent/JOURNAL/review-st315d.md` nhưng chưa vá.

Sóng 165 vá: message vi/en/ja của `VS0204` khớp emitter; `agent/API-CODES.txt` regen theo
`VIS_FREEZE_REGEN=1` (VD-563 nêu đích danh mục đổi, theo `VD-129`); SPEC §7.2 ghi rõ nguồn cập nhật.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `vis explain VS0204` | chứa "cần ghi kiểu tường minh", **không** còn "không phải literal" |
| `--lang en` | "explicit type annotation" |
| `--lang ja` | "型注釈" |
| `const N = 1` | `VS0204` (emitter không đổi) |
| `const N: int = 1` | `ok` |
| `api_codes_khop_code` | PASS sau regen (1 mục đổi: VS0204) |

## 3. Thay đổi

- `crates/vis-diag/src/books.rs` — message vi/en/ja của `VS0204`.
- `crates/vis-cli/tests/cli_it/explain.rs` — test 3 ngôn ngữ + cấm câu cũ.
- `agent/API-CODES.txt` — regen 1 dòng (VD-563).
- `docs/SPEC.md` — bảng §7.2 nêu ví dụ + nguồn cập nhật.
- `agent/DECISIONS.md` — `VD-563`; `QUEUE` **901**; index **552**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3; `lib_api_it` 440 (1 ignored nhóm).
- psvn `gate --fast`: **PASS** 4349/4349; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Iceman dead-code/docs audit** (chuỗi `ses_da32b737...`/`docs-recheck`): ghi nợ câu
  `explain VS0204` lỗi thời trong `review-st315d.md`; sóng này đóng nợ.
- **Security recheck**: xác nhận S159 sạch; không phát hiện mới trong S164/S165.

## 6. Việc tiếp theo

- **Sóng 166**: dọn `#[allow(dead_code)]` che item chết (`code_budget`, `loi/loi_pool`,
  `_frame_touch`, `_mode`, `_giu`); `MapIndex`/`SetIndex` trùng; `bind_pat_env` ↔ `bind_pat_bool`.
- **Backlog**: `FsGuard::list_entries` đồng nhất openat; gom `same_top_val`/`worker_tick`;
  `AsyncNet` embedder docs.
