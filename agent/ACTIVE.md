<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-553` · **HOÀN TẤT SÓNG 155 `ST-469a..b` · ví dụ tổng hợp · API-STD 315/26 module · `877` QUEUE · SÓNG 156 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-553` | **ỔN ĐỊNH** | Sóng 155 ghép `--ff-only` từ `plan/vi-du-tong-hop`; `ST-469a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/vi-du-tong-hop`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 315`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 155 đã hoàn tất (`VD-553` — ví dụ tổng hợp)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-553`) · [`reports/R89-viscript.md`](reports/R89-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-469a`** | **DONE** | `vi-du/tong-hop.vis` (reduce + sort_desc + map.invert); smoke 44 → 48 ca. |
| **`ST-469b`** | **DONE** | README liệt kê ví dụ; VD-553 + 877 hàng QUEUE. |

- **API-STD**: giữ **315 hàm**, 26 module.
- **Test**: smoke **48/48** (ps + psvn); gate 8/8 (ps) + psvn 4332/4332 @ `7171a951`.
- **Bài học**: ví dụ tổng hợp là cách kiểm chéo nhiều API mới cùng lúc (reduce/sort/invert).

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 156 (`plan/std-map-filter`, đang chạy)**: `map.filter` (lambda 2 tham số trả `bool`, `Ty::Fn2Bool`), API-STD 316/26.
