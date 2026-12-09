<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ROADMAP bàn giao — dòng ViScript

> **TRẠNG THÁI HIỆN HÀNH — 2026-12-09 (`VD-508` — HOÀN TẤT 100% SÓNG 113 `ST-425..427` · PHÁT HÀNH `v0.1.1` `Latest` 9 ASSET · MẶC ĐỊNH `vis run`/`vis test` = VM (+cache) · E2E `ps`/`psvn` PASS · `782/786` QUEUE `DONE` + 4 `READY` LỊCH SỬ · IDLE SẠCH). Đọc khối này, [`ACTIVE.md`](ACTIVE.md), [`reports/R47-viscript.md`](reports/R47-viscript.md), [`JOURNAL/release-v011-e2e.md`](JOURNAL/release-v011-e2e.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-508`) trước.**
> - **Sóng 113 (`ST-425..427` trên `plan/dx-v011`, ghép `--ff-only` `1e3ae317..5b1e15b8`, xoá nhánh theo `VD-288`)**: **`ST-425`** đổi mặc định `vis run`/`vis test` sang **VM (+cache)**, thêm `--interp` (giữ `--vm`), `vis repl` giữ interp, test cache hermetic + vá hồi quy VM variadic `...rest` tại call-site (0 đổi VBC1); **`ST-426`** `vis run -e`, tự định tuyến `vis <tệp.vis>`, shebang dòng 1 + 3 test parity; **`ST-427`** bump `0.1.1` (workspace + 2 lock + VS Code + cache `0.1.1+v011-2026-12-09`), cắt tag annotated **`v0.1.1`**, xuất bản **GitHub Release `v0.1.1` `Latest` 9 asset**, E2E tải thật `ps`/`psvn` PASS, nộp **`R47`** (45 báo cáo / 786 hàng QUEUE).
> - **Cổng**: `gate --fast` PASS `ps` + `psvn` (`DIRTY=0`, `C:` 46G), `clippy -D warnings`, dag/vscode/rules, WASI `390/390 + 28/28 + 400×2`, `vis-diff 100k lech=0`, `fuzz_mutate`, `worker_leak_it`, staging + `SHA256SUMS` 8/8. **Giá trị người dùng**: VM nhanh hơn interp **4–19×**, nay là mặc định.
> - **Bất biến**: 0 `unsafe`, 0 dep mới, `VBC1 VERSION = 2`, `Value` 32B, `R8 = 37/40`, max `src/` 996 dòng, `API-STD = 176`, `API-CODES = 57`; tag/Release `v0.1.0` giữ nguyên.
> - **Sóng 114 (`VD-509`, `plan/perf-v5`)**: 3/4 lát DONE (`str.replace`, `json` bọc tại chỗ, `sort_by` `KhoaVec`); `ST-428c` sieve READY; A/B geomean **−4,1%**, stdout sha không đổi.

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/proposals/ROADMAP-lich-su-2026-12-09.md`](archive/proposals/ROADMAP-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
