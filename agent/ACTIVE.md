<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-528` · **HOÀN TẤT SÓNG 131 `ST-445a..b` · `std.bytes` · API-STD 268/21 module · 8/8 CỔNG · `828` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-528` | **ỔN ĐỊNH** | Sóng 131 ghép `--ff-only` từ `plan/std-bytes`; `ST-445a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-bytes`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 268`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 131 đã hoàn tất (`VD-528` — `std.bytes` trên kiểu `bytes` thật)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-528`) · [`reports/R65-viscript.md`](reports/R65-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-445a`** | **DONE** | `std.bytes` 10 hàm trên `Value::Bytes`/`Type::Bytes`; thêm `Ty::Bytes`; slice Python clamp, `to_str` UTF-8 strict, `hex` thường, `list` bytes→list[int], `index_of` dãy con; API-STD 268. |
| **`ST-445b`** | **DONE** | Tài liệu API-STD 268/21 module + `std.bytes`; VD-528 + 828 hàng QUEUE. |

- **API-STD**: 258 → **268 hàm**, 20 → **21 module**; `stdid_tests` 268; `stdlib_ty` 268; `api_dong_bang` 3/3.
- **Test**: 4 unit + CLI parity 10 hàm; 8/8 cổng `ps`+`psvn`.
- **Bài học**: `Value::Bytes`/`Type::Bytes` đã có sẵn — không thêm variant; chỉ cần `Ty::Bytes` cho chữ ký stdlib.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 132 (`plan/std-json-helpers`, dự kiến)**: 8 helper `std.json` (`get_path/as_str/as_int/as_float/as_bool/as_list/as_map/is_null`) trên enum `Json`, hướng `v0.3.0`.
