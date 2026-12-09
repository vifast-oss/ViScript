<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-516` · **HOÀN TẤT SÓNG 119 `ST-433a..b` · `std.http` v2 9 HÀM + `HttpResp` · API-STD 227 · 8/8 CỔNG `ps`+`psvn` · `804` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-516` | **ỔN ĐỊNH** | Sóng 119 ghép `--ff-only` từ `plan/std-http-v2`; `ST-433a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-http-v2`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 227`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 119 đã hoàn tất (`VD-516` — `std.http` v2)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-516`) · [`reports/R53-viscript.md`](reports/R53-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-433a`** | **DONE** | `HttpResp` + 9 hàm `std.http` v2: `get_resp[_timeout]`, `request[_timeout]`, `post`, `post_json`, `put`, `patch`, `delete`; trả `Ok` cho mọi mã HTTP, không tự redirect, Content-Length theo byte, chặn CR/LF, body ≤ 8 MiB; API-STD 227. |
| **`ST-433b`** | **DONE** | 7 ca E2E mock TCP parity interp≡VM; host_parity phủ 78 hàm host; SPEC/CHEAT-SHEET/README 227; async method mới trả `Err` rõ. |

- **API-STD**: 218 → **227 hàm**; `stdid_tests` 227/227; `api_dong_bang` 3/3; `host_parity` 13/13.
- **Test**: unit builder + 7 ca E2E; 8/8 cổng `ps`+`psvn`.
- **Bài học**: `ResultHead` cũ không đủ cho client thực dụng; vẫn giữ biểu diễn map để không đụng `Value 32 B`, nhưng đặt tên kiểu `HttpResp` rõ ràng.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ `regex-lite` ở Sóng 120), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 120 (`plan/std-rand`, dự kiến)**: `std.rand` 8 hàm qua `RandHost` (Xoshiro256**, seed cố định cho parity; **không phải CSPRNG**). Sau đó `std.proc`/`read_stdin`/`time.sleep_ms` và cân nhắc `v0.2.0`.
