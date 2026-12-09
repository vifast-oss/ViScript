<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-543` · **HOÀN TẤT SÓNG 145 `ST-459a..b` · `str.parse_bool/to_fixed` · API-STD 302/25 module · `857` QUEUE · SÓNG 146 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-543` | **ỔN ĐỊNH** | Sóng 145 ghép `--ff-only` từ `plan/std-str-parse`; `ST-459a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-str-parse`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 302`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 145 đã hoàn tất (`VD-543` — `str.parse_bool`/`to_fixed`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-543`) · [`reports/R79-viscript.md`](reports/R79-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-459a`** | **DONE** | `str.parse_bool` (đúng `true`/`false`), `str.to_fixed(f,n)` (0..=17, Err dữ liệu, `-0.0`/`NaN`/`inf`); API-STD 302/25. |
| **`ST-459b`** | **DONE** | Tài liệu API-STD 302/25 + 2 hàm; VD-543 + 857 hàng QUEUE. |

- **API-STD**: 300 → **302 hàm**, 25 module; `stdid_tests` 302; `stdlib_ty` 302; `api_dong_bang` 3/3.
- **Test**: 24 unit `str::parse::` + 2 test parity interp ≡ VM; 8/8 cổng tại `382051f5` (psvn 4307/4307).
- **Bài học**: clippy `approx_constant` bắt literal gần `π` trong test — dùng số trung tính.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 146 (`plan/std-semver`, đang chạy)**: module `std.semver` (`is_valid`, `compare`), API-STD 304/26.
