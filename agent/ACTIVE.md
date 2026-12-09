<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-507` · **MỞ SÓNG 113 `plan/dx-v011` — CLI DX NHANH & PHÁT HÀNH `v0.1.1` · MẶC ĐỊNH `vis run`/`vis test` CHUYỂN SANG VM · QUEUE 786 = 783 `DONE` + 3 `READY`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-507`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-506` | **ỔN ĐỊNH** | Sóng 112 đã ghép (`783/783` QUEUE `DONE`); tag duy nhất `v0.1.0` + Release giữ nguyên. |
| **`plan/dx-v011`** | tách từ `main` | **ĐANG MỞ (W1–W3)** | Sóng 113: `ST-425` mặc định VM, `ST-426` `vis run -e`/auto-route/shebang, `ST-427` phát hành `v0.1.1`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Bất biến**: 24/24 crate, 0 `unsafe`, 0 dep mới, `Value` 32B, `R8 = 37/40`, max `src/` 996 dòng, `VBC1 VERSION = 2`, `BLOCK_COUNT = 31`, `API-CODES = 57`.
- **Quyết định chủ dự án (`VD-507`)**: `vis-interp` chậm hơn `vis-vm` **1,16×–22×** (geomean ~7×) nhưng đang là mặc định ⇒ **đổi mặc định `vis run`/`vis test` sang VM (+cache)**; `--interp` giữ làm engine tham chiếu/debug; `vis repl` giữ interp. Không auto-fallback im lặng: lỗi VM thì báo rõ + gợi ý `--interp`.

## 2. Sóng 113 đang mở (`VD-507` — CLI DX nhanh & `v0.1.1`)

| Task | Nhánh | Trạng thái | Mục tiêu |
|---|---|---:|---|
| **`ST-425`** | `plan/dx-v011` | **READY** | Đổi mặc định `vis run`/`vis test` sang VM (+cache); thêm `--interp`; giữ `--vm`; `vis repl` giữ interp; test CLI (mặc định dùng cache, `--interp` không); usage/README/CHANGELOG. |
| **`ST-426`** | `plan/dx-v011` | **READY** | `vis run -e '<mã>'`; tự định tuyến `vis <file.vis> [-- args]`; bỏ shebang dòng 1 trong lexer; test parity interp ≡ VM. |
| **`ST-427`** | `plan/dx-v011` | **READY** | Phát hành `v0.1.1`: bump `Cargo.toml` + 2 `Cargo.lock` + `editors/vscode/package.json` + re-pin `cache.rs::PHIEN_BAN`; `CHANGELOG.md`; 8/8 cổng; tag annotated `v0.1.1`; GitHub Release `Latest` 9 asset + smoke E2E `ps`/`psvn`; báo cáo `R47`. |

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0` và Release `v0.1.0` (chỉ thêm `v0.1.1` mới); giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **0 tệp `src/` > 1.000 dòng**, **`R8 = 37/40`**, `BLOCK_COUNT = 31`, log đo ngoài repo `/home/ps/vislogs/` (R7), 1 `CARGO_TARGET_DIR`, đĩa `ps` ≥ 10G (`VD-288`).
- **Giờ DeepSeek (`VD-287`)**: chủ dự án cho phép **1 luồng** trong giờ cao điểm, **không chạy song song**.
