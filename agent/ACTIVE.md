<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-501` · **SÓNG 109 `DONE` 8/8 CỔNG · MỞ SÓNG 110 `ST-419a..b` TRÊN NHÁNH `plan/perf-vm-v2`: TỐI ƯU LÕI `vis-vm` v2 · QUEUE 772 = 770 `DONE` + 2 `READY`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-501`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`v0.1.0` + S109)** | Tag duy nhất **`v0.1.0`** (`0c1d8782`) + Release **`Latest`** sống | **ỔN ĐỊNH** | Sóng 109 `DONE` 8/8 cổng (`VisSet` 10×, `VIS_TIME_US=1`, `wall_ms` thắng Python 5/10 bài). Không chạm trực tiếp trong Sóng 110. |
| **`plan/perf-vm-v2`** | Tách từ `main` | **SÓNG 110 `READY` (2/2)** | A0 dựng bản tối ưu lõi `vis-vm` v2 (`ST-419a`) → Agent 2 kiểm chứng, hoàn thiện, chạy 8/8 cổng `ps`+`psvn` & đo chính thức (`ST-419b`) → A0 review ghép `main`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate trong `crates/`** (+ `vis-host-wasm` độc lập, tất cả `0.1.0`), **5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **0 tệp `src/` > 1.000 dòng** (max 970), **`R8 = 37/40`**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`**, QUEUE **772 hàng** (`770 DONE` + `2 READY`).

## 2. Sóng 110 đang mở (`VD-501` — Tối ưu Lõi `vis-vm` v2 trên `plan/perf-vm-v2`)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-500`, `VD-501`) · Nền so sánh S108/S109: [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md)

| Task | Nhánh | Trạng thái | Mục tiêu |
|---|---|---:|---|
| **`ST-419a`** | `plan/perf-vm-v2` | **READY** | A0 dựng bản lõi tối ưu `vis-vm` chạy xanh (khung phẳng `st`/`locals`, `loop_ends: Option`, `Th` pool, lazy `Span`, `budget_fast_w`, `fast_ops.rs` `CallMethod`/`Index`/`Set`/`Interp`, `fast_code.rs` superinstructions trong RAM, 0 đổi VBC1) & đẩy `origin/plan/perf-vm-v2`. |
| **`ST-419b`** | `plan/perf-vm-v2` | **READY** | Agent 2 kiểm chứng/rà soát/hoàn thiện mã trên `plan/perf-vm-v2`, xanh trọn **8/8 cổng `ps` + `psvn` Windows** (`vis-diff 100k lech=0`, WASI `400×2`, `fuzz_mutate`, `worker_leak_it` 50k), đo chính thức trên `ps` & cập nhật `docs/BENCHMARKS.md` → **DỪNG CỨNG trình A0 review ghép `main`**. |

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0` và GitHub Release `v0.1.0`; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`; **Agent 2 CẤM chạm `main` trong Sóng 110**.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **0 tệp `src/` > 1.000 dòng**, **`R8 = 37/40`**, **`BLOCK_COUNT = 31`**, R7 lưu log đo ngoài repo `/home/ps/vislogs/`.
