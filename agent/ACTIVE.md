<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-514` · **HOÀN TẤT SÓNG 117 `ST-431a..b` · `std.math` 26 HÀM + `std.base64` 6 HÀM · API-STD 208 · 8/8 CỔNG `ps`+`psvn` · `800` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-514` | **ỔN ĐỊNH** | Sóng 117 ghép `--ff-only` từ `plan/std-math`; `ST-431a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-math`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 208`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 117 đã hoàn tất (`VD-514` — `std.math` + `std.base64`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-514`) · [`reports/R51-viscript.md`](reports/R51-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-431a`** | **DONE** | `std.math` 26 hàm thuần `f64`/`i64`: abs/abs_int/min/max/clamp/floor/ceil/round/trunc/sqrt/pow/exp/ln/log10/log2/sin/cos/tan/asin/acos/atan2/hypot/is_nan/is_inf/pi/e; `abs_int(i64::MIN)` trap, `clamp` không panic. |
| **`ST-431b`** | **DONE** | `std.base64` 6 hàm: encode/encode_url/decode/decode_url/encode_str/decode_str; bảng chuẩn + URL-safe, decode sai trả `Err`; thêm `Ty::ListInt`. |

- **API-STD**: 176 → **208 hàm**; `MODULES` 13; `stdid_tests` 208/208; `api_dong_bang` 3/3.
- **Test**: unit 6 ca (math/base64) + CLI parity interp≡VM 4 ca; `gate --fast`, `clippy`, `cargo test --workspace`, `vis-diff 100k`, `vis-targets --wasm`, `psvn` gate.
- **Bài học**: thư viện thuần (không host) cho ROI cao và 0 rủi ro frame; `std.env/io` cần trait Host + wiring nên dời Sóng 118.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ `regex-lite` ở Sóng 120), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 118 (`plan/std-sys-a`, dự kiến)**: `std.env` + `std.io` eprint/eprintln/is_tty qua host trait, default `VS0604` trên WASI; `proc.run`/`read_stdin`/`time.sleep_ms` dời sóng sau vì cần thiết kế timeout/cancel/frame (Iceman cross `VD-514`).
