<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R50 — Báo cáo ViScript (Sóng 116 · string builder, `set_ops`, `json`)

- **Round:** R50
- **HEAD:** `bd5763cb`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-430a..d` trên `plan/perf-v7` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 116 xử lý 4 hướng còn lại sau Sóng 115: nối chuỗi, `set_ops`, `map_lookup`,
`json_roundtrip`. Kết quả lớn nhất là **`str_concat` 129,0 → 1,485 ms (−98,8%)**:
`FastOp::StrAppendConstLocal` nối tại chỗ buffer của local, bỏ clone `String` mỗi
vòng và biến O(n²) thành amortized O(n). `set_ops` −7,9% nhờ bỏ `mix64` trùng;
`json` −2,3% nhờ `EnumArgs::One/Zero`. `map_lookup` được đo lại kỹ và **không vá**
vì in-process đã gần Python; nút thắt là cấp phát key nội suy.

## 2. Kết quả A/B

Điều kiện: `ps` i5-1235U, `taskset -c 6`, `runs=7`, `warmup=2`, engine `vis-vm`,
base `06597413` (Sóng 115), HEAD `plan/perf-v7`.

| Bài | Sóng 115 (ms) | Sóng 116 (ms) | Thay đổi |
|---|---:|---:|---:|
| `fib_iter` | 10,440 | 10,579 | +1,3% |
| `fib_rec` | 35,708 | 35,627 | −0,2% |
| `json_roundtrip` | 8,092 | 8,014 | −1,0% |
| `map_lookup` | 30,941 | 31,863 | +3,0% (nhiễu, không vá) |
| `set_ops` | 0,611 | 0,544 | **−11,0%** |
| `sha256_hash` | 0,805 | 0,815 | +1,2% |
| `sieve` | 2,616 | 2,627 | +0,4% |
| `sort_records` | 1,855 | 1,852 | −0,2% |
| **`str_concat` (mới)** | **129,025** | **1,485** | **−98,8%** |
| `str_transform` | 4,418 | 4,440 | +0,5% |
| `stream_pipeline` | 2,797 | 2,823 | +0,9% |

- **10 bài cũ**: geomean **−0,6%** (trung tính). Đo riêng 11 vòng: `set_ops`
  0,598→0,551 ms (−7,9%), `json_roundtrip` 8,093→7,903 ms (−2,3%).
- **`str_concat`**: ca mới, baseline trước patch là O(n²); không dùng geomean 11 bài
  (−33,7%) để tuyên truyền. `stdout` sha256 **11/11 không đổi**.
- `map_lookup`: Iceman đo in-process 2M lookup vis 0,39 s ≈ Python 0,384 s; phần lớn
  delta là cấp phát/định dạng key `"k{int}"`, `get_str`/index đã 0-alloc. Patch
  `get_str` 1–3% nên không nhận.

## 3. Thay đổi

- **`ST-430d`:** `FastOp::StrAppendConstLocal` cho `LoadLocal(s); ConstStr; Bin(Add);
  Assign(s)`; `Add` cũng tái dùng buffer trái (`a.push_str(&b)`). 3 unit test
  (`alias`, `s+s`, Unicode/rỗng); benchmark `test/bench/compare/str_concat/` (Vis,
  Python, Rust); harness tự nhận 11 bài, `--self-test` 11/11.
- **`ST-430a`:** `bam_so` trả bit `f64` thô; `IdHash` trộn `mix64` đúng một lần
  (trước double-mix). Giữ `Int(1)==Float(1.0)`, `-0.0`, NaN, CoW.
- **`ST-430c`:** `boc` dựng `Json` bằng `EnumArgs::One/Zero`, bỏ `Vec` tạm mỗi node;
  giữ `decode()`/`boc()` pub, byte-offset, last-wins, shared-Rc.
- **`ST-430b`:** không sửa mã; ghi lý do và số đo vào `VD-513`/R50.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 67,2 s).
- `./bin/vis-targets --wasm`: **PASS** (WASI sem 390/390, suite 28/28, conformance
  400×2 = 0 hỏng).
- `fuzz_mutate` + `worker_leak_it -- stress_dai_5x10k_cancel_budget_print_cross`:
  **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows `vis-remote psvn` gate: **PASS lần 2** (`vis-remote-exit=0`,
  `DIRTY=0`). Lần đầu flake `vs3_worker::spawn_shared_stress_rounds_read_only`
  (budget 4745≠5000); test đơn chạy 3/3 PASS — ghi nhận flake, không phải hồi quy mã.

## 5. Ghi chú

- Bài học: `LoadLocal` của VM clone `Value` sâu; chỉ sửa `bin` (`push_str`) không
  đủ, phải có FastOp nối tại chỗ mới bỏ được clone `String` mỗi vòng.
- `str_transform` vẫn ~2,2–3× Python trên máy đo; Iceman xác nhận không có patch
  stdlib an toàn ≥3% với `Value::Str(String)` sở hữu.
- KPI Sóng 112 (geomean ≤ 3,8 ms; thắng Python runtime ≥ 4/10) vẫn mở.

## 6. Việc tiếp theo

- **Sóng 117 `plan/std-sys-a`**: `std.env` + `std.io` eprint/eprintln/is_tty qua
  host trait, default `VS0604` trên WASI.
- `proc.run`/`read_stdin`/`time.sleep_ms` dời sóng sau vì cần thiết kế
  timeout/cancel/frame (Iceman cross).
