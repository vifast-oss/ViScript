<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R96 — Báo cáo ViScript (Sóng 162 · `list.unique/frequency/group_by` O(n))

- **Round:** R96
- **HEAD:** `e206eb3e`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-476a..b` trên `plan/std-list-group-perf` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 162 vá P1 hiệu năng của ba hàm thống kê danh sách:

1. **`list.unique`**: tập "đã thấy" là `VisMap` (băm) thay quét `Vec` kết quả tuyến tính.
   `insert(k, Unit)` trả `None` ⇔ khoá mới; giữ thứ tự xuất hiện đầu, `NaN` vẫn là entry mới
   (không bằng chính nó), khoá phức tạp rơi về quét tuyến tính bên trong `VisMap`.
2. **`list.frequency`**: `VisMap` ánh xạ khoá → vị trí trong `Vec<(Value, i64)>` ⇒ một tra cứu
   mỗi phần tử; giữ thứ tự và ngữ nghĩa `NaN`.
3. **`list.group_by`**: khoá là `str` ⇒ `HashMap<String, usize>`; `Vec` giữ thứ tự xuất hiện đầu.

## 2. Kết quả A/B (20k phần tử, 10k giá trị; debug, min-of-3)

| Đường | Trước | Sau | Tăng |
|---|---:|---:|---:|
| `unique`+`frequency` interp | 1,25 s | **0,08 s** | ~15× |
| `unique`+`frequency` VM | 1,19 s | **0,03 s** | ~40× |
| `group_by` 20k/1000 khoá interp | — (O(n·k)) | 0,14 s | — |
| `group_by` 20k/1000 khoá VM | — | 0,05 s | — |

## 3. Ngữ nghĩa được khóa

| Ca | Kết quả |
|---|---|
| `unique([nan, nan, 1.0, nan])` | `4` (mỗi `NaN` là entry mới) |
| `unique([[1],[1],[2]])` | `[[1], [2]]` (so cấu trúc) |
| `unique([1.0,1.0,2.0,2.0])` | `[1, 2]` |
| `frequency([3,1,3,2])` | `{3: 2, 1: 1, 2: 1}` (thứ tự xuất hiện đầu) |
| `group_by(["b","a","b","c","a","b"])` | `{"b": [...], "a": [...], "c": [...]}` |
| 5000 phần tử (`i % 1000`) | `unique` 1000, `frequency` 1000, interp ≡ VM |

## 4. Thay đổi

- `crates/vis-runtime/src/stdlib/dispatch/list.rs` — 3 nhánh dùng chỉ mục băm.
- `crates/vis-runtime/src/stdlib.rs` — bỏ import `eq` không còn dùng.
- `crates/vis-cli/tests/stdlib_it/list_analytics.rs` — +1 ca 5000 phần tử + biên.
- `agent/DECISIONS.md` — `VD-560`; `QUEUE` **894**; index **549**.

## 5. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4346/4346; smoke **48/48**.

## 6. Kiểm chứng subagent (`VD-511`)

- **Subq fastpath `map.insert`** `ses_da313a7ce...` (trả trong sóng): chỉ ra **A1** `method.rs:43`
  clone `recv`/`args` vô hiệu `tach_dich` của VM; **A2** `CallBuiltin` không tách ô đích;
  **A3** interp cần cờ "gán một lần". Baseline 2k/4k/8k = 78/274/1076 ms interp,
  86/329/1274 ms VM ⇒ sóng 163.
- **Subq dead code** `ses_da32b7379...`: P1 `field_of` thiếu nhánh số của enum; trùng lặp
  orchestration worker — backlog sóng kiến trúc.

## 7. Việc tiếp theo

- **Sóng 163 (`plan/std-map-insert-fastpath`)**: áp **A1+A2** (VM) + **A3** (interp) theo thiết kế
  `map-insert-fastpath.md`; A/B 2k/4k/8k, mục tiêu ≥10×, test alias/`k`/`v` alias receiver.
- **Sóng 164**: P1 `field_of` gọi thẳng `doc_truong`; docs `VS0204`/mã ngoài sổ.
