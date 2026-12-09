<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-539` · **HOÀN TẤT SÓNG 141 `ST-455a..b` · `std.ini` · API-STD 296/25 module · `849` QUEUE · SÓNG 142 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-539` | **ỔN ĐỊNH** | Sóng 141 ghép `--ff-only` từ `plan/std-ini2`; `ST-455a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-ini2`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 296`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 141 đã hoàn tất (`VD-539` — `std.ini`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-539`) · [`reports/R75-viscript.md`](reports/R75-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-455a`** | **DONE** | `ini.parse`/`ini.encode` (section, comment `;`/`#`, quote + escape, last-wins; phẳng `section.key`; encode tất định); module 25; API-STD 296. |
| **`ST-455b`** | **DONE** | Tài liệu API-STD 296/25 + `std.ini`; VD-539 + 849 hàng QUEUE. |

- **API-STD**: 294 → **296 hàm**, 25 module; `stdid_tests` 296; `stdlib_ty` 296; `api_dong_bang` 3/3.
- **Test**: 3 unit core + CLI parity interp ≡ VM; 8/8 cổng (`gate --fast` chạy lại sau 1 flake temp-file).
- **Bài học**: `gate --fast` có thể đỏ do tệp tạm `/tmp` biến mất dưới tải; chạy lại xác nhận trước khi kết luận.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 142 (`plan/vi-du-etl`, đang chạy)**: 2 ví dụ ETL SQLite + log analyzer (regex captures), smoke 24 ca; không đổi API.
