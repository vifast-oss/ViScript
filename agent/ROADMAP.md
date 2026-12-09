<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ROADMAP bàn giao — dòng ViScript

> **TRẠNG THÁI HIỆN HÀNH — 2026-12-09 (`VD-508` — HOÀN TẤT 100% SÓNG 113 `ST-425..427` · PHÁT HÀNH `v0.1.1` `Latest` 9 ASSET · MẶC ĐỊNH `vis run`/`vis test` = VM (+cache) · E2E `ps`/`psvn` PASS · `782/786` QUEUE `DONE` + 4 `READY` LỊCH SỬ · IDLE SẠCH). Đọc khối này, [`ACTIVE.md`](ACTIVE.md), [`reports/R47-viscript.md`](reports/R47-viscript.md), [`JOURNAL/release-v011-e2e.md`](JOURNAL/release-v011-e2e.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-508`) trước.**
> - **Sóng 113 (`ST-425..427` trên `plan/dx-v011`, ghép `--ff-only` `1e3ae317..5b1e15b8`, xoá nhánh theo `VD-288`)**: **`ST-425`** đổi mặc định `vis run`/`vis test` sang **VM (+cache)**, thêm `--interp` (giữ `--vm`), `vis repl` giữ interp, test cache hermetic + vá hồi quy VM variadic `...rest` tại call-site (0 đổi VBC1); **`ST-426`** `vis run -e`, tự định tuyến `vis <tệp.vis>`, shebang dòng 1 + 3 test parity; **`ST-427`** bump `0.1.1` (workspace + 2 lock + VS Code + cache `0.1.1+v011-2026-12-09`), cắt tag annotated **`v0.1.1`**, xuất bản **GitHub Release `v0.1.1` `Latest` 9 asset**, E2E tải thật `ps`/`psvn` PASS, nộp **`R47`** (45 báo cáo / 786 hàng QUEUE).
> - **Cổng**: `gate --fast` PASS `ps` + `psvn` (`DIRTY=0`, `C:` 46G), `clippy -D warnings`, dag/vscode/rules, WASI `390/390 + 28/28 + 400×2`, `vis-diff 100k lech=0`, `fuzz_mutate`, `worker_leak_it`, staging + `SHA256SUMS` 8/8. **Giá trị người dùng**: VM nhanh hơn interp **4–19×**, nay là mặc định.
> - **Bất biến**: 0 `unsafe`, 0 dep mới, `VBC1 VERSION = 2`, `Value` 32B, `R8 = 37/40`, max `src/` 996 dòng, `API-STD = 176`, `API-CODES = 57`; tag/Release `v0.1.0` giữ nguyên.
>
> **TỪ ĐÂY TRỞ XUỐNG LÀ LỊCH SỬ** — các khối `VD-*` cũ giữ nguyên theo `VD-142`; hiện trạng chỉ ở đầu tệp + `ACTIVE.md`/`DECISIONS.md`.
>
> *(Khối lịch sử `VD-507`, 2026-12-09, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI LỊCH SỬ — 2026-12-09 (`VD-507` — MỞ SÓNG 113 `plan/dx-v011`: CLI DX NHANH & PHÁT HÀNH `v0.1.1`, MẶC ĐỊNH `vis run`/`vis test` CHUYỂN SANG VM · QUEUE 786 = 783 `DONE` + 3 `READY`).**
> - **Sóng 113 (`ST-425..427` trên nhánh `plan/dx-v011`)**: **`ST-425`** đổi mặc định `vis run`/`vis test` sang VM (+cache), thêm `--interp` (giữ `--vm`), `vis repl` giữ interp + test CLI chứng minh cache; **`ST-426`** `vis run -e '<mã>'`, tự định tuyến `vis <file.vis>`, bỏ shebang dòng 1 ở lexer + test parity; **`ST-427`** phát hành `v0.1.1` (bump 4 nơi + re-pin cache + `CHANGELOG`, 8/8 cổng, tag annotated, GitHub Release `Latest` 9 asset, smoke E2E, `R47`).
> - **Căn cứ**: đo official Sóng 112 cho thấy `vis-interp` chậm hơn `vis-vm` **1,16×–22×** (geomean ~7×); đổi mặc định là thắng lợi người dùng thấy ngay, lớn hơn mọi tối ưu vi mô còn lại.
>
> *(Khối lịch sử `VD-506`, 2026-12-09, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-09 (`VD-506` — HOÀN TẤT 100% SÓNG 112 `ST-421a..d` + `ST-422..424` · TỐI ƯU ĐỢT 4 ĐÃ GHÉP `main` · OFFICIAL GEOMEAN `5,300 → 5,096 ms` (−3,8%) · A/B GHIM `−14,4%` · 8/8 CỔNG PASS · `783/783` QUEUE `DONE` · IDLE SẠCH). Đọc khối này, [`ACTIVE.md`](ACTIVE.md), [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-506`) trước.**
> - **Nghiệm thu & ghép `main` (`6ce2741b..4444607b`, 0 xung đột, xoá `plan/perf-v4` theo `VD-288`)**: 8 commit mã/docs (`ST-421a..d`, `ST-422..424`), 0 đổi VBC1, 0 `unsafe`, 0 dep mới, `Value` 32B, max `src/` 996 dòng. **8/8 cổng PASS** (`gate --fast`, `clippy -D warnings`, `cargo test --workspace` + `rules`/`dag`/`vscode` + R8, WASI sem `390/390` + suite `28/28` + conformance `400×2`, `vis-diff 100k lech=0`, `fuzz_mutate` + `worker_leak_it`, bench self-test + report-check `783` hàng, **`psvn` Windows EXIT 0 `DIRTY=0` `C:` 47G**).
> - **Hiệu năng**: official `ps` (load 0.67/0.72) geomean `runtime_ms` **5,300 → 5,096 ms (−3,8%)**; `set_ops` **1,092 → 0,669 (−38,7%)**, `stream_pipeline` **5,214 → 2,955 (−43,3%)**, `sort_records` **2,623 → 2,110 (−19,6%)**, `sieve` **4,483 → 3,874 (−13,6%)**, `fib_iter` 10,674 → 10,122 (0,96× Python). A/B ghim 1 nhân P: geomean **−14,4%**, `stream` **−43,9%**, `set_ops` **−28,3%**, `sort` **−21,8%**, `sha` **−21,4%**. `wall_ms` thắng Python **10/10**; KPI `3,8 ms` & `runtime ≥ 4/10` **chưa đạt** (ghi rõ).
> - **Chốt chiến lược Sóng 113 (`VD-507`)**: `vis-interp` chậm hơn `vis-vm` **1,16×–22×** (geomean ~7×) ⇒ **đổi mặc định `vis run`/`vis test` sang VM (+cache)**, `--interp` giữ làm engine tham chiếu; `vis repl` giữ interp. Đây là ST đầu tiên của Chặng 0 nối tiếp (`v0.1.1`).
>
> *(Khối lịch sử `VD-505`, 2026-12-09, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-09 (`VD-505` — MỞ SÓNG 112 `plan/perf-v4`: KHÉP TRỌN PHẦN HOÃN `ST-420c` + VỆ SINH `vm.rs` + ĐO LẠI BENCHMARK · QUEUE 783 = 776 `DONE` + 7 `READY`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-505`) trước.**
> - **Sóng 112 (`ST-421a..d` + `ST-422..424` trên nhánh cách ly `plan/perf-v4`, 0 đổi VBC1, 0 `unsafe`, 0 dep mới, `size_of::<Value>() == 32`, `R8 = 37/40`, `BLOCK_COUNT = 31`)**: **`ST-421a..d`** (stream 0-copy, 5 `FastOp` mới, `fast_interp` itoa + cấp phát sát, `VisMap` băm một lần & `Set/Map::clone` giữ chỉ mục) → **`ST-422`** (tách `vm/frame.rs`, `vm.rs` 1.042 → ≤ 950 dòng) → **`ST-423`** (`eval_vm_func_1_fast`, `Rc::get_mut`, map `get_str` 0-alloc, test biên, đo lại register-hoist) → **`ST-424`** (xanh trọn **8/8 cổng `ps` + `psvn`**, đo chính thức `ps`, cập nhật `docs/BENCHMARKS.md` S108→S112, ghép `main`).
> - **Số đo A/B nội bộ** (ghim 1 nhân P, median 9 vòng): `set_ops` **−31%**, `sha256_hash` **−21%**, `stream_pipeline` **−19%**, `sort_records` −8%, `sieve` −8%, geomean 10 bài **−9,2%**; so Python cùng phương pháp: `fib_iter` 0,65×, `sha256` 0,65×, `map_lookup` 1,01×, `fib_rec` 1,03×, `sieve` 1,18×, `sort_records` 1,24×, `json` 1,55×, `stream` 1,86×, `str_transform` 2,06×, `set_ops` 2,20× (geomean **1,24×**; bản gốc 1,33×).
>
> *(Khối lịch sử `VD-504`, 2026-12-09, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-09 (`VD-504` — HOÀN TẤT 100% SÓNG 111 `ST-420a..d` · TỐI ƯU HIỆU NĂNG ĐỢT 3 ĐÃ GHÉP `main` · GEOMEAN `5,300 ms` (−7,3%) · 8/8 CỔNG PASS · `776/776` QUEUE `DONE` · IDLE SẠCH). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-504`) trước.**
> - **Sóng 111 (`ST-420a..d`, Agent 2 thực thi toàn bộ trên nhánh cách ly `plan/perf-v3`, CẤM chạm `main`)**: **`ST-420a`** (`std.*` O(1) `&FUNCS[id.index()]` + `call_std_slice` 0-alloc `CallBuiltin` + `str.char_count`/`crypto::hex_lower` + JSON 1-pass `decode_strict_boc`/`json_strict`) → **`ST-420b`** (`VisSet`/`VisMap` `IdHash`+`mix64` + `intersect`/`diff` 1 lượt + `VisMap::get_str` + `sap_xep_theo_khoa` chuyên biệt `int`/`str`) → **`ST-420c`** (`vis-vm` v3: `FrameExtras` gọn `Frame` ≤ 48B, register-hoist `exec_fast_loop`, `eval_vm_func_1_fast`, `FastOp` mở rộng + unit test biên) → **`ST-420d`** (xanh trọn **8/8 cổng `ps` + `psvn` Windows**, đo chính thức `ps` i5-1235U, cập nhật `docs/BENCHMARKS.md` S108→S111, push `origin/plan/perf-v3` → **DỪNG CỨNG trình A0 kiểm toán & ghép `main`**). KPI: geomean `runtime_ms` ≤ `3,8 ms` (≥ 1,5× so S110), thắng Python ở `runtime_ms` ≥ 4/10 bài & `wall_ms` ≥ 9/10 bài.
>
> *(Khối lịch sử `VD-502`, 2026-12-09, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-09 (`VD-502` — HOÀN TẤT 100% SÓNG 110 `ST-419a..b` · TỐI ƯU LÕI `vis-vm` v2 ĐÃ GHÉP `main` (GEOMEAN `3,49×`, `wall_ms` THẮNG PYTHON `9/10`, 8/8 CỔNG PASS GỒM `psvn`) · `772/772` QUEUE `DONE` · IDLE SẠCH). Đọc khối này, [`ACTIVE.md`](ACTIVE.md), [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-502`) trước.**
> - **Nghiệm thu & ghép `main` (`3ffba3a2..e1fb9ca7`, 0 xung đột, đã xoá `origin/plan/perf-vm-v2` theo `VD-288`)**: A0 dựng lõi `vis-vm` v2 (`ST-419a`: khung phẳng `st`/`locals`, `loop_ends` lười, `Th` pool, `CapturedEnv::Shared`, `budget_fast_w`, `fast_ops.rs`, 24 `FastOp` + vòng trong gọn `exec_fast_loop`, `Host::call_1` + `StrJoin`/`ListSortBy`/`json_tai`, 0 đổi VBC1, 0 `unsafe`, 0 dep mới); Agent 2 kiểm toán bắt & vá lỗi biên `BindLocal` (3 điểm) + thêm 7 test biên (`ST-419b`, `vis-vm` 11/11 PASS) và xanh trọn **8/8 cổng** (`gate --fast`, `clippy -D warnings`, `cargo test --workspace`, WASI `390/390` + `400×2`, `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`, `fuzz_mutate`, `worker_leak_it` 50k, `psvn` Windows EXIT 0 `DIRTY=0` `C:` 49G).
> - **Hiệu năng chính thức trên `ps` (i5-1235U, S108 → S109 → S110)**: trung bình nhân `runtime_ms` **`19,981 → 15,521 → 5,717 ms` (`3,49×` so S108, `2,71×` so S109)**; `fib_iter` **9,918 ms (`0,81×` Python — nhanh hơn CPython!)**, `fib_rec` **29,039 ms (8,44×)**, `sieve` **4,269 ms (6,56×)**, `map_lookup` **22,401 ms (`2,85×` Rust `-O`)**, `set_ops` **1,289 ms (20,17×)**, `stream_pipeline` **5,081 ms (4,72×)**; **`wall_ms` thắng Python 9/10 bài**. Dự án trở về **IDLE SẠCH** (`772/772` QUEUE `DONE`, `R8 = 37/40`, max `src/` 967 dòng).
>
> *(Khối lịch sử `VD-500`/`VD-501`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-500`/`VD-501` — SÓNG 109 `DONE` 8/8 CỔNG GỒM `psvn` · MỞ SÓNG 110 `ST-419a..b` TRÊN NHÁNH `plan/perf-vm-v2`: TỐI ƯU LÕI `vis-vm` v2 · QUEUE 772 = 770 `DONE` + 2 `READY`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-500`/`VD-501`) trước.**
> - **Nghiệm thu Sóng 109 (`VD-500`, `a66aea12..9e98ea9c`)**: xanh trọn **8/8 cổng** gồm `psvn` Windows (`vis-remote-exit=0`, `DIRTY=0`, `C:` 61G); `VisSet` hạ `set_ops` **26,0 → 2,592 ms (10,03×)**, `VIS_TIME_US=1` hoạt động sạch, `wall_ms` thắng Python 3.14 **5/10 bài**; phần VM sâu chưa hoàn tất chuyển sang Sóng 110.
> - **Sóng 110 (`VD-501`, `ST-419a..b` trên nhánh cách ly `plan/perf-vm-v2`, 0 đổi VBC1, 0 `unsafe`, 0 dep mới, mọi `src/` ≤ 1.000 dòng)**: **`ST-419a`** (A0 dựng trực tiếp bản tối ưu lõi `vis-vm` chạy xanh trên `origin/plan/perf-vm-v2`: khung phẳng `st`/`locals`, `loop_ends: Option`, `Th` pool, lazy `Span`, `budget_fast_w`, `fast_ops.rs` `CallMethod`/`Index`/`Set`/`Interp`, `fast_code.rs` superinstructions trong RAM) → **`ST-419b`** (Agent 2 kiểm chứng/hoàn thiện, xanh trọn **8/8 cổng `ps` + `psvn`**, đo chính thức `ps` release & cập nhật `docs/BENCHMARKS.md` → **DỪNG CỨNG trình A0 review ghép `main`**).
>
> *(Khối lịch sử `VD-499`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-499` — MỞ SÓNG 109 `ST-418a..d` TRÊN `main`: TỐI ƯU HIỆU NĂNG TOÀN DIỆN `VisSet` + `vis-vm` + ĐƯỜNG NÓNG THỰC THI · QUEUE 770 = 766 `DONE` + 4 `READY`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-499`) trước.**
> - **Sóng 109 (`ST-418a..d` trên `origin/main`, 0 đổi VBC1 `VERSION = 2`, 0 `unsafe`, 0 dep mới, `size_of::<Value>() == 32`, mọi `src/` ≤ 1.000 dòng, `R8 = 37/40`, `BLOCK_COUNT = 31`)**: **`ST-418a`** (`VisSet` chỉ mục băm lười + CoW `O(1)` theo chuẩn `VisMap`, `gc.rs` sound, `set_ops` ≥ 15×–100×) → **`ST-418b`** (cache hằng `decoded_consts`, `ten_str` 0-alloc, ngăn xếp & `locals` phẳng `st_base`/`local_base`, `loop_ends: Option<Box<HashMap>>`, tối ưu closure `goi_ham_bytecode`) → **`ST-418c`** (dựng `Span` lười, `budget_fast_w`, `fast_ops.rs` cho `Int`/`Bool`/`List[Int]`/`Interp`/`CallMethod`, opt-in `VIS_TIME_US=1`) → **`ST-418d`** (đo lại chính thức trên `ps` release, cập nhật `docs/BENCHMARKS.md` Trước vs Sau, xanh trọn **8/8 cổng** gồm `vis-diff 100k lech=0`, WASI `400×2`, `fuzz_mutate`, `worker_leak_it` 50k và `psvn` Windows EXIT 0 → **DỪNG CỨNG trình A0 kiểm toán**).
>
> *(Khối lịch sử `VD-498`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-498` — HOÀN TẤT 100% SÓNG 108 `ST-417a..c` · XUẤT BẢN BỘ BENCHMARK ViScript vs Python 3 vs Rust & `docs/BENCHMARKS.md` · `766/766` QUEUE `DONE` · IDLE SẠCH). Đọc khối này, [`ACTIVE.md`](ACTIVE.md), [`docs/BENCHMARKS.md`](../docs/BENCHMARKS.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-498`) trước.**
> - **Nghiệm thu Sóng 108 `DONE` 100% (`0a6e74ce..67d6100f` trên `origin/main`, 0 byte sửa `crates/`)**: đủ 10 bài đo công bằng tại `test/bench/compare/` (8 bài 3 chiều thuần `std` 0 `unsafe` + 2 bài 2 chiều stdlib), harness `bin/vis-bench-compare` (5 engine, `runtime_ms`/`wall_ms`, A0 xác minh `--self-test` PASS 10 case), đo chính thức trên `ps` release `vis 0.1.0` vs Python 3.14.4 vs Rust 1.93.1 `-O` (`docs/BENCHMARKS.md` + link `README.md`/`docs/README.md`), trọn cổng xanh (`rules`, `doc-examples` `31`, `readme-examples` `10/10`, `report-check` `44/766`, `vis-dag-check` `24/5`, `vis-vscode-check` `v0.1.0`, `R8 = 37/40`).
> - **Phát hiện hiệu năng thực chứng**: `wall_ms` `vis-vm` thắng Python 3.14 ở 4/10 bài nhờ startup ~3 ms; đồng thời lộ rõ 2 điểm nghẽn lớn có ROI cao cho vòng tối ưu kế tiếp (`Value::Set` `O(N²)` chậm 135× và `vis-vm` `Frame` cấp phát 3–4 heap/call). Dự án ở trạng thái **IDLE SẠCH** (`766/766` QUEUE `DONE`).
>
> *(Khối lịch sử `VD-497`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-497` — MỞ SÓNG 108 `ST-417a..c` TRÊN `main`: BỘ BENCHMARK SO SÁNH CÔNG BẰNG ViScript vs Python 3 vs Rust (`-O`) · QUEUE 766 = 763 `DONE` + 3 `READY`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-497`) trước.**
> - **Sóng 108 (`ST-417a..c` trên `origin/main`, 0 sửa mã `crates/`, 0 `unsafe`, 0 dep mới, `R8 = 37/40`, `BLOCK_COUNT = 31`)**: **`ST-417a`** (10 bài đo công bằng tại `test/bench/compare/<tên>/`: 8 bài 3 chiều thuần `std` + 2 bài 2 chiều stdlib, parity `stdout` 100%, chạy xanh dưới `--strict-caps` & ngân sách mặc định 40M) → **`ST-417b`** (harness `bin/vis-bench-compare` đo 5 cấu hình `vis-interp`/`vis-vm`/`vis-vm-cached`/`python`/`rust`, tách `runtime_ms` & `wall_ms`, `--json`/`--markdown`/`--self-test`, tương thích `bin/vis-lock`, cập nhật `bin/README.md` & `test/README.md`) → **`ST-417c`** (đo chính thức trên `ps` release `target/release/vis`, lưu log/JSON thô ngoài repo `/home/ps/vislogs/`, xuất bản `docs/BENCHMARKS.md` + link `README.md`/`docs/README.md`, xanh trọn cổng → **DỪNG CỨNG trình A0 kiểm toán**).
>
> *(Khối lịch sử `VD-495`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-495` — HOÀN TẤT 100% SÓNG 107 & PHÁT HÀNH CÔNG KHAI ĐẦU TIÊN DUY NHẤT `ViScript v0.1.0` (`Latest`)! · `R46` 44/763 · 763/763 QUEUE `DONE` · `R8 = 37/40` · `0` `src/` > 1.000 LOC · `agent/` −26 MB · IDLE SẠCH). Đọc khối này, [`ACTIVE.md`](ACTIVE.md), [`reports/R46-viscript.md`](reports/R46-viscript.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-495`) trước.**
> - **Nghiệm thu `ST-416d` & Chốt Sóng 107 `DONE` 100% (`7c6e10b3` trên `origin/main`)**: **duy nhất 1 GitHub Release `v0.1.0` (`Latest`)** tại `releases/tag/v0.1.0` & **duy nhất 1 tag annotated `v0.1.0@0c1d8782`** sống đủ 9 asset Linux/Windows/`.vsix`/`channel-stable.json`/`install.{sh,ps1}`/`SHA256SUMS` (A0 xác minh live SHA-256 8/8 & chuẩn hoá lệnh cài trên ghi chú Release sống); smoke E2E tải thật PASS cả `ps` Linux (`vis 0.1.0`, `VIS_WORKERS=4` interp ≡ `--vm`) và `psvn` Windows (`DIRTY=0`, `C:` 65G; macOS `mps` bổ sung sau); nộp **`R46`** (`check_report.py --all` PASS **44 báo cáo / 763 hàng QUEUE**); remote còn đúng 2 nhánh chuẩn `main` & `plan/st309-qa`.
> - **Toàn cảnh kho `v0.1.0` sạch gọn**: **763/763 hàng QUEUE = `DONE`**, **`SO-NO` = `0/211/0/3/1 = 215`**, **24/24 workspace crate trong `crates/`** (+ `vis-host-wasm` độc lập, tất cả `0.1.0`), 0 `unsafe`, 0 dep Cargo mới, 0 tệp `src/` > 1.000 dòng (max 970), **`R8 = 37/40`**, `agent/` 12 MB (−26 MB), `.github/workflows/ci.yml`, `BLOCK_COUNT = 31`. Dự án ở trạng thái **IDLE SẠCH**, sẵn sàng đón người dùng đầu tiên hoặc mở chu kỳ `v0.1.1`/`v0.2.0` kế tiếp.
>
> *(Khối lịch sử `VD-494`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-494` — NGHIỆM THU `ST-416a..c` (`H_code = 34162bf7`, 8/8 CỔNG GỒM `psvn` WINDOWS EXIT 0) · ĐÃ DỌN 3 RELEASE / 26 TAG CŨ / `release/v1.4` & CẮT TAG ANNOTATED DUY NHẤT **`v0.1.0`** TRÊN `main` · PHÁT LỆNH `ST-416d` XUẤT BẢN GITHUB RELEASE `v0.1.0` `Latest` & `R46`!). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-494`) trước.**
> - **Nghiệm thu `ST-416a..c` (`dcc9f115..34162bf7`)**: 24/24 workspace crate hội tụ trong `crates/` (`crates/vis-host-linux/`), max `src/` 970 LOC (0 > 1.000), `R8 = 37/40`, `agent/` giảm **38M → 12M** (−26 MB), 0 crate sót `2.0.0`, cache `0.1.0+v010-2026-12-08` (`1a6cfe79...`), `.github/workflows/ci.yml` sạch, trọn **8/8 cổng Pre-Freeze xanh gồm `psvn` Windows EXIT 0** (`DIRTY=0`, `C:` 65G); A0 xác minh độc lập toàn bộ test lõi (`gc` 12/12, `cache` 5/5, `plugin_it` 18/18, `net_it` 17/17, `cli_it` 20/20, `lib_api_it` 5/5, `doc-examples` 31 khối, `readme-examples` 20/20), hiệu đính 5 tệp docs-only (0 byte mã đổi), dọn 3 release cũ + 26 tag cũ + `origin/release/v1.4` và cắt tag annotated duy nhất **`v0.1.0`**.
> - **Phát lệnh bước cuối Sóng 107 `ST-416d` (`READY`, từ đúng tag `v0.1.0`)**: build 9 asset Linux (`ps`) + Windows (`psvn`, `--features net-sig`) + `viscript-0.1.0.vsix` + `channel-stable.json` (`0.1.0`) + `install.{sh,ps1}` + `SHA256SUMS`, xuất bản duy nhất 1 GitHub Release **`v0.1.0` (`Latest`)**, smoke E2E `ps`/`psvn` (`vis 0.1.0`), nộp **`R46`** (44 báo cáo / 763 hàng QUEUE) + `agent/JOURNAL/release-v010-e2e.md`.
>
> *(Khối lịch sử `VD-493`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-493` — MỞ SÓNG 107 `ST-416a..d` TRÊN `main`: TÁI ĐẶT MỐC CÔNG KHAI ĐẦU TIÊN `ViScript v0.1.0` & TỐI ƯU TOÀN DIỆN CẤU TRÚC / KIẾN TRÚC KHO!). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-493`) trước.**
> - **Chỉ thị chủ dự án (0 người dùng ngoài)**: giữ trọn toàn bộ năng lực hiện có (`Rc + CycleTracker`, M:N `StealPool`, `set`/`stream`/`dyn Trait`, `strict-caps`, `vis.toml`/MVS/`vis.lock` v3/Ed25519/SumDB, `visup`) nhưng tái đặt mốc phát hành công khai duy nhất về **`v0.1.0`** và tối ưu sạch cấu trúc + kiến trúc kho trước khi ra mắt.
> - **Sóng 107 (`ST-416a..d`, QUEUE **763 hàng**: 759 `DONE` + 4 `READY`, chạy trên `origin/main`)**: **`ST-416a`** (dời `vis-host-linux` → `crates/vis-host-linux`, tách `gc_tests.rs` đạt 0 tệp `src/` > 1.000 LOC, gom test binary giảm `R8` `40→37/40`, gỡ CLI `v1→v2` thừa `vis migrate`/`check --v2-compat`) → **`ST-416b`** (xoá 26 MB `agent/archive/journal-pre-v040/` + sạch `r7-legacy-logs.txt`, gộp `docs/COMPATIBILITY.md` + gỡ docs di trú/tạm lỗi thời giữ `BLOCK_COUNT = 31` & R10 `57` mã, thêm `.github/workflows/ci.yml`) → **`ST-416c`** (bump `2.0.0 → 0.1.0` đồng bộ root + 2× `Cargo.lock` + VS Code + làm gọn `cache::PHIEN_BAN` + `CHANGELOG`/`README`/`CHEAT-SHEET`/`VISUP`/`CONTRIBUTING` + xanh **8/8 cổng Pre-Freeze gồm `psvn` Windows EXIT 0** → **DỪNG CỨNG trình A0 dọn 3 release / 26 tag cũ / `release/v1.4` & cắt tag duy nhất `v0.1.0`**) → **`ST-416d`** (đóng gói 9 asset từ tag `v0.1.0`, xuất bản duy nhất 1 GitHub Release `v0.1.0` `Latest`, E2E `ps`/`psvn`, nộp `R46`).
>
> *(Khối lịch sử `VD-492`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-492` — CHÍNH THỨC HOÀN TẤT 100% CHU KỲ `ViScript v2.0.0` GA! · GITHUB RELEASE `v2.0.0` (`Latest`) SỐNG ĐỦ 9 ASSET & E2E PASS `ps`/`psvn` · BÁO CÁO `R45` (43/759) · `0` NỢ MỞ / `0` VS3 · IDLE SẠCH). Đọc khối này, [`ACTIVE.md`](ACTIVE.md), [`reports/R45-viscript.md`](reports/R45-viscript.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-492`) trước.**
> - **Nghiệm thu `ST-415b` & Chốt Sóng 106 `DONE` 100% (`0c44e18f` trên `origin/main`)**: **GitHub Release `v2.0.0` (`Latest`)** sống tại `releases/tag/v2.0.0` đủ 9 asset Linux/Windows/`.vsix`/`channel-stable.json`/`install.{sh,ps1}`/`SHA256SUMS` (A0 xác minh live SHA-256 & ghi chú chuẩn 100%; `v2.0.0-beta.1` giữ `Pre-release`, `v1.4.1` giữ nguyên); smoke E2E tải thật PASS cả `ps` Linux (`vis 2.0.0`, `vis migrate --help`, `set`/`stream`/`dyn Show` + `spawn`/`chan(0)` `VIS_WORKERS=4` interp ≡ `--vm`) và `psvn` Windows (`DIRTY=0`, `C:` 65G; macOS `mps` bổ sung sau); nộp **`R45`** (`check_report.py --all` PASS **43 báo cáo / 759 hàng QUEUE**); dọn sạch `origin/track/v2.0` theo `VD-288` (giữ `origin/main`, `origin/release/v1.4`, `origin/plan/st309-qa`).
> - **Toàn cảnh sau GA `v2.0.0`**: **759/759 hàng QUEUE = `DONE`** (0 `READY`/0 `BLOCKED`), **3/3 Major ADR (`ADR-012`/`013`/`014`) = 100%**, **`SO-NO` = `0 mở / 211 đóng / 0 VS3 / 3 không làm / 1 điều hướng = 215`**, bảo toàn 0 `unsafe`, 0 dep Cargo mới, 24 crate/5 tầng DAG, `Value` 32B, `R8 = 39/40`, `BLOCK_COUNT = 31`. Dự án ở trạng thái **IDLE SẠCH**, chờ chỉ định kế tiếp của chủ dự án (bổ sung macOS hoặc mở chu kỳ `v2.1.0`).
>
> *(Khối lịch sử `VD-491`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-491` — ĐÃ GHÉP `track/v2.0` VÀO `main` & CẮT TAG ANNOTATED **`v2.0.0` GA** (`H_code=266553ae`) · GIỮ NHÁNH BẢO TRÌ `release/v1.4` · PHÁT LỆNH `ST-415b` XUẤT BẢN GITHUB RELEASE `v2.0.0` `Latest` & BÁO CÁO `R45`!). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-491`) trước.**
> - **Nghiệm thu `ST-415a` & Cắt Tag Annotated **`v2.0.0`** (`H_code = 266553ae`, ghép sạch 0 xung đột lên `origin/main`, nhánh bảo trì `origin/release/v1.4` @ `03d3725f`)**: `ST-415a` xanh trọn **8/8 cổng Pre-Freeze GA** gồm **`psvn` Windows lượt 1 EXIT 0** (`DIRTY=0`, `C:` 65G), 0 crate sót `2.0.0-beta.1` trên cả 2 `Cargo.lock`, `vis`/`visup 2.0.0`, cache re-pin `15c6a5db...`, `SO-NO` `0 mở / 211 đóng / 0 VS3`; A0 xác minh độc lập trên `main` sau ghép (`report-check` 42/759, `vis-dag-check`/`vis-vscode-check v2.0.0`/`rules` OK, `cache` 5/5, `st289_version` 1/1, `v20_e2e` 5/5, `version_workspace` 1/1, `./target/debug/vis --version == vis 2.0.0`), ký **GO 100% GA** và cắt + đẩy tag annotated **`v2.0.0`**!
> - **Phát lệnh bước cuối Sóng 106 `ST-415b` (`READY`, chạy trên `origin/main` từ đúng tag `v2.0.0`)**: đóng gói Linux (`ps`) + Windows (`psvn`, `--features net-sig`) + `.vsix` + `channel-stable.json` (`2.0.0`) + `install.{sh,ps1}` + `SHA256SUMS`, xuất bản **GitHub Release `v2.0.0` (`Latest` chính thức)**, smoke E2E tải thật `ps`/`psvn` (`vis 2.0.0`), nộp báo cáo **`agent/reports/R45-viscript.{md,json}`** (`check_report.py --all` PASS) + `agent/JOURNAL/release-v200-ga-e2e.md` và dọn `origin/track/v2.0` (giữ `origin/release/v1.4` & `origin/plan/st309-qa`).
>
> *(Khối lịch sử `VD-490`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-490` — SÓNG 105 `DONE` 100% (`eae6dc17`, DỨT P0 DEADLOCK `VIS_WORKERS=4`) · MỞ SÓNG 106 (`ST-415a..b`) ĐÓNG BĂNG & PHÁT HÀNH CHÍNH THỨC `v2.0.0` GA!). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-490`) trước.**
> - **Nghiệm thu Sóng 105 `DONE` 100% (`ST-414d` @ `eae6dc17` trên `origin/track/v2.0`, `origin/main` nguyên vẹn tại `c24f412b`)**: A0 xác minh độc lập P0 deadlock `interp + VIS_WORKERS=4 + SharedChan` ĐÃ DỨT (`INTERP_FIXED_OK` `7` khớp `VM_OK`), `vis-lsp` **184/184 PASS**, `cli_it::v20_e2e` **5/5 PASS**, `cargo clippy --workspace --all-targets -- -D warnings` **0 warning**, `vis-dag-check`/`vis-vscode-check`/`rules` OK (`0 unsafe`, `R8=39/40`, `BLOCK_COUNT=31`), `ps` `gate --fast` PASS, tài liệu `v2.0` chuẩn xác 100%, atomic `mau.wasm` triệt race Windows.
> - **Mở Sóng 106 (`ST-415a..b`, QUEUE **759 hàng**) — Phát hành Chính thức **`v2.0.0` GA**:** **`ST-415a`** (chạy NGAY trên `origin/track/v2.0`: bump `2.0.0-beta.1 → 2.0.0` trên `Cargo.toml` + 2× `Cargo.lock` + `package.json` + re-pin `cache.rs` `+v200-ga-2026-12-08` + `CHANGELOG.md`/docs giữ `BLOCK_COUNT = 31` + chạy trọn **8/8 cổng Pre-Freeze GA** gồm WASI `400×2`, `vis-diff 100k lech=0`, `worker_leak_it` 50k, staging `vis-release --channel stable`/`vis-vscode-pack --verify`, **`psvn` Windows lượt 1 EXIT 0** → **DỪNG CỨNG trình A0 tạo `release/v1.4`, ghép `main`, ký GO GA & cắt tag annotated `v2.0.0`**) → **`ST-415b`** (đóng gói Linux + Windows + `.vsix`, xuất bản **GitHub Release `v2.0.0` `Latest`**, E2E `ps`/`psvn`, nộp **`R45`** & dọn `track/v2.0`).
>
> *(Khối lịch sử `VD-489`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-489` — KIỂM TOÁN SÓNG 105 `ST-414a..c` @ `fdbad616` (8/8 CỔNG XANH, FUZZ 15,3M) · BẮT P0 DEADLOCK `interp + VIS_WORKERS=4 + SharedChan` (`INTERP_EXIT=124`) + 2 P1 + RACE `mau.wasm` WINDOWS · MỞ LÁT CHỐT `ST-414d` TIỀN `v2.0.0` GA). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-489`) trước.**
> - **Kiểm toán độc lập Sóng 105 (`45ed9c5d..fdbad616` trên `origin/track/v2.0`, `origin/main` nguyên vẹn tại `f277ea20`)**: `vis-dag-check`/`vis-vscode-check`/`rules` OK (`0 unsafe`, `R8=39/40`, `BLOCK_COUNT=31`), `vis-lsp` 180/180 PASS, `cli_it::v20_e2e` 4/4 PASS, fuzz 2 phút `15.315.291 ca / 0 vi phạm`, `vis-diff 100k lech=0`, WASI `400×2`, `worker_leak_it` 50k, `psvn` Windows `gate --fast` PASS (`DIRTY=0`, `C:` 65G).
> - **Mở lát vá chốt cuối Sóng 105 `ST-414d` (`READY`, QUEUE **757 hàng**, 1 commit trên `origin/track/v2.0`, CẤM chạm `main`)**: (1) **P0 deadlock** `interp + VIS_WORKERS>=2 + SharedChan` (`Host::flush_pending_workers` → `exec::flush_jobs(self)` gọi đầu `method_shared` tại `rt/chan.rs:788`, bật `VIS_WORKERS=4` cho CẢ `interp` & `--vm` trong `v20_e2e`); (2) khôi phục `assert!(!label:get)` ở `lsp_hover_builtin.rs:379` + thêm test tích hợp dot-completion `set`/`stream`/`dyn Area`; (3) đính chính 100% sự thật `docs/COMPATIBILITY-v2.md`, `docs/SPEC.md`, `CHEAT-SHEET-ViScript.md` (`57` mã chỉ `+VS0708`, `API-STD=176` từ `std.time`/`std.crypto`, 5 luật migrate, đúng ST/VD/`#143`, giữ `BLOCK_COUNT=31`); (4) atomic temp+rename cho `mau.wasm` triệt race Windows → xanh trọn cổng `ps` + `psvn` lượt 1 EXIT 0 → **DỪNG CỨNG trình A0 mở Sóng 106 Đóng băng & Phát hành `v2.0.0` GA!**
>
> *(Khối lịch sử `VD-488`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-488` — SÓNG 104 `DONE` 100% · GITHUB PRE-RELEASE `v2.0.0-beta.1` SỐNG ĐỦ 9 ASSET & E2E PASS `ps`/`psvn` · MỞ SÓNG 105 `ST-414a..c` GIA CỐ BETA, LSP/VSCODE v2.0 & CHUẨN BỊ `v2.0.0` GA). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-488`) trước.**
> - **Nghiệm thu Sóng 104 `DONE` 100% (`ST-413b` @ `4bfd27df` trên `origin/track/v2.0`, `origin/main` nguyên vẹn tại `0d81d8cf`)**: **GitHub Pre-Release `v2.0.0-beta.1`** (`releases/tag/v2.0.0-beta.1`) sống đủ 9 asset Linux/Windows/`.vsix`/`channel-beta.json`/`install.{sh,ps1}`/`SHA256SUMS` (A0 xác minh live `sha256` khớp 100%, `v1.4.1` giữ nguyên `Latest`, `v2.0.0-beta.1` là `Pre-release` và A0 đã hiệu đính ghi chú trang Release sống chuẩn kỹ thuật); smoke E2E tải thật PASS cả `ps` Linux (`vis 2.0.0-beta.1`, `vis migrate --help`, `set`/`stream`/`dyn Show`) và `psvn` Windows (`DIRTY=0`, `C:` 65G).
> - **Mở Sóng 105 (`ST-414a..c`, QUEUE **756 hàng**, CHỈ trên `origin/track/v2.0`, CẤM chạm `main`) — Gia cố Beta & Chuẩn bị `v2.0.0` GA**: **`ST-414a`** (hoàn thiện `vis-lsp` `inlay_hint`/`goi_y`/`type_definition` cho `set`/`stream`/`dyn` + `viscript.tmLanguage.json`) → **`ST-414b`** (bộ E2E liên chuỗi `cli_it/v20_e2e.rs` giữ `R8 = 39/40`: `vis migrate` + `--strict-caps` + `set`/`stream`/`dyn`/`Error.span`/M:N `StealPool`/`CycleTracker` + `fmt`/`doc` + `vis.toml`/`lock` v3 + Ed25519/SumDB) → **`ST-414c`** (`docs/COMPATIBILITY-v2.md` + đồng bộ `SPEC`/`README`/`CHEAT-SHEET`/`editors/vscode/README`/`SO-NO` giữ `BLOCK_COUNT = 31` + xanh 8/8 cổng gồm `./vis-dev nightly --fuzz-minutes 2` & `psvn` Windows EXIT 0) → **DỪNG CỨNG trình A0 mở Sóng 106 Đóng băng **`v2.0.0` GA** (`R45` + tag `v2.0.0`)**.
>
> *(Khối lịch sử `VD-487`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-487` — ĐÃ CẮT TAG ANNOTATED `v2.0.0-beta.1` (`061f37a9`, `H_code=c7739c0d`) TRÊN `origin/track/v2.0` · `ST-413a DONE` 100% · PHÁT LỆNH `ST-413b` XUẤT BẢN GITHUB PRE-RELEASE). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-487`) trước.**
> - **Nghiệm thu `ST-413a` & Cắt Tag `v2.0.0-beta.1` (`origin/track/v2.0` @ `061f37a9`, `origin/main` nguyên vẹn tại `9a842d5f`)**: `c7739c0d` xanh trọn **7/7 cổng** gồm `psvn` Windows lượt 1 EXIT 0 (`DIRTY=0`, `C:` 65G), 0 crate sót `2.0.0-alpha.1` trên cả 2 `Cargo.lock`, `vis`/`visup 2.0.0-beta.1`, cache re-pin `9f4ef49e...`, `vis-dag-check`/`vis-vscode-check`/`rules` OK (`0 unsafe`, `R8=39/40`, `BLOCK_COUNT=31`); A0 trực tiếp hiệu đính `CHANGELOG.md` (`[ST-00]` `061f37a9`, 0 byte mã đổi từ `H_code`), ký **GO 100%** và cắt + đẩy tag annotated **`v2.0.0-beta.1`**.
> - **Phát lệnh bước cuối Sóng 104 `ST-413b` (`READY`, QUEUE **753 hàng**, CHỈ trên `origin/track/v2.0`, KHÔNG chạm `main`)**: đóng gói Linux (`ps`) + Windows (`psvn`, `--features net-sig`) + `.vsix` + `channel-beta.json` + `install.{sh,ps1}` + `SHA256SUMS` từ đúng tag `v2.0.0-beta.1@061f37a9`, xuất bản **GitHub Pre-Release `v2.0.0-beta.1` (`--prerelease`, giữ `v1.4.1` làm `Latest`)**, chạy smoke E2E `ps` & `psvn` (`vis 2.0.0-beta.1`) và ghi `agent/JOURNAL/release-v200-beta1-e2e.md`.
>
> *(Khối lịch sử `VD-486`, 2026-12-08, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-08 (`VD-486` — SÓNG 103 `track/v2.0` `DONE` 100% (`76977d32`, 7/7 CỔNG GỒM `psvn` WINDOWS EXIT 0) · HOÀN TẤT TRỌN BỘ `ADR-012`/`013`/`014` · MỞ SÓNG 104 `ST-413a..b` PHÁT HÀNH PRE-RELEASE `v2.0.0-beta.1`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-486`) trước.**
> - **Nghiệm thu Sóng 103 `DONE` 100% (`ST-412a..f` @ `76977d32` trên `origin/track/v2.0`, `origin/main` nguyên vẹn)**: A0 xác minh độc lập `ST-412f` (`vis-dag-check`/`rules` OK `0 unsafe` `R8=39/40` `BLOCK_COUNT=31` `Value` 32B, `vis-core gc` 12/12, `dyn_v20` 5/5, `migrate_v20` 4/4) và trọn **7/7 cổng** (`ps` `gate --fast`, `clippy -D warnings`, DAG/rules, WASI `400×2`, `vis-diff 100k lech=0`, `worker_leak_it` 50k, **`psvn` Windows `./vis-dev gate --fast` EXIT 0**, `DIRTY=0`, `C:` **65G**). Toàn bộ **3 Major ADR (`ADR-012`/`013`/`014`) + `9/9` nợ `chuyển VS3`** đã hoàn tất 100% trên `origin/track/v2.0`!
> - **Mở Sóng 104 (`ST-413a..b`, QUEUE **753 hàng**, CHỈ trên `origin/track/v2.0`, CẤM chạm `main`)**: **`ST-413a`** (bump `2.0.0-beta.1` trên `Cargo.toml` + 2× `Cargo.lock` + `package.json` + `cache.rs` + `st289_version`/`version_workspace` + `CHANGELOG.md` 0 khối `vis`/`vish`, gia cố `#[cfg(windows)]` `cache_fastpath.rs`, xanh trọn cổng `ps` + staging thử + `psvn` Windows EXIT 0 → **DỪNG CỨNG trình A0 ký GO & cắt tag `v2.0.0-beta.1`**) → **`ST-413b`** (đóng gói Linux + Windows + `.vsix` + xuất bản **GitHub Pre-Release `v2.0.0-beta.1` `--prerelease`**, giữ `v1.4.1` làm `Latest` ổn định).
>
> *(Khối lịch sử `VD-485`, 2026-12-07, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-07 (`VD-485` — KIỂM TOÁN SÓNG 103B `ST-412c..d` @ `f3b537f1`, 6/7 CỔNG `ps` XANH · BẮT 2 P0 `migrate.rs`/`gc.rs` + 2 P1 + THIẾU CỔNG 7 `psvn` · MỞ LÁT VÁ CHỐT `ST-412f` TIỀN `v2.0.0-beta.1`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-485`) trước.**
> - **Kiểm toán độc lập Sóng 103B (`a49963dd`, `f3b537f1` trên `origin/track/v2.0`, `origin/main` nguyên vẹn)**: `vis-dag-check`/`rules` OK (`0 unsafe`, `R8=39/40`, `BLOCK_COUNT=31`, 0 dep ngoài mới), `vis-core` 34/34 (`Value` 32B), `vis-loader cache` 5/5, `lang_it::dyn_v20` 5/5 (0,03s), `cli_it::migrate_v20` 3/3 (0,02s), `ps` xanh 6/7 cổng (gồm WASI `400×2`, `vis-diff 100k lech=0`, `worker_leak_it` 50k).
> - **Mở lát vá chốt cuối Sóng 103 `ST-412f` (`READY`, 1 commit trên `origin/track/v2.0`, QUEUE **751 hàng**, CẤM chạm `main`)**: vá trọn 2 lỗi P0 (`migrate.rs:230-242` hỏng tệp chẻ đôi token khi `.span` trước `fn main()` + fallback `[deps]` → `[dependencies]`; `gc.rs` quên `Value::Dyn(d)` ở `visit_edges`) + 2 P1 (`tyck/hop.rs` siết `co_impl_trait`/`hop_nhat` + dọn `$dyn_call::`; `dyn_v20`/`migrate_v20` dùng thẳng `CARGO_BIN_EXE_vis` + sửa ví dụ `MIGRATION-v1-to-v2.md:54`) & chạy **Cổng 7 `psvn` Windows** (`/c/Users/ps/viscript-moi` qua `bin/vis-remote psvn`, dọn `target` `C:` ≥ 20G) → **DỪNG CỨNG trình A0 chốt Sóng 103 `DONE` 100% & cắt tag `v2.0.0-beta.1`**.
>
> *(Khối lịch sử `VD-484`, 2026-12-07, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-07 (`VD-484` — SÓNG 103A `track/v2.0` `DONE` 100% (`21b007b2`) · MỞ SÓNG 103B `ST-412c..d` (`dyn Trait` + `vis migrate` + `MIGRATION-v1-to-v2.md` + TRỌN 7/7 CỔNG GỒM `psvn`) TIỀN `v2.0.0-beta.1`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md`](JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md) (§4–§6) trước.**
> - **Nghiệm thu Sóng 103A `DONE` 100% (`ST-412a` `f0f86d49`, `ST-412b` `f90a30b9`, `ST-412e` `21b007b2` trên `origin/track/v2.0`, `origin/main` nguyên vẹn)**: `ST-412e` đóng trọn 6/6 phát hiện `B1..B6` (`frame/proc_expr.rs`, `ForIterKind::Stream` + `stream_next_rc` 3 đường lười thật, GC soundness `StreamSrc::items`, 6 khe `Type::Stream`, `Take{left:0}` trước `stream_pull` + `try_borrow_mut`, E2E `lang_it/stream_v20.rs` & chống hạ cấp Windows `registry_http.rs`); A0 xác minh độc lập `vis-dag-check`/`rules` OK (`0 unsafe`, `R8=39/40`, `Value` 32B), `vis-core gc` 10/10, `vis-pkg --lib` 34/34, `lang_it::stream_v20` 5/5 (0,06s), `net_pkg_it::pkg_v20_migrate` 14/14 (0,11s); `ps` `gate --fast` + `clippy` PASS.
> - **Mở Sóng 103B (`ST-412c` + `ST-412d`, 2 commit cuối trên `origin/track/v2.0`, QUEUE **750 hàng**, CẤM chạm `main`)**: **`ST-412c`** (`dyn Trait` đa hình động 0 `unsafe`, giữ `Value` 32B, 0 opcode VBC1 mới, parity interp/frame/VM + `gc.rs`) → **`ST-412d`** (`vis migrate` token-based idempotent + `docs/MIGRATION-v1-to-v2.md` `BLOCK_COUNT=31` + trọn **7/7 cổng gồm `psvn` Windows** & dọn `target` `C:` ≥ 20G) → **DỪNG CỨNG trình A0 kiểm toán & mở Sóng cắt `v2.0.0-beta.1`**.
>
> *(Khối lịch sử `VD-483`, 2026-12-07, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-07 (`VD-483` — KIỂM TOÁN SÓNG 103A `ST-412a..b` @ `f90a30b9` · DUYỆT `BUILTIN_VALUE_NAMES=15` & ABI V2 · BẮT 3 LỖI P0 + 3 P1 Ở `stream[T]` & 1 ĐIỂM WINDOWS `registry_http.rs` · MỞ LÁT VÁ CHỐT `ST-412e` TRƯỚC SÓNG 103B). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-483`) trước.**
> - **Kiểm toán độc lập Sóng 103A (`f0f86d49`, `f90a30b9` trên `origin/track/v2.0`, `origin/main` nguyên vẹn)**: `ST-412a` (`#118` Ed25519+SumDB: `vis-pkg` 34/34, `pkg_v20_migrate` 12/12) và phần `VIS_PLUGIN_ABI_V2=2` (`vis-plugin-host` 5/5, `PluginValue::Set`/`PluginSpan` hex, v1 tương thích) + `Value` 32B (`vis-core` 32/32) + `Enum` GC + `vis-dag-check`/`rules` (`0 unsafe`, `R8=40/40`, 0 dep ngoài mới) đều ĐẠT; A0 phê duyệt chính thức `BUILTIN_VALUE_NAMES = 15` (`stream`).
> - **Mở lát vá chốt Sóng 103A `ST-412e` (`READY`, 1 commit trên `origin/track/v2.0`, QUEUE **750 hàng**, CẤM chạm `main`)**: vá trọn 6 lỗi `stream[T]` A0 tái hiện trực tiếp (`frame/proc_expr.rs:418` thiếu `Value::Stream`, `for` vật chất hoá treo 100M/trap `map` → đổi sang `ForIterKind::Stream` + `stream_next_rc`, GC Bẫy 4 thiếu `container_refs` cho `StreamSrc::items`, 6 khe `Type::Stream` `generic`/`hop`/`mod`/`goi.filter`/`than`/`infer`, `.take(0)` gọi `map` + `try_borrow_mut`, bổ sung bộ E2E `lang_it/stream_v20.rs` giữ `R8=40/40`) + sửa thứ tự `kiem_path` chống hạ cấp Windows & 2 test `[trust].keys`/hạ cấp ở `registry_http.rs`/`pkg_v20_migrate.rs` → xanh 4 cổng (`ps`) → **DỪNG CỨNG trình A0 chốt Sóng 103A `DONE` 100% & mở Sóng 103B (`ST-412c..d`)**.
>
> *(Khối lịch sử `VD-482`, 2026-12-07, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-07 (`VD-482` — SÓNG 102 `track/v2.0` `DONE` 100% (`cc8bd956`, `9/9` NỢ `chuyển VS3` ĐÓNG SẠCH!) · MỞ SÓNG 103A `ST-412a..b` → Sóng 103B `ST-412c..d` TIỀN `v2.0.0-beta.1`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md`](JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md) trước.**
> - **Nghiệm thu Sóng 102 `DONE` 100% (`ST-411a..e` @ `cc8bd956` trên `origin/track/v2.0`, `origin/main` nguyên vẹn)**: `ST-411e` (`cc8bd956`) đổi sang `with_node_values()` không clone `Value`, vá soundness `Value::Fn`/`Value::Enum`, siết `drop(env_cl)`/`drop(c)` + 3 test soundness thật (`vis-core gc` 7/7 PASS độc lập trên worktree tách rời) và gắn `gc::collect()` cuối `vis-vm`. **Cột mốc lịch sử**: **9/9 mục nợ `chuyển VS3` (`#109a`, `#116`, `#113`, `#143`, `#33`, `#115`, `#71`, `#72`, `#12`) đã đóng sạch 100% trên `origin/track/v2.0`!**
> - **Tách Sóng 103 thành 2 chặng gọn sạch (2 commit / lượt, QUEUE **749 hàng**, CHỈ trên `origin/track/v2.0`, CẤM chạm `main`)**: **Sóng 103A (`ST-412a` `#118` Ed25519 HTTPS + SumDB + `ST-412b` `VIS_PLUGIN_ABI_V2=2` + `stream[T]` 32B + cập nhật `gc.rs` `Stream`/`Enum`)** chạy NGAY → xanh `gate --fast`/`clippy`/`dag`/`rules` → **DỪNG CỨNG trình A0 kiểm toán giữa chặng** → **Sóng 103B (`ST-412c` `dyn Trait` + `ST-412d` `vis migrate` + `docs/MIGRATION-v1-to-v2.md` + trọn 7/7 cổng gồm `psvn`)** → cắt **`v2.0.0-beta.1`**.
>
> *(Khối lịch sử `VD-481`, 2026-12-07, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-07 (`VD-481` — NGHIỆM THU `ST-411d` (`402af71c`, 7/7 CỔNG XANH GỒM `psvn` & KPI `6,60×`) · MỞ HÀNH LANG LIÊN HOÀN `ST-411e` + SÓNG 103 `ST-412a..d` TIỀN `v2.0.0-beta.1`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md`](JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md) trước.**
> - **Nghiệm thu `ST-411d` (`402af71c` trên `origin/track/v2.0`, `origin/main` nguyên vẹn)**: `StealPool` nối thật vào `WorkerPool` + triệt ABBA + guard `wasm32`, `VIS_WORKERS` trước `worker_budget`, `chan(0)` rendezvous xuyên worker W=4 interp/VM, 80k soak 8,51s 0 deadlock, KPI release **`6,60×`** (`7,26s → 1,10s`), `worker_leak_it` 50k 0 rò, WASI `400×2`, `vis-diff 100k lech=0`, **`psvn` Windows EXIT 0** & dọn sạch `target` (`C:` 64G), 0 dep mới, 0 `unsafe`, R8=`40/40`, `Value` 32B. A0 chỉ bắt thêm 1 khe hở 15 dòng ở `gc.rs:216` (`Value::Fn`/`Value::Enum` quên kiểm `container_refs` & test thiếu `drop(env_cl)`/`drop(c)`).
> - **Mở Hành lang Liên hoàn 5 Commit trên `origin/track/v2.0` (`ST-411e` + Sóng 103 `ST-412a..d`, QUEUE **749 hàng**, CẤM chạm `main`)**: **`ST-411e`** (vá 15 dòng `gc.rs` + `collect()` cuối `vis-vm` ⇒ khép 100% **`9/9` nợ `chuyển VS3`**!) → **`ST-412a`** (`ADR-013` Pha 3 `#118`: Ed25519 fail-closed HTTPS + SumDB `VIS_SUMDB_URL`) → **`ST-412b`** (`VIS_PLUGIN_ABI_V2 = 2` + `stream[T]` kéo lười 32B) → **`ST-412c`** (`dyn Trait` đa hình động 0 `unsafe` 32B) → **`ST-412d`** (`vis migrate` + `docs/MIGRATION-v1-to-v2.md` `BLOCK_COUNT=31` + trọn 7/7 cổng gồm `psvn`) → **DỪNG CỨNG trình A0 kiểm toán & mở Sóng cắt `v2.0.0-beta.1`**.
>
> *(Khối lịch sử `VD-480`, 2026-12-07, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-07 (`VD-480` — KIỂM TOÁN SÓNG 102 `ST-411a..c` TRÊN `track/v2.0` @ `c3947775` · BẮT 3 LỖI P0 `gc.rs`/`run_cmd.rs`/`steal.rs` + THIẾU CỔNG 7 `psvn` · MỞ LÁT VÁ CHỐT `ST-411d` TRƯỚC SÓNG 103). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-480`) trước.**
> - **Kiểm toán Sóng 102 (`8c9d8a37`, `31fb78ba`, `c3947775` trên `origin/track/v2.0`, `origin/main` nguyên vẹn)**: nền `SendValue`/`SharedChan`, vá Bẫy 2 `CrossWrite`, lô động `fast.rs` (KPI `5,43×`, `worker_leak_it` 50k 0 rò), `Scheduler.kenh` `Weak`, WASI `400×2`, `vis-diff 100k lech=0`, 0 `unsafe`, 0 dep mới, R8=`40/40` đều đạt.
> - **3 lỗi P0 + 1 P1 A0 bắt được & Mở `ST-411d` (`READY`, QUEUE **744 hàng**, 1 commit chốt trên `origin/track/v2.0`)**: (1) **`gc.rs:161,191,220-237` unsound + panic** (chưa kiểm container chia sẻ Bẫy 4 ⇒ xoá nhầm dữ liệu đang sống, `seen_edge` thiếu đa cạnh, dedup sai, `borrow()` panic, thiếu `collect()` cuối `run*`); (2) **`run_cmd.rs:276`** đọc `VIS_WORKERS` sau `worker_budget` (`:210`) ⇒ vượt qua hoàn toàn `--max-budget`/`40M`; (3) **`steal.rs:125-135` ABBA deadlock** & chưa nối thật `StealPool` vào `WorkerPool` (`pool.rs`) + thiếu guard `wasm32`; (4) tinh chỉnh `send.rs` + E2E `chan(0)` xuyên worker + chạy đủ **7/7 cổng gồm `psvn` Windows** → **DỪNG CỨNG trình A0 chốt `#12` (`9/9`) & mở Sóng 103**.
>
> *(Khối lịch sử `VD-479`, 2026-12-07, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-07 (`VD-479` — SÓNG 101 `track/v2.0` `DONE` 100% (`48964c45`, `doc-examples` XANH) · MỞ SÓNG 102 `ST-411a..c`: `ADR-012` PHA 2–3 KHÉP MỤC NỢ `chuyển VS3` CUỐI CÙNG `#12`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song102-mn-workstealing-gc-track-v20.md`](JOURNAL/huong-dan-song102-mn-workstealing-gc-track-v20.md) trước.**
> - **Nghiệm thu Sóng 101 `DONE` 100% (`ST-410a..d` @ `48964c45` trên `origin/track/v2.0`, `origin/main` nguyên vẹn)**: A0 xác minh độc lập trên worktree tách rời `48964c45` — **`./vis-dev doc-examples: OK`** (31 khối + 12 fixture QD, dứt panic `.vish` `co_so.rs:558`), `vis-types` 225/225, `set_v20` 11/11, `vd_205` 27/27, `st239_parity` 8/8, `vis-dag-check` OK (`24 crate / 5 tầng`), `./vis-dev rules` OK (0 `unsafe`, 0 dep Cargo mới, R8 = `40/40`, `BLOCK_COUNT = 31`, `Value` 32B); `ps` `gate --fast` + `clippy` + `vis-diff 100k lech=0` + WASI `400×2` PASS; `psvn` `doc-examples: OK` & dọn sạch `target` (`C:` 64G).
> - **Mở Sóng 102 (`ST-411a..c` trên `origin/track/v2.0`, QUEUE **743 hàng**, CẤM chạm `main`)**: **`ST-411a`** (`SendValue` zero-copy `Arc<str>`/`Arc<[u8]>` + `SharedChan` xuyên luồng `cap>=1`/`cap==0` ở `vis-core/src/value/send.rs`, vá `CrossWrite` giả `Value::Chan`) → **`ST-411b`** (M:N Work-Stealing deque thuần `std` `worker/steal.rs`, vá bẫy `BATCH_CHUNK=512`, giữ WASI đơn luồng, gom lô VM, biến `VIS_WORKERS`, `worker_leak_it` 50k 0 rò, KPI release **`speedup >= 1.6x`**) → **`ST-411c`** (`CycleTracker` 0 `unsafe` Bacon–Rajan sound ở `vis-core/src/value/gc.rs`, đổi `Scheduler.kenh` sang `Weak`, stress 10k chu trình `Env`/`Chan` `live_after == 0`, khép trọn **`9/9` nợ `chuyển VS3`**, chạy trọn 7/7 cổng) → **DỪNG CỨNG trình A0 mở Sóng 103 (`ADR-013`/`ADR-014` Pha 3 → `v2.0.0-beta.1`)**.
>
> *(Khối lịch sử `VD-478`, 2026-12-07, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-07 (`VD-478` — KIỂM TOÁN SÓNG 101 `ST-410a..c` TRÊN `track/v2.0` · BẮT PANIC THẬT `.vish` `co_so.rs:558` + 4 KHE HỞ `Type::Set` · MỞ LÁT VÁ `ST-410d` TRƯỚC SÓNG 102). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`DECISIONS.md`](DECISIONS.md) (`VD-478`) trước.**
> - **Kiểm toán Sóng 101 (`ST-410a` `a8716204`, `ST-410b` `ec6b8d09`, `ST-410c` `57dfcf1f` trên `origin/track/v2.0`, `origin/main` nguyên vẹn)**: MVS + `vis pkg lock` + `manifest_hash`, `Span`/`Error.span: Span?`, `set[T]` (`Value::Set` 32B, 8 phương thức, re-pin `PHIEN_BAN` giữ `VERSION=2`) đã xong với `clippy`/DAG/`rules`/WASI (`390/390`, `400×2`)/`vis-diff 100k lech=0` đều PASS.
> - **Phát hiện kiểm toán A0 & Mở `ST-410d` (`READY`, QUEUE **740 hàng**, 1 commit vá gọn trên `origin/track/v2.0`)**: lỗi `doc-examples` KHÔNG phải nợ cũ mà do **panic thật tại `co_so.rs:558`** (`debug_assert_eq!(span_rec_id.0, 2)` vỡ `left: 5` trên tệp `.vish` đã đẩy 3 prelude record trước `declare_kieu_dung_san`); đồng thời vá 4 khe hở `Type::Set` (`hop.rs` `hop_nhat`/`same`/`coerce_cond`, `tyck/mod.rs`, `lower/generic.rs`, `trait_impl/{json,sinh}.rs`, `codegen/than.rs`) + 3 ca hồi quy → xanh trọn `./vis-dev gate --fast` (`ps` + `psvn` Windows gồm `doc-examples`) → **DỪNG CỨNG trình A0 mở Sóng 102 (`#12`)**.
>
> *(Khối lịch sử `VD-477`, 2026-12-07, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-07 (`VD-477` — SÓNG 100 `track/v2.0` `DONE` 100% · ĐÓNG 8/9 NỢ `chuyển VS3` · MỞ SÓNG 101 `ST-410a..c`: MVS + `Error.span: Span?` + `set[T]`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song101-mvs-errspan-set-track-v20.md`](JOURNAL/huong-dan-song101-mvs-errspan-set-track-v20.md) trước.**
> - **Nghiệm thu Sóng 100B (`ST-409e` `3dcb378a` + `ST-409f` `b8b01fd3` trên `origin/track/v2.0`, `DONE` 100%)**: A0 xác minh độc lập trên worktree tách rời — 0 dep Cargo ngoài mới, 0 `unsafe`, **R8 = `40/40`**, `vis-dag-check` OK (`24 crate / 5 tầng`), `vis-vscode-check` OK (`v2.0.0-alpha.1`), `./vis-dev rules` OK, `vis-types` 100%, `async_it` **108/108** (`kenh_cap0` 16/16), `vis-pkg` 29/29, `strict_caps_v12` 5/5, `pkg_v20_migrate` 4/4, `cli_it` 574/575 (1 ca Landlock do VM devbox không LSM). **8/9 nợ `chuyển VS3` đã đóng trên `track/v2.0`** (`#109a`, `#116`, `#113`, `#143`, `#33`, `#115`, `#71`, `#72` — chỉ còn `#12` cho Sóng 102!).
> - **Mở Sóng 101 (`ST-410a..c` trên `origin/track/v2.0`, QUEUE **739 hàng**, CẤM chạm `main`)**: **`ST-410a`** (MVS trong `resolver.rs` + `vis pkg lock` đọc `vis.toml` ghi `manifest_hash` + kiểm `manifest_hash` + gia cố `Spawn|Await` trong `ho_tro.rs`) → **`ST-410b`** (`Span` dựng sẵn `RecId(2)`, `Error.span: Span?`, `Span.to_str() -> str`, JSON encode) → **`ST-410c`** (kiểu `set[T]` tách biệt, `Value::Set` giữ cứng 32B, 8 phương thức + `for`, nâng `VBC1 VERSION = 2 → 3`, re-pin cache, xanh 7/7 cổng) → **DỪNG CỨNG trình A0 kiểm toán trước Sóng 102 (`#12` M:N Work-Stealing + `CycleTracker`)**. *(Hiệu đính `ADR-014`: `#155` đã đóng từ `ST-301`.)*
>
> *(Khối lịch sử `VD-476`, 2026-12-06, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-06 (`VD-476` — SÓNG 99 `DONE` 100% · GITHUB RELEASE `v1.4.1` ĐÃ XUẤT BẢN · MỞ SÓNG 100B `ST-409e..f` HOÀN THIỆN PHA 1 `track/v2.0`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song100b-hoan-thien-track-v20.md`](JOURNAL/huong-dan-song100b-hoan-thien-track-v20.md) trước.**
> - **Sóng 99 (`main`, `ST-408a..c` `DONE` 100%)**: `ST-408a` (`c5031424`) dứt flake timing `http148` (`ps` + `psvn` Windows exit 0); **GitHub Release `v1.4.1`** đã sống đủ 9 asset Linux/Windows tại `releases/tag/v1.4.1`, kiểm chứng E2E tải thật `install.sh`/`install.ps1` + `visup update stable` PASS cả `ps` & `psvn` (`e75c840e`, `release-v141-e2e.md`; macOS `mps` bổ sung sau khi rảnh).
> - **Kiểm toán Sóng 100 (`origin/track/v2.0` @ `333e7cba`) & Mở Sóng 100B (`ST-409e`, `ST-409f`, QUEUE **736 hàng**, cách ly tuyệt đối khỏi `main`)**: `ST-409a` (`2.0.0-alpha.1`/cache `ca0787af...`), `ST-409c` (`#115`/`vis.toml`/`LOCK_PHIEN_BAN=3`), `#109a`/`#116`/`#113`/`BUILTIN_VALUE_NAMES=14` đã xong. A0 chẩn đoán tận dòng mã 3 điểm tắc và giao **Sóng 100B**: **`ST-409e`** (vá 3 vị trí `lower/expr.rs` + bật `NamePolicy::Strict` `#143`; bật `--strict-caps` mặc định `#33` cho `vis run` & `vis test` + cập nhật helper `chay(...)` dứt 9 lỗi `vistest` + 81 test cũ; tinh chỉnh `vis_toml.rs`) → **`ST-409f`** (định tuyến `hir_can_frame` ở `run_cmd/ho_tro.rs:137` mở `chan(0)` rendezvous & wait-set drain `#71`/`#72` trên interp & VM + chạy xanh 7/7 cổng `ps`/clippy/dag/rules/WASI/`vis-diff 100k`/`psvn`) → **DỪNG CỨNG trình A0 kiểm toán trước Sóng 101**.
>
> *(Khối lịch sử `VD-475`, 2026-12-06, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-06 (`VD-475` — KÝ `ACCEPTED` `ADR-012`/`ADR-013`/`ADR-014` CHO `v2.0.0`/VS4 & MỞ HÀNH LANG TỰ TRỊ SÓNG 99 GITHUB RELEASE `v1.4.1` → SÓNG 100 `track/v2.0` `2.0.0-alpha.1`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song99-100-release-v141-va-track-v20.md`](JOURNAL/huong-dan-song99-100-release-v141-va-track-v20.md) trước.**
> - **A0 trực tiếp ký `ACCEPTED` trọn bộ 3 Major ADR VS4** (trích `tệp:dòng` thật từ `v1.4.1`, `BLOCK_COUNT = 31`): [`ADR-012`](../docs/adr/ADR-012-vs4-concurrency-gc-chan0.md) (M:N work-stealing + cycle collector 0 `unsafe` + `chan(0)`/`#12`/`#71`/`#72`), [`ADR-013`](../docs/adr/ADR-013-vs4-vis-toml-mvs-lock-v3.md) (`vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118`), [`ADR-014`](../docs/adr/ADR-014-vs4-language-security-migrate.md) (`#33`/`#109a`/`#113`/`#116`/`#143`/`#155`/`set[T]`/`Error.span`/`dyn Trait`/`stream`/`VIS_PLUGIN_ABI_V2` + `vis migrate`).
> - **Hành lang Tự trị Sóng 99 → Sóng 100 (QUEUE **734 hàng**, cách ly nhánh tuyệt đối `main` ↔ `track/v2.0`)**: **Sóng 99 trên `main` (`ST-408a..c`)** sửa test `http148` đo `time.monotonic_ms()` nội bộ (`psvn` xanh lượt 1) + đóng gói đa nền tảng tại tag `v1.4.1` + xuất bản **GitHub Release `v1.4.1`** & smoke tải thật `install.sh`/`install.ps1` → **Sóng 100 trên `track/v2.0` (`ST-409a..d`)** mở `2.0.0-alpha.1` + triển khai Pha 1 của `ADR-014` (`#33`/`#109a`/`#113`/`#116`/`#143`), `ADR-013` (`#115`/`vis.toml`/`LOCK_PHIEN_BAN=3`), `ADR-012` (`#71`/`#72` `chan(0)` rendezvous & wait-set) → **DỪNG CỨNG trình A0 kiểm toán trước Sóng 101**.
>
> *(Khối lịch sử `VD-474`, 2026-12-06, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-06 (`VD-474` — **`v1.4.1` ĐÃ TAG**, KHÉP TRỌN DÒNG `1.x` · 727/727 HÀNG QUEUE `DONE` · CHỜ CHỌN HƯỚNG GITHUB RELEASE `v1.4.1` HAY PHA THIẾT KẾ `v2.0.0`/VS4). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/tag-v141.md`](JOURNAL/tag-v141.md) trước.**
> - **Chốt `ST-407e` (`13b2cadb`) & Cắt tag annotated `v1.4.1` (`VD-474`, 0 byte mã đổi từ `H_code 1.4.1`)**: A0 ký GO Q1–Q6 có phạm vi minh bạch — `ps` PASS 100% + staging `vis 1.4.1`/`channel-stable.json` `"1.4.1"` + WASI `400×2` + `vis-diff 100k lech=0` + dọn 3 nhánh `origin/track/v1.{2,3,4}` + `R44` (`42/727`); `psvn` gỡ chặn đĩa (`64G` trống) + `vis-up --features net-sig` **43/43 PASS** + PowerShell `install.ps1` **3/3 PASS** (`visup 1.4.1`, `Assert-SafeVersion` chặn `../../evil`). **2 caveat minh bạch**: flake timing `http148` đo bọc ngoài `CreateProcess` trên `psvn` (0 lỗi mã, đơn lẻ PASS 2/3 `0,64s`/`0,65s`) & `mps` bận tải thừa kế `v1.4.0@517b2fde`.
> - **Mốc kế tiếp**: chờ chủ dự án chọn giữa xuất bản GitHub Release binary `v1.4.1` hoặc mở ngay Pha Thiết kế **`v2.0.0` (VS4 · `ADR-012..014`, chỉ thiết kế)** + cải tiến phép đo test `http148`.
>
> *(Khối lịch sử `VD-473`, 2026-12-06, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-06 (`VD-473` — KIỂM TOÁN SÓNG 98 `ST-407a..d` `DONE`, A0 HIỆU ĐÍNH 3 TỆP DOCS `ST-407c`, `NO-GO TẠM` `Q4` DO ĐĨA `psvn` ĐẦY 100% & `mps` BẬN → MỞ `ST-407e` TRƯỚC TAG `v1.4.1`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/tag-v141.md`](JOURNAL/tag-v141.md) trước.**
> - **Nghiệm thu Sóng 98 (`ST-407a..d` `DONE`, `Q1/Q2/Q3/Q5 = GO`)**: `ST-407a` (`dcb5f0bf`) & `ST-407b` (`0c1c29cf`) sạch 100% (bump `1.4.1`, 0 sót `1.1.0` ở 2 `Cargo.lock`, re-pin cache `c6081cdc…` + `assert_ne!` `1.1.0`, D1 `install.sh`/`ps1` +11 ca hồi quy PASS); A0 hiệu đính trực tiếp 3 tệp docs `ST-407c` (`CHANGELOG`/`CHEAT-SHEET`/`vscode/README`) trong `[ST-00]` `VD-473` (0 byte mã đổi); `ps` PASS 100% + staging `vis 1.4.1`/`channel-stable.json` `"1.4.1"` + WASI `400×2` + `diff 100k lech=0` + dọn `origin/track/v1.{2,3,4}` (giữ `plan/st309-qa`) + `R44` PASS `42/726`.
> - **Phán quyết `Q4 = NO-GO TẠM` → mở `ST-407e` (`READY`, QUEUE **727 hàng**, 0 đổi mã sản phẩm)**: dọn `target` ~`62G` trên `psvn` (`C:` đầy 100% `476G/476G, Avail 0` gây `os error 112`/flake `http148`) → chạy trọn `psvn` (`gate --fast` + `vis-up --features net-sig` + PowerShell `install.ps1` `1.4.1` & chặn `../../evil`) + `mps` `gate --fast` khi rảnh → cập nhật `tag-v141.md` (không sửa `R44`) → **DỪNG CỨNG trình A0 ký tag `v1.4.1`**.
>
> *(Khối lịch sử `VD-472`, 2026-12-06, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-06 (`VD-472` — HẬU KIỂM `VD-471` PHÁT HIỆN 4 KHOẢNG HỞ `F1..F4`, MỞ SÓNG 98 `ST-407a..d` BẢN VÁ ĐỒNG BỘ `v1.4.1` TRÊN `main` & KHUNG TIỀN THIẾT KẾ `v2.0.0`/VS4). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song98-v141-hau-kiem-vd471.md`](JOURNAL/huong-dan-song98-v141-hau-kiem-vd471.md) trước.**
> - **Hậu kiểm `VD-471` (`ba09ef41`)**: 4 tag annotated `v1.1.0@176926ba`, `v1.2.0@0f920703`, `v1.3.0@2602cfb5`, `v1.4.0@517b2fde` và FF-merge `main` được giữ bất biến (**KHÔNG rewrite/re-tag**); toàn bộ bất biến lõi đều xanh (**24 crate / 5 tầng DAG**, 0 `unsafe`, R1..R10 PASS, R8 `40/40`, `SO-NO` `0/202/9/3/1 = 215`). Tuy nhiên do cắt tắt Pre-Freeze Pha 1 ở `VD-471`, phát sinh 4 khoảng hở thật: **`F1`** (`Cargo.toml`/VS Code/`cache::PHIEN_BAN` còn `1.1.0` ⇒ `vis`/`visup --version` và `bin/vis-release` ra `1.1.0`, cache đụng khoá `v1.1.0`), **`F2`** (sót phòng thủ `D1` `VD-470` ở `install.sh`/`install.ps1`), **`F3`** (`CHANGELOG`/`README`/`CHEAT-SHEET`/`vscode/README` kẹt `1.1.0`, thiếu `R44`), **`F4`** (chưa dọn 3 nhánh `origin/track/v1.{2,3,4}` đã FF-merge theo `VD-288`; giữ `origin/plan/st309-qa`).
> - **Sóng 98 (`ST-407a..d`, QUEUE **726 hàng**, 2 Pha `VD-444` §2 trên `main`)**: **Pha 1** (`ST-407a` bump `1.4.1` + 2×`Cargo.lock` + `cache::PHIEN_BAN` `assert_ne!` `1.1.0`; `ST-407b` gia cố `D1` `install.sh`/`install.ps1` + test hồi quy; `ST-407c` đồng bộ `CHANGELOG`/`README`/`CHEAT-SHEET`/`vscode`) → đóng băng `H_code 1.4.1` → **Pha 2** (`ST-407d`: 3-OS lượt 1 + staging thật `bin/vis-release` `1.4.1` + WASI `400×2` + `diff 100k lech=0` + dọn `origin/track/v1.{2,3,4}` + nộp `R44` 42/726 & `tag-v141.md`) → **DỪNG CỨNG trình A0 ký tag `v1.4.1` & GitHub Release**. Ngay sau `v1.4.1`: mở Pha Thiết kế `v2.0.0` (VS4 — `ADR-012..014`, chỉ thiết kế).
>
> *(Khối lịch sử `VD-457`, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-457` — ĐỢT 2A `ps`+`psvn` PASS 9/9, `main` ĐÓNG BĂNG `v1.1.0` CHỜ `mps` & MỞ SÓNG 84 `ST-395a..c` TRÊN NHÁNH CÁCH LY `track/v1.2`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song84-v12.md`](JOURNAL/huong-dan-song84-v12.md) trước.**
> - **Trục A (`main`, `H_code 1.1.0 = f42c6c08` ĐÓNG BĂNG TUYỆT ĐỐI)**: Đợt 2A (`ST-394c` Bước 1–9) đã **PASS 9/9 exit 0** trên `ps` + `psvn` (`psvn` lượt 1 xanh, bench Q4 `0/10` `loadavg 0,19`, `origin/main` nguyên vẹn); chờ `mps` rảnh chạy nốt Đợt 2B (Bước 10–13) → A0 cắt tag **`v1.1.0`**.
> - **Trục B (`track/v1.2`, chạy NGAY trên `ps` + kiểm chứng chéo `psvn`)**: mở **Sóng 84 (`ST-395a..c`, QUEUE 682 hàng, 0 phụ thuộc Cargo mới, 0 `unsafe`, R8 39/40)** triển khai trọn `ADR-005` (`#43`, `#120`, `#33` pha 1 `--audit-caps`) + `ADR-004` `#127` (Landlock `ABI::V5` đàm phán mềm) theo [`JOURNAL/huong-dan-song84-v12.md`](JOURNAL/huong-dan-song84-v12.md). **CẤM push/merge `track/v1.2` vào `main` trước khi A0 cắt tag `v1.1.0`.**
>
> *(Khối lịch sử `VD-456`, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-456` — ĐÓNG BĂNG TUYỆT ĐỐI `H_code 1.1.0 = f42c6c08` & BAN HÀNH RUNBOOK CHI TIẾT PHA 2 ĐỢT 2A/2B). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md) trước.**
> - **`H_code 1.1.0` chính thức = `f42c6c08`** (comment-only diff ở `cmd_help.rs:88`, 0 đổi logic) — **CẤM TUYỆT ĐỐI** mọi commit sửa thêm mã nguồn cho đến khi xong Sóng 83 Pha 2.
> - **Tách Pha 2 thành 2 đợt tại [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md)**: **Đợt 2A** (Bước 1–9: `ps` + WASI `400×2` + diff 100k + staging + `csv-join-smoke` 22/22 + 4 security smoke + `psvn` Windows lượt 1 + bench tuần tự `loadavg < 2,0`) **chạy NGAY không cần chờ `mps`**; **Đợt 2B** (Bước 10–13: `mps` macOS lượt 1 + `st394c-prefreeze-v110.md` + `R44` + `tag-v110.md`) chạy ngay khi `mps` rảnh → **DỪNG CỨNG trình A0 ký GO & cắt tag annotated `v1.1.0`**.
>
> *(Khối lịch sử `VD-455`, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-455` — NGHIỆM THU CHỐT SÓNG 83 PHA 1 `DONE` 2/2, ĐÓNG BĂNG `H_code 1.1.0 = 9feb4d82` & MỞ ĐÈN XANH PHA 2 KHI `mps` RẢNH). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`docs/ROADMAP-LONG-TERM.md`](DOC-QUY-CHIEU.md) trước.**
> - **Nghiệm thu Pha 1 (`ST-394a` `9feb4d82` + `ST-394b` `bab7c912`) — ĐẠT 2/2**: toàn bộ workspace + 2×`Cargo.lock` (đủ 12 crate `vis-host-wasm`, 0 sót `1.1.0-dev`) + `cache::PHIEN_BAN` (`v110-2026-12-01`) + tài liệu `v1.1.0` + vá kiểm toán `cmd_help.rs`/`pkg_lock.rs`/`pool.rs` đã hoàn tất sạch (`vis --version == vis 1.1.0`, `gate --fast` PASS, `vis-diff 100k lech=0`, `clippy` PASS, `rules` OK, R8 39/40, `BLOCK_COUNT = 31`).
> - **Đóng băng `H_code 1.1.0 = 9feb4d82` & Đèn xanh Pha 2 (`ST-394c` + `ST-394d`)**: **KHÔNG** sửa mã nguồn thêm; ngay khi `mps` rảnh, chạy tuần tự Pre-Freeze 3-OS lượt 1 + staging + WASI + bench yên tĩnh (`ST-394c`) và nộp `R44` + `tag-v110.md` (`ST-394d`) → **DỪNG CỨNG trình A0 ký GO & cắt tag annotated `v1.1.0`** (`ADR-004`/`ADR-005` đã `ACCEPTED` từ `VD-452`, sẽ mở Track `v1.2.0` ngay sau tag). Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd455.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd455.md).
>
> *(Khối lịch sử `VD-454`, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-454` — KIỂM TOÁN SÓNG 83 PHA 1 `3ab21151..9d283515`, A0 TRỰC TIẾP ĐÓNG `ST-394b` `bab7c912` & KHÉP 2 ĐIỂM NHỎ CUỐI `ST-394a` TRƯỚC PHA 2). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`docs/ROADMAP-LONG-TERM.md`](DOC-QUY-CHIEU.md) trước.**
> - **Kiểm toán Pha 1 (`3ab21151`..`9d283515`)**: lõi vá `pool.rs` (`is_parallel` guard + bỏ clone thừa) **ĐÚNG LOGIC** và bump workspace chính sang `1.1.0` + re-pin `cache.rs` (`v110-2026-12-01`) **ĐẠT**; nhưng Agent 2 bỏ trống cả 4 tệp của `ST-394b` (vẫn chấm `DONE`), bỏ sót `vis-host-wasm/Cargo.lock` (12 crate còn `1.1.0-dev`), và để `fast_boards_parallel_w4` (`pool.rs:1027-1055`) `assert!(got <= 8)` xanh giả + dư `Mutex`.
> - **Chốt `ST-394b` (`bab7c912`) & Lát cuối `ST-394a` trước Pha 2**: A0 trực tiếp hoàn tất và đóng sạch **`ST-394b`** (`bab7c912`: `CHANGELOG.md`, `README.md`, `CHEAT-SHEET-ViScript.md`, `editors/vscode/README.md`). Trả **`ST-394a = READY`** cho lát vá 2 phút cuối trên `ps` (đồng bộ `vis-host-wasm/Cargo.lock` + siết `fast_boards_parallel_w4` & dọn `Mutex` + commit tiếng Việt có dấu) → ngay sau đó & khi `mps` rảnh chạy **Pha 2 (`ST-394c` + `ST-394d`)** rồi **DỪNG CỨNG trình A0 cắt tag `v1.1.0`**. Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd454.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd454.md).
>
> *(Khối lịch sử `VD-453`, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-453` — KIỂM TOÁN `17181b74`, VÁ HỒI QUY `pool.rs` `W=1`, UỶ QUYỀN TRỌN PHA 1 `v1.1.0` & LUẬT COMMIT TIẾNG VIỆT CÓ DẤU). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`docs/ROADMAP-LONG-TERM.md`](DOC-QUY-CHIEU.md) trước.**
> - **Kiểm toán `17181b74` (`ST-394a` bán phần, giữ `READY`)**: `cmd_help.rs` & `pkg_lock.rs` **ĐẠT**, nhưng `pool.rs:697-722` **gây hồi quy logic** (bỏ qua fast task ở cả `Sequential` `W=1` lẫn `Parallel` ⇒ rớt 100% publish lên `wait_board`/`outcome_board` khi `W=1`) và còn `result.clone()` thừa ở `:889`. Bắt buộc vá (`is_parallel` guard + bỏ clone thừa + 2 unit test `fast_boards_sequential_w1`/`fast_boards_parallel_w4`).
> - **Uỷ quyền rõ Pha 1 Sóng 83 (`ST-394a` + `ST-394b`) & Luật Commit Tiếng Việt Có Dấu**: Builder **được phép và bắt buộc** hoàn tất trọn Pha 1 trên `ps` (vá `pool.rs` + bump `1.1.0-dev → 1.1.0` + re-pin `cache.rs` + `CHANGELOG`/`README`/`CHEAT-SHEET`/`vscode`, **chỉ** cắt tag `v1.1.0` sau Pha 2 mới thuộc quyền A0). Từ `VD-453`, **mọi commit message bắt buộc viết tiếng Việt có dấu đầy đủ** (`AGENTS.md` §3). Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd453.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd453.md).
>
> *(Khối lịch sử `VD-452`, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-452` — KIỂM TOÁN LOGIC TOÀN DIỆN SÓNG 81–82b `894864c2`, A0 CHỐT `ADR-004`/`005` `ACCEPTED` CHO `v1.2.0` & MỞ SÓNG 83 `ST-394a..d` PRE-FREEZE 2 PHA `v1.1.0`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`docs/ROADMAP-LONG-TERM.md`](DOC-QUY-CHIEU.md) trước.**
> - **Kiểm toán logic toàn bộ 12 tệp mã Sóng 81–82b (`c582e120..894864c2`)**: `#31` parent-walk & `#119` `GoiKhoa.deps` **SẠCH (0 lỗi logic)**; `cmd --help`/`-h` lõi đúng nhưng có **1 test xanh giả** (`cmd_help.rs:84-92` bỏ qua stdout); `pool.rs` (`#[doc(hidden)]`, chưa nối engine) có **double-publish `OutcomeBoard`** (`pool.rs:860-887` + `:696-705`) và lệch thứ tự `Sequential` khi trộn general+fast ⇒ vá 3 điểm nhỏ đích danh trong `ST-394a` và dời nối engine `ADR-002` Bước 2 sang `v1.2.0` để bảo vệ độ ổn định `v1.1.0`.
> - **A0 trực tiếp chốt tài liệu & ADR**: đồng bộ `agent/SO-NO.md` (`0/196/15/3/1 = 215`), `docs/SPEC.md` §8.2/§12.1, `docs/README.md`, và tự biên soạn ký **`ACCEPTED`** [`ADR-004`](../docs/adr/ADR-004-http-landlock-v12.md) + [`ADR-005`](../docs/adr/ADR-005-strict-caps-audit-v12.md) (tích hợp số đo thật `vis test --strict-caps`: `conformance` 573/573, `sem` 518/525; chỉ mở mã sau tag `v1.1.0`).
> - **Sóng 83 (`ST-394a..d`, QUEUE **679 hàng**, Luật 2 Pha `VD-444` §2)**: **Pha 1** chạy ngay trên `ps` (`ST-394a` bump `1.1.0` + cache re-pin + 3 vá nhỏ đích danh; `ST-394b` `CHANGELOG`/`README`/`CHEAT-SHEET`/`vscode`) → merge `main` → **Pha 2** tuần tự khi `mps` rảnh (`ST-394c` 3-OS lượt 1 + staging + WASI + bench yên tĩnh; `ST-394d` `R44` + `tag-v110.md`) → **DỪNG CỨNG trình A0 cắt tag `v1.1.0`**. Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd452.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd452.md).
>
> *(Khối lịch sử `VD-451`, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-451` — KIỂM TOÁN SÓNG 82 `8da0edf9`, DUYỆT SẠCH `ST-393b`, BÁC VIẾT LẠI `ADR-004`/`005` & MỞ SÓNG 82b `ST-393d..g` CHẠY NGAY TRÊN `ps` KHI `mps` BẬN). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`docs/ROADMAP-LONG-TERM.md`](DOC-QUY-CHIEU.md) trước.**
> - **Kiểm toán Sóng 82 (`8da0edf9`)**: `st392b-fast`/`st392c-help` đã xoá sạch (`VD-288`), commit `[ST-###]`/`[ST-00]` tách đúng (`VD-279`), **`ST-393b`** (`8afcd3f7`: vá `cmdsig:393`, `stage.rs` direct-children, `hop.rs` `Type::Str`, +8 E2E `cmd_help.rs`) **DUYỆT SẠCH `DONE`**. Tuy nhiên còn 4 khoảng hở: (1) `ST-393a` mới xong Bước 1 (`pool.rs` 963 dòng, chưa nối `exec.rs`/`vm/worker.rs`); (2) `ST-393c` sửa nhầm dòng 375 `SO-NO.md` (chưa đóng dòng `#119`:207 & §8) và thiếu E2E `net_pkg_it`; (3) `ST-392d` bỏ sót `docs/SPEC.md`/`docs/README.md`; (4) **`ADR-004`/`ADR-005` BỊ BÁC (`REWRITE REQUIRED`)** vì sai hiện trạng mã thật (TLS + HTTP/1.1 keep-alive + Landlock `ABI::V3` + `vis test --strict-caps` đều đã có sẵn).
> - **Sóng 82b (`ST-393d..g`, QUEUE **675 hàng**, 100% chạy ngay trên `ps`) → Sóng 83 (`ST-394a..d`, 2 Pha `v1.1.0`)**: khép trọn 4 khoảng hở trên `ps` (`pool.rs ≤ 700` + `ADR-002` Bước 2, E2E `net_pkg_it` + đóng đúng `SO-NO.md` `#119`/§8, `SPEC.md` `v1.1.0` + viết lại `ADR-004`/`ADR-005` có dẫn chứng `tệp:dòng` & đo corpus thật) → chạy tiếp Sóng 83 Pha 1 trên `ps` → khi `mps` rảnh chạy Pha 2 (`3-OS` + `R44`) rồi **DỪNG trình A0 cắt tag `v1.1.0` & duyệt `ADR-004`/`005` mở `v1.2.0`**. Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd451.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd451.md).
>
> *(Khối lịch sử `VD-450`, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-450` — NGHIỆM THU SÓNG 81, THÁO HOLD `ADR-002` SANG BƯỚC 2 & MỞ SÓNG 82 `ST-393a..c` + `ST-392d` → SÓNG 83 `v1.1.0` PRE-FREEZE). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`docs/ROADMAP-LONG-TERM.md`](DOC-QUY-CHIEU.md) trước.**
> - **Nghiệm thu Sóng 81 (`bfcde4b1` / `4f4e626a`, gate **4022**, `vis-diff 100k lech=0`)**: **`ST-392c`** (`#119` `GoiKhoa.deps`, ẩn khi rỗng, `LOCK_PHIEN_BAN = 2`) **DUYỆT SẠCH `DONE`**; **`ST-392a`** (`ADR-002` Bước 1 `4f4e626a`, `pool4_none 15,0 → 3,5 ms` = **-77%**, `1,46×` so với nền W=1 cũ `2,4 ms`) **THÁO HOLD → `DONE` Bước 1** (cherry-pick + tách `worker/fast.rs` + sửa `OutcomeBoard` 1-lần + Bước 2 giao `ST-393a`); **`ST-392b`** (`cmd --help`/`-h`) `DONE` có 3 điểm vá/test giao `ST-393b`; **CẤM merge `st392c-help`**, xoá cả `st392b-fast` & `st392c-help` (`VD-288`).
> - **Sóng 82 (`ST-393a..c` + `ST-392d`, QUEUE **671 hàng**) → Sóng 83 (`ST-394a..d`, Luật 2 Pha `VD-444` §2)**: hoàn tất Bước 2 `ADR-002` (`P2B_BATCH W4/W1 ≤ 1,8×`), vá 3 lỗi + ≥8 test E2E `cmd --help`, E2E đa tầng + đóng `#119` ở `SO-NO.md` (`196 đóng / 15 VS3`) + soạn `ADR-005`, đồng bộ `SPEC.md` `v1.1.0` + soạn `ADR-004` → tự mở Sóng 83 Pre-Freeze 2 Pha `1.1.0` + `R44` + `tag-v110.md` → **DỪNG trình A0 ký tag `v1.1.0` & duyệt `ADR-004`/`005` mở `v1.2.0`**. Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd450.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd450.md).
>
> *(Khối lịch sử `VD-449`, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-449` — DUYỆT `ADR-002`/`ADR-003`, BAN HÀNH KẾ HOẠCH DÀI HẠN `v1.1.0`–`v2.0.0` & MỞ SÓNG 81 `ST-392a..d` + HÀNH LANG TỰ TRỊ TỚI `v1.1.0`). Đọc khối này, [`ACTIVE.md`](ACTIVE.md) và [`docs/ROADMAP-LONG-TERM.md`](DOC-QUY-CHIEU.md) trước.**
> - **Sóng 80 (`DONE` 4/4, `VD-448`)**: mở nhánh **`1.1.0-dev`** (`ST-391a`), triển khai **`#31` `vis.lock` parent-walk** theo `ADR-001` (+12 test trong aggregator, `ST-391b`), profile yên tĩnh `load 1.48` + **`ADR-002`** (`ST-391c`), đối chiếu mã thật + **`ADR-003`** (`ST-391d`).
> - **Phê duyệt ADR & Hiệu đính kỹ thuật (`VD-449`)**: **`ADR-002`** (`ACCEPTED`, tách 2 lát có chốt HOLD cứng `≤ 1,8×`); **`ADR-003`** (`ACCEPTED` có 2 hiệu đính tại §7: A dùng `vis_hir::cmdsig::help_text` + `lower/cmd/stage.rs::ha_stage` thay vì `cli/run_cmd.rs` để parity 100% interp/VM/WASI; B dùng `GoiKhoa.deps` tuỳ chọn trong `packages[]` ẩn khi rỗng, giữ `LOCK_PHIEN_BAN = 2`, 0 deps byte-identical `v1.0.0`; C giữ `set{…} = list[T]` suốt `1.x`, hoãn `set[T]` sang `v2.0.0`/VS4).
> - **Kế hoạch Dài hạn 4 Chân trời ([`docs/ROADMAP-LONG-TERM.md`](DOC-QUY-CHIEU.md))**: **`v1.1.0`** (Sóng 80–83: `#31`, `P2b-4b`, `cmd --help`, `#119`) → **`v1.2.0`** (Sóng 84–88: `ADR-004` `#83`/`#127`, `ADR-005` `#43`/`#120`/`#33` opt-in, `ADR-006` `#114`/`#118` cục bộ) → **`v1.3.0`** (Sóng 89–93: `ADR-007` LSP v2 + `.vsix`, `ADR-008` `std.time`/`std.crypto` additive có VD đích danh, `ADR-009` `vis fmt`/`vis doc`) → **`v2.0.0` / VS4** (Major breaking: `#12`/`#71`/`#72`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#115`/`#116`/`VIS_PLUGIN_ABI_V2`). Toàn bộ **16/16 mục VS3** có đích rõ ràng (0 mồ côi).
> - **Hành lang Tự trị `v1.1.0` (`ST-392a..d` → Sóng 82 → Sóng 83 `R44`)**: Sóng 81 (`ST-392a..d`, QUEUE **668 hàng**) triển khai `ADR-002` Bước 1 + `ADR-003` A/B + SPEC `#31`/`ADR-004`; Builder được uỷ quyền tự mở Sóng 82 (`ADR-002` Bước 2 hoặc fallback HOLD, E2E `1.0↔1.1`, `SPEC` §12 + đóng `#119`, `ADR-005`) và Sóng 83 (Pre-Freeze 2 Pha `1.1.0` + `R44`), rồi **DỪNG trình A0 ký tag `v1.1.0` & duyệt `ADR-004`/`005`**. Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd449.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd449.md).
>
> *(Khối lịch sử `v1.0.0` GA & mở Sóng 80, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-446` — **`v1.0.0` GA ĐÃ PHÁT HÀNH**, CHỐT DÒNG `1.0` & CHUẨN BỊ TRACK `v1.1.0` ADR-GATED). Đọc khối này và [`ACTIVE.md`](ACTIVE.md) trước.**
> - **Mốc `v1.0.0` GA ĐÃ CHỐT & TAG (`VD-446`, 2026-12-01)**: A0 ký GO Q1–Q6 trên bằng chứng 4/4 tươi của Sóng 79 (`VD-445`, Luật 2 Pha tuân thủ 100%) và gắn tag annotated **`v1.0.0`** trên commit `[ST-00]` `VD-446` (**0 byte mã đổi** so với `015bcd18`; Pre-Freeze 3-OS lượt 1 duy nhất — `ps` **4002/4**, `mps` **3973/3**, `psvn` **3916/3** với `release: OK` **0 mục sai** & **0 flake `10053`**, WASI `400×2`, `vis-diff 100k lech=0`, staging `bin/vis-release` thật + `SHA256SUMS` 3/3 OK, `csv-join-smoke` 22/22, bench tuần tự `loadavg 0,12..0,48` **0/10 ca fail Q4**, **`R43`** PASS **41 báo cáo / 660 hàng QUEUE**, `SO-NO = 0/195/16`, `ST-309 = DONE`). Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY.md)) chính thức có hiệu lực. Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd446.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd446.md), [`JOURNAL/tag-v100.md`](JOURNAL/tag-v100.md).
> - **Lộ trình hậu GA — Track `v1.1.0` (SemVer `1.x` Additive-Only, ADR-gated)**: mở có chọn lọc qua ADR — `#31` `vis.lock` parent-walk an toàn có biên, profile & thiết kế `ADR-002` worker envelope `P2b-4b` (`ST-379c`), và `ADR-003` tự sinh `cmd --help` + `vis.lock` `deps` (`#119`) + đánh giá `set[T]` thật.
>
> *(Khối lịch sử Sóng 78–79, 2026-12-01, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-12-01 (`VD-444` — NO-GO TẠM `v1.0.0` GA TRÊN SÓNG 78, BAN HÀNH LUẬT 2 PHA PRE-FREEZE & MỞ SÓNG 79 `ST-390a..d`). Đọc khối này và [`ACTIVE.md`](ACTIVE.md) trước.**
> - **Hiện trạng (`VD-441`/`VD-443`)**: `Cargo.toml` + `cache::PHIEN_BAN` đã bump **`1.0.0`** (`ST-389a`, `vis --version == vis 1.0.0`, gate Linux **4002/4**, `vis-diff 100k lech=0`), flake Windows `10053` đã vá triệt (`ST-388a`, 20/20 Linux+Windows), **0 lỗi P0/P1 ở mã lõi** (không cần `v1.0.0-rc2`), `ST-309 = DONE`, `SO-NO = 0/195/16`, `R42` PASS 40/656. Tuy nhiên A0 giữ **NO-GO tạm** trước tag `v1.0.0` GA vì `psvn` Windows đỏ 6 mục kỳ vọng MINGW ở `test/release/run.sh` (dừng trước L0) và `ST-389b/c/d` chạy song song trên `1.0.0-rc1` trước khi `ST-389a` landed.
> - **Sóng 79 (`ST-390a..d`, 2 Pha Tuần tự — `VD-444`)**: **Pha 1** (`ST-390a` vá `test/release/run.sh` + fallback Python `bin/vis-release` trên MINGW; `ST-390b` đồng bộ `test/csv-join-smoke.sh` 22/22) merge xong lên `main` → **Pha 2** (`ST-390c` Pre-Freeze 3-OS lượt 1 trên đúng `H_code 1.0.0` + staging `bin/vis-release` & `SHA256SUMS` cả 3 OS + bench yên tĩnh 5 vòng xác nhận `≤ +2,0%`; `ST-390d` nộp **`R43`** 41/660 & điền số thật vào `tag-v100.md`/`CHANGELOG.md`) → A0 ký cắt tag **`v1.0.0` GA** và mở track **`v1.1.0`** (ADR-gated). Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd444.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd444.md).
>
> *(Khối lịch sử `v1.0.0-rc1`, 2026-11-30, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-11-30 (`VD-439` — ĐÃ TAG `v1.0.0-rc1`, `ST-309` = `DONE`, KÍCH HOẠT FEATURE-FREEZE `1.x` HƯỚNG TỚI `v1.0.0` GA). Đọc khối này và [`ACTIVE.md`](ACTIVE.md) trước.**
> - **Mốc `v1.0.0-rc1` ĐÃ CHỐT & TAG (`VD-439`, 2026-11-30)**: A0 ký Q1–Q7 trên hồ sơ Sóng 75–76 (`VD-436`/`VD-438`), gắn tag annotated **`v1.0.0-rc1`** trên commit `[ST-00]` `VD-439` (0 byte mã đổi từ `e5294ccd`; `docs/COMPATIBILITY-v1.md` chốt hợp đồng `1.x`; 3-OS tươi `ps` **3997/4**, `mps` **3968/3**, `psvn` **3911/3** lượt 2; WASI `400×2`; smoke `st309_fuzz_verify` 200k + `fuzz_mutate` 5p `636.997` ca `0` vi phạm + `worker_leak_it` 2/2 + `landlock` 20/20 + `security_it` 79/79; **`R41`** PASS 39/648; `SO-NO.md` `0/195/16`) và chuyển **`ST-309`: `BLOCKED → DONE`**. Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-11-30-vd439.md`](JOURNAL/quyet-dinh-a0-2026-11-30-vd439.md), [`JOURNAL/tag-v100-rc1.md`](JOURNAL/tag-v100-rc1.md).
> - **Lộ trình **`v1.0.0` GA** (Feature-Freeze `1.x`, Sóng 77–78)**: **Sóng 77 (`ST-388a..d`)** vá dứt điểm flake Windows `os error 10053` (`set_nonblocking(false)` ở `net_http.rs`), nâng cấp `bin/vis-release` hỗ trợ `.exe` Windows + `SHA256SUMS` thật, dogfooding E2E (`vi-du/*.vis`, `csv-join`, cache, LSP `.`, exit codes `0/1/2/101`), tài liệu nâng cấp `docs/MIGRATION-v06-to-v1.md` → **Sóng 78 (`ST-389a..d`)** bump `1.0.0`, Pre-Freeze 3-OS + staging `bin/vis-release` thật, **bench yên tĩnh tuần tự** (không chạy chồng gate/fuzz), nộp **`R42`** → A0 ký tag **`v1.0.0`** GA. Hậu GA mở track **`v1.1.0`** có chọn lọc qua ADR riêng.
>
> *(Khối lịch sử `v0.6.0`, 2026-11-30, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-11-30 (`VD-434`/`VD-435` — ĐÃ TAG `v0.6.0`, CHUYỂN PHA CẮT `v1.0.0-rc1` → `v1.0.0` GA). Đọc khối này và [`ACTIVE.md`](ACTIVE.md) trước.**
> - **Mốc `v0.6.0` ĐÃ CHỐT & TAG (`VD-434`, 2026-11-30)**: A0 ký Go Q1–Q6 trên hồ sơ 4/4 bằng chứng tươi (`VD-431`/`ST-385a..d`) và gắn tag annotated **`v0.6.0`** trên commit `[ST-00]` `VD-434` (cùng `H_code` với cây 3-OS đã verify `f354867f`; `CHANGELOG.md` + `docs/SPEC.md` §12 đã đồng bộ; `SO-NO.md` **0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng**; gate 3-OS tươi `ps` **3989/4**, `mps` **3960/3**, `psvn` **3903/3**, WASI `400×2`, bench `0/10` hồi quy, `R40` PASS 38/640). Chi tiết: [`JOURNAL/quyet-dinh-a0-2026-11-30-vd434.md`](JOURNAL/quyet-dinh-a0-2026-11-30-vd434.md), [`JOURNAL/tag-v060.md`](JOURNAL/tag-v060.md).
> - **Lộ trình tiếp theo (`VD-434`/`VD-435`)**: **Sóng 75 (`ST-386a..d`)** chuẩn bị & gia cố `1.0.0-rc1` (version/cache bump `0.6.0 → 1.0.0-rc1`, fuzz `Span.file_id` + diff `int`/`float`/`Shape.Circle`, đồng bộ `README`/`CHEAT-SHEET`/`editors/vscode`, hợp đồng ổn định `docs/COMPATIBILITY-v1.md`) → **Sóng 76 (`ST-387a..d`)** chu kỳ kiểm chứng ngắn 3-OS + smoke bảo mật 15 phút + bench A/B + nộp **`R41`** → tag **`v1.0.0-rc1`** và chuyển **`ST-309`: `BLOCKED → DONE`** → **Sóng 77–78** feature-freeze dogfooding → **`v1.0.0` GA**. Toàn bộ 16 mục VS3 & tính năng nặng hoãn chính thức sang **`v1.1+`/VS4**.
>
> *(Khối lịch sử Sóng 67–74, 2026-11-29, giữ nguyên theo `VD-142`)*
> **TRẠNG THÁI HIỆN HÀNH — 2026-11-29 (`VD-432` — SÓNG 74 `DONE`, SẴN SÀNG TRÌNH GO, CHỜ A0/NGƯỜI DÙNG QUYẾT; nền `VD-419` — CHUYỂN PHA HẬU-0-NỢ-MỞ: LỘ TRÌNH SÓNG 68–70 & TIÊU CHÍ THOÁT `VD-289`).**
> - **Nền đạt được tới Sóng 66 (`VD-390`..`VD-417`)**: **23 crate / 5 tầng DAG** (`vis-dag-check` OK), **0 `unsafe`**, R1..R10 PASS (**0 tệp > 1.000 dòng**, max `vm_frame.rs` 958), **R8 39/40**, **23/23 crate rustdoc sạch** (727 link, 0 hỏng), gate **3.973/3.973 (4 skip)**, 3-OS Tier 1 xanh (`VD-307`), WASI `400×2` / sem `390/390` (`VD-413`). Sổ nợ **`SO-NO.md` đạt `0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng`** (`VD-403`; gồm 3 FIX thật `#66` LSP cache `55,73× → 1,28×`, `#9` map `Var(1)`, `#99` bytecode `Span.file_id` + 3 fix race script cổng `VD-411`/`VD-413`).
> - **Điều chỉnh kế hoạch (`VD-419`, áp từ Sóng 68 `ST-379`, Sóng 67 `ST-378` đóng gọn bình thường)**: **Cấm** vòng lặp VS3-HOLD lặp, **cấm** `ST-XXXc` rustdoc thủ công, **cấm** `ST-XXXd` đuổi hash `HEAD`. Tập trung **3 Sóng trọng tâm**: **Sóng 68** (`ST-379a..d`: khoá `cargo doc -D warnings` vào `bin/vis-dev` + VM `CallBuiltin` `StdId` dispatch + Worker reuse `Vm`/`Interp` + đồng bộ `SPEC.md` §12) → **Sóng 69** (`ST-380a..d`: `int()`/`float()` + pattern `Shape.Circle(r)` + LSP std-method completion + nộp **`R40`**) → **Sóng 70** (`ST-381a..d`: bench A/B + Pre-Freeze 3-OS/WASI ở khung 0-LLM + Go/No-Go mở lại `ST-309` cho `v0.6.0` → `v1.0.0-rc1`). Xem [`JOURNAL/quyet-dinh-a0-2026-11-29-vd419.md`](JOURNAL/quyet-dinh-a0-2026-11-29-vd419.md).
>
> - **Sóng 74 (`ST-385a..d` / `VD-432`) — `DONE` / SẴN SÀNG TRÌNH GO, CHỜ A0/NGƯỜI DÙNG**: 4/4 tiêu chí thoát `VD-289` **đạt trên bằng chứng** (`VD-431`: sổ `SO-NO.md` **0 mở**; `≥3/4` luồng mã thật 2 sóng liên tiếp; full gate 3-OS tươi `ps` **3989** + `mps` **3960** + `psvn` **3903**, exit thật từ tệp `.exit`, rustdoc/release OK; bench `ST-383b` 0 ca hồi quy > +1%). Hồ sơ Go lập xong — Builder **KHÔNG tự tag** `v0.6.0`/`v1.0.0-rc1`, **KHÔNG tự mở `ST-309`** (giữ `BLOCKED`), **KHÔNG đuổi hash `HEAD`** (`VD-419` §2.3 — `git rev-parse --short HEAD` khi cần). Quyết định phát hành thuộc **A0/người dùng**. Chi tiết: [`ACTIVE.md`](ACTIVE.md), `JOURNAL/st385d-active-roadmap-san-sang-go.md`.
>
> **Khối lịch sử Sóng 4–21 (2026-11-28, giữ nguyên văn theo `VD-142`; chỉ đính chính lỗi sed ở dòng trích dẫn `VD-308`):**
> **TRẠNG THÁI HIỆN HÀNH — 2026-11-28 (`VD-289`/`VD-308`/`VD-312` — CHẾ ĐỘ PHÁT TRIỂN KIẾN TRÚC TỐI ƯU; `ST-309` tạm dừng vô thời hạn). Sóng 12 đã `DONE` 4/4 (`VD-308`, gate 3955/3955 4 skip); Sóng 13 `DONE` 4/4 (`VD-310`); Sóng 14 `DONE` (`VD-312`, gate 3955/3955); Sóng 15 `DONE` (`VD-314`); Sóng 16 `DONE` (`VD-316`); Sóng 17 `DONE` (`VD-318`); Sóng 18 `DONE` (`VD-320`); Sóng 19 `DONE` (`VD-322`); Sóng 20 `DONE` (`VD-324`); Sóng 21 mở (`VD-326`) (đã merge docs `ST-324b`).**
> - **Đã duyệt `DONE` (`VD-290` + `VD-291` + `VD-292` + `VD-293` + `VD-294` + `VD-295`, 2026-11-25..27, nền `8ff19b42` / mã `7014fb7b` / tích hợp Sóng 5 `882b7ffa` / `main` @`4e03a19c`)**: hoàn tất Kiến trúc 5 Tầng DAG (`ST-312a..ST-313d`), hậu-kiểm `ST-314a`, trọn **Sóng 4 (`ST-315a..ST-315d DONE`)**, trọn **Sóng 5 (`ST-316a`, `ST-316b`, `ST-316d` DONE)** và **trọn Sóng 6 (`ST-317a`/`ST-317b`/`ST-317c` `DONE`)** — 23 crate/5 tầng (`vis-dag-check` + self-test), R1..R10 PASS (0 `unsafe`, R8 `39 ≤ 40`), `StdId` **167/167**, corpus **568/568** + WASI **395×2** + sem **390/390**; `vis_runtime::value_ops` một nguồn + true O(1) CoW `Rc::ptr_eq` cho `Map`/`List` (0 đổi VBC1), release `vis-bench` **writebench ~240×** / **listbench 13–21×**; đóng `#199` (25k `const` 1,604 → **0,196 s**), `#48`, `#7`, `#186`, `#145`, `#47`; DAG cấm `vis-host-native → vis-runtime` (+self-test), đóng `#198` (0 binary R8 mới), tách `host_parity.rs` 1.457 → 4 tệp < 500 dòng. Tích hợp gate **3.880/3.880 (4 skip)** + clippy exit 0 + `vis-diff 100k lech=0`; Windows full gần nhất **3.779/0/4 @`7014fb7b`**; macOS full `mps` còn nợ ở `ST-316c`. Sổ nợ: **`#200`** (P2 lệch interp↔VM `main` nhiều tham số `int`) & **`#201`** (P3 `argv` gán vào tham số `int` không kiểm kiểu) còn `mở`, VS3/correctness; **`VD-294`** phê chuẩn **`ST-317a`** (Value **64 → 32 B**, gate **3886/3886**, conformance **568/568**, `size_of::<Value>() == 32`) và **`ST-317c`** (StdId **167**, `lsp_it` **158/158**, `API-STD.txt` không đổi) `DONE`; đăng ký **`#202`** (P2 flake `host_parity::net_http`, stdout chứa ms thật); **`VD-295`** phê chuẩn **`ST-317b`** (worker orchestration một nguồn `orchestrate.rs` **135**, `value/mod.rs` **748**, `sqlite/mod.rs` **282**, `vis-lsp/lib.rs` **236**; gate **3906/3906 (5 ignored)** ≡ 3901/3901+4 skip, diff 100k `lech=0` 56,5 s, clippy 0 warning, W **10/10**) — **Sóng 6 đủ 3/3 `DONE`**; đăng ký **`#203`** (W2 frame W=1 lệch interp↔VM) & **`#204`** (non-frame W≥2 nuốt lỗi task) — sổ **205 = 85 mở + 101 đóng + 16 VS3 + 2 không làm + 1 điều hướng**.
> - **Sóng 7 — `DONE` 9/9 (`VD-296`..`VD-299`, `main` @ `2cda3a68`)**: `ST-318a` (đóng `#203`/`#204`; frame W=1 parity + non-frame W≥2 `VS0506`; audit F3 PASS `5e79bf54`) + `ST-318h` (`vis-interp/src/frame.rs` 1030→**159** + 4 tệp; audit PASS `03c1dc1f`) + `ST-318b/c/d/e/f/g/i` (audit PASS từng lát); **R1: 0 tệp > 1.000** (max **1000**, `vis-cli/src/cli/run_cmd.rs`), 0 tệp > 1.500; sổ **208 = 85 mở / 104 đóng / 16 VS3 / 2 không làm / 1 điều hướng**; cổng cuối `main` **3912/3912 (4 skip)**, diff 100k `lech=0` 84,9 s, clippy/rules exit 0, R8 **39/40**, 0 `unsafe`; nợ mới `#206`/`#207`/`#208` (`VD-299`).
> - **Sóng 8 — `DONE` 5/5 (`VD-300`..`VD-303`, `main` @`ee8f252d`)**: `ST-319b` **`DONE`** (#207 đóng; merge `eb7f5830`, PASS `4dff8b31`), `ST-319c` **`DONE (chẩn đoán)`** (#208 mở ở `ST-319c`, đóng ở `ST-319d`, design `design-208-codegen.md`), `ST-319a` **`DONE`** (merge `07a5e2b3`, PASS `b2033ebd`; `#206` đóng), `ST-319c2` **`DONE`** (`#209` đóng; merge `1ec1105a`, PASS `afed0250`), `ST-319d` **`DONE`** (`#208` đóng; merge `ee8f252d`, PASS `64e84b25`; 32 test, gate 3929), `ST-319e` **`DONE`** (`#210` đóng; merge `a9c02abb`, PASS `4baa4d2d`; env module, gate 3922); WASI **398×2 (371+27)** — final2 `60064a5c…996bbb` @`8c883a16`; cổng cuối **3934/3934** (4 skip), diff 100k `lech=0` 79,7 s; sổ hiện hành **210 = 82 mở / 109 đóng / 16 VS3 / 2 không làm / 1 điều hướng**.
> - **Sóng 9 nhỏ — `DONE` 2/2 (`VD-304` mở, `VD-305` chốt; nền merge `56d349a6`)**: `ST-320a` **`DONE`** (audit PASS `2f60d023`, code `f133aea6`, 35 test nhánh, **`#211` đóng**) + `ST-320b` **`DONE`** (PASS `05dd131e`, F1 `7c807ba8`/F2 `985b0883`, **`#212` đóng**); merge `56d349a6`, cây gộp **38 test** (32+3+3, w25/w26/w27), blob **`61a82fd7`**, gate **`3940/3940`** (4 skip), diff 100k `lech=0` (143,5 s), clippy/rules exit 0. **`VD-305`** numbering R1 (ballot `b2fc7e12…`): `#213` free HOF / `#214` rò param / `#215` test W>1 **mở**, giao Sóng 10; sổ sau `VD-305` **215 = 84 mở / 112 đóng** (`81+3`/`110+2`/`210+5`; không lưu hành `85/111` hay `84/113`).
> - **Sóng 10 — `DONE` 4/4 (`VD-306`; `main` @`0b32c5dc`, gate **`3942/3942`** 4 skip / **40 test**)**: `ST-321a` **`DONE`** (merge `5d57d8e4`: tyck chữ ký `main` `VS0412`/`VS0401`, corpus **573/573**, **`#200`/`#201` đóng**); `ST-321b` **`DONE`** (merge `22d7108b`: journal **568/568** + `vistest` `.trap`/`.out_prefix`/`.exit`); `ST-321c` **`DONE`** (merge `0b32c5dc`: errno `ECONNREFUSED` 61/111 theo `target_os`); `ST-321d` **`DONE`** (merge `39effc26`: `cfg(unix)` import `Command` Windows); diff 100k `lech=0`, clippy/rules exit 0, R8 **39/40**. Sổ hiện hành **215 = 82 mở / 114 đóng / 16 VS3 / 2 không làm / 1 điều hướng** (`84−2`/`112+2`, tổng 215 giữ nguyên; `84/112`, `84/113` là số cũ/lịch sử).
> - **Sóng 11 — `DONE` 2/2 (`ST-322a`/`ST-322b`; code HEAD `0dc9207a` / docs HEAD `12cf227c`, gate **3942/3942** 4 skip / **40 test**)**: `ST-322a` R1 headroom `vis-cli/src/cli/run_cmd.rs` **1000 → 872** (tách `run_cmd/ho_tro.rs`, conformance **573/573**, diff 100k `lech=0`, merge `54e96658`); `ST-322b` sửa import dư `ngau_nhien_os` cho Windows tại `vis-host-native/src/db/sqlite/mod.rs` (merge `0dc9207a`, gate/clippy PASS). **Không cấp số nợ mới** — sổ giữ **215 = 82 mở / 114 đóng / 16 VS3 / 2 không làm / 1 điều hướng**. R8 **39/40**, 0 tệp > 1.000.
> - **Sóng 12 — `DONE` 4/4 (`VD-308`, 2026-11-28; HEAD `ba2d3e4f`, đã push, ahead 0)**: `ST-323a` (merge `e68bc7db`, tip `387ffec2…`: `worker/pool.rs` **962 → 645**), `ST-323b` (`f04e0b79`, tip `e180795b…`: `vis-http/src/lib.rs` **983 → 52**), `ST-323d` (`932a1b25`, tip `fbbc7337…`: **`#214` đóng**, 2 unit red→xanh + 2 test), `ST-323c` (`ba2d3e4f`, tip `430f27d0…`: **`#213`/`#215` đóng**, repro `interp [3],3,0,0`/`vm [3],3,0,3` → cả hai `[3],3,0,3`, w28 W=1 + w29 W=2/4 xanh). Gate sạch `/home/ps/vislogs/final-song12-clean-20261128T113807Z.log` sha `ff102f89…`: **3955/3955 passed, 4 skipped**, 5/5 `EXIT=0`, diff 100k `lech=0` (104,4 s), clippy/report-check (**37 báo cáo / 388 hàng QUEUE** tại thời điểm gate)/rules OK, audit **6/6 PASS**; R1 **pool 645 / http 52 / run_cmd 872**, 0 tệp sản phẩm > 1.000; R8 **39/40**, 0 binary cấp 1 mới. Sổ tại mốc `VD-308` **215 = 79 mở / 117 đóng / 16 VS3 / 2 không làm / 1 điều hướng** (`82−3=79`, `114+3=117`; đính chính lỗi sed ở `VD-419`). `ST-309` vẫn `BLOCKED`, **không** tag; 4 worktree/nhánh `st323a..d` đã dọn.
> - **Nền 3-OS xanh (`VD-307`; `ST-316c` `DONE`)**: Phần `ps` — **WASI 400×2 (373 `.out` + 27 `.trap`)** @`304cb610`, sem **390/390**, suite **28/28**, log sha `92228388…962f`; gate **3942/3942** (4 skip, **40 test**) @`0dc9207a` (`final-main-st322a-gate-fast.log` sha `5262918c…`); bench A/B **PASS** (Δmed = Δp90 = **0,0 %**). Chain peak1 `exit=1` (16/18 PASS, 2 FAIL) đã fix tuần tự `ST-321c`/`ST-321d` → `ST-322b`: **`psvn` peak3 PASS exit 0** @`0dc9207a` (`peak3-psvn-result-20261127T033939Z.md`, log sha `a45b002468e13c966e4db69bae7181d4656f5f86c4014c650637c2fd17498d85`: 3863 test/0 failed, clippy 0 unused import, host_conformance 54/54, vis-targets FAIL=0); **`mps` peak4 PASS exit 0** @`12cf227c` (`peak4-mps-result-20261127T034632Z.md`, log sha `89ad50b0c507c9f9bc2bbeccf9fec365263290be73ac14c8b0dc680a30f1d1ed`: `net_loopback_parity` PASS, nextest **3913/3913**, 0 failed, clippy 0 warning). **Caveat**: `mps` @`12cf227c` cùng mã nguồn với `psvn` @`0dc9207a` (chỉ khác docs-only). Sổ nợ giữ **215 = 82 mở / 114 đóng / 16 VS3 / 2 không làm / 1 điều hướng** (tại `VD-307`, không nợ mới; sau `VD-308` là **79/117**, sau `VD-403` là **0/195**); R8 **39/40**. `R39` đã nộp `304cb610` (report-check **37 báo cáo / 386 hàng QUEUE** tại mốc nộp); `R38` giữ nguyên.
> - **Nền kỹ thuật đã đạt trước `VD-289`**: **3-OS Tier 1** (Linux, Windows x86_64 `ST-298`, macOS arm64 `ST-300m3`), WASI `wasm32-wasip1` runtime, kiến trúc 4 tầng `v0.5.5` (`3d85bd2`), bảo mật & hygiene `ST-311a..f` (đóng `#190`/`#194`, vá `#195`, 0 `unsafe`, R1..R9 PASS).
> - **Tag lịch sử đã chốt**: `v0.5.5` @ `3d85bd2`, `v0.5.0` @ `c06d7c6` (`R36`), `v0.4.5` @ `3daff62` (`R35`), `v0.4.1` @ `90844bc`, `v0.4.0` @ `c2accdf`. Các khối dated bên dưới là **lịch sử**, số cũ giữ nguyên (`VD-142`).
> - **Đọc chi tiết hiện hành**: [`ACTIVE.md`](ACTIVE.md), [`QUEUE.md`](QUEUE.md) (`ST-315a..ST-379d`), [`JOURNAL/quyet-dinh-a0-2026-11-29-vd419.md`](JOURNAL/quyet-dinh-a0-2026-11-29-vd419.md) (`VD-419`: lộ trình Sóng 68–70 & tiêu chí thoát `VD-289`); lịch sử Sóng 12: [`JOURNAL/quyet-dinh-a0-2026-11-28-vd308.md`](JOURNAL/quyet-dinh-a0-2026-11-28-vd308.md) (`VD-308`: chốt Sóng 12, 3 nợ đóng, sổ 79/117, HEAD `ba2d3e4f`, đính chính lỗi sed ở `VD-419`); trước đó [`JOURNAL/quyet-dinh-a0-2026-11-27-vd307.md`](JOURNAL/quyet-dinh-a0-2026-11-27-vd307.md) (`VD-307`: chốt 3-OS, `ST-316c` `DONE`).

> **`v0.5.0` prep — 2026-11-23 (ST-305, chưa tag)** — workspace bump **0.5.0** (mọi crate
> `version.workspace = true`); `vis --version` ⇒ **`vis 0.5.0`**; `PHIEN_BAN`
> `+v050-release-2026-11-23`, khoá cache mới
> `fc20a81123cdb432a976e7d3d1fa15b7f4a2dd3b2276241bd0888e55bda53117`; `assert_ne` khoá 0.4.5
> `d92f31c2…` ⇒ cache cũ tự vô hiệu; `Cargo.lock` + `vis-host-wasm/Cargo.lock` đồng bộ 0.5.0.
> Bằng chứng GĐ 3: gate Linux **3.747/4**; `ST-302`/`302b` (`#13`/`#8` + spawn method),
> `ST-304`/`304b` (`vish-edit` 17/17), `ST-305` (`lsp_it` 155/155, `vis-lsp` 29/29, VS Code),
> `ST-306`/`307` (plugin tĩnh/WASI, Windows quick **91/91**), `ST-308` (`vish-term`).
> **macOS arm64 Tier 1: ĐÃ công bố** (`ST-300m3`: 3× full + soak 4 h **1.878 vòng** +
> `vis-wasm-sem` 388/390) — xem khối đầu tệp.
> **Chưa tạo tag, chưa merge `plan/v050-prep`.**

> **`v0.4.5` — 2026-11-23 (ST-298/VD-283, tag trên commit R35)** — workspace bump **0.4.5**;
> cache `PHIEN_BAN` `+v045-release-2026-11-23`, khoá mới
> `d92f31c28ed5e97a07976b83be0fb6a3c4c3914120e4e8f98e9fc832685418ce`; vá `bin/vis-dev` fuzz theo
> `CARGO_TARGET_DIR`; `vis-host-wasm/Cargo.lock` đồng bộ 0.4.5. **Windows Tier 1: đã công bố**
> — chờ soak `985` vòng / `0` fail / fd-RSS `free RAM 8204–8766 MB; proc/threads 0/0 sau mỗi vòng; fd/handle không đo được sau soak (NO_PROC; không còn tiến trình vis/cargo/rustc); dirty cuối 0` / free `8204–8766 MB`.
>
> **Cập nhật 2026-11-23 (hậu tag `v0.4.1` + xác nhận Windows ST-297)** — **`v0.4.1` đã tag
> @ `90844bc`** (annotated, pushed); **`v0.4.0` @ `c2accdf`**. **ST-297** đã merge `f4cb136`:
> Windows **3× full 3611/0/3** (4 ca mới UNC/mixed/percent + `--grant` Windows), host 54/54,
> targets **18/18 + 17/1**; Linux **10×** `vis-lsp` **29/29**, `path_impl` **2/2** (`8b03077`);
> **`#149` đóng**. **ST-299b** đã merge `3b8049c` (`vis-loader` đa tệp trong WASI; native 29/29,
> wasm 28/28). **P2b-3/4 NO-GO** `16fba3a` (bench 4,0×, không đổi production); flake fix `044b289`.
> **ST-298** @ `f4cb136`: **3× `vis-gate-windows --full` PASS 3611/0/3** (host 54/54, targets
> 18/18 + 17/1, dirty 0); **soak 4h đang chạy** `985`/`0`/`free RAM 8204–8766 MB; proc/threads 0/0 sau mỗi vòng; fd/handle không đo được sau soak (NO_PROC; không còn tiến trình vis/cargo/rustc); dirty cuối 0`;
> **chưa** tuyên bố Windows Tier 1. **ST-300 DONE/merged** `3581c9a`+`8286caf`: `bin/vis-wasm-sem`
> **388/390 eligible = 99,5%** (2 stack-overflow interp, VM pass), suite cũ **28/28**, native
> **29/29**, row `wasm32-wasip1 (runtime)` trong `vis-targets`. **Final Linux soak**
> `45122b7`/`84e8eb6`: **10/10** (759 s), 3× diff 0, host 54/54, cache 5/5, wasm 28/28.
> **Cập nhật 2026-11-23 (`v0.4.0` — R33 CHỐT)** — workspace **0.4.0** (`version.workspace`),
> `vis --version` = `vis 0.4.0`; cache `PHIEN_BAN` ghim lại (`+v040-release-2026-11-23`).
> Linux final QA @ `e47b3ca`: gate **3656/4**, release **3661/0/4**, 2× soak **10/10**; Windows
> @ `e47b3ca`: full **3607/0/3**, release **3606/0/3**; Windows release `0.4.0` @ `8696edc`
> (`vis.exe` 11.530.240 B, sha256 `3813a1b3…cb065`). **Tag `v0.4.0` trên commit R33**; tag trước
> **`v0.3.6` @ `8fa2c09`**. Hai nhánh **READY chưa merge** — `plan/w4-st296a-tests` @ `f961b83`,
> `plan/w3-st296b-crates` @ `7c4c205` — **merge sau tag**.
> **Cập nhật 2026-11-22 (VD-281 — Duyệt `ST-290`/`ST-294` DONE, Chèn GĐ 1.5 `v0.4.1` Tối ưu Repo & DevEx)** — A0 duyệt **`ST-290` (`a48d5b87`, budget 40M + `VS0509`/`VS0510`)** và **`ST-294` (`cce2d0fb`, `async-h2` Windows + default-on non-wasm, Linux 3.607/4, Windows 3.563/0/3)** → **`DONE`**. Bổ sung nối `SharedBudget` vào `ST-292`, fix chịu tải `vd270_test_slowest` + `TMPDIR` ngoài `/tmp` vào `ST-296`, chèn **GĐ 1.5 (`v0.4.1`, `ST-296a`..`ST-296d`)** (gom 278 test binary → 12–15, tách `vis-loader`/`vis-lsp`, gom stdlib theo miền, dọn `agent/archive/` + `agent/ACTIVE.md` + `bin/vis-{gc-targets,jobs,status,gate-windows}`), tách `ST-304`/`ST-304b`, và chốt Plugin Phương án A (`Native static` + `WASI/WASM dynamic`, 0 `unsafe`). Chi tiết: `agent/archive/journal-pre-v040/quyet-dinh-a0-2026-11-22-vd281.md`, bảng điều khiển nhanh: `agent/ACTIVE.md`.
>
> **Cập nhật 2026-11-22 (VD-280 — Duyệt đóng GĐ 0 `v0.3.6`, MỞ GĐ 1 `v0.4.0`)** — A0 duyệt `APPROVED` toàn bộ `ST-284`..`ST-289` → **`DONE`** (tag `v0.3.6` @ `8fa2c09`, Windows tag verify `be51ae09`: `3538/0/3`, cancel `10/10`, host `54/54`). Mở **Giai đoạn 1 (`v0.4.0`)** với phân luồng tái cân bằng (`W1`: `ST-291`→`ST-292`; `W2`: `ST-294` + `ST-295`; `W3`: `ST-290`→`ST-293`; `W4`: nightly bù R32 + `#191` sớm + `ST-296`/`R33`), rào R1 đợt 2 và đăng ký chung `VS0509`/`VS0510` ở `ST-290`. Chi tiết: `agent/archive/journal-pre-v040/quyet-dinh-a0-2026-11-22-vd280.md`.
>
> **Cập nhật 2026-11-22 (Stage 0 `v0.3.6` @ `8fa2c09` — ĐÃ TAG)** — Giai đoạn 0 **đủ 6/6**:
> **DONE** `ST-284` (`83a9a10`/merge `e363a15`: `vm.rs` 1240, `frame.rs` 1042), `ST-285`
> (`ab5d292`/merge `246b6c5`: `value` 1186, `codegen` 1045, `tyck/expr` 1064, `interp/goi` 1155),
> `ST-286` (`f193c57`/merge `cfba662`: `async_net` 606, `quyen` 1190, `sqlite` 1245), `ST-287`
> (`03ed84c`/merge `f8f1d4b`: hook huỷ HTTP h1/h2 — `vs3_http_cancel` h1 **5/5**, h2 **8/8**),
> `ST-288` (`c513e7a`/merge `545a38d`: `VS0708` + `#142`; **Gatekeeper DONE 2026-11-22**), `ST-289`
> (`ff55056`/merge `84915aa`: `0.3.6`, `#111`/`#151`, khung R32). **Final QA** (fresh-clone
> `4c5dec6`): gate **3581/3**, release workspace **3586/0/3**, diff 100k seed `202611221700`
> **0 lệch**, **2× soak = 20/20 vòng** (593 s + 602 s); P2/P1/P3 14/8/10, h2 19 + feature 34+1,
> `pkg` 25, sig 10, http_cancel 5+8, host 54/54. Main merge **`a1930cb`**; R32 chốt phần Stage 0.
> **Windows final @ `a1930cb`**: workspace lần 2 **3538/0/3** nhưng `vs3_http_cancel` h1 **flake ~21 %**
> (`V:post` sau 10053); **`v0.3.6` đã tag @ `8fa2c09`** (ST-287 fix xong; Linux 3581/3, Windows 3538/0); GĐ 1..4 vẫn
> `BLOCKED` chờ A0 mở.
>
> **Cập nhật 2026-11-22 (VD-272..VD-279)** — Chốt **kế hoạch dài hạn hậu `v0.3.5`** (`v0.3.6` R0 Refactor & Hygiene → `v0.4.0` G4a Core → `v0.4.5` Windows Tier 1 & WASI → `v0.5.0` Pha 2 Ngôn ngữ & ViShell → `v0.6.0`/`v1.0.0-rc1` Plugin ABI & ViTerm) và **quy trình vai trò độc lập môi trường `VD-279`**. Nguồn quyết định: `agent/archive/journal-pre-v040/quyet-dinh-a0-2026-11-22.md`, `agent/DECISIONS.md` (`VD-272`..`VD-279`); hàng việc: `agent/QUEUE.md` (`ST-284`..`ST-309`; GĐ 0 `ST-284`..`ST-289`, GĐ 1..4 `BLOCKED` chờ cổng chặn cứng R0).
>
> **Cập nhật 2026-11-21 (VD-271)** — **VS3 ĐÃ MỞ**. Kế hoạch đầy đủ: `KE-HOACH-VS3-2026-11-21.md`; tiến độ: `VS3-TIEN-DO.md`. Phạm vi **tất cả tính năng** (async, kênh, net/TLS, quyền, LSP, gói, nền tảng, host, plugin/ViTerm), triển khai theo lát cắt **G0→G5**; **macOS ngoài phạm vi** *(lịch sử — `VD-284` đã đưa macOS arm64 vào phạm vi)*; **batch test 4 giờ** (không big-bang). Tag mốc: **`v0.3.5`** @ `03bb7b9`; `v0.3.4` @ `8fa1f96`, `v0.3.3` @ `bbf3484`, `v0.3.2` @ `864cc96`, `v0.3.1` @ `e689c3d`, `v0.3.0` @ `0d26527`, `v0.2.0` @ `42b700c`, `v0.1.0` @ `50675dd` giữ lịch sử; `pha1-rc1` giữ nguyên. Runtime async default đã flip (v0.2.0); HTTP/2 default-on (v0.3.0).
>
> **Cập nhật 2026-11-21 (VD-270)** — A0 tiếp tục đợt **tối ưu liên tục** VD-258..VD-270 (uỷ quyền đến 09:00 23/11); **chưa** mở pha 2/VS3, **chưa** tag mới (`pha1-rc1` = `05e42d0` giữ nguyên), runtime mặc định **không đổi**. HEAD lúc ghi `745851a` (08:04 21/11); số đo mới nhất trong `CHANGELOG.md`: `gate --fast` **2840 passed / 0 skipped**, `vis test test/sem` **525/525** cả interp và VM; core-test/release/toolchain/host 54/54 PASS. API-STD **136** mục. Số đo sẽ còn tăng trong đợt. Windows Tier 2 (xanh @ `c7cef71`, **chưa verify lại ở HEAD**); macOS **chưa verify**. **Đọc khối “Trạng thái sau VD-270” ở cuối tệp**; các khối R22/R23/R26/R27/R29 trong thân là lịch sử, số cũ không xoá (VD-142). Chi tiết từng mục: `JOURNAL/vd260-report.md`.
>
> **Cập nhật 2026-11-20 (VD-242)**: A0 mở đợt **“Ổn định sau pha 1”** — baseline `31b51d2`; chưa mở pha 2/VS3. Duyệt cả 10 parity + triage đủ 18 std/CLI; ngữ nghĩa chốt trong `DECISIONS.md` VD-242; bốn luồng Agent 2 tại `QUEUE.md` ST-237..ST-243. Tag `pha1-rc1` giữ nguyên; macOS chưa verify; Windows Tier 2 + verify commit cuối; RFC typed/CSV/str hoãn. Điều kiện mở pha 2 ở VD-242 §8. Các cập nhật dưới đây là lịch sử. **VD-243**: #172 `percent` báo `VS0507`, không bão hoà; gỡ blocker quyết định, ST-240 được chuẩn bị/sửa khi không xung đột tệp.

> **Cập nhật 2026-11-20**: HEAD `7e23c59` (origin/main). VD-winport DONE kỹ thuật (A0 VD-241); Windows verify exit 0 @ c7cef71/2d93101/5f4edd7/c12979f/da24c7d; Tier 2 giữ, Tier 1 không tuyên bố; pha1-rc1 nguyên; narrow freeze +9 std.sqlite.*; macOS không có máy. Đọc `agent/SNAPSHOT-2026-11-20.md`. VD-winport mở theo lệnh người dùng; Linux xanh toàn workspace, gate/nightly PASS (@ `f9430b9`: fuzz 18,769,716 ca); **Windows**: verify @ `6ccf367` → 7 suite đỏ → fix @ `f9430b9` → 1 ca → fix @ `c7cef71` → **exit 0 — toàn workspace xanh** (150 khối ok); Tier 2 giữ nguyên, chưa tuyên bố; `pha1-rc1` nguyên; narrow freeze chỉ `+9 std.sqlite.*`; macOS chưa có kết luận (mps bận). Đọc **`agent/SNAPSHOT-2026-11-20.md`** để biết đầy đủ trạng thái trước khi bắt đầu.
> **Cập nhật 2026-11-19**: đọc **khối cuối tệp** (“Trạng thái cuối sau R30”) trước; **pha 1 đóng trên ps** tại HEAD `49b33b8` (ST-205…ST-211, ST-226, ST-228 + VD-215..VD-228); mac chờ + ratify A0. Lưu ý nội dung thân tệp (các khối R22/R23/R25/R26/R29 trong thân) giữ nguyên lịch sử; mọi số R22 đã lỗi thời.

Tài liệu một trang cho người tiếp nhận: 8 hạng mục VS2, mức thật **đo được**, điều kiện đóng 100%,
nơi đọc và lệnh chạy. Không mục nào “xong” nếu chưa đạt cột điều kiện. Số đo cuối: xem khối
**“Trạng thái sau VD-270”** ở cuối tệp (R31 là baseline 20/11); các số R22 trong thân tệp là **lịch sử**.

## A. Tám hạng mục VS2 — mức thật cuối (không vượt mức)

| # | Hạng mục | Mức thật (đo được) | Bằng chứng | Còn thiếu để đóng 100% |
|---|---|---|---|---|
| 1 | **Async** | `async fn`/`await`/`spawn`/join; scheduler **một luồng, run-to-completion**, **không song song thật**, **không GC**; 10k task interp **316 ms** / VM **168 ms**; drain 100 đúng thứ tự | ST-60/61/94/98; `async_10k`; R22 §3 | **Song song thật**/work-stealing + suspend-resume; test tăng tốc ≥2 core; async method/cmd; GC/ownership |
| 2 | **Kênh** | `chan(n≥1)` send/recv/close; **`chan(0)` bị từ chối** `VS0505` ngay khi tạo (**không** rendezvous); `recv` sau close `none`; `send` sau close `VS0504`; deadlock `VS0505` không treo | ST-61/94; `kenh.rs`/`kenh_cap0.rs`; soak 10/10 | **Wait-set/rendezvous** `chan(0)` (hoặc tuyên bố từ chối vĩnh viễn có văn bản); `select`/timeout; test hai đường |
| 3 | **Net/HTTP** | Loopback TCP thật; **chunked** (+`;ext`, trailer bỏ), **redirect GET ≤5** (Location `..`/query-only/fragment/rỗng), **`http.head` không thân/không redirect**, timeout đọc 2 s, cap 8 MiB; **không TLS/HTTP2/keep-alive**; 21 ca http | ST-64/70/71/104/109; `net.rs` 463; R22 §3 | **TLS** (duyệt crate rustls/webpki), HTTP2, keep-alive, cookie/auth, HEAD redirect; ≥2 kết nối đồng thời; test Internet thật |
| 4 | **Quyền** | `cap[Dir/File/Net/Proc]`; `--strict-caps`; `--grant` Dir/File/Net = đường dẫn, **Proc = allowlist** (basename/canonical); `VS0604` exit 2; **chưa siết mặc định**; **chưa Landlock thật**; con **không sandbox** | ST-72b/81/93/97; `quyen.rs` 460 | **Landlock thật** Linux (duyệt crate `landlock` **hoặc** `unsafe` đóng) + **runner Linux**; siết mặc định; sandbox con |
| 5 | **LSP** | `--stdio`; diagnostics **module-aware**, UTF-16; **4 ca chẩn đoán đa tệp đúng tài liệu mở** (ST-117); completion sau `.`; **hover trường** + `didClose`; cache module phụ **0,466 ms** | ST-91/100/117; `lsp_std*.rs` 43 + `lsp_da_tep.rs` 4; R22 §3 | **Publish chẩn đoán tệp phụ**, hover method, generic/`list[P]`, bảng `std.str`, incremental sync |
| 6 | **Gói** | Registry **local**, manifest `files[]`, lock SHA-256, `.vis/store`, `use pkg.*`, `VS0701/0702`, lock `entry`, `pkg update` idempotent, `list --json`, `remove`; **chưa** resolver/HTTP/ký số | ST-64/66/69/80/90/102; `pkg.rs` 927 | **Semver ranges** + resolver; registry HTTP; chữ ký số; GC store; migration lock cũ |
| 7 | **Đa nền tảng** | **Chỉ `cargo check`**: ma trận **18/18 `PASS`**; **chưa runner** Windows/Linux/wasm | ST-58/73/86; `vis-targets` 18/18; R22 §3 | **Runner thật**: wasm32-wasip1 (wasmtime), Linux (Landlock), Windows; CI 54 host trên ≥2 nền |
| 8 | **Hợp chuẩn host** | **54 ca chạy thật macOS ×2, 0 lệch**; **VM 54/54**; cache **520×4 0 lệch**; net **không** nằm trong suite | ST-87/88/89/98; `HOST-BAO-DAM.md`; soak 10/10 | 54 ca × **4 nền thật**; net/TLS trong suite; CI lặp; đo hiệu năng từng nền |

### Quyết định Agent 0 cho điều kiện đóng (2026-11-16, VD-119..VD-131)

| # | Hạng mục | Trạng thái sau quyết định | Việc |
|---|---|---|---|
| 1 | Async | Chưa có trong VS2: song song, suspend, GC (VD-123) | VS3 thiết kế riêng |
| 2 | Kênh | Chưa có trong VS2: rendezvous, select, timeout (VD-123) | VS3 |
| 3 | Net/HTTP | Chưa có trong VS2: TLS, HTTP/2, keep-alive (VD-122) | VS3 |
| 4 | Quyền | Siết khi dùng gói: ST-130. Landlock: ST-132, chờ runner Linux | ST-130, ST-131, ST-132 |
| 5 | LSP | Một tài liệu là quyết định cuối (VD-126); nợ #104 đóng | không |
| 6 | Gói | Ranges + resolver: ST-127..129. Mạng/chữ ký: VS3 | ST-127..129 |
| 7 | Đa nền tảng | Linux: ST-121, ST-131. Windows, wasm: chỉ check trong VS2 (VD-121) | ST-121, ST-131 |
| 8 | Hợp chuẩn host | Nền thứ hai = Linux qua ST-131 | ST-131 |

R1 cứng ≤1.500 dòng/tệp (VD-128); **mục tiêu nội bộ Sóng 7 <1.000 đã đóng**: **0 tệp > 1.000** (max **1000** lúc đóng Sóng 7, `vis-cli/src/cli/run_cmd.rs` — nay **872** sau `ST-322a` @`0dc9207a`; `vis-interp/src/frame.rs` **159**).

## B. Lệnh chạy (tuần tự, **không** song song build/cổng khác — AGENTS §6)

```bash
cd viscript
cargo test --workspace                  # 1066 test
cargo test -p vis-cli --test sem        # 447 ca / 22 nhóm
target/debug/vis test test/sem          # 447 ok (interp)
target/debug/vis test --vm test/sem     # 447 ok + 0 SKIP (VM)
../vis-dev gate --fast                  # fmt, clippy, R1..R4, L0, report-check
bin/vis-soak                            # 10 vòng: gate×3, diff×3, host×2, cache×2 (1297 s lần cuối)
VIS_DIFF_N=100000 VIS_DIFF_SEED=20261115 ./bin/vis-diff   # 0 lệch
target/release/vis-parse-fuzz --seconds 60 --seed 20261115 # 0 vi phạm
./bin/vis-host-suite                    # 54/54 macOS
./bin/vis-targets                       # 18/18 check (số R22, TRƯỚC SQLite); 2026-11-20: **16/18** — nợ #156
```

## C. Nợ correctness đa tệp — **ĐÃ ĐÓNG** (ST-112 → ST-114b)

- `Span.file` + `lex_file`/`parse_file`/`LowerOptions.file`; `Nap.file_rel` chính **0**, module theo `use`;
  tyck dùng `d.span.file` (fallback heuristic cũ **chỉ** ngoài bảng + log); `vi_tri` đúng văn bản tệp.
- **6 ca** `chan_doan_da_tep.rs` red-first (5/6 đỏ → 6/6 xanh) + 4 ca LSP `lsp_da_tep.rs`; JSON/TAP đúng
  tệp/dòng cho a/b/cả hai/TAP/b dài.

## D. Điều kiện đóng **100%** (giữ nguyên danh sách; thêm số liệu cuối)

1. **`Span` tổng hợp `file=0`** — audit các node lower sinh; LSP **chưa publish chẩn đoán tệp phụ**.
2. **Landlock thật** Linux (crate `landlock` **hoặc** `unsafe` được duyệt) + **runner Linux** 54 host.
3. **Runner wasm32-wasip1** (wasmtime) + **Windows**; CI 4 nền.
4. **TLS/HTTP2/keep-alive** + HEAD redirect/cookie; test Internet thật.
5. **Async song song thật** + wait-set/rendezvous `chan(0)` (hoặc tuyên bố vĩnh viễn có văn bản).
6. **Siết mặc định caps** + sandbox tiến trình con; cập nhật host suite.
7. **Resolver/registry HTTP/ký số** cho gói + GC store.
8. **R1 nội bộ <1.000 (Sóng 7, `DONE`)**: **0 tệp > 1.000** — max **1000** lúc đóng Sóng 7 (`vis-cli/src/cli/run_cmd.rs`, nay **872** sau `ST-322a`), `vis-interp/src/frame.rs` **1030 → 159**
   (+4 tệp, max 366); `lower/cmd` max **680**, `parse/mod.rs` **69**, `parse/cmd` **39**; **0 tệp > 1.500** (luật R1 cứng).
9. **100 nợ R21** + nợ mới đóng hết; **R23** xác nhận lại toàn bộ số đo.

**Hiện trạng R22**: **1066 test**, sem **447/22**, `--vm` **0 SKIP**, parity **398+49**, diff **0 lệch**,
cache **520×4 0 lệch**, host **54/54 ×2**, soak **10/10 (1297 s)**, fuzz **0 vi phạm**, `FUNCS` **52**,
`all_codes` **32**, `VBC1` **53**, targets **18/18 check**, R1 max **1000** (R22 lịch sử: 1060). **VS2 chưa đóng** — 9 điều kiện.

## E. Nơi đọc

- [`QUEUE.md`](QUEUE.md) **134 hàng**; [`DECISIONS.md`](DECISIONS.md) VD-01..VD-118.
- `reports/R1..R22` (bắt đầu R21/R22); [`HOST-BAO-DAM.md`](HOST-BAO-DAM.md) — host/HTTP.
- [`STATE.md`](STATE.md) — trạng thái hiện tại.

### Trạng thái cuối sau R23 (đo ở `c96506ba`, soak 10/10 = 1447 s)

| # | Hạng mục | Trạng thái (đúng 3 loại của VD-131) | Ghi chú |
|---|---|---|---|
| 1 | Async | **chưa có trong VS2** → VS3 | tuần tự một luồng, run-to-completion (VD-123) |
| 2 | Kênh | **chưa có trong VS2** → VS3 | `chan(0)` bị từ chối `VS0505`; rendezvous/select/timeout = VS3 |
| 3 | Net/HTTP | **chưa có trong VS2** → VS3 | HTTP/1.1 loopback; không TLS/HTTP2/keep-alive (VD-122) |
| 4 | Quyền | **macOS đã đóng · Linux CHƯA đóng** | Landlock thật 12/12 ca trên Linux (ST-132); **rò rỉ TOCTOU 798/50 000 trên Linux** ⇒ nợ #128 |
| 5 | LSP | **đã đóng** | publish chỉ tài liệu đang mở (VD-126) |
| 6 | Gói | **đã đóng** (phạm vi VS2) | semver + resolver + lock định dạng 2 + migration; mạng/chữ ký = VS3 |
| 7 | Đa nền tảng | **một phần** | Linux **chạy thật** (ST-131); Windows/wasm **chỉ check** (VD-121) |
| 8 | Hợp chuẩn host | **đã đóng** | 54/54 ca trên **cả** macOS và Linux, 0 lệch |

**Số khoá R23**: 1153 test (129 suite) macOS · 1147/6 Linux · sem 447/22 · `vis test` 447 ok · `--vm` 447 ok + 0 SKIP ·
differential 100k `lech=0` (3 lần: 174/162/181 s) · cache 520×4 `lech=0` · host 54/54 hai nền · targets 18/18 `check` ·
R1 max **1498** · FUNCS **52** · all_codes **33** · VBC1 **53** · allowlist **6** · soak **10/10 = 1447 s**.

### Trạng thái cuối **sau đợt 25** — R26, `head` `b1c07802` (2026-11-17)

> Khối này **thêm** sau khối R23; số cũ **không xoá** (VD-142). Nguồn: `reports/R26-viscript.md`.

**VS2 đóng về kỹ thuật 8/8 hạng mục** (**VD-151**, 2026-11-17). Từ đây **không** mở task VS2 mới trừ: nợ đã có
số trong [`SO-NO.md`](SO-NO.md), đính chính tài liệu, và báo cáo vòng. **Không** bắt đầu tính năng **VS3** cho tới
khi Agent 0 ban hành **tài liệu thiết kế VS3** (VD-148 giữ nguyên; hiến chương VS3 = `JOURNAL/quyet-dinh-a0-2026-11-17.md` §5).

| # | Hạng mục | Trạng thái (3 loại của VD-131) | Ghi chú |
|---|---|---|---|
| 1 | Async | **chưa có trong VS2** → VS3 | tuần tự một luồng, run-to-completion (VD-123) |
| 2 | Kênh | **chưa có trong VS2** → VS3 | `chan(0)` bị từ chối `VS0505`; rendezvous/select/timeout = VS3 |
| 3 | Net/HTTP | **chưa có trong VS2** → VS3 | HTTP/1.1 loopback; không TLS/HTTP2/keep-alive (VD-122) |
| 4 | Quyền | **ĐÓNG** (macOS giới hạn VD-145) | Linux Landlock thật **14/14** ca (thêm ca âm **GHI** ở ST-150) + TOCTOU **0/50 000**; macOS bảo đảm theo **đo** |
| 5 | LSP | **ĐÓNG** | publish chỉ tài liệu đang mở (VD-126) |
| 6 | Gói | **ĐÓNG** (phạm vi VS2) | semver + resolver + lock định dạng 2; mạng/chữ ký = VS3 |
| 7 | Đa nền tảng | **ĐÓNG theo nghĩa kỹ thuật** | Linux **"chạy thật"** (`ps` gate PASS L0 **1169/0**) · Windows **"chỉ đo"** · wasm **"chỉ check"** |
| 8 | Hợp chuẩn host | **ĐÓNG** | 54/54 trên **macOS và Linux**; `vis-host-linux` **14/14**; Windows **39/54** (chỉ đo) |

**Số khoá sau đợt 25** (R26 §3; log trong `JOURNAL/`, hash đo từng nền theo VD-147(4)):

```
macOS (@ b1c07802) : gate --fast PASS · L0 **1175/0** (**130** suite; = 1166 + 9 ca ST-151) · 10/10 bước
        vis test 447/447 ×2 (0 SKIP) · diff 100k lech=0 · cache 520×4 0 lệch · host 54/54 · targets 18/18
        soak 10/10 = 1352 s (**đo ở HEAD cũ** 3079dede — không chạy lại) · R1 1498 · FUNCS 52 · all_codes 33 · VBC1 53
Linux ps (@ 32b79d4a/4a805115): gate --fast PASS · L0 **1169/0** (129 suite) — **số TRƯỚC 9 ca ST-151, CHƯA đo lại**
        · cargo test 1162/0 (ST-140) · `vis-host-linux` **14/14** (@ 9eeb936b) · vis test 447/447 ×2 · diff lech=0
        · cache 0 lệch · host 54/54 · targets 18/18 · soak 10/10 = 250 s (@ 2866f8c2) · TOCTOU 0/50 000
Windows psvn (@ 3dc13342; cổng @ 4a805115) — **CHỈ ĐO, "chưa hỗ trợ"**:
        self-test **12/12** (7/12 → 11/12 → 12/12) · cổng đi **qua 9/10 bước**, dừng ở **L0** (fail-fast `cap_proc`
        **150/4** vì `/bin/echo` — VS3) · cargo test **1053/100** · host **39/54** · targets **18/18**
Sổ nợ : **144 mục** = **91 mở** / **31 đóng** / **20 VS3** / 1 không làm / 1 điều hướng (`SO-NO.md`; §8)
```

**Đợt 25 đã đóng**: **6/6 hàng** (ST-147 · ST-148 · ST-149 · ST-150 · ST-151 · ST-153) — nợ **#136**, **#133**,
**#135** và **ca 7 self-test của ST-147** (không cấp số mới); thêm số **#142/#143** (VD-149).
**Còn lại**: nợ trong sổ (**91 mở** / **20 VS3**) và **Windows** (hỗ trợ thật = **VS3**).

### Trạng thái cuối **sau R26** — đêm 17/11 (2026-11-17), `head` `dd088322`

> Khối này **thêm** sau khối R26; số cũ **không xoá** (VD-142). Nguồn: `reports/R27-viscript.md`.

**Phần còn lại sau R26, đêm 17/11 đóng nốt** (ST-152 = R26 · **ST-154** · **ST-155** · **ST-156** = R27):

| Việc | Nội dung | Trạng thái |
|---|---|---|
| Nợ **#144** | Ca **dương** `read_dir` trên thư mục **có quyền ghi** (`vis-host-linux` ca 15): `exit 0` + `co.txt`, đối chứng ghi `exit 0`, âm cùng ca `exit 7` + `EACCES` | **ĐÓNG** (ST-154) — `ps` **15/15** |
| Nợ **#143** | `NamePolicy::Strict` cho mọi tệp có `use` — điều kiện VD-133 đã thoả (ca `st130b` xanh) | **chuyển VS3** (VD-154(b)) |
| Nợ **#145** | Chú thích `rt.rs` nói **sai** đường chặn `chan(0)`: tyck **không** kiểm `cap`, runtime mới chặn (`exit 1`) | **mở** — xử khi có task VS3 kênh |
| **Bộ đầu vào VS3** | `JOURNAL/st155-vs3-dieu-tra.md` **222 dòng**: 6 mục × 5 khối, **57** dẫn chứng `tệp:dòng`, `[ƯL]` **19–28 task ≈ 57–84 h**, §8 Top 5 câu hỏi, §9 6 việc đề nghị KHÔNG làm | **ĐÃ CÓ** (ST-155) — **chưa** có tài liệu thiết kế ⇒ **chưa** mở tính năng VS3 (VD-148) |

| # | Hạng mục | Trạng thái (3 loại của VD-131) | Ghi chú |
|---|---|---|---|
| 1 | Async | **chưa có trong VS2** → VS3 | tuần tự một luồng, run-to-completion (VD-123) |
| 2 | Kênh | **chưa có trong VS2** → VS3 | `chan(0)` bị từ chối `VS0505`; rendezvous/select/timeout = VS3; **#145** ghi lệch tài liệu–mã |
| 3 | Net/HTTP | **chưa có trong VS2** → VS3 | HTTP/1.1 loopback; không TLS/HTTP2/keep-alive (VD-122) |
| 4 | Quyền | **ĐÓNG** (macOS giới hạn VD-145) | Linux Landlock thật **15/15** (thêm ca **dương** `read_dir` — đóng #144) + TOCTOU **0/50 000**; macOS bảo đảm theo **đo** |
| 5 | LSP | **ĐÓNG** | publish chỉ tài liệu đang mở (VD-126) |
| 6 | Gói | **ĐÓNG** (phạm vi VS2) | semver + resolver + lock định dạng 2; mạng/chữ ký = VS3 |
| 7 | Đa nền tảng | **ĐÓNG theo nghĩa kỹ thuật** | Linux **"chạy thật"** (`ps` gate PASS L0 **1169/0**) · Windows **"chỉ đo"** (**9/10 bước**, self-test **12/12**, dừng **L0**) · wasm **"chỉ check"** |
| 8 | Hợp chuẩn host | **ĐÓNG** | 54/54 trên **macOS và Linux**; `vis-host-linux` **15/15**; Windows **39/54** (chỉ đo) |

**Số khoá sau đêm 17/11** (R27 §3; log trong `JOURNAL/`, hash đo từng nền theo VD-147(4)):

```
macOS (@ dd088322) : gate --fast PASS · L0 **1175/0** (**130** suite) · 10/10 bước · check_report **27** báo cáo / **174** hàng
        vis test 447/447 ×2 (0 SKIP) · diff 100k lech=0 (157,4 s) · cache 520×4 0 lệch (25,43 s) · host 54/54 · targets 18/18
        soak 10/10 = 1352 s (**đo ở HEAD cũ** 3079dede — không chạy lại) · R1 1498 · FUNCS 52 · all_codes 33 · VBC1 53
Linux ps (@ 32b79d4a; Landlock @ d203b664; vis test @ ee58a518; soak @ 2866f8c2): gate --fast PASS · L0 **1169/0**
        (129 suite) — **số TRƯỚC 9 ca ST-151, CHƯA đo lại** · `vis-host-linux` **15/15** · vis test 447/447 ×2
        · diff lech=0 (40,9 s) · cache 0 lệch (6,33 s) · host 54/54 · targets 18/18 · soak 10/10 = 250 s · TOCTOU 0/50 000
Windows psvn (@ 3dc13342; cổng @ 4a805115) — **CHỈ ĐO, "chưa hỗ trợ"**:
        self-test **12/12** · cổng đi **qua 9/10 bước**, dừng ở **L0** (`cap_proc` **150/4** vì `/bin/echo` — VS3)
        · cargo test **1053/100** · host **39/54** · targets **18/18**
Sổ nợ : **146 mục** = **91 mở** / **32 đóng** / **21 VS3** / 1 không làm / 1 điều hướng (`SO-NO.md` §8; VD-155)
```

**Đêm 17/11 đã đóng**: **8 hàng công việc** (ST-147 · ST-148 · ST-149 · ST-150 · ST-151 · ST-153 · **ST-154** ·
**ST-155**) + **2 hàng báo cáo vòng** (ST-152 · ST-156); **không** hàng nào `BLOCKED`.
**Còn lại**: nợ trong sổ (**91 mở** / **21 VS3**) và **Windows** (hỗ trợ thật = **VS3**).
**Việc kế**: **Agent 0** trả lời **5 câu hỏi** (`st155` §8) rồi ban hành **tài liệu thiết kế VS3** (6 quyết định riêng).

### Trạng thái cuối **sau R29** — tách repo + pha 1 công thái học (2026-11-18, HEAD `2f62022`)

> Khối này **thêm** sau khối R27; số cũ **không xoá** (VD-142). Nguồn: `reports/R29-viscript.md`,
> `agent/JOURNAL/2026-11-17-*.md`, `agent/archive/journal-pre-v040/2026-11-18.md`, `git log` từ `39041b3f`.

**Đã đóng trong đợt R29 (17/11):** **ST-174** (vá nợ #146 — TOCTOU symlink, phương án A VD-176; ca A đỏ-trước 100/100,
sau vá 100/100 mac+ps, 6 000 000 vòng 0 đỏ; gate mac 3 lần PASS L0 **1184/0**) · **ST-175** (`vis-remote` từ chối cây bẩn) ·
**ST-176** (`vis-lock`; #147 mở: mac 1489 s vs ps 261 s = **5,70×** > 3× — chưa đóng) · **ST-178** (sửa 6 tài liệu VS3 theo VD-178,
0 dòng mã) · **ST-171** (**tách repo** — repo `https://github.com/vifast-oss/ViScript` public, 459 commit giữ lịch sử, gốc repo = cây
ViScript; repo cũ đã xoá cây `viscript/` + `VISCRIPT.md` trỏ sang).

**Pha 1 công thái học (đêm 17→18/11, theo C3 của VD-178) — đã làm:** ST-179 (P0a `newtype` báo lỗi dòng khai + bỏ “VS0”) ·
ST-180 (R19c float literal cần chữ số sau `.`) · ST-181 (P0-3 cheat sheet thành doc-test, 11 ca khoá) · ST-182 (R9 — 49 mã,
thoát **101**) · ST-183 (R6 — `p"…"`, `str+str`, format spec `{expr:spec}`, `print(a,b)`) · ST-184 (R17 — điều kiện chỉ `bool`) ·
ST-185/186 (R3b/R3a — `let … else`, `if let` nhận pattern) · ST-187 (R16 — `let` che tên) · ST-188 (R12a — `type X = T`, `type Email(str)`) ·
ST-189 (R11 — mọi hàm dựng là hàm) · ST-190 (R7 — `/` float, `//`, `%`) · ST-191 (R8 — `xs[i]?`) · ST-192 (R5a — named args, mặc định bản ghi) ·
ST-193 (R5c — method toàn std) · ST-194 (R1a — `VS0111` + fmt tự sửa `Some/Ok/Err`) · ST-195 (R20a — `assert cond, "msg"`) ·
ST-196 (R20b — `enumerate/any/all/find`) · ST-197 (review chéo R7/R8; hàng QUEUE bổ sung hồi tố 18/11) · ST-198 (PR #26 port — record ẩn danh in `{a: int}`) ·
ST-199 (PR #27 port — nhóm `( … )` đầu tệp `.vish`) · ST-200 (brand — icon ViScript/ViShell).

**Số đo (ST-198/199, `st198-199-gate-macos-lan2.log`)**: `gate --fast` **PASS** (10/10 bước) — **136 suite, 1211 test, 0 đỏ**;
**Số đo (ST-202, 2026-11-18)**: `gate --fast` **PASS** — **136 suite, 1215 test, 0 đỏ**; `vis test` **465/465** ×2 đường;
**Số đo (ST-203, 2026-11-18)**: `gate --fast` **PASS** — **136 suite, 1217 test, 0 đỏ**; `vis test` **469/469** ×2 đường;
`sem` **464** ca; check gate macOS @ R29 HEAD `39041b3f`: L0 **1184/0** (131 suite); ps clone sạch: L0 **1188/0**; Windows **chỉ đo**
(9/10 bước, L0 152/4 — VS3 mục 5, không tuyên bố hỗ trợ); VS2 **đóng 8/8** vẫn giữ nguyên (VD-151).

**Còn thiếu — pha 1 (C3):** ~~R1+R2~~ (R1a xong ở ST-194; R2 xong ở ST-203 — `none` bỏ, `T??`, fmt tự sửa; **enum-hoá `Option/Result`** — VD-208 chốt **A**: tầng chạy = enum std thật (done ở ST-217); tầng kiểu giữ dựng sẵn) ·
**R4** (`Error` record + `Json` enum + `AnyError`; mọi hàm std trả `Result[T, Error]`) · **R5b′** (huỷ R5b theo **VD-210** — giữ bản ghi ẩn danh, chốt quy tắc khoá `{…}` + gợi ý, ≤ 2 h) ·
**R5d** (chuẩn hoá `str(x)` vs method std.str) · ~~R19b~~ (đóng ở ST-202) · R20a phần 2 (`use std.fs as f`, `use std.fs.{..}`) ·
R20b phần 2 (`(1..5).step(n)`). Pha 2 (R13–R24) và VS3 **chưa mở** (VD-148; chờ pha 1 xong).

**Sổ nợ**: **147 mục = 89 mở / 35 đóng / 21 VS3 / 1 không làm / 1 điều hướng** (R29 §4; #147 mở chờ A0 — macOS phạt syscall là giới hạn nền hay gộp `report-check`/`rules`).

**Bất thường đã ghi nhận/bổ sung 18/11**: ST-197 thiếu hàng QUEUE khi làm (đã bổ sung hồi tố, commit `ed490d2`); `SO-NO.md` §8/header còn số cũ
(đã đồng bộ, commit `2f62022`); `ROADMAP.md` thiếu khối sau R29 (khối này); chưa có báo cáo **R30** cho đợt pha 1 (STATE/QUEUE là nguồn thật trong lúc chờ).

### Trạng thái cuối sau R30 — pha 1 đóng trên **ps** (2026-11-19 sáng, HEAD `49b33b8`)

> Khối này **thêm** sau khối R29; số cũ **không xoá** (VD-142). Nguồn: `BAO-CAO-A0-2026-11-19-0900.md`,
> `agent/DEM-2026-11-18.md`, `agent/archive/journal-pre-v040/2026-11-18.md`, `git log` từ commit `a570d77` (HEAD ban đầu của phiên, nay `d27e78d`).

**Đã đóng trong đợt R30 (18–19/11):** **ST-205** (R4a — `trait Error: Show` 3 phương thức mặc định-less; `Json` enum dựng sẵn
`EnumId(0)`; bản ghi `Error` `RecId(0)`; `AnyError` := alias bản ghi `Error` (**VD-231**, superseded VD-222 §5); `print(e)` chỉ `{message}`; std fns → `Result[T, Error]`) ·
**ST-206** (R4b — `?` giữ nguyên; VD-222 #5) · **ST-207** (R4c — migrate std; `vis test` 469/469 cả hai đường) ·
**ST-208** (R5b′ — quy tắc khoá `{…}` theo VD-215: trộn loại khoá bất kể thứ tự ⇒ **VS0207**, gợi ý theo khoá đầu; `{[k]: …}`
⇒ cảnh báo **VS0208** tắt bằng `{([k]): …}`; ca khoá `vd_215.rs` 6/6 hai đường) ·
**ST-209** (R5d — warnings `VS0211` khi khai báo trùng tên module std; `vd_223.rs` 5/5; VD-224 đảo VD-223(i)) ·
**ST-226** (R18b — `while let PAT = EXPR:`; `vd_226.rs` 8/8 hai đường byte-identical) ·
**VD-227** (interp tự nâng `T → T?` tại `let x: int? = expr`; mirror `Instr::MakeSome` — `vd_227.rs` 6/6 byte-identical) ·
**ST-211** (VS3-5-pre — `check.rs` root fallback `ten_goc()` tách cả `/` và `\\`; ca khoá `ten_goc_du`) ·
**ST-213** (VD-186 patches — `HOST-BAO-DAM.md` + `docs/ViScript-thiet-ke.md` Phụ lục C; nhãn `[thiết kế VS3-6, chưa triển khai]`).

**Ledger:** `VD-215` … `VD-228` ghi trong `DECISIONS.md`; `vd_205.rs`, `vd_206.rs`, `vd_213.rs`, `vd_215.rs`, `vd_216.rs`, `vd_218.rs`,
`vd_223.rs`, `vd_226.rs`, `vd_227.rs` tất cả xanh; `./vis-dev gate --fast` **PASS 10/10** mọi commit; `vis explain` = **53 mã**
(vắng `VS0206/VS0209/VS0210`); `api_dong_bang` (freeze) **xanh** — `FUNCS`+`CODES` khớp đúng;
**report-check**: **PASS 30 báo cáo, 242 hàng QUEUE phủ đủ**; clone sạch ps gate **PASS 10/10**; **nightly** PASS (fuzz 18,98 M ca, 0 violation).

**Ngắn gọn khi bàn giao tiếp theo (sau 9h sáng 2026-11-19):**

- **pha 1 đóng trên ps; mac chờ**: gate `--fast` ps **PASS 10/10**; mac không đo được trong khung; R30 không viết lại;
  A0 ratify VD-221..VD-228 (hoặc revert) bắt buộc trước khi nói “pha 1 đóng chính thức”.
- `**ST-212**` (VS3-QĐ-1 — async song song thật): **HOÃN** — `agent/vd212-thiet-ke-ghi-chu.md`; re-scope ước tính ~2 tuần.
- `**ST-228**` (proxy A0 — `fn f() -> int?:` return `T → T?` lift): **BLOCKED-CHO-A0** — Option A/B/C đề xuất.
- `**#147**`: ps đo đủ; mac chưa đo; ngưỡng 3× của VD-197 vẫn áp nếu mac ≥ 10 s.
- `**#149**`: `agent/PATH-SPLIT-AUDIT-2026-11-18.md` đã viết — `check.rs` sạch sau ST-211; các chỗ khác liệt kê ở audit, chỉ sửa khi đụng tệp.
- `**#151**`: VS3 pha 2 (fixture đặt tên theo số dòng — `VD-198`);
- `**#152**`: giữ “chờ đo chuẩn” (máy có tải, VM 1,129 / interp 1,109 — cả hai **CHƯA RÕ**);
- `**check_report.py --all**`: PASS 30 báo cáo · 242 hàng QUEUE.
- `vis` hiện thực đang chạy (phase 1) bằng `./vis-dev gate --fast` và `vis test test/sem` đều **xanh**.


### Đóng khung VD-220 ~09:00 (sáng 2026-11-19) — HEAD cuối khung `c98adb4`

> Khối này **thêm** (sau khối “sau R30”) theo VD-142 — số cũ không xoá.

**Chứng minh cuối khung** (fresh clone ps từ origin/main @ `0259e20`): gate **PASS** toàn bộ
(fmt, clippy, luật R1..R6, self-test case âm, build, doc-examples 24 khối, L0 tests);
`report-check` **PASS (30 báo cáo, 243 hàng QUEUE)**; `cargo test --workspace` **147 binary xanh / 0 đỏ**;
`vis test test/sem` **469/469** ×2 (interp, VM); `vis-dev nightly` **PASS** (fuzz 0 vi phạm; fmt vòng tròn bất động;
fuzz 10’ = **94 028 787 ca** ở `894e826`); `./vis explain --list` = **53 mã** khớp `all_codes()`;
`cargo doc --workspace --no-deps` exit 0 (22 warnings doc-link style, không mạch của session).

**Mã đã merge đợt này** (branch main): VD-222..VD-229, ST-205..ST-229
(recap: R4a/R4b/R4c, R5b′, R5d, while-let, VD-227, VD-228, VD-229, VD-218…); **R4a/R4b/R4c DONE**;
pha 1 **đóng trên ps** — mac chờ; **A0 ratify/revert VD-221..VD-229** — Q1..Q12 trong `BAO-CAO-A0-2026-11-19-0900.md`.

**Chờ ngoài khung** (không thuộc proxy authority để buột): mac measurement #147 (VD-197/206);
phase-1 đóng chính thức trên mac; ST-212 async song song thật (deferred, `agent/vd212-thiet-ke-ghi-chu.md`);
#151 VS3 pha 2; #152 “chờ đo chuẩn” (VD-217: VM 1,154 / interp 1,108 — khoảng cắt 1,10); #149 (path-split — audit liệt kê, sửa khi đụng tệp).

### Đóng pha 1 chính thức (2026-11-19 ~10:55, VD-237) — tag `pha1-rc1` == `05e42d0`

> Khối **thêm** sau khối “Đóng khung VD-220 ~09:00” (VD-142); số cũ không xoá; VD-236 phê duyệt addendum thay rewrite R30.
**Cả hai máy `ps` (Linux) và `mps` (arm64 mac)**
- gate `--fast` **PASS 10/10** (clone sạch, checkout `pha1-rc1`)
- `vis test test/sem` **469/469** interp
- `vis test --vm test/sem` **469/469** VM
- `cargo test --workspace --no-fail-fast` **147 binary test xanh / 0 đỏ**
- fuzz / nightly PASS; `vis explain --list` = **53 mã** khớp `all_codes()`; report-check **30/243** ✓
**VD-231 DONE** (`fa4c2d8`), **VD-232 DONE** (`2ee8c1e`), **VD-238 DONE** (`05e42d0`), **VD-235→VD-240** hướng (b) cho phase 2 (test grid, sau đóng pha 1), **VD-239 (a,c,d)** đạt (clone-clean ps tại tag; mac đo đủ; báo cáo sửa 6 mục).
**VD-186 patch nộp**; pha 2 mở: **VD-240 (b)** `+ VD-156` (trait default cho Error), **#151/#152/#149** giữ.
**Báo cáo đóng** = `agent/BAO-CAO-A0-2026-11-19-0900.md` §12 (VD-237) + addendum này.


### Windows — Tier 2 (2026-11-19, A0, @ `349af67`) — khối thêm, không sửa lịch sử

> Theo quyết định A0 "Windows tier 2 tại `349af67`" (`agent/DECISIONS.md`, block A0 2026-11-19 — Windows Tier 2).

Windows = **Tier 2 — product verified** @ `349af67`: compiler, interpreter, VM, module loading,
CRLF handling, doc-examples, LSP cơ bản đã kiểm chứng trên máy Windows thật (psvn). `cargo test --workspace`
**chưa** là cổng bắt buộc trên Windows — **101 ca đỏ / 25 suite** đã phân loại sơ bộ (lớp portability/VS3),
**chưa** được port và xác nhận độc lập từng ca. Sem 483/483 ×2 (interp, VM); fmt/clippy/R1..R6/
report-check/build/doc-examples PASS.

- VD "Windows test-suite portability" được mở **sau khi pha 1 đóng chính thức**, base `349af67`.
- `pha1-rc1` (`05e42d0…`) không bị di chuyển; Tier 1 chỉ sau VD portability + required CI.
- Windows gate tối thiểu sau VD: formatter/check cần thiết, build, test sản phẩm đa nền tảng, sem ×2, doc-examples, LSP/path fixtures; Unix-only tests không tính trong Windows count.

### Trạng thái sau VD-270 — đợt tối ưu liên tục (2026-11-21)

> Khối **thêm** sau khối Windows Tier 2; số cũ **không xoá** (VD-142). Nguồn: `JOURNAL/vd260-report.md`,
> `JOURNAL/vd258-plan.md`, `JOURNAL/vd258-progress.md`, `STATE.md`, `DECISIONS.md` VD-258..VD-270, `SO-NO.md`.
> HEAD lúc ghi `745851a` (21/11 08:04). Số đo cổng dưới đây lấy từ mốc mới nhất (`745851a`) và
> `JOURNAL/vd260-report.md`; đợt đang chạy nên số sẽ còn tăng.

**Bối cảnh**: sau R31 (baseline `31b51d2`, VD-242), A0 mở đợt tối ưu liên tục 20–21/11. Đợt này **không**
mở pha 2/VS3, **không** đổi runtime mặc định (frame/budget/quota chỉ trên đường test), **không** tag mới;
`pha1-rc1` = `05e42d0` giữ nguyên. Từ baseline đến `330d86c` là **476 commit**.

| # | Hạng mục | Mức thật (21/11) | Còn thiếu để đóng 100% |
|---|---|---|---|
| 1 | **Async** | runtime mặc định tuần tự/run-to-completion; **đường test** có suspend/resume + reactor + timer + cancellation | worker/GC/song song thật; chưa bật default; step-cap parity |
| 2 | **Kênh** | `chan(n≥1)` send/recv/close; `chan(0)` `VS0505`; frame test phủ đầy/rỗng/đóng | rendezvous/select/timeout (VS3) |
| 3 | **Net/HTTP** | loopback, chunked, redirect, HEAD, **deadline tổng** (ST-265) | TLS/HTTP2/keep-alive; test Internet thật |
| 4 | **Quyền** | runtime mọi nền; **Landlock Linux**; đường đọc đã đóng khe symlink (Linux) | macOS chưa verify; đường ghi TOCTOU (#140/#109b); Windows mức thấp hơn |
| 5 | **LSP** | definition/symbol/references/rename/signatureHelp/folding/formatting/typeDefinition/implementation/hover/completion | publish chẩn đoán tệp phụ; incremental sync |
| 6 | **Gói** | registry cục bộ, semver + resolver, lock SHA-256, `pkg update/list/remove` | registry HTTP, chữ ký số, GC store |
| 7 | **Đa nền tảng** | Linux chạy thật; Windows **Tier 2**; wasm **check** | runner macOS/Windows/wasm; macOS chưa verify |
| 8 | **Hợp chuẩn host** | Linux 54/54 + POSIX real | macOS chưa verify; Windows 39/54 (chỉ đo) |

**Đã làm (tóm tắt; chi tiết từng mục ở `JOURNAL/vd260-report.md`)**:

- **Checker/soundness**: `Result?` không bị coi là hai lớp Option; `None` có kiểu; record ctor/default;
  `?.` lồng; lift Option ở ctor/`with`/`push` và biên nhánh; or-pattern; `let … else` buộc thoát mọi nhánh
  (`VS0206`); refutable `let`/`for` bị từ chối tĩnh; generic field/instantiation; suy kiểu sau pattern lồng.
- **Frame/async (chỉ đường test)**: lát 0–3 (suspend/resume, reactor read/accept + timer, `mio = 1.2.5`),
  coverage `?`/`chan`/`cmd`/field-index assign/closure/`await` trong closure, cancellation/lifecycle,
  fairness/Q thử nghiệm. **Chưa bật runtime mặc định**, chưa worker/GC, chưa TLS/HTTP2.
- **Ngân sách**: instrumentation 8 sự kiện + bảng phụ theo PC, verifier cấu trúc/CFG, fuel VM riêng,
  tương thích VERSION/cache; **chưa bật ngân sách mặc định**; step-cap parity còn mở.
- **SQLite**: feature tùy chọn (`default = ["sqlite"]`), trần cell/overhead/byte, authorizer chặn
  `dbstat`/trang thô, `query` chỉ đọc, cache schema + prepared statement; thêm `query_one`,
  `execute_batch`, `tables`/`columns`/`indexes`/`index_columns`/`primary_keys`/`index_exists`/
  `schema_sql`/`explain`.
- **Stdlib**: mở rộng `std.fs` (read_lines/append/mkdir/remove/walk/glob/copy/rename/size/is_file/
  is_dir/read_bytes/write_bytes), `std.path` (normalize/relative/is_absolute/is_relative/join_all/
  with_extension), `std.str` (find/rfind/count/pad/trim/splitn/parse_int/parse_float/strip/replace_*),
  `std.list` (zip/min/max/median/sum/product/sum_float/mean/contains/index_of/binary_search/flatten/
  windows), `std.sqlite`; `panic`; `i64::MIN`; list rest pattern `[a, ..]`/`[a, ..r]`.
  `agent/API-STD.txt` hiện **135** mục.
- **CLI/LSP**: `run/check --stdin`, `fmt --stdin [--check] [--mode]`, `fmt --check --json|--list|--diff|--stat`,
  `test --filter/--fail-fast/--list/--repeat/--shuffle/--timeout/--json-out`, `explain --json`,
  `doctor`, `run --time`; LSP definition/documentSymbol/references/rename/prepareRename/signatureHelp/
  foldingRange/workspace symbol/documentHighlight/selectionRange/formatting/typeDefinition/implementation/
  hover/completion `std.*`.
- **Hiệu năng**: range lười (RSS 146 MB → ~9,5 MB @2M), release strip 7,26 → 6,23 MB, cache SQLite
  (6,8× với 300 bảng), enum `Rc<str>` (Value 72 → 64 B), cache LSP theo `(uri, text)`.

**Số đo cuối khối này**:

```
gate --fast @ 745851a : PASS — 2840 passed / 0 skipped
vis test test/sem     : 525/525 (interp) và 525/525 (--vm)
core-test / release / toolchain / host 54/54 @ a71c85b : PASS
nightly gần nhất      : PASS — fuzz 10.880.217 ca / 246.857.797 token / 0 vi phạm, fmt 475 tệp bất động @ da6b12c
Windows               : Tier 2 — workspace xanh @ c7cef71 (20/11), CHƯA verify lại ở HEAD
macOS                 : CHƯA verify (không có máy Darwin; `vis-remote mac` từ chối nếu không Darwin)
tag                   : chỉ pha1-rc1 = 05e42d0 (không di chuyển)
```

**Còn mở / chưa tuyên bố**: step-cap parity; P3 enum alloc (#152); #190 `pop_frame`; #191 Windows nextest;
#147/#152 blocked phần cứng; TLS/HTTP2/keep-alive; runner wasm; runner macOS (Landlock **đã có** trên Linux,
15/15); budget/fuel/Q chưa chốt default. **Đợt chưa đóng** — chờ mốc A0 09:00 23/11.

### VS3 — mục tiêu G0..G5 (2026-11-21, VD-271) — *lịch sử; `VD-284` đã đưa macOS arm64 vào phạm vi*

> Kế hoạch đầy đủ + bảng bao phủ tính năng: `agent/KE-HOACH-VS3-2026-11-21.md`.
> Tiến độ từng lát: `agent/VS3-TIEN-DO.md`. **macOS ngoài phạm vi**.

| Mốc | Mục tiêu | Tag |
|---|---|---|
| **G0** | Baseline sau pha 1 + VS3 wave 1 (Linux gate 3448/3; Windows 3404/0) | **`v0.1.0`** (tag tại commit này; `rc1` lịch sử) |
| **G1** | Nền VS3: 1a/1b/2a/4a/5a + test; 1c/1d/2b/4b/5b test/kế hoạch; 3a spike | — |
| **G2** | Async default + kênh (1a–1d, 2a–2b) | `v0.2.0` |
| **G3** | TLS/HTTP2/keep-alive + registry HTTP/chữ ký/GC | `v0.3.0` |
| **G4** | Worker pool + Windows Tier 1 + wasm runner | `v0.4.0` |
| **G5** | LSP tệp phụ/incremental + plugin/ViTerm | `v0.5.0` / `v1.0.0` candidate |

**Luật**: mọi tính năng VS3 phải có lát + test + docs + gate; không bỏ mảng nào; không tuyên bố xong
khi bảng `VS3-TIEN-DO.md` còn `TODO/BLOCKED` trong phạm vi mốc.

### Stage 0 — `v0.3.6` (2026-11-22, tag `8fa2c09`, code `0645700`)

> Nguồn: `QUEUE.md` ST-284..289, `VS3-TIEN-DO.md` §2c, `JOURNAL/st284-refactor.md`,
> `JOURNAL/st286-tach-module.md`, `JOURNAL/st288-goi.md`, `JOURNAL/st28{4,6}-diff-100k.log`,
> `agent/reports/R32-viscript.md`. Chi tiết từng task: QUEUE + R32.

| Task | Trạng thái | Commit | Bằng chứng chính |
|---|---|---|---|
| ST-284 — R0a `vm.rs`/`frame.rs` | **DONE** | `83a9a10` (merge `e363a15`) | `vm.rs` 1240, `frame.rs` 1042 dòng (≤1250); gate `3571/3`; diff 100k `20261115` **0 lệch** |
| ST-285 — R0b `value`/`codegen`/`tyck`/`interp/goi` | **DONE** | `ab5d292` (merge `246b6c5`) | 1186 / 1045 / 1064 / 1155 dòng (≤1250); gate `3576/3`; diff 100k `20261115` **0 lệch** |
| ST-286 — R0c `async_net`/`quyen`/`sqlite` | **DONE** | `f193c57` (merge `cfba662`) | 606 / 1190 / 1245 dòng; gate PASS; diff 100k `20261122` **0 lệch** (93 770 ca) |
| ST-287 — hook huỷ HTTP request | **DONE** | `03ed84c` (merge `f8f1d4b`) | h1 **5/5**, h2 **8/8** `vs3_http_cancel`; `cancel_task_handles` + `RST_STREAM`/đóng socket; không rò tay, parity interp↔VM; gate `3581/3`; diff 100k `20261122` **0 lệch** (`JOURNAL/st287-http-cancel.md`) |
| ST-288 — `VS0708` + `#142` + `pkg gc --root` | **DONE** (Gatekeeper 2026-11-22) | `c513e7a` (merge `545a38d`) | `VS0708` vi/en/ja + explain 54 + API-CODES 54; 6 ca âm chữ ký/khoá đều `VS0708`; soft pin #142; `gc --root` 4/4; `pkg` 25/25, sig 10/10. QUEUE còn REVIEW — chờ A0 lật |
| ST-289 — version `0.3.6` + `#111`/`#151` + R32 | **DONE** | `ff55056` (merge `84915aa`) | 8 crate `version.workspace`; `vis 0.3.6`; 24 fixture slug R100%; R32 khung |

**Gate Stage 0 — final QA** @ **`4c5dec6`**: fresh-clone `gate --fast` **3581 passed / 3 skipped**;
release workspace **3586 passed / 0 failed / 3 ignored**; P2 14, P1 8, P3 10; h2 19 + feature 34+1;
`pkg` 25, sig 10, http_cancel 5+8, host 54/54; diff 100k seed `202611221700` **0 lệch**;
**2× soak 20/20 vòng** (593 s + 602 s). Soak huỷ HTTP 1 giờ (`vs3_http_cancel` 5/5 + 8/8 mỗi vòng,
fd/RSS/threads phẳng) ghi `JOURNAL/st287-soak-1h.md`. Windows final @ `a1930cb`: workspace lần 2
**3538/0/3** nhưng `vs3_http_cancel::cancel_http_h1_lap_nhieu_vong_khong_ro` **flake ~21 %**
(`V:post` sau 10053); feature h2 **BLOCKED-ENV** (Unix-only). **`v0.3.6` đã tag @ `8fa2c09` — ST-287 fix xong
rồi verify lại Windows.** **Stage 0 đủ 6/6** — R32 chốt phần Stage 0; GĐ 1 (`ST-290..`) vẫn
`BLOCKED` chờ A0 mở.
