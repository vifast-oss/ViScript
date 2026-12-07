<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-479` · **Sóng 101 `track/v2.0` `DONE` 100% (`48964c45`) · Mở Sóng 102 `ST-411a..c`: `ADR-012` Pha 2–3 Khép Mục Nợ `chuyển VS3` Cuối Cùng `#12`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-479`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ bất biến cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`48964c45`) | **SÓNG 101 `DONE` 100% → MỞ SÓNG 102 (`ST-411a..c`)** | Sóng 100 (`#109a`/`#116`/`#113`/`#143`/`#33`/`#115`/`#71`/`#72`) + Sóng 101 (`MVS` + `vis pkg lock` + `Error.span: Span?` + `set[T]` 32B + `ST-410d` `doc-examples: OK`) đã **`DONE` 100%**. Mở **Sóng 102** triển khai `ADR-012` Pha 2–3 (`SendValue`/`SharedChan` + M:N Work-Stealing + `CycleTracker` 0 `unsafe`) khép mục nợ `chuyển VS3` **cuối cùng `#12`** (`8/9 → 9/9`). |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` đã đóng 8/9 mục VS3, Sóng 102 đóng nốt `#12` ⇒ **9/9**), QUEUE **743 hàng** (`R44` 42 báo cáo).

## 2. Sóng 102 Đang mở trên `origin/track/v2.0` (`VD-479`)

> Runbook chi tiết: [`agent/JOURNAL/huong-dan-song102-mn-workstealing-gc-track-v20.md`](JOURNAL/huong-dan-song102-mn-workstealing-gc-track-v20.md)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 102** | **`ST-411a`** (`ADR-012` Pha 2A: `SendValue` zero-copy `Arc<str>`/`Arc<[u8]>` + `SharedChan` xuyên luồng) | **READY** | Đưa `SendValue` + `SharedChan` về `vis-core/src/value/send.rs` (giữ `Value` 32B), nối `rt/chan.rs` (`cap>=1` & `cap==0`), vá `CrossWrite` giả cho `Value::Chan` top-level. |
| **`track/v2.0` · Sóng 102** | **`ST-411b`** (`ADR-012` Pha 2B: M:N Work-Stealing thuần `std` + `VIS_WORKERS` + gom lô VM + KPI `≥ 1,6×`) | **READY** | `worker/steal.rs` (vá bẫy `BATCH_CHUNK=512`, giữ WASI đơn luồng), `VIS_WORKERS` (`1`/`N`/`auto`), `worker_leak_it` 50k 0 rò, đo release `speedup >= 1.6x`. |
| **`track/v2.0` · Sóng 102** | **`ST-411c`** (`ADR-012` Pha 3: `CycleTracker` 0 `unsafe` + `Scheduler.kenh` `Weak` + trọn 7/7 cổng) | **READY** | Bacon–Rajan trial-deletion sound ở `vis-core/src/value/gc.rs`, 10k chu trình `Env`/`Chan` `live_after == 0`, trọn 7/7 cổng (`ps`/`clippy`/`dag`/`rules`/WASI/`vis-diff 100k`/`psvn`) → **DỪNG CỨNG trình A0 mở Sóng 103**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.

