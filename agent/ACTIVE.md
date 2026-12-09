<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-515` · **HOÀN TẤT SÓNG 118 `ST-432a..b` · `std.env` 7 HÀM + `std.io` 3 HÀM · API-STD 218 · 8/8 CỔNG `ps`+`psvn` · `802` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-515` | **ỔN ĐỊNH** | Sóng 118 ghép `--ff-only` từ `plan/std-sys-a`; `ST-432a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-sys-a`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 218`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 118 đã hoàn tất (`VD-515` — `std.env` + `std.io`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-515`) · [`reports/R52-viscript.md`](reports/R52-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-432a`** | **DONE** | `EnvHost`/`IoHost` + `Host::env/io` (mặc định `None` ⇒ `VS0604`); `std.env` 7 hàm (`get/has/vars/os/arch/home_dir/temp_dir`) + `std.io` 3 hàm (`eprint/eprintln/is_tty`); native host an toàn non-UTF8, stderr thật, `is_tty` stdout; API-STD 218. |
| **`ST-432b`** | **DONE** | Wiring sync+async cho interp/VM/CLI bằng hàm `_sys` (hàm cũ giữ chữ ký); parity interp≡VM; cập nhật test `std.io` không còn hoãn; worker `>1`/WASI ⇒ `VS0604`. |

- **API-STD**: 208 → **218 hàm**; `MODULES` 15; `stdid_tests` 218/218; `api_dong_bang` 3/3.
- **Test**: unit host đầy đủ/thiếu host/lỗi dữ liệu + CLI parity 1 ca; 8/8 cổng `ps`+`psvn`.
- **Bài học**: host trait mới tốn công wiring nhưng giữ được ranh giới "mã không biết OS"; hàm `_sys` tránh phá 23 call site cũ.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ `regex-lite` ở Sóng 120), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 119 (`plan/std-http-v2`, dự kiến)**: `HttpResp`, `http.request`, `post/post_json/put/patch/delete/get_resp`, gzip/chunked, `cap[Net]`, SSRF/redirect an toàn; E2E mock TCP; mốc **`v0.2.0`**. `std.proc`/`read_stdin`/`time.sleep_ms` sau khi chốt timeout/cancel/frame.
