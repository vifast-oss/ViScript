<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-544` · **HOÀN TẤT SÓNG 146 `ST-460a..b` · module `std.semver` · API-STD 304/26 module · `859` QUEUE · SÓNG 147 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-544` | **ỔN ĐỊNH** | Sóng 146 ghép `--ff-only` từ `plan/std-semver`; `ST-460a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-semver`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 304`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 146 đã hoàn tất (`VD-544` — `std.semver`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-544`) · [`reports/R80-viscript.md`](reports/R80-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-460a`** | **DONE** | Module `std.semver`: `is_valid` + `compare` SemVer 2.0.0 (prerelease §11, bỏ qua build, lỗi ⇒ `Err` dữ liệu); module 26; API-STD 304. |
| **`ST-460b`** | **DONE** | Tài liệu API-STD 304/26 + `std.semver`; VD-544 + 859 hàng QUEUE. |

- **API-STD**: 302 → **304 hàm**, 25 → **26 module**; `stdid_tests` 304; `stdlib_ty` 304; `api_dong_bang` 3/3.
- **Test**: 6 unit core (dãy mẫu semver.org §11, pseudoprime/số dài) + 2 test parity; 8/8 cổng tại `117ff01f` (psvn 4315/4315).
- **Bài học**: parser tự viết phải khoá cả **leading zero** và **identifier rỗng**; thêm ca `alpha..1`.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 147 (`plan/std-math-int`, đang chạy)**: `math.gcd`/`lcm`/`is_prime` (Miller–Rabin 64-bit), API-STD 307/26.
