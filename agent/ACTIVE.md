<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-520` · **HOÀN TẤT SÓNG 123 `ST-437a..b` · `std.csv` 2 HÀM · API-STD 243 · 8/8 CỔNG `ps`+`psvn` · `812` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-520` | **ỔN ĐỊNH** | Sóng 123 ghép `--ff-only` từ `plan/std-csv`; `ST-437a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-csv`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 243`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 123 đã hoàn tất (`VD-520` — `std.csv`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-520`) · [`reports/R57-viscript.md`](reports/R57-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-437a`** | **DONE** | `std.csv` RFC 4180: `parse` (quote kép, CR/LF, BOM, lỗi quote ⇒ `Err` dữ liệu) + `encode` (quote tối thiểu, CRLF, không CRLF cuối); `Ty::ResultListListStrErr`; API-STD 243, MODULES 18. |
| **`ST-437b`** | **DONE** | Tài liệu API-STD/SPEC/CHEAT-SHEET/README/COMPAT 243 hàm/18 module + `std.csv`; VD-520 + 812 hàng QUEUE. |

- **API-STD**: 241 → **243 hàm**; `stdid_tests` 243/243; `api_dong_bang` 3/3; không đụng host/WASI.
- **Test**: unit parser/encoder (CRLF/LF, quote lồng, field nhiều dòng, input rỗng, quote hỏng) + CLI parity `stdlib_it/csv.rs`; 8/8 cổng `ps`+`psvn`.
- **Bài học**: parser trạng thái cần test input rỗng/dòng trống riêng; thêm `Ty` mới phải cập nhật cả `api_dong_bang` và nhóm “chỉ giá trị trả” của `kiem_arg`.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ `regex-lite` ở Sóng 120), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 124 (`plan/std-regex`, dự kiến)**: `regex.is_valid/is_match/find/find_all/replace_first/replace_all/split` dùng ngoại lệ `regex-lite` đã duyệt; test biên mẫu hỏng/Unicode. Sau đó `std.proc` MVP và mốc `v0.2.0`.
