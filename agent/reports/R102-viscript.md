<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R102 — Báo cáo ViScript (Sóng 168 · gỡ `allow(dead_code)` thừa)

- **Round:** R102
- **HEAD:** `fd268c37`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-482a..b` trên `plan/std-allow-cleanup` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Audit dead-code chỉ ra nhiều `#[allow(dead_code)]` **lỗi thời** (item đã dùng) và vài item
0 tham chiếu còn lại. Sóng 168:

1. `vis-interp/src/interp.rs`: bỏ `allow` ở field `symbols` (dùng `self.symbols.name_of/kind_of`)
   và 7 `set_*` host (dùng trong `lib.rs::run_with_*`).
2. `vis-lsp/src/protocol/vi_tri.rs`: bỏ `allow` `byte_tu_vi_tri` (dùng ở `server/run.rs`).
3. `vis-runtime/src/worker/steal.rs`: `push_many_balanced` → `#[cfg(test)]` (chỉ unit test dùng).
4. `vis-loader/src/modules/kieu.rs`: xoá `Loaded::tong_byte` (0 refs); **giữ** `tep_chinh`
   (native 0 refs nhưng `vis-host-wasm/src/runner.rs` dùng — `vis-targets --wasm` bắt trong cổng đầu).
5. `vis-loader/src/semver.rs`: xoá `LY_DO_PRERELEASE` (0 refs).

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `cargo check --workspace` | **0 warning** |
| `./bin/vis-targets --wasm` | PASS sau khi giữ `tep_chinh` |
| `cargo test -p vis-loader` | 5 PASS |
| `cargo test -p vis-lsp` | 34 PASS |
| `cargo test -p vis-runtime` | 359 PASS |
| `cargo test -p vis-interp` | PASS |
| `./vis-dev gate --fast` | PASS |

## 3. Thay đổi

- `crates/vis-interp/src/interp.rs` — bỏ 8 `allow` thừa.
- `crates/vis-lsp/src/protocol/vi_tri.rs` — bỏ `allow` (hàm đang dùng).
- `crates/vis-runtime/src/worker/steal.rs` — `#[cfg(test)]` cho `push_many_balanced`.
- `crates/vis-loader/src/modules/kieu.rs` — xoá `tong_byte`; giữ `tep_chinh` cho host wasm.
- `crates/vis-loader/src/semver.rs` — xoá `LY_DO_PRERELEASE`.
- `agent/DECISIONS.md` — `VD-566`; `QUEUE` **907**; index **555**.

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

- **Subq dead code** `ses_da32b7379...`: chỉ rõ nhóm `allow(dead_code)` lỗi thời
  (`interp.rs set_*`, LSP, loader) và item 0 refs (`tong_byte`/`tep_chinh`/`LY_DO_PRERELEASE`);
  sóng này chỉ lấy nhóm đã xác nhận an toàn.

## 6. Việc tiếp theo

- **8h–11h ICT (cao điểm DeepSeek)**: chỉ chạy nặng **0-LLM** (`vis-diff` 5×100k, fuzz parser,
  WASI conformance), log ngoài repo + `sha256sum`; không gọi LLM.
- **Sóng 169 (thấp điểm kế tiếp)**: `FsGuard::list_entries` openat; gom `same_top_val`/`worker_tick`;
  `MapIndex`/`SetIndex`; `bind_pat_env` ↔ `bind_pat_bool`.
