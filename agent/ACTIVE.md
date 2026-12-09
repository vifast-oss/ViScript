<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-542` · **HOÀN TẤT SÓNG 144 `ST-458a..b` · `list.frequency/group_by/partition` · API-STD 300/25 module · `855` QUEUE · SÓNG 145 ĐANG CHẠY**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-542` | **ỔN ĐỊNH** | Sóng 144 ghép `--ff-only` từ `plan/std-list-analytics`; `ST-458a..b` `DONE`. Tag/Release `v0.2.0` @ `215610b7` (9 asset) giữ nguyên. |
| **`plan/std-list-analytics`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 300`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 144 đã hoàn tất (`VD-542` — list analytics)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-542`) · [`reports/R78-viscript.md`](reports/R78-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-458a`** | **DONE** | `list.frequency`/`group_by`/`partition`; `Ty::FnStr`/`FnBool`; giữ thứ tự xuất hiện đầu; khoá/lọc sai kiểu ⇒ `VS0501`; API-STD 300/25. |
| **`ST-458b`** | **DONE** | Tài liệu API-STD 300/25 + list analytics; VD-542 + 855 hàng QUEUE. |

- **API-STD**: 297 → **300 hàm**, 25 module; `stdid_tests` 300; `stdlib_ty` 300; `api_dong_bang` 3/3.
- **Test**: 2 test parity interp ≡ VM (8 ca thành công + 2 ca trap); 8/8 cổng tại `2488255c` (psvn 4301/4301).
- **Bài học**: so stderr giữa hai engine phải dùng **cùng một tệp** (đường dẫn tạm khác nhau sẽ lệch byte).

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 145 (`plan/std-str-parse`, đang chạy)**: `str.parse_bool` + `str.to_fixed`, API-STD 302/25.
