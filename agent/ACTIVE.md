<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-545` · **HOÀN TẤT SÓNG 147 `ST-461a..b` · `math.gcd/lcm/is_prime` · API-STD 307/26 module · `861` QUEUE · SÓNG 148 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-545` | **ỔN ĐỊNH** | Sóng 147 ghép `--ff-only` từ `plan/std-math-int`; `ST-461a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-math-int`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 307`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 147 đã hoàn tất (`VD-545` — math int)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-545`) · [`reports/R81-viscript.md`](reports/R81-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-461a`** | **DONE** | `math.gcd/lcm/is_prime`; `unsigned_abs` + `u128`, tràn ⇒ `VS0501`; Miller–Rabin tất định 12 cơ số; API-STD 307/26. |
| **`ST-461b`** | **DONE** | Tài liệu API-STD 307/26 + math int; VD-545 + 861 hàng QUEUE. |

- **API-STD**: 304 → **307 hàm**, 26 module; `stdid_tests` 307; `stdlib_ty` 307; `api_dong_bang` 3/3.
- **Test**: 5 unit core (dãy giả nguyên tố mạnh, Mersenne 2^61-1) + 2 test parity; 8/8 cổng tại `3f8b0c2b` (psvn 4322/4322).
- **Bài học**: clippy 1.100 bắt `n % p == 0` — dùng `is_multiple_of` từ đầu.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 148 (`plan/vi-du-version-math`, đang chạy)**: 2 ví dụ `version-gate.vis` + `bao-cao-so.vis`, smoke 24 → 32 ca; không đổi API.
