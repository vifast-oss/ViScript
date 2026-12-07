<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-480` · **Kiểm toán Sóng 102 `ST-411a..c` (`c3947775`) · Bắt 3 Lỗi P0 (`gc.rs` Unsound, `VIS_WORKERS` Vượt Budget, `steal.rs` ABBA/Chưa Nối) + Mở Lát Vá Chốt `ST-411d` trên `track/v2.0`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-480`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ bất biến cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`c3947775`) | **SÓNG 102B (`ST-411d` — 1 commit vá chốt trước khi khép `#12` `9/9`)** | `ST-411a..c` đã có nền `SendValue`/`SharedChan`, lô động `fast.rs` (KPI `5,43×`, `worker_leak_it` 50k 0 rò), `Scheduler.kenh` `Weak`, WASI `400×2` & `vis-diff 100k lech=0`. Kiểm toán A0 bắt 3 lỗi P0 (`gc.rs` unsound/panic, `VIS_WORKERS` sau `worker_budget` ở `run_cmd.rs:276`, `steal.rs:125-135` ABBA deadlock & chưa nối `pool.rs`) + thiếu Cổng 7 `psvn` ⇒ vá dứt điểm trong `ST-411d`. |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` đã đóng 8/9 mục VS3, `ST-411d` chốt sạch `#12` ⇒ **9/9**), QUEUE **744 hàng** (`R44` 42 báo cáo).

## 2. Sóng 102B Đang mở trên `origin/track/v2.0` (`VD-480`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 102B** | **`ST-411d`** (vá 3 P0 + 1 P1 kiểm toán Sóng 102 & chạy đủ 7/7 cổng gồm `psvn`) | **READY** | (1) Vá soundness Bẫy 4 + `try_borrow` + dedup + đa cạnh ở `gc.rs` + 2 test soundness + `gc::collect()` cuối `run*`; (2) dời đọc `VIS_WORKERS` lên trước `run_cmd.rs:210` + test CLI `VIS_WORKERS`/`--max-budget`; (3) vá ABBA `steal.rs:125-135`, nối thật `StealPool` vào `WorkerPool` + guard `wasm32`; (4) tinh chỉnh `send.rs` + E2E `chan(0)` xuyên worker + chạy trọn 7/7 cổng gồm `psvn` → **DỪNG CỨNG trình A0 mở Sóng 103**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.


