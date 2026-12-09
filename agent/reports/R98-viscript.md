<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R98 — Báo cáo ViScript (Sóng 164 · một nguồn đọc trường frame/async)

- **Round:** R98
- **HEAD:** `0334dd9e`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-478a..b` trên `plan/std-field-of` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

`frame::helper::field_of` là bản chép tay của `Interp::field_of`/VM, nhưng **thiếu** nhánh đọc
đối số enum (`e.0`, `name.parse::<usize>()`) và tối ưu `Rc::try_unwrap` của bản chung. Đường
frame/async vì thế lệch non-frame/VM ở biên (audit dead-code P1; cú pháp `e.0` hiện chưa mở nên
lỗi là tiềm ẩn, không tái lập từ nguồn).

Sóng 164 hợp nhất: `field_of` gọi thẳng `crate::gan::doc_truong` — **một nguồn** duy nhất cho
interp thường, frame/async và VM; 0 đổi chữ ký/ngữ nghĩa đường reachable.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `doc_truong(E.A(7,"x"), "0")` | `7` |
| `doc_truong(E.A(7,"x"), "1")` | `"x"` |
| `doc_truong(E.A(7,"x"), "2")` | lỗi `không có đối số thứ 2` |
| atom `E` + `doc_truong("B")` | `Value::Enum` (atom mới) |
| atom `E` + `truong("0")` | lỗi (atom không có đối số) |
| `async_it` (108 ca) | PASS — frame/async không hồi quy |
| `cargo check -p vis-interp` | 0 warning |

## 3. Thay đổi

- `crates/vis-interp/src/frame/helper.rs` — `field_of` gọi `crate::gan::doc_truong`.
- `crates/vis-runtime/src/value_ops.rs` — unit test `s164_tests` (đối số enum/atom/ngoài phạm vi).
- `agent/DECISIONS.md` — `VD-562`; `QUEUE` **899**; index **551**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3; `async_it` 108.
- psvn `gate --fast`: **PASS** 4348/4348; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Subq dead code** `ses_da32b7379...`: chỉ ra `frame/helper.rs:158` thiếu nhánh `e.0` +
  `Rc::try_unwrap` so với `doc_truong`; đề xuất gọi thẳng `crate::gan::doc_truong` — đã áp dụng.
- **Iceman security recheck**: xác nhận S159 sạch (không bypass fs/async_net).

## 6. Việc tiếp theo

- **Sóng 165**: docs drift `VS0204` (SPEC vs `API-CODES`), `AsyncNet` embedder docs;
  `FsGuard::list_entries`; gom trùng lặp `same_top_val`/`worker_tick`.
- **Backlog P2**: `#[allow(dead_code)]` che item chết thật; `MapIndex`/`SetIndex` trùng;
  `bind_pat_env` ↔ `bind_pat_bool` trùng.
