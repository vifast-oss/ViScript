<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Benchmark so sánh ViScript / Python 3 / Rust

Tài liệu này ghi lại kết quả đo **thực tế** của bộ 10 bài benchmark so sánh đa ngôn ngữ tại `test/bench/compare/`. Số liệu được sinh tự động bằng `bin/vis-bench-compare` và lưu bản thô ngoài repo (xem mục Tái lập).

> Ghi chú công bằng: đây là benchmark vi mô (micro-benchmark) trên 10 bài được chọn để bao phủ các mẫu phổ biến (vòng lặp số học, đệ quy, mảng/sàng, map, set, sort, chuỗi UTF-8, stream, JSON, SHA-256). Nó **không** đại diện cho mọi workload; kết quả phụ thuộc máy, phiên bản công cụ và cách triển khai từng bài.

## Môi trường đo (Sóng 109, chính thức)

| Trường | Giá trị |
|---|---|
| Ngày đo (UTC) | 2026-12-09T01:22:02Z |
| Máy | Linux 7.0.0-44-generic x86_64 |
| CPU | 12th Gen Intel(R) Core(TM) i5-1235U (12 lõi) |
| Loadavg (trước / sau) | 1.62 / 1.04 (yên tĩnh, < 2.0) |
| Git HEAD | `d1923e19` (Sóng 109, sau ST-418c) |
| ViScript | `vis 0.1.0` (release, sha256 `5384e773ca916fc6a6024a9c1fc7d328c14c5689f61729a99af89ee68c61a524`) |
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
- **`VIS_TIME_US=1` (ST-418c)**: harness đặt `VIS_TIME_US=1` khi chạy engine `vis-*` để lấy `# time: <N> us` (độ phân giải micro-giây). Mặc định `vis run --time` vẫn in `ms`/`us` theo ngưỡng cũ.
- **Chống "nhanh giả"**: mọi mẫu phải exit `0`, có `# time:` hợp lệ, tất định qua các lần chạy, và `stdout` khớp tuyệt đối 100% byte giữa mọi engine đã chạy; lệch là lỗi (exit 1).
- **Tính công bằng**: cùng thuật toán, cùng độ phức tạp, cùng `N`, cùng stdout. Dữ liệu sinh tất định (LCG/tổng hợp), 0 I/O đĩa/mạng. Python chỉ dùng stdlib; Rust chỉ dùng `std` + `std::hint::black_box` (0 `unsafe`). Tất cả bài ViScript chạy xanh dưới `--strict-caps` mặc định và ngân sách mặc định 40M (không dùng `--unlimited-budget`).
- **Giới hạn có chủ đích**: 2 bài `json_roundtrip` và `sha256_hash` chỉ có 2 chiều ViScript/Python (`skipped_no_source` cho Rust) vì Rust `std` không có JSON/SHA-256 sẵn.

## Kết quả Sóng 109 (median, vis-vm)

Đơn vị: ms. `vis-vm/python` và `vis-vm/rust` là tỉ số `runtime_ms median` của `vis-vm` chia cho engine kia (lớn hơn 1 nghĩa là ViScript VM chậm hơn ở bài đó).

| Bài | vis-vm (rt/wall) | python (rt/wall) | rust (rt/wall) | compile rust | vis-vm/python | vis-vm/rust | Trước Sóng 108 (rt/wall) | Cải thiện rt |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| fib_iter | 65.212 / 68.043 | 10.946 / 22.083 | 1.092 / 1.962 | 140.805 | 5.96x | 59.72x | 75.000 / 78.632 | 1.15x |
| fib_rec | 209.428 / 212.187 | 20.646 / 29.739 | 1.220 / 2.114 | 153.845 | 10.14x | 171.66x | 245.000 / 248.594 | 1.17x |
| json_roundtrip | 8.765 / 11.439 | 3.912 / 20.712 | skip (stdlib 2 chiều) | - | 2.24x | - | 9.000 / 12.086 | 1.03x |
| map_lookup | 58.624 / 61.412 | 17.806 / 29.114 | 6.057 / 7.082 | 248.671 | 3.29x | 9.68x | 65.000 / 68.174 | 1.11x |
| set_ops | 2.592 / 5.114 | 0.203 / 11.142 | 0.330 / 1.186 | 345.054 | 12.77x | 7.85x | 26.000 / 29.101 | 10.03x |
| sha256_hash | 2.303 / 5.386 | 0.875 / 11.916 | skip (stdlib 2 chiều) | - | 2.63x | - | 2.000 / 6.142 | 0.87x |
| sieve | 27.247 / 30.111 | 2.009 / 13.331 | 0.111 / 0.954 | 164.577 | 13.56x | 245.47x | 28.000 / 30.720 | 1.03x |
| sort_records | 3.954 / 6.728 | 1.163 / 21.200 | 0.095 / 0.909 | 236.495 | 3.40x | 41.62x | 3.000 / 6.607 | 0.76x |
| str_transform | 7.905 / 10.053 | 1.391 / 11.251 | 1.497 / 2.400 | 251.596 | 5.68x | 5.28x | 9.000 / 12.009 | 1.14x |
| stream_pipeline | 22.744 / 25.442 | 1.977 / 15.280 | 0.239 / 1.133 | 173.325 | 11.50x | 95.16x | 24.000 / 26.661 | 1.06x |

## So sánh ngắn Trước / Sau (Sóng 108 → Sóng 109)

- **`set_ops` (mục tiêu chính): 26.0 ms → 2.592 ms (10.03x nhanh hơn, -90%)** nhờ `VisSet` chỉ mục băm lười + CoW O(1) (`ST-418a`). Vẫn chưa đạt KPI rất căng `≤ 1.5 ms` nhưng đã loại bỏ tắc nghẽn O(N) trên hot path.
- **`fib_iter/fib_rec/sieve/map_lookup`** cải thiện khiêm tốn (1.03x–1.17x) nhờ cache hằng + cache mirror closure + fast-path số nguyên/`JumpIfFalse` (`ST-418b/c`). **Chưa đạt** KPI 2.5x/2.5x/2.0x/1.8x; các tối ưu sâu hơn (khung phẳng, budget fast-path, fast-op CallMethod/Index/Interp) chưa hoàn tất.
- **`vis-vm` thắng Python ở `wall_ms` trên 5/10 bài** (`json_roundtrip`, `set_ops`, `sha256_hash`, `sort_records`, `str_transform`) — đạt ngưỡng KPI "≥ 5/10".
- **Hồi quy nhỏ**: `sha256_hash` (+15% runtime) và `sort_records` (+32% runtime, nhưng biên độ tuyệt đối nhỏ: 3.0→3.95 ms) trong lần đo này; cần xác nhận bằng đo lại yên tĩnh khi hoàn tất ST-418b/c đầy đủ.
- **VM vẫn nhanh hơn interp** trên mọi bài (không hồi quy hành vi).

## Nhận xét khách quan

- Cải thiện lớn nhất và rõ rệt là `set_ops` (đúng mục tiêu tối ưu cấu trúc dữ liệu). Các bài vòng lặp số học/đệ quy còn bị giới hạn bởi chi phí khung gọi và budget charge theo từng sự kiện; cần hoàn tất khung phẳng + budget fast-path để đạt KPI còn lại.
- So với Python 3: VM còn chậm 2.2x–13.6x ở đa số bài (ngoại lệ set/json/sha256 gần hơn hoặc thắng wall). So với Rust `-O`: khoảng cách 5x–245x (kỳ vọng cho VM ngôn ngữ script).
- `wall_ms` được công bố cùng `runtime_ms` để minh bạch chi phí tiến trình/khởi động.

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

Ghi chú: giữ máy yên tĩnh (`loadavg < 2.0`) khi so sánh số; không ghim CPU. Kết quả thô của lần công bố nằm ngoài repo tại `/home/ps/vislogs/st418d-bench-compare.{json,md}` kèm `.sha256`.
