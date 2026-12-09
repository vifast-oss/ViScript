<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-499` · **MỞ SÓNG 109 `ST-418a..d` TRÊN `main`: TỐI ƯU HIỆU NĂNG `VisSet` + `vis-vm` + ĐƯỜNG NÓNG THỰC THI · `v0.1.0` ĐÃ PHÁT HÀNH · QUEUE 770 = 766 `DONE` + 4 `READY`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-499`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`v0.1.0` + Sóng 109)** | Tag duy nhất **`v0.1.0`** (`0c1d8782`) + Release **`Latest`** sống | **SÓNG 109 `READY` (4/4)** | Tối ưu hiệu năng `VisSet` (lazy hash index + CoW `O(1)`), khung phẳng & cache hằng `vis-vm`, đường nóng `Th::exec` + `budget_fast_w` + `VIS_TIME_US=1`, đo lại `docs/BENCHMARKS.md` (`ST-418a..d`, `VD-499`). |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho (`v0.1.0`)**: **24/24 workspace crate trong `crates/`** (+ `vis-host-wasm` độc lập, tất cả `0.1.0`), **5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **0 tệp `src/` > 1.000 dòng** (max 970), **`R8 = 37/40`**, `agent/` gọn **12 MB** (−26 MB), không dùng GitHub Actions CI (`2258a7ec`), `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`**, QUEUE **770 hàng** (`766 DONE` + `4 READY`).

## 2. Sóng 109 đang mở (`VD-499` — Tối ưu Hiệu năng `VisSet` + `vis-vm`)

> Chi tiết kỹ thuật & KPI: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-499`) · Nền so sánh Sóng 108: [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md)

| Task | Nhánh | Trạng thái | Mục tiêu |
|---|---|---:|---|
| **`ST-418a`** | `main` | **READY** | `VisSet` (`vis-core/src/value/set.rs`, chỉ mục băm lười + CoW `O(1)`), `Value::Set(Rc<VisSet>)` 32B, `gc.rs` sound, `method.rs`/`show_eq.rs`/`iter.rs` + tests (`set_ops` ≥ 15×–100×). |
| **`ST-418b`** | `main` | **READY** | `vis-vm`: cache hằng `decoded_consts`, `ten_str` 0-alloc, ngăn xếp & `locals` phẳng (`st_base`/`local_base`), `loop_ends: Option<Box<HashMap>>`, tối ưu closure/callback `goi_ham_bytecode` (0 đổi VBC1). |
| **`ST-418c`** | `main` | **READY** | Đường nóng `Th::exec` + `fast_ops.rs`: dựng `Span` lười, `budget_fast_w`, fast-path `Int`/`Bool`/`List[Int]`/`Interp`/`CallMethod`, và opt-in `VIS_TIME_US=1` (`run.rs` + `bin/vis-bench-compare`). |
| **`ST-418d`** | `main` | **READY** | Đo lại chính thức trên `ps` release (`loadavg < 2.0`), cập nhật `docs/BENCHMARKS.md` (Trước vs Sau), xanh trọn **8/8 cổng** gồm `vis-diff 100k lech=0`, WASI `400×2`, `fuzz_mutate`, `worker_leak_it` 50k & `psvn` Windows EXIT 0 → **DỪNG CỨNG trình A0**. |

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0` và GitHub Release `v0.1.0`; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **0 tệp `src/` > 1.000 dòng**, **`R8 = 37/40`** (cấm tạo `.rs` cấp 1 mới trong `crates/*/tests/`), **`BLOCK_COUNT = 31`**, R7 lưu log đo ngoài repo `/home/ps/vislogs/`.
