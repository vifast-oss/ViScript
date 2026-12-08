<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-487` · **ĐÃ CẮT TAG ANNOTATED `v2.0.0-beta.1` (`061f37a9`) TRÊN `track/v2.0` · `ST-413a DONE` · MỞ `ST-413b` XUẤT BẢN GITHUB PRE-RELEASE**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-487`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ làm `Latest` ổn định cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | Tag **`v2.0.0-beta.1`** (`061f37a9`, `H_code=c7739c0d`) | **ĐÃ TAG `v2.0.0-beta.1` → CHẠY `ST-413b` PRE-RELEASE** | `ST-413a` (`c7739c0d`) xanh **7/7 cổng gồm `psvn` Windows lượt 1 EXIT 0** (`DIRTY=0`, `C:` 65G); A0 hiệu đính `CHANGELOG.md` (`[ST-00]` `061f37a9`, 0 byte mã đổi), ký **GO 100%** và **đã cắt tag annotated `v2.0.0-beta.1`** trên `origin/track/v2.0`! Bước cuối: `ST-413b` đóng gói & xuất bản **GitHub Pre-Release `v2.0.0-beta.1` (`--prerelease`)**. |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 39/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` **9/9 mục `chuyển VS3` đã đóng sạch 100%**!), QUEUE **753 hàng** (`R44` 42 báo cáo).

## 2. Sóng 104 Đang chạy trên `origin/track/v2.0` (`VD-487` — Xuất bản Pre-Release `v2.0.0-beta.1`)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-487`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 100–103** | **`ST-409a..ST-412f`** (`76977d32`) | **DONE 100%** | Trọn bộ `ADR-012`/`013`/`014` + `9/9` VS3 + 7/7 cổng gồm `psvn` Windows EXIT 0. |
| **`track/v2.0` · Sóng 104 (Bước 1)** | **`ST-413a`** (`c7739c0d` + `[ST-00]` `061f37a9` → tag **`v2.0.0-beta.1`**) | **DONE 100%** | 0 crate sót `2.0.0-alpha.1`, `vis`/`visup 2.0.0-beta.1`, cache `9f4ef49e...`, 7/7 cổng xanh gồm `psvn` lượt 1; A0 đã cắt tag annotated **`v2.0.0-beta.1`**! |
| **`track/v2.0` · Sóng 104 (chạy NGAY)** | **`ST-413b`** (Đóng gói Linux `ps` + Windows `psvn` + `.vsix` + `channel-beta.json` + `SHA256SUMS` & xuất bản GitHub Pre-Release `v2.0.0-beta.1` `--prerelease` + E2E) | **READY** | Build từ đúng tag `v2.0.0-beta.1@061f37a9`; `gh release create v2.0.0-beta.1 --prerelease` (giữ `v1.4.1` là `Latest`); smoke E2E `ps` & `psvn` + ghi `agent/JOURNAL/release-v200-beta1-e2e.md`. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 ≤ 40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
