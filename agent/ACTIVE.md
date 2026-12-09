<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-517` · **HOÀN TẤT SÓNG 120 `ST-434a..b` · `std.rand` 8 HÀM · API-STD 235 · 8/8 CỔNG `ps`+`psvn` · `806` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-517` | **ỔN ĐỊNH** | Sóng 120 ghép `--ff-only` từ `plan/std-rand`; `ST-434a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-rand`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 235`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 120 đã hoàn tất (`VD-517` — `std.rand`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-517`) · [`reports/R54-viscript.md`](reports/R54-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-434a`** | **DONE** | `RandHost` (SplitMix64 → Xoshiro256**, seed time/pid/counter) + 8 hàm `std.rand`: `seeded`, `int`, `float`, `bool`, `bytes`, `uuid`, `choice`, `shuffle`; `int` khoảng đóng rejection sampling, `float` `[0,1)`, `bytes` ≤ 1 MiB, `uuid` v4 hình thức, `choice([])` trap; API-STD 235. |
| **`ST-434b`** | **DONE** | Tài liệu SPEC/CHEAT-SHEET/README/COMPAT 235 hàm/16 module; CLI parity interp≡VM cùng seed + interp 2 lần; VD-517 + 806 hàng QUEUE. |

- **API-STD**: 227 → **235 hàm**; `stdid_tests` 235/235; `api_dong_bang` 3/3; `host_parity` PASS.
- **Test**: unit `st420a_tests` (seed cố định, biên i64, min>max, UUID format/version, thiếu host ⇒ `VS0604`) + CLI parity `stdlib_it/rand.rs`; 8/8 cổng `ps`+`psvn`.
- **Bài học**: PRNG phải **seed tường minh** cho parity; state nằm trong host instance, không global/thread-local. `uuid` chỉ là hình thức v4, tài liệu phải nói rõ **không phải CSPRNG**.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ `regex-lite` ở Sóng 120), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 121 (`plan/std-time-io`, dự kiến)**: `time.sleep_ms` **sync-only** (guard frame async trả `Err` rõ, validate âm/cap) + `std.io.read_stdin` (cap 8 MiB). Hoãn `std.proc` async/spawn vì `exec.*`/`Ngoai` đã có MVP đồng bộ; timer động production là sóng riêng.
