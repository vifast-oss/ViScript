<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-471` · **Chốt phát hành v1.1.0–v1.4.0 theo uỷ quyền người dùng khi A0 vắng mặt**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 4 dòng phát hành `1.x` (sau VD-471)

| Nhánh / mốc | HEAD | Trạng thái | Tóm tắt |
|---|---:|---|---|
| **`main`** | **`517b2fde`** | **ĐÃ FF-MERGE & PHÁT HÀNH** | FF sạch `176926ba..517b2fde`; chứa toàn bộ chuỗi v1.1.0→v1.4.0. |
| **`track/v1.2`** | `0f920703` | **ĐÃ ĐÓNG BĂNG & GẮN TAG** | Fast-forward sạch trên `main` v1.1.0. |
| **`track/v1.3`** | `2602cfb5` | **ĐÃ ĐÓNG BĂNG & GẮN TAG** | Fast-forward sạch trên `track/v1.2`. |
| **`track/v1.4`** | `517b2fde` | **ĐÃ ĐÓNG BĂNG & GẮN TAG** | Fast-forward sạch trên `track/v1.3`; VD-470 tái đóng băng. |

- **Tags đã push origin**: `v1.1.0@176926ba`, `v1.2.0@0f920703`, `v1.3.0@2602cfb5`, `v1.4.0@517b2fde`.
- **Kiểm chứng mps (2026-12-03)**: `vis-dev gate --fast` PASS exit 0 trên cả 4 HEAD (`/home/ps/vislogs/st406-mps-gate-{main,v12,v13,v14}.log`); `mps` restore `12cf227c` DIRTY=0.
- **Bằng chứng trước đó**: Đợt 2A `ps`+`psvn` PASS 9/9 cho v1.1.0 (`st394c-*`); Sóng 97 ps/psvn/vis-targets --wasm xanh cho v1.4.0 (`st406-*`).
- **Kiến trúc & Chất lượng**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `API-STD` = **176**, `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`**, QUEUE **722 hàng**.

## 2. Hành lang đang mở

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`main`** | **Sóng 83 · `ST-394c`+`ST-394d`** | **DONE (VD-471)** | Chốt phát hành theo uỷ quyền người dùng khi A0 vắng mặt; tags v1.1.0-v1.4.0 đã push, main FF-merged. R44/tag-v110 cũ không tạo; A0 có thể hậu kiểm. |
| **Tiếp theo** | **Major `v2.0.0` (VS4) / ADR-gated** | **CHỜ A0/CHỦ DỰ ÁN** | Soạn RFC/ADR cho runtime đồng thời thật M:N, `vis.toml`/MVS/`LOCK_PHIEN_BAN=3`, hệ kiểu & chuẩn hoá lỗi, `vis migrate` — chỉ thiết kế, không chạm phát hành `1.x`. |

## 3. Luật Cứng Vĩnh viễn

- **Không rewrite lịch sử phát hành**: tags `v1.1.0`–`v1.4.0` và commit đã push trên `main`/tracks không bị force-push/re-tag trừ sự cố bảo mật có quyết định rõ ràng.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, đĩa `ps` ≥ 12 GB.
- **Công việc mới trên `1.x`**: chỉ qua ADR/VD rõ ràng; không sửa mã phát hành retroactive ngoài hotfix được phê duyệt.
