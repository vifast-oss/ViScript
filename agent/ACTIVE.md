<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-474` · **ĐÃ TAG `v1.4.1`, Khép Trọn Dòng `1.x` & Chờ Mở `v2.0.0` (VS4) / GitHub Release**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Chuỗi phát hành dòng `1.x` (đã khép hoàn chỉnh tại `v1.4.1`)

| Mốc / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|
| **`v1.0.0` GA** | `2026-12-01` | **ĐÃ TAG** | Nền hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md)), `R43`. |
| **`v1.1.0`..`v1.4.0`** | `176926ba`..`517b2fde` | **ĐÃ TAG (bất biến)** | `v1.1.0` (`#31`, `cmd --help`, `#119`), `v1.2.0` (`ADR-004`–`006`, đóng 6 VS3), `v1.3.0` (`ADR-007`–`010`, `API-STD 176`), `v1.4.0` (`ADR-011` `visup`). 3 nhánh `origin/track/v1.{2,3,4}` đã dọn sạch (`VD-288`), giữ `origin/plan/st309-qa@623f3ba5`. |
| **`v1.4.1`** | `git rev-parse --short HEAD` (`VD-474`) | **ĐÃ TAG (GO có phạm vi)** | Đồng bộ tuyệt đối phiên bản/2×`Cargo.lock`/VS Code/cache `PHIEN_BAN` (`1.4.1`, `assert_ne!` `1.1.0`), khép phòng thủ `D1` `install.sh`/`install.ps1`, hiệu đính sạch `CHANGELOG`/`CHEAT-SHEET`/`vscode/README`, `ps` PASS 100% + staging `vis 1.4.1`/`channel-stable.json` `"1.4.1"`, `psvn` `64G` trống + `net-sig` 43/43 + `install.ps1` 3/3 PASS, `R44` (`42/727`). **2 caveat minh bạch (`tag-v141.md`)**: flake timing `http148` đo bọc ngoài `CreateProcess` trên `psvn` (0 lỗi mã) & `mps` bận thừa kế `v1.4.0@517b2fde`. |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `API-STD` = **176**, `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`**, QUEUE **727/727 hàng `DONE`** (`R44` 42 báo cáo).

## 2. Bước kế tiếp (CHỜ CHỦ DỰ ÁN CHỐT ƯU TIÊN)

| Hạng mục | Trạng thái | Ghi chú |
|---|---:|---|
| **Hậu kiểm nhẹ (tùy chọn)** | **THEO DÕI** | (1) Chạy 1× `mps` `gate --fast` khi rảnh; (2) Cải tiến test `http148` (`http.rs:782-793`) đo `time.monotonic_ms()` nội bộ loại nhiễu `CreateProcess` Windows. |
| **Hướng A — GitHub Release `v1.4.1`** | **CHỜ CHỦ DỰ ÁN** | Đóng gói + xuất bản binary `.tar.gz`/`.zip` + `SHA256SUMS` + `channel-stable.json` + `.vsix` + `install.sh`/`install.ps1` lên GitHub Releases `v1.4.1`. |
| **Hướng B — Pha Thiết kế `v2.0.0` (VS4 · `ADR-012..014`)** | **CHỜ CHỦ DỰ ÁN** | Chỉ RFC/ADR (0 đụng mã `1.x`): `ADR-012` (M:N/GC/`chan(0)`), `ADR-013` (`vis.toml`/MVS/`LOCK_PHIEN_BAN=3`), `ADR-014` (hệ kiểu/`--strict-caps`/`vis migrate`). |

## 3. Luật Cứng Vĩnh viễn

- **Không rewrite lịch sử phát hành**: tags `v1.0.0`–`v1.4.1` và `R44` đã nộp không bị sửa/rewrite.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
- **Bảo toàn hợp đồng `1.x` §1 trên `main`**: mọi thay đổi phá vỡ §1 chỉ được mở trên nhánh/track **`v2.0.0` (VS4)** sau khi ADR tương ứng được ký `ACCEPTED`.
