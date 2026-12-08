<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-488` · **GITHUB PRE-RELEASE `v2.0.0-beta.1` SỐNG (Sóng 104 `DONE` 100%) · Mở Sóng 105 (`ST-414a..c`) Gia cố Beta, LSP/VSCode v2.0 & Chuẩn bị `v2.0.0` GA**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-488`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · `Latest`** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ nguyên nhãn **`Latest`** ổn định cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | Tag **`v2.0.0-beta.1`** (`061f37a9`) + Pre-Release sống | **SÓNG 104 `DONE` 100% → MỞ SÓNG 105 GIA CỐ GA** | **GitHub Pre-Release `v2.0.0-beta.1`** sống đủ 9 asset Linux/Windows/`.vsix`/`channel-beta.json`/`SHA256SUMS`, E2E tải thật PASS cả `ps` Linux & `psvn` Windows (`4bfd27df`), ghi chú Release đã được A0 hiệu đính chính xác. Mở **Sóng 105 (`ST-414a..c`)** hoàn thiện IDE/LSP/VSCode + E2E liên chuỗi + đặc tả `v2.0` + fuzz/hardening tiền **`v2.0.0` GA**! |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 39/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` **9/9 mục `chuyển VS3` đã đóng sạch 100%**!), QUEUE **756 hàng** (`R44` 42 báo cáo).

## 2. Sóng 105 Đang mở trên `origin/track/v2.0` (`VD-488` — Gia cố Beta & Chuẩn bị `v2.0.0` GA)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-488`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 100–104** | **`ST-409a..ST-413b`** (Tag **`v2.0.0-beta.1`** sống) | **DONE 100%** | Trọn bộ `ADR-012`/`013`/`014` + `9/9` VS3 + GitHub Pre-Release `v2.0.0-beta.1` sống + E2E `ps` & `psvn` PASS. |
| **`track/v2.0` · Sóng 105 (`W1`)** | **`ST-414a`** (`vis-lsp` cho `set`/`stream`/`dyn` + `viscript.tmLanguage.json`) | **READY** | `inlay_hint.rs` + `goi_y.rs` + `type_definition.rs` + VS Code grammar + test `vis-lsp` + `vis-vscode-check`. |
| **`track/v2.0` · Sóng 105 (`W2`)** | **`ST-414b`** (Bộ kiểm thử E2E liên chuỗi `v2.0` `cli_it/v20_e2e.rs`) | **READY** | `vis migrate` + `--strict-caps` + `set`/`stream`/`dyn`/`Error.span`/M:N `StealPool`/`CycleTracker` + `fmt`/`doc` + `vis.toml`/`lock` v3 + Ed25519/SumDB (giữ `R8 = 39/40`). |
| **`track/v2.0` · Sóng 105 (`W3`)** | **`ST-414c`** (`COMPATIBILITY-v2.md` + đồng bộ `SPEC`/`README`/`CHEAT-SHEET`/`SO-NO` + 8/8 cổng gồm fuzz & `psvn`) | **READY** | Giữ `BLOCK_COUNT = 31`; xanh trọn 8/8 cổng (`nightly --fuzz-minutes 2` + `vis-diff 100k` + WASI + `worker_leak_it` + `psvn` Windows EXIT 0) → **DỪNG CỨNG trình A0 mở Sóng 106 `v2.0.0` GA**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 ≤ 40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
