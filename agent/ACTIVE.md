<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-508` · **HOÀN TẤT 100% SÓNG 113 `ST-425..427` · PHÁT HÀNH `v0.1.1` `Latest` 9 ASSET · MẶC ĐỊNH `vis run`/`vis test` = VM (+cache) · E2E `ps`/`psvn` PASS · `782/786` QUEUE `DONE` + 4 `READY` LỊCH SỬ · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-508`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-508` | **ỔN ĐỊNH** | Sóng 113 đã ghép `--ff-only` (`1e3ae317..5b1e15b8`), tag annotated **`v0.1.1` @ `5b1e15b8`**, Release **`v0.1.1` Latest** 9 asset. `v0.1.0` + Release `v0.1.0` giữ nguyên. |
| **`plan/dx-v011`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate trong `crates/`**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng** (0 tệp > 1.000), `BLOCK_COUNT = 31`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO` = `0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 113 đã hoàn tất (`VD-507`/`VD-508` — CLI DX nhanh & `v0.1.1`)

> Chi tiết & số đo: [`DECISIONS.md`](DECISIONS.md) (`VD-507`, `VD-508`) · [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md) · [`reports/R47-viscript.md`](reports/R47-viscript.md) · [`JOURNAL/release-v011-e2e.md`](JOURNAL/release-v011-e2e.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-425`** | **DONE** | `vis run`/`vis test` mặc định **VM (+cache)**; `--interp` escape hatch, `--vm` tương thích; `vis repl` giữ interp; test cache chứng minh đường mặc định ghi `.vbc`, `--interp` không. Vá hồi quy VM variadic `...rest` (gom `list` tại call-site, **0 đổi VBC1**); cách ly cache test `extern`; sửa test interp dùng `--interp`. |
| **`ST-426`** | **DONE** | `vis run -e '<mã>'`; tự định tuyến `vis <tệp.vis|.vish> [-- args…]` (kể cả cờ đứng trước tệp); shebang `#!...` dòng 1; 3 test CLI parity **VM ≡ interp**. |
| **`ST-427`** | **DONE** | Bump `0.1.0 → 0.1.1` (workspace + 2 `Cargo.lock` + VS Code + `PHIEN_BAN` + re-pin cache); cập nhật `CHANGELOG`/`README`/`COMPATIBILITY`/`VISUP`/`SPEC`; tag annotated **`v0.1.1`**; **GitHub Release `v0.1.1` `Latest` 9 asset**; E2E tải thật `ps`/`psvn` PASS; **`R47`** (45 báo cáo / 786 hàng QUEUE). |

- **Cổng**: `gate --fast` PASS `ps` + `psvn` (`GATE_EXIT=0`, `DIRTY=0`, `C:` 46G), `clippy -D warnings`, `dag`/`vscode`/`rules`, WASI `390/390 + 28/28 + 400×2`, `vis-diff 100k lech=0`, `fuzz_mutate`, `worker_leak_it`, `test/release`, `test/visup`, staging + `SHA256SUMS` 8/8.
- **E2E phát hành**: `install.sh`/`install.ps1` từ Release thật cài `vis`/`visup 0.1.1`; `visup update/default stable` PASS; chạy mặc định VM, `-e`, shebang, `--interp` — stdout khớp `ok/3/7`.
- **Giá trị người dùng thấy ngay**: VM nhanh hơn interp **4–19×** (official Sóng 112); đổi mặc định là thắng lợi lớn hơn mọi tối ưu vi mô.

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag `v0.1.0`, tag `v0.1.1` và 2 GitHub Release tương ứng; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **0 tệp `src/` > 1.000 dòng**, **`R8 = 37/40`**, `BLOCK_COUNT = 31`, R7 lưu log đo ngoài repo `/home/ps/vislogs/`, 1 `CARGO_TARGET_DIR` chung, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Giờ DeepSeek (`VD-287`)**: trong giờ cao điểm chỉ chạy nặng 0-LLM; phát triển/refactor mới vào giờ thấp điểm. Không polling tiến trình nền.
- **Sóng 114 (`VD-509`, `plan/perf-v5`)**: 3/4 lát `DONE` (`ST-428a` str.replace, `ST-428b` json boc, `ST-428d` sort_by); `ST-428c` sieve giữ `READY` (chỉ fuse inner marking loop, cần kiểm budget/deadline). A/B 4 bài: geomean **4,200→4,030 ms (−4,1%)**; stdout sha không đổi.
