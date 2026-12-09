<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-538` · **HOÀN TẤT SÓNG 140 `ST-454a..b` · `env.get_or/require/parse` · API-STD 294/24 module · `847` QUEUE · SÓNG 141 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-538` | **ỔN ĐỊNH** | Sóng 140 ghép `--ff-only` từ `plan/std-env-utils`; `ST-454a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-env-utils`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 294`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 140 đã hoàn tất (`VD-538` — `env.get_or`/`require`/`parse`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-538`) · [`reports/R74-viscript.md`](reports/R74-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-454a`** | **DONE** | `env.get_or`/`env.require`/`env.parse` (.env: comment/export/quote/escape, last-wins, lỗi kèm dòng); API-STD 294/24. |
| **`ST-454b`** | **DONE** | Tài liệu API-STD 294/24 + env utils; VD-538 + 847 hàng QUEUE. |

- **API-STD**: 291 → **294 hàm**, 24 module; `stdid_tests` 294; `stdlib_ty` 294; `api_dong_bang` 3/3.
- **Test**: 3 unit core + CLI parity interp ≡ VM; 8/8 cổng (workspace test đơn sau 1 flake tải).
- **Bài học**: test timing `vd270_test_slowest` có thể đỏ dưới tải đồng thời dù sản phẩm đúng — ghi nhận, không nới ngưỡng.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 141 (`plan/std-ini`, đang chạy)**: `ini.parse`/`ini.encode` (INI phẳng `section.key`), API-STD 296/25.
