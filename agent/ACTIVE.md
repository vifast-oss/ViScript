<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-506` · **HOÀN TẤT 100% SÓNG 112 `ST-421a..d` + `ST-422..424` · TỐI ƯU ĐỢT 4 ĐÃ GHÉP `main` · OFFICIAL GEOMEAN `5,300 → 5,096 ms` (−3,8%) · A/B GHIM `−14,4%` · 8/8 CỔNG PASS · `783/783` QUEUE `DONE` · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-506`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | `4444607b` (`ST-424`) + commit chốt `[ST-00]` VD-506 | **ỔN ĐỊNH** | Sóng 112 ghép `--ff-only` (`6ce2741b..4444607b`, 8 commit), **`783/783` QUEUE `DONE`**. Tag duy nhất **`v0.1.0`** + Release giữ nguyên. |
| **`plan/perf-v4`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`; chỉ còn `main` + `plan/st309-qa`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate trong `crates/`**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng** (0 tệp > 1.000), `BLOCK_COUNT = 31`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO` = `0/211/0/3/1 = 215`.

## 2. Sóng 112 đã hoàn tất (`VD-505`/`VD-506` — Tối ưu Hiệu năng Đợt 4)

> Chi tiết & số đo: [`DECISIONS.md`](DECISIONS.md) (`VD-505`, `VD-506`) · [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md) (Sóng 112)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-421a`** | **DONE** | `.stream()` 0-copy (`Rc` chia sẻ), `take(0)` chốt lúc dựng, `FrameExtras` lười, `list.sort` 1 copy — `stream_pipeline` **−19%** |
| **`ST-421b`** | **DONE** | 5 `FastOp` mới — `set_ops` **−27%**, `sort_records` −9%, `sieve` −5% |
| **`ST-421c`** | **DONE** | `fast_interp` itoa + capacity, `str.len()` ASCII — `sha256_hash` **−20%** |
| **`ST-421d`** | **DONE** | `VisMap` băm một lần, `Set/Map::clone` giữ chỉ mục — `set_ops` thêm −7..9% |
| **`ST-422`** | **DONE** | `vm/frame.rs`; `vm.rs` 1.042 → **914** dòng |
| **`ST-423`** | **DONE** | `eval_vm_func_1_fast` (bỏ prologue capture) — `stream` **−29%**, `sort` **−9%**; +5 test biên. Register-hoist đo lại **+0,8% ⇒ không nhận**; `Rc::get_mut` no-op; map `get_str` 0-alloc hoãn (ROI) |
| **`ST-424`** | **DONE** | `vm/fast_op.rs` (R1), **8/8 cổng `ps`+`psvn`**, official geomean **5,300 → 5,096 ms (−3,8%)**, A/B ghim **−14,4%**, `wall_ms` 10/10 |

- **KPI Sóng 112 chưa đạt trọn**: geomean official `5,096 ms` > mục tiêu `3,8 ms`; `runtime_ms` thắng Python **1/10** (`fib_iter` `0,96×`); `wall_ms` thắng **10/10**. Nguyên nhân: bảng official đo **không ghim CPU** (nhiễu P/E-core) + 3 nhóm còn chậm (`set_ops` hash index, `str_transform` split/replace, `json` dựng cây 2 lượt).
- **Phát hiện chiến lược**: `vis-interp` chậm hơn `vis-vm` **1,16×–22×** (geomean ~7×) nhưng `vis run`/`vis test` đang **mặc định interp**. Chủ dự án đã chốt: **Sóng 113 (`VD-507`) đổi mặc định sang VM (+cache), giữ `--interp`** — đây là thắng lợi người dùng thấy ngay, lớn hơn mọi tối ưu vi mô còn lại.

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0` và GitHub Release `v0.1.0`; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`; không chạm `main` bằng commit mã ngoài luồng.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **0 tệp `src/` > 1.000 dòng**, **`R8 = 37/40`**, `BLOCK_COUNT = 31`, R7 lưu log đo ngoài repo `/home/ps/vislogs/`, 1 `CARGO_TARGET_DIR` chung, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Giờ DeepSeek (`VD-287`)**: chủ dự án cho phép **1 luồng** trong giờ cao điểm, **không chạy song song**; hết giờ vẫn phải commit điểm sạch.
