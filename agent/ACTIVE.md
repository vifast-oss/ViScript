<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-494` · **ĐÃ CẮT TAG ANNOTATED DUY NHẤT `v0.1.0` TRÊN `main` (`H_code = 34162bf7`) · PHÁT LỆNH BƯỚC CUỐI `ST-416d` XUẤT BẢN GITHUB RELEASE `v0.1.0` `Latest` & BÁO CÁO `R46`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-494`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`v0.1.0` công khai đầu tiên)** | Tag duy nhất **`v0.1.0`** (`H_code = 34162bf7`) | **SÓNG 107 · CHỜ `ST-416d` RELEASE** | Đã hoàn tất `ST-416a..c` (8/8 cổng gồm `psvn` Windows EXIT 0, 24/24 crate trong `crates/`, 0 `src/` > 1.000 LOC, `R8 = 37/40`, `agent/` −26 MB, 0 crate sót `2.0.0`, `.github/workflows/ci.yml`), A0 hiệu đính docs-only (0 byte mã đổi), dọn sạch 3 GitHub Release + 26 tag cũ + `origin/release/v1.4`, cắt tag annotated duy nhất **`v0.1.0`** & phát lệnh **`ST-416d`**. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Bất biến kiến trúc đã khoá (`v0.1.0`)**: **24 crate / 5 tầng DAG** (24/24 trong `crates/`), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, R1..R10 PASS, **`R8 = 37/40`**, 0 tệp `src/` > 1.000 dòng (max 970), `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`**.

## 2. Lịch trình Sóng 107 (`VD-494` — QUEUE 763 hàng: 762 `DONE` + 1 `READY`)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-494`)

| Bước | Task | Trạng thái | Kết quả / Mục tiêu |
|---|---|---:|---|
| **Xong** | **`ST-416a`** (`dcc9f115`) | **DONE 100%** | `crates/vis-host-linux`, tách `gc_tests.rs` (max 970 LOC), `R8 = 37/40`, gỡ CLI `v1→v2`. |
| **Xong** | **`ST-416b`** (`c0a7512d`) | **DONE 100%** | Xoá 26 MB `journal-pre-v040`, hợp nhất `docs/COMPATIBILITY.md`, thêm `.github/workflows/ci.yml`. |
| **Xong** | **`ST-416c`** (`34162bf7`) | **DONE 100%** | Bump `0.1.0` + 2× `Cargo.lock` (`0/0` sót `2.0.0`), cache `1a6cfe79...`, **8/8 cổng xanh gồm `psvn` EXIT 0**; A0 đã cắt tag duy nhất **`v0.1.0`**. |
| **Chạy NGAY** | **`ST-416d`** | **READY** | Build 9 asset từ đúng tag `v0.1.0`, xuất bản duy nhất 1 GitHub Release `v0.1.0` (`Latest`), smoke E2E `ps`/`psvn` (`vis 0.1.0`), nộp **`R46`** + `agent/JOURNAL/release-v010-e2e.md`. |

## 3. Luật Cứng

- **Build phát hành `ST-416d` từ ĐÚNG tag `v0.1.0`**: KHÔNG sửa mã nguồn, KHÔNG rewrite/xoá tag `v0.1.0`, KHÔNG đụng các tệp quản trị của A0 (`QUEUE`/`DECISIONS`/`ACTIVE`/`ROADMAP`/`STATE`).
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), bảo toàn `origin/plan/st309-qa@623f3ba5`, `check_report.py --all` PASS (**44 báo cáo / 763 hàng QUEUE** sau `R46`), đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
