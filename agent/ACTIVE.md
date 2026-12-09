<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-513` · **HOÀN TẤT SÓNG 116 `ST-430a..d` · `str_concat` −98,8% · `set_ops` −7,9% · `json` −2,3% · 10 BÀI CŨ GEOMEAN −0,6% · 8/8 CỔNG `ps`+`psvn` · `798` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-513` | **ỔN ĐỊNH** | Sóng 116 ghép `--ff-only` từ `plan/perf-v7`; 4 task `ST-430a..d` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/perf-v7`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 116 đã hoàn tất (`VD-513` — string builder, `set_ops`, `json`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-513`) · [`reports/R50-viscript.md`](reports/R50-viscript.md) · [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-430d`** | **DONE** | `FastOp::StrAppendConstLocal` + tái dùng buffer trái cho `s = s + "..."`; bench mới **`str_concat` 129,0→1,485 ms (−98,8%)** — bỏ O(n²), 3 unit test, harness 11 bài. |
| **`ST-430a`** | **DONE** | Bỏ `mix64` trùng trong `bam_so` (`IdHash` đã trộn); **`set_ops` 0,598→0,551 ms (−7,9%)**. |
| **`ST-430c`** | **DONE** | `boc` dựng `Json` bằng `EnumArgs::One/Zero`, bỏ `Vec` tạm mỗi node; **`json_roundtrip` 8,093→7,903 ms (−2,3%)**. |
| **`ST-430b`** | **DONE** | **Không vá**: đo in-process 2M lookup vis ≈ Python (0,39 s vs 0,384 s); nút thắt là cấp phát key nội suy, `get_str`/index đã 0-alloc. |

- **A/B**: 10 bài cũ geomean **−0,6%** (trung tính); `str_concat` là ca mới nên báo tách riêng, không dùng geomean 11 bài (−33,7%) để tuyên truyền. `stdout` sha256 **11/11 không đổi**.
- **Cổng 8/8**: `gate --fast` PASS; `clippy --workspace --all-targets -D warnings` PASS; `cargo test --workspace` PASS; `vis-diff 100k lech=0`; `vis-targets --wasm` PASS (WASI 390/390, suite 28/28, conformance 400×2); `fuzz_mutate` + `worker_leak_it` PASS; `vis-bench-compare --self-test` 11/11; `psvn` gate PASS lần 2 (`vis-remote-exit=0`) sau một flake worker budget (`4745≠5000`, test đơn 3/3 PASS).

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ `regex-lite` ở Sóng 120), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 117 (`plan/std-sys-a`, dự kiến)**: `std.env` (get/has/vars/os/arch/home_dir/temp_dir) + `std.io` eprint/eprintln/is_tty qua host trait mới, default `VS0604` trên WASI; `proc.run`/`read_stdin`/`time.sleep_ms` dời sóng sau vì cần thiết kế timeout/cancel/frame (Iceman cross `VD-514`).
