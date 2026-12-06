<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-473` · **Sóng 98 `ST-407a..d` `DONE`, `NO-GO TẠM` `Q4` & Mở `ST-407e` Dọn đĩa `psvn` + Bổ sung `psvn`/`mps` trước Tag `v1.4.1`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái dòng `1.x` & Hồ sơ Pre-Freeze `v1.4.1` (`VD-473`)

| Mốc / Nhánh | Commit | Trạng thái | Ghi chú kiểm toán A0 (`VD-473`) |
|---|---:|---|---|
| **`v1.1.0`..`v1.4.0`** | `176926ba`..`517b2fde` | **ĐÃ TAG (giữ bất biến)** | 4 tag giữ nguyên không rewrite; 3 nhánh `origin/track/v1.{2,3,4}` đã xoá sạch (`VD-288`), giữ `origin/plan/st309-qa@623f3ba5`. |
| **`H_code 1.4.1`** | `0c1c29cf` / `d5dfd6af` | **ĐÓNG BĂNG (0 byte mã đổi)** | `ST-407a` (`dcb5f0bf`), `ST-407b` (`0c1c29cf`) sạch 100%; A0 hiệu đính trực tiếp 3 tệp docs `ST-407c` (`CHANGELOG`/`CHEAT-SHEET`/`vscode/README`) trong `[ST-00]` `VD-473`. |
| **Linux `ps` + WASI + Staging** | `d5dfd6af` | **PASS 100% (GO Q1/Q2/Q3/Q5)** | `gate --fast`, `net-sig` 3/3, `clippy`, `install_test.sh`, `release/run.sh`, `vscode-pack` (`v1.4.1`), staging `vis-release` (`vis 1.4.1`, `channel-stable.json` `"1.4.1"`), `vis-targets --wasm` (`400×2`, `390/390`), `vis-diff 100k lech=0`, `csv-join 22/22`, `R44` (`42/726`). |
| **Windows `psvn` & macOS `mps`** | `H_code 1.4.1` | **NO-GO TẠM Q4 → `ST-407e`** | `psvn`: đĩa `C:` đầy 100% (`476G/476G, Avail 0`, `target` ~`62G`) gây `os error 112`/flake `http148`. `mps`: máy bận (`4.99/7.45/6.73`). |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `API-STD` = **176**, `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`**, QUEUE **727 hàng** (`R44` 42 báo cáo).

## 2. Hành lang đang mở

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`main` · Sóng 98 (Đợt 2B)** | **`ST-407e`** (W4 · dọn `target` ~62G trên `psvn` + chạy trọn `psvn` & `mps` + cập nhật `tag-v141.md`) | **READY** | **0 sửa mã sản phẩm**, không sửa `R44` (`VD-142`); dọn `C:` `psvn` ≥ 20G trống → `gate --fast` + `net-sig` + PowerShell `install.ps1` thật + `mps` (khi rảnh) → **DỪNG CỨNG trình A0 ký GO Q4/Q6 & cắt tag `v1.4.1`**. |
| **Sau tag `v1.4.1`** | **Pha Thiết kế `v2.0.0` (VS4 · `ADR-012..014`)** | **CHỜ SAU `v1.4.1`** | Chỉ RFC/ADR (0 đụng mã `1.x`): `ADR-012` (M:N/GC/`chan(0)`), `ADR-013` (`vis.toml`/MVS/`LOCK_PHIEN_BAN=3`), `ADR-014` (hệ kiểu/`--strict-caps`/`vis migrate`). |

## 3. Luật Cứng Vĩnh viễn

- **Không rewrite lịch sử phát hành**: tags `v1.1.0`–`v1.4.0` và `R44` đã nộp không bị sửa/rewrite; **CẤM** Builder tự cắt tag `v1.4.1`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
- **Bảo toàn hợp đồng `1.x` §1 ở `v1.4.1`**: `API-STD = 176`, `API-CODES = 56`, `VBC1 53+2`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`.
