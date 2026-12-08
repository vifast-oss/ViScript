<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-492` · **PHÁT HÀNH CHÍNH THỨC `ViScript v2.0.0` GA HOÀN TẤT 100%! · GitHub Release `v2.0.0` (`Latest`) Sống · `R45` 43/759 · `0` Nợ Mở / `0` VS3**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-492`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`2.0.x` GA)** | Tag **`v2.0.0`** (`f7b89b39`) + Release **`Latest`** sống | **HOÀN TẤT 100% · IDLE SẠCH** | **GitHub Release `v2.0.0` (`Latest`)** sống đủ 9 asset Linux/Windows/`.vsix`/`channel-stable.json`/`install.{sh,ps1}`/`SHA256SUMS` (`releases/tag/v2.0.0`), E2E tải thật PASS cả `ps` Linux (`vis 2.0.0`, `VIS_WORKERS=4`) & `psvn` Windows (`DIRTY=0`, `C:` 65G), báo cáo **`R45`** phủ đủ **43 báo cáo / 759 hàng QUEUE**; `origin/track/v2.0` đã dọn sạch theo `VD-288`. |
| **`release/v1.4` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) · nhánh `03d3725f` | **BẢO TRÌ ỔN ĐỊNH** | Bảo toàn toàn bộ dòng `1.4.x` (`v1.4.1` vẫn sống trên GitHub Releases) cho bản vá bảo mật nếu cần. |

- **Kiến trúc & Chất lượng hiện hành (`v2.0.0` GA)**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, R1..R10 PASS, **R8 = 39/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`** (`0 mở`, `0 chuyển VS3`!), QUEUE **759/759 `DONE`** (`R45` 43 báo cáo).

## 2. Kết quả Chu kỳ `v2.0.0` GA (`VD-492` — Toàn bộ Sóng 100–106 `DONE` 100%)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-492`) · Báo cáo chính thức: [`agent/reports/R45-viscript.md`](reports/R45-viscript.md)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`main` · Sóng 100–105** | **`ST-409a..ST-414d`** | **DONE 100%** | Trọn bộ `ADR-012`/`013`/`014` + `9/9` VS3 + LSP/VSCode + E2E + fuzz 15,3M + dứt P0 deadlock `VIS_WORKERS=4`. |
| **`main` · Sóng 106 (Bước 1)** | **`ST-415a`** (`266553ae` → ghép `main` → tag **`v2.0.0`**) | **DONE 100%** | 8/8 cổng Pre-Freeze GA xanh gồm `psvn` lượt 1; tạo `origin/release/v1.4`; A0 cắt tag annotated **`v2.0.0`** (`f7b89b39`). |
| **`main` · Sóng 106 (Bước 2)** | **`ST-415b`** (`0c44e18f` → Release **`v2.0.0` `Latest`** + **`R45`**) | **DONE 100%** | 9 asset + `channel-stable.json` khớp SHA-256 live, E2E `ps`/`psvn` PASS, `R45` (43/759) PASS, đã dọn `origin/track/v2.0`. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 ≤ 40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
