<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-472` · **Hậu kiểm `VD-471`, Mở Sóng 98 Bản vá Đồng bộ `v1.4.1` (`ST-407a..d`) & Khung Tiền thiết kế `v2.0.0` (VS4)**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Hậu kiểm 4 mốc phát hành `1.x` (`VD-471` → `VD-472`)

| Mốc / Nhánh | Commit | Trạng thái | Ghi chú hậu kiểm A0 (`VD-472`) |
|---|---:|---|---|
| **`v1.1.0`** | `176926ba` | **ĐÃ TAG (giữ bất biến)** | Đợt 2A `ps`+`psvn` PASS 9/9 + `mps` `gate --fast` PASS (`st406-mps-gate-main.log`). |
| **`v1.2.0`** | `0f920703` | **ĐÃ TAG (giữ bất biến)** | `mps` `gate --fast` PASS; `track/v1.2` đã FF-merge vào `main` (chờ dọn nhánh remote). |
| **`v1.3.0`** | `2602cfb5` | **ĐÃ TAG (giữ bất biến)** | `mps` `gate --fast` PASS; `track/v1.3` đã FF-merge vào `main` (chờ dọn nhánh remote). |
| **`v1.4.0`** | `517b2fde` | **ĐÃ TAG (giữ bất biến)** | `mps` `gate --fast` PASS; **phát hiện 4 khoảng hở `F1..F4`** do cắt tắt Pre-Freeze Pha 1 (`Cargo.toml`/VS Code/`cache::PHIEN_BAN` còn `1.1.0`, sót `D1` `install.sh`/`ps1`, thiếu `CHANGELOG`/`R44`, chưa dọn `track/v1.*`) ⇒ **khắc phục tiến tới bằng bản vá `v1.4.1` (KHÔNG rewrite/re-tag)**. |
| **`main`** | `git rev-parse --short HEAD` | **ĐANG MỞ SÓNG 98 (`v1.4.1`)** | Hành lang 2 Pha `ST-407a..d` theo [`JOURNAL/huong-dan-song98-v141-hau-kiem-vd471.md`](JOURNAL/huong-dan-song98-v141-hau-kiem-vd471.md). |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `API-STD` = **176**, `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`**, QUEUE **726 hàng**.

## 2. Hành lang đang mở

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`main` · Sóng 98 (Pha 1)** | **`ST-407a`** (W1 · bump `1.4.1` + 2×`Cargo.lock` + `cache::PHIEN_BAN` + version tests) | **READY** | Khép `F1`: `vis --version == vis 1.4.1`, `visup --version == visup 1.4.1`, `bin/vis-release` nhận `1.4.1`, `assert_ne!` khoá `1.1.0`. |
| **`main` · Sóng 98 (Pha 1)** | **`ST-407b`** (W2 · gia cố `D1` `VD-470` cho `install.sh` & `install.ps1` + ≥ 3 ca hồi quy) | **READY** | Khép `F2`: lọc chặt `VER` `[0-9A-Za-z._-]`, tải về `visup.dl(.exe)`, thay thế nguyên tử `mv -f` Unix. |
| **`main` · Sóng 98 (Pha 1)** | **`ST-407c`** (W3 · đồng bộ `CHANGELOG`/`README`/`CHEAT-SHEET`/`vscode/README`) | **READY** | Khép `F3` phần docs: phủ đủ `v1.1.0–v1.4.1`, `24 crate`, `visup`; giữ `BLOCK_COUNT = 31`. |
| **`main` · Sóng 98 (Pha 2)** | **`ST-407d`** (W4 · 3-OS lượt 1 + staging `vis-release` `1.4.1` + dọn `track/v1.*` + `R44` + `tag-v141.md`) | **READY** | Chạy tuần tự trên `H_code 1.4.1` sau Pha 1; giữ `origin/plan/st309-qa`; **DỪNG CỨNG trình A0 cắt tag `v1.4.1` & GitHub Release**. |
| **Sau tag `v1.4.1`** | **Pha Thiết kế `v2.0.0` (VS4 · `ADR-012..014`)** | **CHỜ SAU `v1.4.1`** | Chỉ RFC/ADR (0 đụng mã `1.x`): `ADR-012` (M:N/GC/`chan(0)`), `ADR-013` (`vis.toml`/MVS/`LOCK_PHIEN_BAN=3`), `ADR-014` (hệ kiểu/`--strict-caps`/`vis migrate`). |

## 3. Luật Cứng Vĩnh viễn

- **Không rewrite lịch sử phát hành**: tags `v1.1.0`–`v1.4.0` và commit đã push không bị force-push/re-tag; **CẤM** Builder tự cắt tag `v1.4.1`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa`, đĩa `ps` ≥ 12 GB.
- **Bảo toàn hợp đồng `1.x` §1 ở `v1.4.1`**: `API-STD = 176`, `API-CODES = 56`, `VBC1 53+2`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`.
