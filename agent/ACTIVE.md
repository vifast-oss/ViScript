<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-475` · **`ADR-012..014` `ACCEPTED` · Mở Hành lang Tự trị Sóng 99 GitHub Release `v1.4.1` → Sóng 100 `track/v2.0` `2.0.0-alpha.1`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-475`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) | **ỔN ĐỊNH · MỞ SÓNG 99 (`ST-408a..c`)** | Toàn bộ dòng `1.x` đã chốt tại tag `v1.4.1`. Sóng 99 sửa flake test `http148` (0 đổi mã sản phẩm), đóng gói đa nền tảng từ đúng tag `v1.4.1` và xuất bản **GitHub Release `v1.4.1`** + kiểm chứng E2E tải thật `install.sh`/`install.ps1`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (rẽ sau `ST-408a`) | **ĐÃ KÝ `ADR-012..014` · MỞ SÓNG 100 (`ST-409a..d`)** | Nhánh cách ly tuyệt đối cho Major `v2.0.0` (CẤM trộn vào `main`). Triển khai Pha 1 của `ADR-014` (`#33`/`#109a`/`#113`/`#116`/`#143`), `ADR-013` (`#115`/`vis.toml`/`LOCK_PHIEN_BAN = 3`), `ADR-012` (`#71`/`#72` `chan(0)` rendezvous & wait-set). |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `API-STD` = **176** (`1.x`), `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`**, QUEUE **734 hàng** (`R44` 42 báo cáo).

## 2. Hành lang Tự trị Đang mở ([`JOURNAL/huong-dan-song99-100-release-v141-va-track-v20.md`](JOURNAL/huong-dan-song99-100-release-v141-va-track-v20.md))

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`main` · Sóng 99** | **`ST-408a`** (sửa test `http148` đo `time.monotonic_ms()` nội bộ) | **READY** | 0 đổi mã sản phẩm; mục tiêu `psvn` Windows `gate --fast` exit 0 lượt 1. |
| **`main` · Sóng 99** | **`ST-408b`** (đóng gói artifact từ tag `v1.4.1` `ps`/`psvn`/`mps` + `SHA256SUMS` + `channel-stable.json`) | **READY** | Gồm `vis-1.4.1-*`, `visup-1.4.1-*` (`net-sig`), `.vsix`, `install.{sh,ps1}`; chạy 1× hậu kiểm `mps` nếu rảnh. |
| **`main` · Sóng 99** | **`ST-408c`** (xuất bản GitHub Release `v1.4.1` + E2E tải thật `install.sh`/`ps1` + `release-v141-e2e.md`) | **READY** | Kiểm chứng cài thật vào thư mục tạm (`visup 1.4.1` + `vis 1.4.1`), 0 đụng `$HOME`/`%USERPROFILE%`. |
| **`track/v2.0` · Sóng 100** | **`ST-409a`** (mở `track/v2.0` ở `2.0.0-alpha.1` + 2×`Cargo.lock` + cache re-pin) | **READY** | Rẽ từ `main` sau `ST-408a`; chỉ push lên `origin/track/v2.0`. |
| **`track/v2.0` · Sóng 100** | **`ST-409b`** (`ADR-014` Pha 1: `#109a`/`#116`, `#113`, `#143`, `#33` `--strict-caps` mặc định) | **READY** | Giữ `--no-strict-caps` là cờ thoát hiểm trong `alpha`. |
| **`track/v2.0` · Sóng 100** | **`ST-409c`** (`ADR-013` Pha 1: `#115` SemVer chặt, parser `vis.toml`, `LOCK_PHIEN_BAN = 3` + `migrate`) | **READY** | Thuần Rust 0 dep mới, 0 `unsafe`, R8 giữ `40/40`. |
| **`track/v2.0` · Sóng 100** | **`ST-409d`** (`ADR-012` Pha 1: mở mặc định `chan(0)` rendezvous & wait-set drain `#71`/`#72`) | **READY** | Parity interp ≡ VM (`vis-diff 100k lech=0`, `ps`/WASI/`psvn`) → **DỪNG CỨNG trình A0 kiểm toán trước Sóng 101**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
