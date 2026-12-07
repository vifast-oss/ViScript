<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-483` · **Kiểm toán Sóng 103A (`f0f86d49`, `f90a30b9`) · Mở Lát Vá Chốt `ST-412e` Trên `track/v2.0` Trước Sóng 103B**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-483`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ bất biến cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`f90a30b9`) | **SÓNG 103A ĐÃ ĐẨY → MỞ LÁT VÁ CHỐT `ST-412e`** | `ST-412a` (`f0f86d49`: `#118` Ed25519+SumDB) và phần ABI v2 (`VIS_PLUGIN_ABI_V2=2`) của `ST-412b` (`f90a30b9`) ĐẠT (duyệt `BUILTIN_VALUE_NAMES=15`); A0 tái hiện độc lập bắt **3 lỗi P0 + 3 P1 ở `stream[T]`** (`frame/proc_expr.rs:418`, `for` không lười treo 100M, GC Bẫy 4 `StreamSrc::items`, 6 khe `Type::Stream`, `.take(0)` gọi `map`, thiếu E2E `lang_it`) + 1 điểm thứ tự `kiem_path` Windows ở `registry_http.rs`. Mở **`ST-412e`** (1 commit vá chốt) trước khi mở **Sóng 103B (`ST-412c..d`)**. |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` **9/9 mục `chuyển VS3` đã đóng sạch 100%**!), QUEUE **750 hàng** (`R44` 42 báo cáo).

## 2. Sóng 103 Đang mở trên `origin/track/v2.0` (`VD-483` — Vá Chốt `ST-412e` Trước Sóng 103B)

> Runbook chi tiết: [`agent/JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md`](JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md) & [`agent/DECISIONS.md`](DECISIONS.md) (`VD-483`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 103A** | **`ST-412a`** (`f0f86d49`: `#118` Ed25519 HTTPS + SumDB) | **DONE** | 34/34 `vis-pkg`, 12/12 `pkg_v20_migrate` (1 điểm thứ tự Windows + 2 test gom vào `ST-412e`). |
| **`track/v2.0` · Sóng 103A** | **`ST-412b`** (`f90a30b9`: `VIS_PLUGIN_ABI_V2=2` + `stream[T]`) | **DONE (bán phần)** | ABI v2 + `Enum` GC + `Value` 32B ĐẠT; 6 lỗi `stream[T]` vá dứt tại `ST-412e`. |
| **`track/v2.0` · Sóng 103A (chạy NGAY)** | **`ST-412e`** (Lát vá chốt Sóng 103A: 3 P0 + 3 P1 `stream[T]` & thứ tự Windows `registry_http.rs`) | **READY** | 1 commit gọn → xanh 4 cổng Sóng 103A (`ps`) → **DỪNG CỨNG trình A0 chốt Sóng 103A `DONE` 100%**. |
| **`track/v2.0` · Sóng 103B (kế tiếp)** | **`ST-412c`** (`ADR-014` Pha 3B: `dyn Trait` đa hình động 0 `unsafe` giữ `Value` 32B) | **READY** | Chạy ngay sau khi A0 duyệt `ST-412e`. |
| **`track/v2.0` · Sóng 103B (kế tiếp)** | **`ST-412d`** (`ADR-014` Pha 3C: `vis migrate` + `docs/MIGRATION-v1-to-v2.md` + trọn 7/7 cổng) | **READY** | Chạy sau `ST-412c`, trọn 7/7 cổng gồm `psvn` → **trình A0 cắt `v2.0.0-beta.1`**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
