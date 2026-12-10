<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R103 — Báo cáo ViScript (Sóng 169 · `VS0415` mở rộng vị trí async)

- **Round:** R103
- **HEAD:** `96ee5c7c`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-483a..b` trên `plan/std-async-place` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

S161 mở `VS0415` cho `async` trên `type`/`enum`/`trait`/`const` tại lowering. Parser vẫn nhận
`async` trước **mọi** item rồi báo `VS0201` chung cho `use`/`impl`/`extern` — lệch SPEC
§"async sai chỗ" (mọi `async` không phải `fn` cấp tệp/`impl`/`cmd` ⇒ `VS0415`).

Sóng 169: `parse/khai_bao.rs::item` ghi `co_async`; gặp modifier trước item không thuộc
`fn/cmd/type/enum/trait/const` ⇒ trả `VS0415` tại token item. `pub` đơn thuần vẫn `VS0201`.

## 2. Kiểm chứng

| Ca | Trước | Sau |
|---|---|---|
| `async use std.fs` | `VS0201` (cú pháp chung) | `VS0415 1:7`, exit 1 |
| `async impl P:` | `VS0201` | `VS0415 1:7`, exit 1 |
| `async type/enum/trait/const` (S161) | `VS0415` | `VS0415` (không hồi quy) |
| `async fn` cấp tệp | xanh | xanh |

## 3. Thay đổi

- `crates/vis-syntax/src/parse/khai_bao.rs` — `co_async` + nhánh `VS0415`.
- `crates/vis-cli/tests/lang_it/trait_cli.rs` — +2 ca (`use`, `impl`).
- `agent/DECISIONS.md` — `VD-567`; `QUEUE` **909**; index **556**.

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

- **Subq tests `VS0415`** `ses_da313a7cd...`: chứng minh `VS0415` 0 emitter reachable trước S161;
  S161 mở cho 4 loại khai báo, S169 mở nốt `use`/`impl`/`extern` theo SPEC.
- **Iceman security recheck**: S159 sạch; parser change không chạm quyền/host.

## 6. Việc tiếp theo

- **Cao điểm 08:00–11:00 ICT**: chỉ 0-LLM (`vis-diff` 5×100k, WASI, fuzz verify/mutate 2h);
  đọc `run.log` + `sha256` khi xong.
- **Sóng 170 (thấp điểm kế tiếp)**: `FsGuard::list_entries` openat; gom `same_top_val`/`worker_tick`;
  `MapIndex`/`SetIndex`; `bind_pat_env` ↔ `bind_pat_bool`.
