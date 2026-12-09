<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Benchmark so sánh ViScript / Python 3 / Rust

Tài liệu này ghi lại kết quả đo **thực tế** của bộ 10 bài benchmark so sánh đa ngôn ngữ tại `test/bench/compare/`. Số liệu được sinh tự động bằng `bin/vis-bench-compare` và lưu bản thô ngoài repo (xem mục Tái lập).

> Ghi chú công bằng: đây là benchmark vi mô (micro-benchmark) trên 10 bài được chọn để bao phủ các mẫu phổ biến (vòng lặp số học, đệ quy, mảng/sàng, map, set, sort, chuỗi UTF-8, stream, JSON, SHA-256). Nó **không** đại diện cho mọi workload; kết quả phụ thuộc máy, phiên bản công cụ và cách triển khai từng bài.

## Môi trường đo (lần đo chính thức)

| Trường | Giá trị |
|---|---|
| Ngày đo (UTC) | 2026-12-09T01:04:04Z |
| Máy | Linux 7.0.0-44-generic x86_64 |
| CPU | 12th Gen Intel(R) Core(TM) i5-1235U (12 lõi) |
| Loadavg (trước / sau) | 1.56 / 1.43 (yên tĩnh, < 2.0) |
| Git HEAD | `b9ac4cb1b38d2a821259992fa9932925abae9e48` |
| ViScript | `vis 0.1.0` (release, sha256 `eb03976a1fd810900ed8e2943e249cfb629c77943bb95f4092e4ea54e67d5bb2`) |
| Python | `Python 3.14.4` |
| Rust | `rustc 1.93.1 (01f6ddf75 2026-02-11) (built from a source tarball)` |
| Số lần chạy | `runs=5`, `warmup=1` |

## Phương pháp

- **5 cấu hình engine**:
  - `vis-interp`: `vis run --time --no-cache <bench.vis>`
  - `vis-vm`: `vis run --time --vm --no-cache <bench.vis>` (VM lạnh, vẫn tính codegen mỗi lần)
  - `vis-vm-cached`: `vis run --time --vm <bench.vis>` trong `XDG_CACHE_HOME` tạm riêng, warm 1 lần trước khi đo (đo đường cache nóng), dọn sạch khi thoát
  - `python`: `python3 <bench.py>`
  - `rust`: biên dịch `rustc -C opt-level=3 -o <tmp>/bench <bench.rs>` một lần rồi chạy binary; ghi nhận `compile_ms`; dọn sạch khi thoát
- **Hai loại thời gian**:
  - `runtime_ms` (median): thời gian thân tính toán do chương trình tự đo và in `# time: <us> us` ra stderr (ViScript dùng `vis run --time`; Python dùng `time.perf_counter_ns()`; Rust dùng `std::time::Instant::now()`).
  - `wall_ms` (median): thời gian toàn tiến trình đo từ bên ngoài (`time.perf_counter()`), gồm khởi động/process/compile-on-run tùy engine.
- **Chống "nhanh giả"**: mọi mẫu phải exit `0`, có `# time:` hợp lệ, tất định qua các lần chạy, và `stdout` khớp tuyệt đối 100% byte giữa mọi engine đã chạy; lệch là lỗi (exit 1).
- **Tính công bằng**: cùng thuật toán, cùng độ phức tạp, cùng `N`, cùng stdout. Dữ liệu sinh tất định (LCG/tổng hợp), 0 I/O đĩa/mạng. Python chỉ dùng stdlib; Rust chỉ dùng `std` + `std::hint::black_box` (0 `unsafe`). Tất cả bài ViScript chạy xanh dưới `--strict-caps` mặc định và ngân sách mặc định 40M (không dùng `--unlimited-budget`).
- **Giới hạn có chủ đích**: 2 bài `json_roundtrip` và `sha256_hash` chỉ có 2 chiều ViScript/Python (`skipped_no_source` cho Rust) vì Rust `std` không có JSON/SHA-256 sẵn; đây là so sánh stdlib-thuần, không kéo crate ngoài.

## Kết quả (median)

Đơn vị: ms. Cột `vis-vm/python` và `vis-vm/rust` là tỉ số `runtime_ms median` của `vis-vm` chia cho engine kia (lớn hơn 1 nghĩa là ViScript VM chậm hơn ở bài đó).

| Bài | vis-interp (rt/wall) | vis-vm (rt/wall) | vis-vm-cached (rt/wall) | python (rt/wall) | rust (rt/wall) | compile rust | vis-vm/python | vis-vm/rust |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| fib_iter | 120.000 / 123.489 | 75.000 / 78.632 | 76.000 / 79.380 | 11.034 / 24.448 | 1.090 / 1.932 | 136.084 | 6.80x | 68.81x |
| fib_rec | 346.000 / 348.732 | 245.000 / 248.594 | 242.000 / 245.194 | 20.706 / 33.953 | 1.214 / 2.074 | 139.260 | 11.83x | 201.81x |
| json_roundtrip | 11.000 / 14.331 | 9.000 / 12.086 | 9.000 / 12.027 | 3.894 / 18.857 | skip (stdlib 2 chiều) | - | 2.31x | - |
| map_lookup | 84.000 / 87.274 | 65.000 / 68.174 | 69.000 / 71.717 | 17.759 / 27.080 | 5.791 / 6.656 | 247.498 | 3.66x | 11.22x |
| set_ops | 37.000 / 39.968 | 26.000 / 29.101 | 27.000 / 30.427 | 0.192 / 10.971 | 0.323 / 1.101 | 283.749 | 135.42x | 80.50x |
| sha256_hash | 3.000 / 6.639 | 2.000 / 6.142 | 2.000 / 6.136 | 0.845 / 12.588 | skip (stdlib 2 chiều) | - | 2.37x | - |
| sieve | 41.000 / 43.937 | 28.000 / 30.720 | 29.000 / 32.575 | 2.026 / 12.847 | 0.121 / 0.969 | 161.735 | 13.82x | 231.40x |
| sort_records | 26.000 / 29.045 | 3.000 / 6.607 | 6.000 / 9.606 | 1.159 / 21.080 | 0.098 / 0.927 | 238.550 | 2.59x | 30.61x |
| str_transform | 12.000 / 14.049 | 9.000 / 12.009 | 7.000 / 10.205 | 1.346 / 11.522 | 1.500 / 2.323 | 274.517 | 6.69x | 6.00x |
| stream_pipeline | 26.000 / 29.107 | 24.000 / 26.661 | 25.000 / 27.529 | 1.748 / 15.406 | 0.246 / 1.191 | 167.638 | 13.73x | 97.56x |

## Nhận xét khách quan

- **ViScript VM nhanh hơn interp một cách ổn định** trên mọi bài (đặc biệt rõ ở `sort_records`, `sieve`, `fib_iter/fib_rec`) vì bỏ qua cây AST ở vòng lặp nóng.
- **So với Python 3** (cùng bài, cùng stdout): ViScript VM chậm hơn khoảng ~2.3x–13.8x ở đa số bài; `set_ops` là ngoại lệ xấu nhất (135x) vì Python set là cấu trúc C tối ưu còn ViScript set là giá trị CoW ở tầng ngôn ngữ. `json_roundtrip`/`sha256_hash` gần hơn (2.3x) vì phần nặng nằm ở stdlib Rust phía dưới.
- **So với Rust `-O`**: khoảng cách lớn (6x–231x) — đây là khác biệt kỳ vọng giữa ngôn ngữ script có VM/GC-managed runtime và mã máy native tối ưu tĩnh. Bài `str_transform` gần nhất (6x) do chi phí xử lý UTF-8 chiếm ưu thế ở cả hai.
- **`vis-vm-cached`** gần tương đương `vis-vm` lạnh về `runtime_ms` trong bộ này (đo thân tính toán, không gồm parse/codegen); lợi ích cache chủ yếu nằm ở chi phí khởi động/end-to-end khi chạy lặp lại cùng chương trình.
- **`wall_ms`** cho thấy chi phí tiến trình/khởi động: Python/Rust có `wall_ms` lớn hơn `runtime_ms` do startup; ViScript cũng vậy. Vì thế so sánh công bằng dùng `runtime_ms`; `wall_ms` được công bố để minh bạch.

## Tái lập trên máy của bạn

Yêu cầu: Python 3, Rust toolchain (có `rustc`), và binary `vis`.

```sh
# dựng binary release
cargo build --release -p vis-cli --bin vis

# tự kiểm parity stdout 10/10 (nhanh)
./bin/vis-bench-compare --self-test --bin target/release/vis

# đo đầy đủ (giống lần công bố) và xuất JSON/Markdown
mkdir -p /tmp/visbench
bin/vis-lock -- ./bin/vis-bench-compare --bin target/release/vis --runs 5 --warmup 1 --json > /tmp/visbench/bench.json
bin/vis-lock -- ./bin/vis-bench-compare --bin target/release/vis --runs 5 --warmup 1 --markdown > /tmp/visbench/bench.md
```

Ghi chú: giữ máy yên tĩnh (`loadavg < 2.0`) khi so sánh số; không ghim CPU. Kết quả thô của lần công bố nằm ngoài repo tại `/home/ps/vislogs/st417c-bench-compare.{json,md}` kèm `.sha256`.
