<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-490` · **Sóng 105 `DONE` 100% (`eae6dc17`, Dứt P0 Deadlock `VIS_WORKERS=4`) · MỞ SÓNG 106 (`ST-415a..b`) ĐÓNG BĂNG & PHÁT HÀNH CHÍNH THỨC `v2.0.0` GA!**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-490`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · `Latest`** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`); sẽ tạo nhánh bảo trì `release/v1.4` trước khi ghép `v2.0.0` GA vào `main`. |
| **`track/v2.0` (VS4)** | Pre-Release **`v2.0.0-beta.1`** · HEAD `eae6dc17` | **SÓNG 105 `DONE` 100% → MỞ SÓNG 106 `v2.0.0` GA** | `ST-414d` (`eae6dc17`) dứt sạch P0 deadlock `interp + VIS_WORKERS=4` (`INTERP_FIXED_OK`), `vis-lsp` 184/184, `v20_e2e` 5/5, `clippy -D warnings` 0 warning, docs `v2.0` chuẩn 100%, `SO-NO` `0 VS3`, atomic `mau.wasm` Windows ⇒ **Sẵn sàng 100% đóng băng & phát hành `v2.0.0` GA!** |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 39/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/211/0/3/1 = 215`** trên `track/v2.0` (`9/9` `chuyển VS3` đóng sạch!), QUEUE **759 hàng** (`R44` 42 báo cáo → **`R45`** tại `ST-415b`).

## 2. Sóng 106 Đang mở (`VD-490` — Đóng băng & Phát hành Chính thức **`v2.0.0` GA**)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-490`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 100–105** | **`ST-409a..ST-414d`** (`eae6dc17`) | **DONE 100%** | Trọn bộ `ADR-012`/`013`/`014` + `9/9` VS3 + Pre-Release `v2.0.0-beta.1` sống + LSP/VSCode + E2E + fuzz 15,3M + dứt P0 deadlock. |
| **`track/v2.0` · Sóng 106 (chạy NGAY)** | **`ST-415a`** (Đóng băng `H_code v2.0.0`: bump `2.0.0` + 2× `Cargo.lock` + `package.json` + re-pin `cache.rs` + `CHANGELOG.md`/docs + trọn **8/8 cổng Pre-Freeze GA** gồm `psvn` Windows) | **READY** | CHỈ trên `origin/track/v2.0` → `vis`/`visup 2.0.0`, 0 crate sót `beta.1`, xanh 8/8 cổng gồm `psvn` lượt 1 EXIT 0 → **DỪNG CỨNG trình A0 ghép `main` (`release/v1.4`), ký GO GA & cắt tag `v2.0.0`**. |
| **`main` · Sóng 106 (kế tiếp)** | **`ST-415b`** (Đóng gói Linux + Windows + `.vsix` + GitHub Release **`v2.0.0` `Latest`** + E2E + báo cáo **`R45`** + dọn `track/v2.0`) | **READY** | Chạy ngay sau khi A0 ghép `main` & cắt tag annotated `v2.0.0`. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 ≤ 40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
