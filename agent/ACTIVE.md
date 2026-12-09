<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-519` · **HOÀN TẤT SÓNG 122 `ST-436a..b` · `std.url` 4 HÀM · API-STD 241 · 8/8 CỔNG `ps`+`psvn` · `810` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-519` | **ỔN ĐỊNH** | Sóng 122 ghép `--ff-only` từ `plan/std-url`; `ST-436a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-url`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 241`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 122 đã hoàn tất (`VD-519` — `std.url`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-519`) · [`reports/R56-viscript.md`](reports/R56-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-436a`** | **DONE** | `std.url` 4 hàm thuần Rust: `encode` (unreserved RFC 3986, `%XX` hoa), `decode` (`%`/UTF-8 hỏng ⇒ `Err`, không đổi `+`), `parse_query` (`+`=space, last-wins, lenient), `build_query` (sắp khoá tất định); API-STD 241, MODULES 17. |
| **`ST-436b`** | **DONE** | Tài liệu API-STD/SPEC/CHEAT-SHEET/README/COMPAT 241 hàm/17 module + `std.url`; VD-519 + 810 hàng QUEUE. |

- **API-STD**: 237 → **241 hàm**; `stdid_tests` 241/241; `api_dong_bang` 3/3; không đụng host/WASI.
- **Test**: unit `dispatch/url.rs` (encode/decode biên, `%` hỏng, `+`, last-wins, build sắp khoá) + CLI parity `stdlib_it/url.rs`; 8/8 cổng `ps`+`psvn`.
- **Bài học**: hàm thuần chuỗi nên có unit ngay trong module dispatch + 1 ca parity CLI; không cần host trait mới.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ `regex-lite` ở Sóng 120), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 123 (`plan/std-csv`, dự kiến)**: `csv.parse`/`csv.encode` RFC 4180 (quote, CRLF, field chứa dấu phẩy/quote/xuống dòng); thêm `Ty::ResultListListStrErr`. Sau đó `std.proc` MVP và mốc `v0.2.0`.
