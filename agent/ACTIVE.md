<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-470` · **Toàn bộ 4 Nhánh `1.x` 100% `DONE` & ĐÓNG BĂNG** — chờ `mps` Đợt 2B)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Bốn Nhánh `1.x` Cách ly Fast-Forward (`VD-457` → `VD-470`)

| Nhánh | Mốc | Trạng thái | Tóm tắt bàn giao |
|---|---|---|---|
| **`main`** | **`v1.1.0`** | **ĐÓNG BĂNG (`176926ba`)** · chờ `mps` Đợt 2B | `#31` `vis.lock` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps`; Đợt 2A (`ps`+`psvn`) PASS 9/9. |
| **`track/v1.2`** | **`v1.2.0`** | **100% DONE & ĐÓNG BĂNG (`0f920703`)** | `ADR-004`/`005`/`006`, `SPEC.md`, `SO-NO.md` (`202/9`). Fast-forward sạch trên `main`. |
| **`track/v1.3`** | **`v1.3.0`** | **100% DONE & ĐÓNG BĂNG (`2602cfb5`)** | `ADR-007`/`008`/`009`/`010`, `API-STD` 176, `SPEC.md`, `MIGRATION-v1-to-v13.md`. Fast-forward sạch trên `track/v1.2`. |
| **`track/v1.4`** | **`v1.4.0`** | **100% DONE + ĐÁNH BÓNG & TÁI ĐÓNG BĂNG (`VD-470`)** | `ADR-011` **`visup`** (`ST-403a..d`, `ST-404a..d`, `ST-405a..c`, `ST-406a..c` `DONE` 100%): tải mạng SHA-256 `install.sh`/`install.ps1` + chạy PowerShell thật trên `psvn`, 0% `ETXTBSY` đa luồng, `VISUP_CA_CERT` + test TLS `rustls`, `show`/`list --json`, `SPEC.md` §9.11 & §12.1. Fast-forward sạch trên `track/v1.3`. |

- **Kiến trúc & Chất lượng**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `API-STD` = **176**, `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`**, đĩa `ps` 15 GB trống, QUEUE **722 hàng**.

## 2. Công việc Chờ Mở Tiếp theo (Dây chuyền Cắt Tag `1.x` & `v2.0.0`)

| Thứ tự | Hạng mục | Điều kiện mở | Trạng thái |
|---|---|---|---|
| **1** | **Đợt 2B `mps` (macOS)** → `ST-394c`+`d` (`R44`) → tag **`v1.1.0`** trên `main` | Máy macOS `mps` rảnh | **CHỜ `mps`** |
| **2** | Ghép fast-forward `track/v1.2` → `main` + Pre-Freeze 3-OS (`R45`) → tag **`v1.2.0`** | Sau tag `v1.1.0` | **SẴN SÀNG** |
| **3** | Ghép fast-forward `track/v1.3` → `main` + Pre-Freeze 3-OS (`R46`) → tag **`v1.3.0`** | Sau tag `v1.2.0` | **SẴN SÀNG** |
| **4** | Ghép fast-forward `track/v1.4` → `main` + Pre-Freeze 3-OS (kèm gia cố nhỏ `D1` `VD-470`, `R47`) → tag **`v1.4.0`** | Sau tag `v1.3.0` | **SẴN SÀNG** |
| **5** | Thảo luận **Major ADR `v2.0.0` (VS4)** *(đồng thời thật, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`, `vis migrate`)* | Khi người dùng duyệt mở Chân trời 4 | **ĐỂ MỞ** |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly 4 nhánh đóng băng**: `main` (`176926ba`), `track/v1.2` (`0f920703`), `track/v1.3` (`2602cfb5`), `track/v1.4` (`VD-470`) đều đóng băng; không mở code mới khi chưa có `[ST-00]` của A0.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, đĩa `ps` ≥ 12 GB, **CẤM tự cắt `git tag`**.
