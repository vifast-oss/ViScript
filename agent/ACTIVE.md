<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-498` · **SÓNG 108 `ST-417a..c` `DONE` 100% · BỘ BENCHMARK ViScript vs Python 3 vs Rust & `docs/BENCHMARKS.md` ĐÃ XUẤT BẢN · `v0.1.0` `Latest` · `766/766` QUEUE `DONE` · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-498`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`v0.1.0` + Sóng 108)** | Tag duy nhất **`v0.1.0`** (`0c1d8782`) + Release **`Latest`** sống | **IDLE SẠCH** | Đã xuất bản bộ benchmark so sánh đa ngôn ngữ (`test/bench/compare/`, `bin/vis-bench-compare`, [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md)); **766/766 QUEUE = `DONE`**. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho (`v0.1.0`)**: **24/24 workspace crate trong `crates/`** (+ `vis-host-wasm` độc lập, tất cả `0.1.0`), **5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **0 tệp `src/` > 1.000 dòng** (max 970), **`R8 = 37/40`**, `agent/` gọn **12 MB** (−26 MB), không dùng GitHub Actions CI (`2258a7ec`), `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`**, QUEUE **766/766 `DONE`**.

## 2. Kết quả Sóng 108 vừa hoàn tất (`VD-498`)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-498`) · Số đo chính thức: [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md) · Báo cáo phát hành gần nhất: [`agent/reports/R46-viscript.md`](reports/R46-viscript.md)

| Task | Commit | Trạng thái | Tóm tắt nghiệm thu |
|---|---|---:|---|
| **`ST-417a`** | `0a6e74ce` | **DONE** | 10 bài đo tại `test/bench/compare/<tên>/` (8 bài 3 chiều thuần `std` 0 `unsafe` + 2 bài 2 chiều stdlib), parity `stdout` 10/10. |
| **`ST-417b`** | `b9ac4cb1` | **DONE** | `bin/vis-bench-compare` (5 engine, `runtime_ms`/`wall_ms`, `--json`/`--markdown`/`--self-test` PASS 10 case) + `bin/README.md`, `test/README.md`. |
| **`ST-417c`** | `67d6100f` | **DONE** | Đo chính thức `ps` release (`vis 0.1.0` vs Python 3.14.4 vs Rust 1.93.1 `-O`), xuất bản `docs/BENCHMARKS.md` + link `README.md`/`docs/README.md`, trọn cổng xanh (`R8 = 37/40`, `BLOCK_COUNT = 31`). |

- **Điểm nhấn hiệu năng phát hiện được**: `wall_ms` `vis-vm` thắng Python 3.14 ở **4/10 bài** nhờ startup ~3 ms; nhưng lộ rõ lỗi **`O(N²)` ở `Value::Set`** (`set_ops` chậm 135×) và **3–4 heap alloc / lần gọi `Frame`** trong `vis-vm` — là ứng viên số 1 nếu mở Sóng 109 tối ưu hiệu năng.

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0` và GitHub Release `v0.1.0`; giữ `origin/plan/st309-qa@623f3ba5`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`R8 = 37/40`**, **`BLOCK_COUNT = 31`**.
