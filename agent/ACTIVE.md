<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-541` · **HOÀN TẤT SÓNG 142–143 `ST-456a..b` + `ST-457a..b` · ví dụ ETL/log + `proc.run_with` · API-STD 297/25 module · `853` QUEUE · SÓNG 144 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-541` | **ỔN ĐỊNH** | Sóng 143 ghép `--ff-only` từ `plan/std-proc-with` (gồm Sóng 142); `ST-456a..b` + `ST-457a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-proc-with`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 297`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 142–143 đã hoàn tất (`VD-540` ví dụ ETL/log · `VD-541` `proc.run_with`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-540`, `VD-541`) · [`reports/R76-viscript.md`](reports/R76-viscript.md) · [`reports/R77-viscript.md`](reports/R77-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-456a`** | **DONE** | `vi-du/etl-sqlite.vis` (CSV→SQLite) + `vi-du/log-analyzer.vis` (regex captures); smoke 24 ca, 24/24 interp+VM. |
| **`ST-456b`** | **DONE** | README liệt kê 2 ví dụ; VD-540 + 851 hàng QUEUE. |
| **`ST-457a`** | **DONE** | `proc.run_with(cmd,args,stdin,cwd,env)`; host `Ngoai::chay_day_du_with`; API-STD 297/25; sửa rustdoc + test parity Windows. |
| **`ST-457b`** | **DONE** | Tài liệu API-STD 297/25 + `proc.run_with`; VD-541 + 853 hàng QUEUE. |

- **API-STD**: 296 → **297 hàm**, 25 module; `stdid_tests` 297; `stdlib_ty` 297; `api_dong_bang` 3/3.
- **Test**: smoke 24/24 (ps + psvn); CLI parity `run_with` xanh cả Linux/Windows; 8/8 cổng tại `09b786aa` (psvn 4299/4299).
- **Bài học**: không sửa cây làm việc khi cổng đang chạy; test đường dẫn phải dùng dấu hiệu tương đối để chạy được Windows.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 144 (`plan/std-list-analytics`, đang chạy)**: `list.frequency`/`list.group_by`/`list.partition` (closure `fn(T)->str`/`fn(T)->bool`), API-STD 300/25.
