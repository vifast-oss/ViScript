<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-486` · **Sóng 103 `DONE` 100% (`76977d32`, 7/7 Cổng Gồm `psvn`) · Mở Sóng 104 (`ST-413a..b`) Đóng băng & Xuất bản Pre-Release `v2.0.0-beta.1`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-486`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ làm `Latest` ổn định cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`76977d32`) | **SÓNG 103 `DONE` 100% → MỞ SÓNG 104 `v2.0.0-beta.1`** | `ST-412f` (`76977d32`) hoàn tất **7/7 cổng gồm `psvn` Windows EXIT 0** (`DIRTY=0`, `C:` 65G) ⇒ **Sóng 103 `DONE` 100%**, khép trọn bộ **3 Major ADR (`ADR-012`/`013`/`014`) + `9/9` nợ `chuyển VS3`**! Mở **Sóng 104 (`ST-413a..b`)** để bump `2.0.0-beta.1`, cắt tag annotated và xuất bản **GitHub Pre-Release `v2.0.0-beta.1`**! |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 39/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` **9/9 mục `chuyển VS3` đã đóng sạch 100%**!), QUEUE **753 hàng** (`R44` 42 báo cáo).

## 2. Sóng 104 Đang mở trên `origin/track/v2.0` (`VD-486` — Phát hành Pre-Release `v2.0.0-beta.1`)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-486`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 100–103** | **`ST-409a..ST-412f`** (`76977d32`) | **DONE 100%** | Trọn bộ `ADR-012`/`013`/`014` + `9/9` VS3 + 7/7 cổng gồm `psvn` Windows EXIT 0. |
| **`track/v2.0` · Sóng 104 (chạy NGAY)** | **`ST-413a`** (Bump `2.0.0-beta.1` + 2× `Cargo.lock` + `package.json` + `cache.rs` + `CHANGELOG.md` + gia cố `cache_fastpath.rs` Windows + trọn cổng `ps` & `psvn`) | **READY** | 1 commit sạch `H_code 2.0.0-beta.1` → xanh cổng `ps` + staging thử + `psvn` Windows EXIT 0 (`DIRTY=0`, `C:` ≥ 20G) → **DỪNG CỨNG trình A0 ký GO & cắt tag `v2.0.0-beta.1`**. |
| **`track/v2.0` · Sóng 104 (kế tiếp)** | **`ST-413b`** (Đóng gói Linux + Windows + `.vsix` + xuất bản GitHub Pre-Release `v2.0.0-beta.1` `--prerelease`) | **READY** | Chạy ngay sau khi A0 cắt tag `v2.0.0-beta.1`; giữ `v1.4.1` làm `Latest` ổn định. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 ≤ 40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
