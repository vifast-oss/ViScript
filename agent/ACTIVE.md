<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-521` · **HOÀN TẤT SÓNG 124 `ST-438a..b` · `std.regex` 7 HÀM · API-STD 250 · 8/8 CỔNG `ps`+`psvn` · `814` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-521` | **ỔN ĐỊNH** | Sóng 124 ghép `--ff-only` từ `plan/std-regex`; `ST-438a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-regex`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 250`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 124 đã hoàn tất (`VD-521` — `std.regex`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-521`) · [`reports/R58-viscript.md`](reports/R58-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-438a`** | **DONE** | ADR duyệt `regex-lite 0.1.9` + `std.regex` 7 hàm `is_valid/is_match/find/find_all/replace_first/replace_all/split`; mẫu hỏng ⇒ `Err` dữ liệu; API-STD 250, MODULES 19. |
| **`ST-438b`** | **DONE** | Tài liệu API-STD/SPEC/CHEAT-SHEET/README/COMPAT 250 hàm/19 module + `std.regex`; VD-521 + 814 hàng QUEUE. |

- **API-STD**: 243 → **250 hàm**; `stdid_tests` 250/250; `api_dong_bang` 3/3; WASI/Windows PASS.
- **Test**: unit (mẫu hỏng, find/find_all/replace/split, Unicode) + CLI parity `stdlib_it/regex.rs`; 8/8 cổng.
- **Bài học**: test đếm thread toàn process có thể flake khi chạy song song; test đơn PASS, cần làm bền ở sóng QA sau. Regex chưa cache — ghi nợ có chủ đích.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 125 (`plan/std-url2`, dự kiến)**: `url.parse` (map thành phần) + `url.join` RFC 3986, thêm `Ty::ResultMapStrErr`. Sau đó `std.proc` MVP và mốc `v0.2.0`.
