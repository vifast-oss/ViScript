<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-493` · **SÓNG 107 `ST-416a..d` — TÁI ĐẶT MỐC CÔNG KHAI `ViScript v0.1.0` & TỐI ƯU TOÀN DIỆN CẤU TRÚC / KIẾN TRÚC KHO**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mục tiêu & Trục nhánh hiện hành (`VD-493`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`0.1.0` công khai đầu tiên)** | Chuẩn bị cắt tag duy nhất **`v0.1.0`** | **SÓNG 107 ĐANG MỞ (`ST-416a..c` READY)** | Theo chỉ thị chủ dự án (0 người dùng ngoài): tối ưu toàn diện cấu trúc/kiến trúc kho (`vis-host-linux` vào `crates/`, 0 tệp `src/` > 1.000 LOC, giảm `R8` `40→37/40`, gỡ CLI `v1→v2`, dọn 26 MB log chết, gộp `docs/COMPATIBILITY.md`, thêm `.github/workflows/ci.yml`), đồng bộ toàn dự án về **`0.1.0`** + xanh 8/8 cổng (`ps` + `psvn`) → A0 dọn 3 release/26 tag cũ & `release/v1.4`, cắt tag duy nhất **`v0.1.0`** → `ST-416d` phát hành Release `v0.1.0` (`Latest`) + `R46`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Bất biến kiến trúc giữ cứng**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK, sau `ST-416a` 24/24 nằm gọn trong `crates/`), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, R1..R10 PASS, **`R8 ≤ 37/40`**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`** (`0 mở`, `0 VS3`).

## 2. Lịch trình Sóng 107 (`VD-493` — QUEUE 763 hàng: 759 `DONE` + 4 `READY`)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-493`)

| Bước | Task | Trạng thái | Mục tiêu chính |
|---|---|---:|---|
| **Chạy NGAY** | **`ST-416a`** | **READY** | Dời `vis-host-linux` → `crates/vis-host-linux`, tách `gc_tests.rs` (0 `src/` > 1.000 LOC), gom test binary (`R8` `40→37/40`), gỡ `vis migrate` & `check --v2-compat`. |
| **Chạy NGAY** | **`ST-416b`** | **READY** | Xoá 26 MB `agent/archive/journal-pre-v040/` + làm sạch `r7-legacy-logs.txt`, gộp `docs/COMPATIBILITY.md` + gỡ docs di trú/tạm lỗi thời (giữ `BLOCK_COUNT=31` & R10 `57` mã), thêm `.github/workflows/ci.yml`. |
| **Chạy NGAY** | **`ST-416c`** | **READY** | Bump `2.0.0 → 0.1.0` (root + 2× `Cargo.lock` + VS Code + version tests), làm gọn `cache::PHIEN_BAN` (`0.1.0+v010-2026-12-08`), cập nhật `CHANGELOG`/`README`/`CHEAT-SHEET`/`VISUP`/`CONTRIBUTING`, xanh **8/8 cổng gồm `psvn` Windows EXIT 0** → **DỪNG CỨNG trình A0!** |
| **Chờ A0 cắt `v0.1.0`** | **`ST-416d`** | **READY (sau GO A0)** | Đóng gói 9 asset từ tag `v0.1.0`, xuất bản duy nhất 1 GitHub Release `v0.1.0` (`Latest`), smoke E2E `ps`/`psvn` (`vis 0.1.0`), nộp `R46`. |

## 3. Luật Cứng

- **Builder CẤM tự xoá GitHub Releases, CẤM tự xoá/cắt tag hay xoá `origin/release/v1.4`**: việc dọn 3 release cũ / 26 tag cũ / `release/v1.4` và cắt tag `v0.1.0` do **A0 trực tiếp thực hiện** sau khi nghiệm thu `ST-416a..c`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`R8 ≤ 37/40`** (cấm tạo `.rs` cấp 1 mới), **`BLOCK_COUNT = 31`**, bảo toàn `origin/plan/st309-qa@623f3ba5` và `agent/reports/` (`check_report.py --all` PASS), đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
