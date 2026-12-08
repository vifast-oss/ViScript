<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-491` · **ĐÃ GHÉP `main` & CẮT TAG ANNOTATED `v2.0.0` GA! · Giữ Nhánh Bảo trì `release/v1.4` · Chạy `ST-415b` Xuất bản GitHub Release `v2.0.0` `Latest` & Báo cáo `R45`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-491`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`2.0.x` GA)** | Tag annotated **`v2.0.0`** (`H_code=266553ae`) | **ĐÃ TAG `v2.0.0` GA → CHẠY `ST-415b` RELEASE `Latest` & `R45`** | `ST-415a` (`266553ae`) xanh **8/8 cổng Pre-Freeze GA gồm `psvn` Windows lượt 1 EXIT 0**; ghép sạch 0 xung đột vào `main`; A0 ký **GO 100% GA** & cắt tag annotated **`v2.0.0`**! Bước cuối: `ST-415b` xuất bản **GitHub Release `v2.0.0` (`Latest`)**, E2E `ps`/`psvn`, nộp **`R45`** & dọn `track/v2.0`. |
| **`release/v1.4` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) · nhánh `03d3725f` | **BẢO TRÌ ỔN ĐỊNH** | Bảo toàn toàn bộ dòng `1.4.x` (`v1.4.1` vẫn sống trên GitHub Releases) cho bản vá bảo mật nếu cần. |

- **Kiến trúc & Chất lượng hiện hành (`v2.0.0` GA)**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 39/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/211/0/3/1 = 215`** (`9/9` `chuyển VS3` đóng sạch!), QUEUE **759 hàng** (`R44` 42 báo cáo → **`R45`** tại `ST-415b`).

## 2. Sóng 106 — Bước Cuối trên `origin/main` (`VD-491` — Xuất bản **`v2.0.0` GA**)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-491`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`main` · Sóng 100–105** | **`ST-409a..ST-414d`** | **DONE 100%** | Trọn bộ `ADR-012`/`013`/`014` + `9/9` VS3 + LSP/VSCode + E2E + fuzz 15,3M + dứt P0 deadlock. |
| **`main` · Sóng 106 (Bước 1)** | **`ST-415a`** (`266553ae` → ghép `main` → tag **`v2.0.0`**) | **DONE 100%** | 0 crate sót `beta.1`, `vis`/`visup 2.0.0`, cache `15c6a5db...`, 8/8 cổng xanh gồm `psvn` lượt 1; A0 đã cắt tag annotated **`v2.0.0`**! |
| **`main` · Sóng 106 (chạy NGAY)** | **`ST-415b`** (Đóng gói Linux + Windows + `.vsix` + GitHub Release **`v2.0.0` `Latest`** + E2E + báo cáo **`R45`** + dọn `track/v2.0`) | **READY** | Build từ đúng tag `v2.0.0`; `gh release create v2.0.0 --latest`; E2E `ps`/`psvn` (`vis 2.0.0`); nộp `R45` (`check_report.py --all` PASS) & xoá nhánh đã merge `origin/track/v2.0`. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 ≤ 40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
