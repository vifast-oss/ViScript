<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-497` · **MỞ SÓNG 108 `ST-417a..c` TRÊN `main`: BỘ BENCHMARK SO SÁNH CÔNG BẰNG ViScript vs Python 3 vs Rust (`-O`) · `v0.1.0` ĐÃ PHÁT HÀNH · QUEUE 766 = 763 `DONE` + 3 `READY`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-497`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`v0.1.0` + Sóng 108)** | Tag duy nhất **`v0.1.0`** (`0c1d8782`) + Release **`Latest`** sống | **SÓNG 108 `READY` (3/3)** | Bổ sung bộ benchmark so sánh công bằng **ViScript (`interp`/`vm`/`vm-cached`) vs Python 3 vs Rust (`-O`)** (`ST-417a..c`, `VD-497`) và xuất bản `docs/BENCHMARKS.md`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho (`v0.1.0`)**: **24/24 workspace crate trong `crates/`** (+ `vis-host-wasm` độc lập, tất cả `0.1.0`), **5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **0 tệp `src/` > 1.000 dòng** (max 970), **`R8 = 37/40`**, `agent/` gọn **12 MB** (−26 MB), không dùng GitHub Actions CI (`2258a7ec`), `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`**, QUEUE **766 hàng** (`763 DONE` + `3 READY`).

## 2. Sóng 108 đang mở (`VD-497` — Benchmark ViScript vs Python 3 vs Rust)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-497`) · Báo cáo gần nhất: [`agent/reports/R46-viscript.md`](reports/R46-viscript.md)

| Task | Nhánh | Trạng thái | Mục tiêu |
|---|---|---:|---|
| **`ST-417a`** | `main` | **READY** | 10 bài đo chuẩn tại `test/bench/compare/<tên>/` (8 bài 3 chiều thuần `std` + 2 bài 2 chiều stdlib; 0 `unsafe`, 0 dep mới, parity `stdout` 100%). |
| **`ST-417b`** | `main` | **READY** | Harness `bin/vis-bench-compare` (`--runs`/`--warmup`/`--only`/`--engines`/`--json`/`--markdown`/`--self-test`, tách `runtime_ms`/`wall_ms`, `vis-lock`) + `bin/README.md`, `test/README.md`. |
| **`ST-417c`** | `main` | **READY** | Đo chính thức trên `ps` release (`target/release/vis`), lưu log/JSON ngoài repo `/home/ps/vislogs/`, xuất bản `docs/BENCHMARKS.md` (`BLOCK_COUNT = 31`) + link `README.md`/`docs/README.md` + xanh trọn cổng → **DỪNG CỨNG trình A0**. |

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0`; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG sửa mã nguồn `crates/` trong Sóng 108.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`R8 = 37/40`** (cấm tạo `.rs` cấp 1 mới trong `crates/*/tests/`), **`BLOCK_COUNT = 31`** (0 khối `vis`/`vish-session` trong `docs/BENCHMARKS.md`), R7 lưu log đo ngoài repo `/home/ps/vislogs/`.
