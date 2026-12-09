<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-530` · **HOÀN TẤT SÓNG 133 `ST-447a..c` · `std.toml` · API-STD 278/22 module · 8/8 CỔNG · `833` QUEUE · SÓNG 134 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-530` | **ỔN ĐỊNH** | Sóng 133 ghép `--ff-only` từ `plan/std-toml`; `ST-447a..c` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-toml`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 278`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 133 đã hoàn tất (`VD-530` — `std.toml`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-530`, `VD-531`) · [`reports/R67-viscript.md`](reports/R67-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-447a`** | **DONE** | `toml.decode`/`toml.encode`: TOML subset thực dụng (bảng, mảng bảng, dotted key, string/multiline, số hex/oct/bin, float inf/nan, array, inline table, comment); chống trùng bảng/khoá + sealed inline; API-STD 278/22. |
| **`ST-447b`** | **DONE** | Tài liệu API-STD 278/22 + `std.toml`; VD-530 + 832 hàng QUEUE. |
| **`ST-447c`** | **DONE** | Hotfix flake budget chunk `vs3_worker` stress (test-only); VD-531; psvn final 4269/4269 PASS. |

- **API-STD**: 276 → **278 hàm**, 22 module; `stdid_tests` 278; `stdlib_ty` 278; `api_dong_bang` 3/3.
- **Test**: 7 unit TOML + CLI parity interp ≡ VM; 8/8 cổng `ps`+`psvn` @ `8ad05377`.
- **Bài học**: budget lease theo chunk khiến `used` không nhất thiết chạm `limit` khi cạn — test phải khẳng định **bất biến** (`used+remaining==limit`, `Ok==used`), không phải giá trị tuyệt đối.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 134 (`plan/std-args`, đang chạy)**: `args.parse`/`args.help` (spec `long|short:kind=default`, trả cây `Json`, không host), API-STD 280/23; hướng `v0.3.0`/Chặng 3.
