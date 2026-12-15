<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R177: `ST-879` Công cụ DX (`vis fmt --normalize-use`, LSP Module v2.1/`pub(test)`, REPL test, VS Code grammar) & Bin-hardening đợt 3

- **Round:** R177 (nối R176)
- **HEAD nghiệm thu:** mã `[ST-879]` `810baa66` (docs `[ST-00]` chốt `VD-905`/`R177` kế sau); `ST-878` trước đó `85d8cf87` + `95f2f7a8` + `c24530ec` + `cb114020`
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-879` **DONE**; `VD-905`; `API-STD = 457/29`, `API-CODES = 59`; `ST-880..880c` READY theo `ADR-026`/`VD-903`; `ST-881..882` BLOCKED chờ chốt phát hành `v0.7.0`; `v0.6.0` Latest giữ nguyên (không retag)

## 1. Tóm tắt `ST-879`

| Hạng mục | Trạng thái | Kết quả chính |
|---|---|---|
| REPL state bền | DONE | Xác nhận state đột biến qua `if`/`elif`/`while`/`for` lồng nhau đã hoạt động nhờ ST-839 (`run_voi_env` + env snapshot theo tên); thêm test hồi quy `st879_dot_bien_qua_if_elif_while_for_long_nhau` (2 → 5 → 26), không sửa code REPL. |
| `vis fmt` gom/chuẩn `use` | DONE | Thêm `FmtOptions.normalize_use: bool` (mặc định `false`, 0 đổi byte mặc định) + cờ opt-in `--normalize-use` cho stdout/tệp/`--check`/`--write`/`--stdin`/`--diff`/`--stat`/`--json`; pass `chuan_use` sắp xếp + khử trùng, gom tiền tố chung (`use std: …`), không gom qua chú thích/dòng trống/khai báo khác, giữ node có chú thích bên trong, giữ hậu tố newline node nhóm nhiều dòng; `pub(test)` chuẩn hoá `pub ( test )` ⇒ `pub(test)` **mặc định**; `--normalize-space` cũng thu `pub(test)` và xử lý `from`/`test`/`bench`/`weak`; idempotent. |
| `vis lsp` Module v2.1 & `pub(test)` | DONE | Thêm `KetQua.items_test`, `KetQua.ns_goi_y_test`, `DinhNghiaNgoai.test_only`; phân biệt `Visibility::Public` vs `Visibility::TestOnly` từ `Loaded.symbols.visibility_of`; item/namespace/`pub(test)` chỉ lộ khi con trỏ nằm trong thân `test fn`/`bench fn` (`trong_test_fn`), bị loại khỏi `pub use` facade và không lộ qua `pkg`; goto lọc `test_only` theo ngữ cảnh + ánh xạ bí danh `from … use gốc as alias`; semantic tokens tô `from`/`as`/`test` trong `pub(test)` là keyword và không nhầm tên hàm sau `pub(test)`. |
| VS Code grammar | DONE | `editors/vscode/syntaxes/viscript.tmLanguage.json`: thêm `from`, `as`, `pub(test)`, `bench`, `assert_eq`/`assert_ne`/`assert_err`, `ProcOut`/`SqlValue`/`RowSet`, `weak`; sửa regex tên hàm `(?:(test|bench)\s+)?(fn|cmd)`; gỡ `alias`/`newtype` khỏi keyword; allowlist `bin/vis-vscode-check` tương ứng + kiểm token bắt buộc. |
| Dogfood `use std:` | DONE | Dùng `target/debug/vis fmt --normalize-use --write` trên `web/server/main.vis` + `web/server/lib/*.vis` (9 tệp; giữ nguyên `headers.vis`; không đụng `static/content/examples`); `use std:` gom một dòng, `from … use` sắp lại; `vis check` xanh toàn bộ. |
| Bin-hardening đợt 3 (B) | DONE | Bật `set -e` an toàn cho 14 script cổng: `vis`, `vis-dag-check`, `vis-dev`, `vis-gate-windows`, `vis-gc-targets`, `vis-host-suite`, `vis-jobs`, `vis-linux`, `vis-lock`, `vis-release`, `vis-remote`, `vis-soak`, `vis-status`, `vis-targets` (giữ thân probe `vis-linux:170` `set -u`, thân sinh `vis-remote` nguyên trạng); bảo vệ các đường rc≠0 hợp lệ (grep không khớp, `wc` gom, `df`/`du`, `mktemp`, `sed`/`awk`, `$?` bắt sau lệnh đỏ); fail-injection fixtures 47..57 cho từng script, `vis-targets` chốt cuối. |

## 2. Cổng & bằng chứng

- `./vis-dev gate --fast </dev/null`: **PASS** (`/tmp/opencode/gate879.log`, `rc=0`), gồm fmt, clippy `--workspace --all-targets -D warnings`, rustdoc, luật R1..R11 (R1-mềm **0 mục**), fixtures 57/57, L0 test, build, doc-examples, examples-smoke, web-lessons 145/145.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 seed=3523158054` (109,8 s; log `/tmp/opencode/diff879.log`), dải 2000 seed 20261115 `lech=0`.
- Test đích: `cargo test -p vis-fmt --test fmt` 38/38; `cargo test -p vis-cli --test cli_it` 665/665 (gồm `fmt_normalize_use_stdin_tep_va_check`, `st879_dot_bien_qua_if_elif_while_for_long_nhau`, `soak_script`); `cargo test -p vis-lsp --lib` 35/35; `cargo test -p vis-lsp --test lsp_it` 204/204 (gồm completion/goto/references/highlight `pub(test)`, alias `from … as`, `use` nhóm Module v2.1); `lib_api_it` `vis_linux_hop_le_va_hai_bien_nam_o_dau_tep` PASS.
- `bin/vis-vscode-check`: PASS (`viscript v0.6.0`); `bin/vis-remote --self-test`: 5 ok; `bin/vis-soak --dry-run`: 10 vòng; `bin/vis-docs-check` OK (960 liên kết); `bin/vis-state-check` OK; `gen_decisions_index --check` OK (894 mục tới `VD-905`).
- Gate web/server: `target/debug/vis check web/server/main.vis` và 9 tệp `web/server/lib/*.vis` xanh; `vis fmt --check --normalize-use web/server/{main,lib/*}.vis` exit 0.

## 3. Lỗi phát hiện & sửa trong sóng

- **`set -e` làm lộ các đường rc≠0 hợp lệ**: `vis-gc-targets` `grep -F` không khớp bị dừng oan (`g_rc` bắt bằng `|| g_rc=$?`), `du`/`df` hỏng phải về `loihong`/exit 3 thay vì abort mơ hồ; `vis-dev` `grep -Ec` 0 job trả rc 1 và R6 `awk` rc≠0 phải bắt vào `rc` để giữ thông điệp; `vis-targets` `run_matrix`/`wasm` `$?` sau lệnh đỏ phải bắt bằng `|| var=$?`; `vis-remote` `tee|ssh` rc chẩn đoán và `remote_sha256`/`read_exit_file` phải chịu lỗi ssh; `vis-soak` `chay` bắt mã bằng `if` (giữ `|| true` cấm) và `git rev-parse` không làm dừng khi chạy ngoài repo; `vis-lock` `cat` hỏng dựng PYCODE phải dừng thay vì chạy Python rỗng exit 0.
- **`pub(test)` bị lẫn trong semantic tokens**: token `test` của `pub(test)` từng bị gắn như tên khai báo; sửa `la_test_pub_test` bỏ token `test` khỏi tên, đồng thời tô `from`/`as` keyword.
- **Dogfood web**: formatter chuẩn hoá đúng 1 newline cuối nên `web/server/lib/admin.vis` mất dòng trống cuối; các tệp còn lại chỉ đổi khối `use std:`/`from … use` (10 tệp, +15/−55 dòng), không đổi ngữ nghĩa (`vis check` xanh).
- **R1/R8**: không thêm tệp Rust cấp 1 mới; `module.rs` sau tách/sửa 876 dòng (<1.000), R1-mềm **0 mục**; R8 = 37/40.

## 4. Số đo & bất biến

- Không mở tối ưu hiệu năng mới (`VD-892` tạm hoãn); không chạy benchmark 12 bài. `vis-diff 100k` `lech=0` giữ parity compiler/VM.
- Bất biến: **0 `unsafe`**, **0 dependency Cargo mới**, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `FastOp ≤ 32 B`, `API-STD = 457/29`, `API-CODES = 59`, **R8 = 37/40**, R1-mềm **0 mục**, max `src/` **995** dòng (`goi.rs`); không đổi hành vi mặc định `vis fmt`/REPL/VM/interp.

## 5. Golden / fixture / tài liệu đã thêm

- `crates/vis-fmt/src/chuan_use.rs` + `crates/vis-fmt/tests/fmt_it/moi.rs` (normalize-use/precision `pub(test)`, idempotence, không gom qua comment/dòng trống, gom tiền tố chung); `crates/vis-cli/tests/cli_it/fmt_moi.rs` (CLI stdin/tệp/--check/--write).
- `crates/vis-lsp/src/analysis/{module,phan_tich}.rs` + `features/{dinh_nghia,goi_y,semantic_tokens}.rs` + test `lsp_it/lsp_part2.rs`, `lsp_v2.rs`, `lsp_semantic_tokens.rs` (`pub(test)` completion/goto/references/highlight, alias `from … as`, `use` nhóm Module v2.1).
- `crates/vis-cli/tests/cli_it/repl_term.rs`: test state bền `if/elif/while/for`; `soak_script.rs`/`sync_list_lib.rs` cập nhật khoá `set -eu`/`set -euo pipefail`.
- `test/fixtures/run_fixtures.sh`: 57 ca (thêm `expect_fail_b` + fail-injection B cho 14 script cổng); `editors/vscode/syntaxes/viscript.tmLanguage.json` + `bin/vis-vscode-check`.
- Tài liệu: `docs/SPEC.md` §9.5 (`--normalize-use`, `pub(test)` mặc định), `docs/cli.md`, README 4 ngữ (`vi`/`en`/`ja`/`ko`); `agent/DECISIONS.md` `VD-905`, `DECISIONS-INDEX.md` 894 mục.

## 6. Chặn & bước kế

- Không có blocker kỹ thuật cho `ST-879`. `ST-881`/`ST-882` giữ **BLOCKED** chờ chủ dự án duyệt mở Pha Phát hành **`v0.7.0`** (`VD-288`/`VD-902`/`VD-903`); không tự tạo tag/Release.
- Bước kế: mở nhánh `plan/st880-...` từ `main` sau merge `--ff-only`, thi công **`ST-880`** theo `ADR-026`/`VD-903`: parser `vis.toml` v2, `$VIS_HOME` atomic store, `vis.lock` v4 TOML không `files[]`, strict loader/Multi-Major, bundle v2, `vis init`/`new`/no-arg/`-p`; tiếp **`ST-880b`** rồi **`ST-880c`**, dừng trước `ST-881..882`.
