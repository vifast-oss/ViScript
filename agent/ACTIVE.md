<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-489` · **Kiểm toán Sóng 105 (`fdbad616`, 8/8 Cổng Xanh) · Bắt P0 Deadlock `interp + VIS_WORKERS=4 + SharedChan` · Mở Lát Chốt `ST-414d` Tiền `v2.0.0` GA**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-489`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · `Latest`** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ nguyên nhãn **`Latest`** ổn định cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | Tag **`v2.0.0-beta.1`** (`061f37a9`) · HEAD `fdbad616` | **SÓNG 105: CHỜ LÁT CHỐT `ST-414d` → SÓNG 106 `v2.0.0` GA** | `ST-414a..c` xanh 8/8 cổng (fuzz `15,3M ca / 0 vi phạm`, `vis-lsp` 180/180, `v20_e2e` 4/4, `SO-NO` `0 VS3`); nhưng A0 tái hiện bắt **P0 deadlock** `interp + VIS_WORKERS=4 + SharedChan` (`INTERP_EXIT=124` vì `exec.pending` chưa flush trước `method_shared`) + 2 P1 + race `mau.wasm` Windows ⇒ vá dứt tại **`ST-414d`** rồi bước thẳng vào **Sóng 106 `v2.0.0` GA**! |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 39/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` **`0/211/0/3/1 = 215`**, `9/9` `chuyển VS3` đóng sạch!), QUEUE **757 hàng** (`R44` 42 báo cáo).

## 2. Sóng 105 — Lát Chốt Cuối trên `origin/track/v2.0` (`VD-489`)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-489`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 100–104** | **`ST-409a..ST-413b`** (Pre-Release **`v2.0.0-beta.1`** sống) | **DONE 100%** | Trọn bộ `ADR-012`/`013`/`014` + `9/9` VS3 + GitHub Pre-Release `v2.0.0-beta.1` sống. |
| **`track/v2.0` · Sóng 105 (`W1–W3`)** | **`ST-414a..c`** (`45ed9c5d..fdbad616`) | **DONE bán phần** | 8/8 cổng xanh (fuzz `15,3M`, `vis-lsp` 180/180, `v20_e2e` 4/4); chốt 4 điểm còn lại ở `ST-414d`. |
| **`track/v2.0` · Sóng 105 (chạy NGAY)** | **`ST-414d`** (Vá P0 deadlock `exec::flush_jobs` trước `method_shared` + khôi phục LSP assert/test + đính chính docs `v2.0` + atomic `mau.wasm` Windows) | **READY** | 1 commit sạch trên `origin/track/v2.0` → xanh trọn cổng `ps` + `psvn` Windows lượt 1 EXIT 0 (`DIRTY=0`, `C:` ≥ 20G) → **DỪNG CỨNG trình A0 mở Sóng 106 `v2.0.0` GA**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 ≤ 40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
