<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-503` · **MỞ SÓNG 111 `ST-420a..d` TRÊN NHÁNH `plan/perf-v3`: TỐI ƯU HIỆU NĂNG ĐỢT 3 (`std.*` O(1) + JSON 1-PASS + `VisSet`/`VisMap`/`sort_by` + `vis-vm` v3) · QUEUE 776 = 772 `DONE` + 4 `READY`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-503`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`v0.1.0` + S108–S110)** | Tag duy nhất **`v0.1.0`** (`0c1d8782`) + Release **`Latest`** sống | **ỔN ĐỊNH** | Sóng 110 đã ghép sạch (`3ffba3a2..e1fb9ca7`, 8/8 cổng PASS): geomean `5,717 ms` (`3,49×` so S108), `fib_iter` `0,81×` Python, `wall_ms` thắng Python `9/10` bài. Không chạm trực tiếp trong Sóng 111. |
| **`plan/perf-v3`** | Agent 2 tách từ `main` | **SÓNG 111 `READY` (4/4)** | Agent 2 thực thi toàn bộ `ST-420a..d` trên `plan/perf-v3`, xanh 8/8 cổng `ps`+`psvn`, dừng cứng trình A0 kiểm toán & ghép `main`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate trong `crates/`** (+ `vis-host-wasm` độc lập, tất cả `0.1.0`), **5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **0 tệp `src/` > 1.000 dòng** (max 967), **`R8 = 37/40`**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`**, QUEUE **776 hàng** (`772 DONE` + `4 READY`).

## 2. Sóng 111 đang mở (`VD-503` — Tối ưu Hiệu năng Đợt 3 trên `plan/perf-v3`)

> Chi tiết kỹ thuật & KPI: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-503`) · Nền so sánh S108–S110: [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md)

| Task | Nhánh | Trạng thái | Mục tiêu |
|---|---|---:|---|
| **`ST-420a`** | `plan/perf-v3` | **READY** | `std.*` O(1) (`&FUNCS[id.index()]` + `call_std_slice` 0-alloc `Vec` ở `CallBuiltin`), tối ưu `str.char_count` & `crypto::hex_lower`, JSON 1-pass (`decode_strict_boc`, `json_strict`, zero-escape `chuoi`/`viet_chuoi`). |
| **`ST-420b`** | `plan/perf-v3` | **READY** | `VisSet`/`VisMap` (`IdHash` + `mix64`, `contains` thoát sớm, `intersect`/`diff` 1 lượt, `union` `reserve`, `VisMap::get_str(&str)`), và `sap_xep_theo_khoa` chuyên biệt `int`/`str` index sort. |
| **`ST-420c`** | `plan/perf-v3` | **READY** | `vis-vm` v3: `FrameExtras` gọn `Frame` ≤ 48B, nâng biến `exec_fast_loop` lên thanh ghi, `eval_vm_func_1_fast`, mở rộng `FastOp` (`AddModConstAssign`, `SetAddLocal`, `SetHasLocalJumpFalse`, `Rc::get_mut`, tra map khoá `"prefix{int}"` 0-alloc khi `uses_local == 1`) + unit test biên. |
| **`ST-420d`** | `plan/perf-v3` | **READY** | Xanh trọn **8/8 cổng** (`ps` + `psvn` Windows), đo chính thức `ps` i5-1235U, cập nhật `docs/BENCHMARKS.md` (S108→S111), push `origin/plan/perf-v3` → **DỪNG CỨNG trình A0 kiểm toán & ghép `main`**. |

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0` và GitHub Release `v0.1.0`; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`; **Agent 2 CẤM chạm `main` và `agent/*` trong Sóng 111**.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **0 tệp `src/` > 1.000 dòng**, **`R8 = 37/40`**, **`BLOCK_COUNT = 31`**, R7 lưu log đo ngoài repo `/home/ps/vislogs/`, dùng 1 `CARGO_TARGET_DIR` chung (giữ đĩa `ps` ≥ 10G theo `VD-288`).
