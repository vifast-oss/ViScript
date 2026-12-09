<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R95 — Báo cáo ViScript (Sóng 161 · async safety + `VS0415`)

- **Round:** R95
- **HEAD:** `7fb72e6d`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-475a..c` trên `plan/std-async-safety` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 161 vá 2 lỗ hổng API/chẩn đoán và thêm test recovery:

1. **`AsyncNet::try_new`**: S159 đổi `new -> io::Result` phá vỡ embedder (`new` là `pub`).
   Nay `try_new` trả `Result` (CLI/test dùng), `new -> Self` giữ nguyên chữ ký cũ.
2. **`VS0415` async sai chỗ**: parser nhận `async` trước `type`/`enum`/`trait`/`const`,
   lowering bỏ qua ⇒ `vis check` exit 0 im lặng. Nay lowering báo `VS0415` tại span khai báo.
3. **Parser recovery**: khóa hành vi 2 lỗi độc lập (lexer `$` → parser `@`) đúng thứ tự byte,
   không panic, không nuốt lỗi.

## 2. Kết quả A/B

| Ca | Trước | Sau |
|---|---|---|
| Embedder `AsyncNet::new(false)` | không biên dịch (trả `Result`) | biên dịch, trả `Self` như trước S159 |
| CLI `ulimit -n 4` | (S159) lỗi sạch exit 1 | giữ nguyên: `vis: không khởi tạo được mạng async: …`, exit 1 |
| `vis check` `async type A:` | exit 0, không chẩn đoán | exit 1, `VS0415 1:1` |
| `vis check` `async enum/trait/const` | exit 0 | exit 1, `VS0415 1:1` |
| `async fn f()` cấp tệp | xanh | xanh (không hồi quy) |
| `let a = 1 $\nlet b = 2 @\n` | (chưa khóa) | đúng 2 chẩn đoán: `VS0103` byte 10 → `VS0201` sau |

## 3. Thay đổi

- `async_net/conn.rs` — `try_new -> io::Result<Self>`; `new -> Self` wrapper
  (`expect("khởi tạo reactor mạng (kiểm `ulimit -n`)")`).
- `async_net/conn/tls.rs`, `run_cmd.rs`, test call sites — dùng `try_new`.
- `vis-types/src/lower/khai_bao.rs` — `build_item` báo `VS0415` cho async trên 4 loại khai báo.
- `vis-cli/tests/lang_it/trait_cli.rs` — 4 ca async sai chỗ + async fn.
- `vis-syntax/tests/syntax_it/errors.rs` — recovery 2 lỗi độc lập.
- `agent/DECISIONS.md` — `VD-559`; `QUEUE` **892**; index **548**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4345/4345; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Subq tests VS0415/VS0205** `ses_da313a7cd...`: chứng minh `VS0415` **0 emitter reachable**
  (parser chặn trait async; tyck bỏ qua trait) và `VS0205` **0 emitter** (giữ dành riêng theo
  VD-210/VD-215, không de-register vì đổi chỉ số `SYNTAX_CODES`); đề xuất lowering cho
  `async type/enum/trait/const` — đã áp dụng.
- **Async-net design** `ses_da31d08e7...`: P2 `new` là API `pub` ⇒ `try_new` giữ tương thích —
  đã áp dụng.
- **Subq dead code** `ses_da32b737d...`: P1 `field_of` thiếu nhánh `e.0` (frame/async lệch
  non-frame/VM) + trùng lặp orchestration worker — ghi backlog sóng kiến trúc.

## 6. Việc tiếp theo

- **Sóng 162 (`plan/std-field-of`)**: P1 `field_of` gọi thẳng `doc_truong` + test chéo `e.0`
  frame/async; có thể kèm test `VS0205` tài liệu hóa lý do 0 emitter.
- **Sóng 163**: fast path `map.insert` (A/B 2k/4k/8k) hoặc perf `list.unique/frequency/group_by`.
- **P2**: `FsGuard::list_entries` đồng nhất openat; gom `same_top_val`/`worker_tick` về runtime.
