<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-549` · **HOÀN TẤT SÓNG 151 `ST-465a..b` · `str.chars/from_chars` · API-STD 313/26 module · `869` QUEUE · SÓNG 152 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-549` | **ỔN ĐỊNH** | Sóng 151 ghép `--ff-only` từ `plan/std-str-chars`; `ST-465a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-str-chars`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 313`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 151 đã hoàn tất (`VD-549` — str chars)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-549`) · [`reports/R85-viscript.md`](reports/R85-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-465a`** | **DONE** | `str.chars` + `str.from_chars` (scalar Unicode, không grapheme; `from_chars` sai ⇒ `Err` nêu chỉ số); API-STD 313/26. |
| **`ST-465b`** | **DONE** | Tài liệu API-STD 313/26 + str chars; VD-549 + 869 hàng QUEUE. |

- **API-STD**: 311 → **313 hàm**, 26 module; `stdid_tests` 313; `stdlib_ty` 313; `api_dong_bang` 3/3.
- **Test**: 4 unit core + 1 test parity interp ≡ VM; 8/8 cổng tại `5d9457ca` (psvn 4330/4330).
- **Bài học**: `psvn` có thể treo sau rustdoc (không còn tiến trình cargo/vis) — kill phiên rồi chạy lại; lần 2 PASS 4330/4330.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 152 (`plan/vi-du-json-unicode`, đang chạy)**: 2 ví dụ `json-cau-hinh.vis` + `chuoi-unicode.vis`, smoke 36 → 44 ca; không đổi API.
