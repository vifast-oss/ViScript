<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-484` · **Sóng 103A `DONE` 100% (`21b007b2`) · Mở Sóng 103B (`ST-412c` `dyn Trait` + `ST-412d` `vis migrate` + Trọn 7/7 Cổng Gồm `psvn`) Tiền `v2.0.0-beta.1`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-484`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ bất biến cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`21b007b2`) | **SÓNG 103A `DONE` 100% → MỞ SÓNG 103B (`ST-412c..d`)** | `ST-412e` (`21b007b2`) đóng sạch 6/6 lỗi `B1..B6` (`vis-core gc` 10/10, `lang_it::stream_v20` 5/5 0,06s, `net_pkg_it::pkg_v20_migrate` 14/14 0,11s, `vis-pkg` 34/34, `ps` `gate --fast` + `clippy` PASS) ⇒ **Sóng 103A (`ST-412a`/`ST-412b`/`ST-412e`) `DONE` 100%** (`#118` Ed25519+SumDB, `VIS_PLUGIN_ABI_V2=2`, `stream[T]` lười thật). Mở chặng cuối **Sóng 103B (`ST-412c` `dyn Trait` + `ST-412d` `vis migrate` + `docs/MIGRATION-v1-to-v2.md` + trọn 7/7 cổng gồm `psvn`)** → cắt **`v2.0.0-beta.1`**! |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 39/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` **9/9 mục `chuyển VS3` đã đóng sạch 100%**!), QUEUE **750 hàng** (`R44` 42 báo cáo).

## 2. Sóng 103B Đang mở trên `origin/track/v2.0` (`VD-484` — 2 Commit Cuối Tiền `v2.0.0-beta.1`)

> Runbook chi tiết: [`agent/JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md`](JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md) (§4–§6) & [`agent/DECISIONS.md`](DECISIONS.md) (`VD-484`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 103A** | **`ST-412a` + `ST-412b` + `ST-412e`** (`f0f86d49..21b007b2`) | **DONE** | `#118` Ed25519+SumDB, `VIS_PLUGIN_ABI_V2=2`, `stream[T]` lười thật 3 đường + GC sound. |
| **`track/v2.0` · Sóng 103B (chạy NGAY)** | **`ST-412c`** (`ADR-014` Pha 3B: `dyn Trait` đa hình động 0 `unsafe`, giữ `Value` 32B, 0 opcode VBC1 mới) | **READY** | `dyn <Trait>` trong `parse_type`, `Value::Dyn(Rc<VisDyn>)`, `Func.name = T::m` (strip stack trace), dispatch interp/frame/VM, `gc.rs`, E2E `dyn Show` & `dyn Area`. |
| **`track/v2.0` · Sóng 103B (chạy NGAY)** | **`ST-412d`** (`ADR-014` Pha 3C: `vis migrate` + `docs/MIGRATION-v1-to-v2.md` + trọn **7/7 cổng gồm `psvn`**) | **READY** | Token-based `v2_compat.rs`, idempotent, `BLOCK_COUNT = 31`, `R8 ≤ 40`, đủ 7/7 cổng (`psvn` dọn `target` `C:` ≥ 20G) → **DỪNG CỨNG trình A0 cắt `v2.0.0-beta.1`**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 ≤ 40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
