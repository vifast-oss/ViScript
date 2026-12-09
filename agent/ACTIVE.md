<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-547` · **HOÀN TẤT SÓNG 149 `ST-463a..b` · `list.sort_desc/sort_by_desc` · API-STD 309/26 module · `865` QUEUE · SÓNG 150 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-547` | **ỔN ĐỊNH** | Sóng 149 ghép `--ff-only` từ `plan/std-list-sort-desc`; `ST-463a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-list-sort-desc`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 309`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 149 đã hoàn tất (`VD-547` — sort giảm dần)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-547`) · [`reports/R83-viscript.md`](reports/R83-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-463a`** | **DONE** | `list.sort_desc` + `sort_by_desc` (giảm dần **ổn định**, lõi `sap_xep_theo_khoa(desc=true)`); API-STD 309/26. |
| **`ST-463b`** | **DONE** | Tài liệu API-STD 309/26 + sort desc; VD-547 + 865 hàng QUEUE. |

- **API-STD**: 307 → **309 hàm**, 26 module; `stdid_tests` 309; `stdlib_ty` 309; `api_dong_bang` 3/3.
- **Test**: 2 test parity interp ≡ VM (int/str/rỗng/1 phần tử, ổn định khoá, trap NaN); 8/8 cổng tại `474683e8` (psvn 4324/4324).
- **Bài học**: giảm dần bằng đảo comparator, **không** `reverse()` — giữ ổn định.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 150 (`plan/std-fs-json`, đang chạy)**: `fs.read_json`/`fs.write_json` (JSON compact, strict), API-STD 311/26.
