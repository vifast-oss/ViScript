<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-518` · **HOÀN TẤT SÓNG 121 `ST-435a..b` · `time.sleep_ms` + `io.read_stdin` · API-STD 237 · 8/8 CỔNG `ps`+`psvn` · `808` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-518` | **ỔN ĐỊNH** | Sóng 121 ghép `--ff-only` từ `plan/std-time-io`; `ST-435a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-time-io`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 237`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 121 đã hoàn tất (`VD-518` — `time.sleep_ms` + `io.read_stdin`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-518`) · [`reports/R55-viscript.md`](reports/R55-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-435a`** | **DONE** | `time.sleep_ms` **sync-only** (0..=86.400.000 ms; âm/vượt trần/frame async ⇒ `Err` dữ liệu, không block) + `io.read_stdin` qua `IoHost` (EOF, cap 8 MiB, UTF-8 lossy, frame async ⇒ `Err`, thiếu host ⇒ `VS0604`); API-STD 237. |
| **`ST-435b`** | **DONE** | Tài liệu API-STD/SPEC/CHEAT-SHEET/README/COMPAT 237 hàm/16 module; VD-518 + 808 hàng QUEUE; host_parity 79 hàm. |

- **API-STD**: 235 → **237 hàm**; `stdid_tests` 237/237; `api_dong_bang` 3/3; `host_parity` 79/79.
- **Test**: unit `st420a_tests` (sleep 0/20 ms biên lỏng, âm/trần, frame Err; stdin mock/host lỗi/thiếu host) + CLI parity `stdlib_it/time_io.rs`; 8/8 cổng `ps`+`psvn`.
- **Bài học**: hàm chặn (`sleep`, đọc stdin) phải có **guard frame** và trả lỗi dữ liệu rõ; không để scheduler async bị treo. Hoãn `std.proc`/timer động tới sóng riêng.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ `regex-lite` ở Sóng 120), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 122 (`plan/std-url`, dự kiến)**: `url.encode`, `url.decode`, `url.parse_query`, `url.build_query` — thuần Rust, không host, không dep mới; test biên UTF-8/`%` hỏng. Sau đó cân nhắc `std.csv`/`std.proc` MVP và mốc `v0.2.0`.
