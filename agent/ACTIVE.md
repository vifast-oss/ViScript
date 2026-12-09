<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-505` · **MỞ SÓNG 112 `plan/perf-v4` — KHÉP TRỌN PHẦN HOÃN `ST-420c` + VỆ SINH `vm.rs` + ĐO LẠI BENCHMARK · QUEUE 783 = 776 `DONE` + 7 `READY`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-505`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | `61138b2a` (`VD-504`) + tag duy nhất **`v0.1.0`** | **ỔN ĐỊNH** | Sóng 111 đã ghép sạch (`5f2fc7f4..cdf45c63`, 8/8 cổng PASS), **`776/776` QUEUE `DONE`**. Không chạm trực tiếp trong Sóng 112. |
| **`plan/perf-v4`** | `9093f562..6dc57f46` (4 commit `ST-421a..d`) | **ĐANG MỞ (W1–W4)** | Đã push `origin/plan/perf-v4`. Có 4 commit mã + đo A/B nội bộ; còn `ST-422` (tách `vm/frame.rs`), `ST-423` (`eval_vm_func_1_fast`, `Rc::get_mut`, `get_str` 0-alloc, test biên), `ST-424` (8/8 cổng + benchmark chính thức + `BENCHMARKS.md`). |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate trong `crates/`**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, `BLOCK_COUNT = 31`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO` = `0/211/0/3/1 = 215`.
- **Nợ bắt buộc vá trong sóng**: `crates/vis-vm/src/vm.rs` hiện **1.042 dòng** (> 1.000) — `ST-422` phải hạ **≤ 950** bằng cách tách `Frame`/`FrameExtras`/`CapturedEnv` sang `crates/vis-vm/src/vm/frame.rs`.

## 2. Sóng 112 đang mở (`VD-505` — Tối ưu Hiệu năng Đợt 4 trên `plan/perf-v4`)

> Chi tiết kỹ thuật & số đo A/B: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-505`) · Nền so sánh: [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md)

| Task | Nhánh | Trạng thái | Mục tiêu |
|---|---|---:|---|
| **`ST-421a`** | `plan/perf-v4` | **READY** | Stream/list/frame: `.stream()` chia sẻ `Rc` (0 copy nguồn), `take(0)` chốt `done` lúc dựng, bỏ clone closure mỗi phần tử, `FrameExtras` cấp lười, `list.sort` bớt 1 lần copy. |
| **`ST-421b`** | `plan/perf-v4` | **READY** | 5 superinstruction `FastOp`: `SetAddLocal`, `SetHasLocalJumpFalse`, `RemLocalConstAssign`, `DivRemConstAssign`, `AddModConstAssign`. |
| **`ST-421c`** | `plan/perf-v4` | **READY** | `fast_interp` tự viết itoa + `with_capacity` sát sức chứa; `str.len()` ASCII fast-path. |
| **`ST-421d`** | `plan/perf-v4` | **READY** | `VisMap::insert` băm **một lần**; `VisSet`/`VisMap::clone` giữ chỉ mục băm (bỏ dựng lại N phần tử sau CoW). |
| **`ST-422`** | `plan/perf-v4` | **READY** | Tách `Frame`/`FrameExtras`/`CapturedEnv`/[`frame_extras`] sang `crates/vis-vm/src/vm/frame.rs`; `vm.rs` ≤ **950** dòng. |
| **`ST-423`** | `plan/perf-v4` | **READY** | `eval_vm_func_1_fast` (lambda 1 đối số `*Ret`), `Rc::get_mut` ở `SetListLocalConstBool`, tra map khoá `"prefix{int}"` 0-alloc qua `VisMap::get_str`, unit test biên cho 5 `FastOp` mới; **đo lại** register-hoist `exec_fast_loop` và chỉ giữ nếu thắng. |
| **`ST-424`** | `plan/perf-v4` | **READY** | Xanh trọn **8/8 cổng** (`ps` + `psvn` Windows), đo chính thức `ps` i5-1235U, cập nhật `docs/BENCHMARKS.md` (S108 → S112) → **DỪNG CỨNG trình A0 kiểm toán & ghép `main`**. |

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0` và GitHub Release `v0.1.0`; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`; không chạm `main` bằng commit mã.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **0 tệp `src/` > 1.000 dòng**, **`R8 = 37/40`**, `BLOCK_COUNT = 31`, R7 lưu log đo ngoài repo `/home/ps/vislogs/`, 1 `CARGO_TARGET_DIR` chung, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Giờ DeepSeek (`VD-287`)**: chủ dự án cho phép **1 luồng** trong giờ cao điểm, **không chạy song song**; hết giờ vẫn phải commit điểm sạch.
