<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-502` · **HOÀN TẤT 100% SÓNG 110 `ST-419a..b` · TỐI ƯU LÕI `vis-vm` v2 ĐÃ GHÉP `main` (GEOMEAN `3,49×`, `wall_ms` THẮNG PYTHON `9/10`, 8/8 CỔNG PASS) · `772/772` QUEUE `DONE` · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-502`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`v0.1.0` + S108–S110)** | Tag duy nhất **`v0.1.0`** (`0c1d8782`) + Release **`Latest`** sống | **IDLE SẠCH** | Đã ghép sạch Sóng 110 (`3ffba3a2..e1fb9ca7`, 8/8 cổng PASS gồm `psvn` Windows): geomean `runtime_ms` `19,98 → 5,72 ms` (`3,49×`), `fib_iter` `0,81×` Python, `wall_ms` thắng Python `9/10` bài, `set_ops` `1,289 ms`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. *(Nhánh `plan/perf-vm-v2` đã ghép `main` & xoá sạch theo `VD-288`.)* |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate trong `crates/`** (+ `vis-host-wasm` độc lập, tất cả `0.1.0`), **5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **0 tệp `src/` > 1.000 dòng** (max 967), **`R8 = 37/40`**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`**, QUEUE **772/772 `DONE`** (`0 READY`, `0 BLOCKED`).

## 2. Kết quả Sóng 110 vừa chốt (`VD-502` — [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md))

| Task | Commit trên `main` | Trạng thái | Thành tựu chính |
|---|---|---:|---|
| **`ST-419a`** | `3ffba3a2` | **DONE** | A0 dựng lõi `vis-vm` v2: khung phẳng `st`/`locals`, `loop_ends` lười, `Th` pool, `CapturedEnv::Shared`, `budget_fast_w`, `fast_ops.rs`, 24 `FastOp` + vòng trong `exec_fast_loop` (0 đổi VBC1, 0 `unsafe`), + `Host::call_1` & tối ưu `StrJoin`/`ListSortBy`/`json_tai`. |
| **`ST-419b`** | `0eb82b36`, `e1fb9ca7` | **DONE** | Agent 2 kiểm toán bắt & vá lỗi biên `BindLocal` (3 chỗ) + 7 unit test biên (`vis-vm` 11/11); **8/8 cổng PASS** (`vis-diff 100k lech=0`, WASI `390/390` + `400×2`, `fuzz_mutate`, `worker_leak_it` 50k, `psvn` Windows EXIT 0 `DIRTY=0` `C:` 49G); đo chính thức `ps` i5-1235U & cập nhật `docs/BENCHMARKS.md`. |

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0` và GitHub Release `v0.1.0`; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **0 tệp `src/` > 1.000 dòng**, **`R8 = 37/40`**, **`BLOCK_COUNT = 31`**, R7 lưu log đo ngoài repo `/home/ps/vislogs/`.
