<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Benchmark so sánh ViScript / Python 3 / Rust

## Phạm vi và phương pháp

Tài liệu này ghi lại kết quả đo **thực tế** của bộ 12 micro-benchmark đa ngôn ngữ tại `test/bench/compare/` (11 bài lịch sử + `map_build` từ `ST-709`). Số liệu được sinh bằng `bin/vis-bench-compare` và lưu bản thô ngoài kho mã nguồn (xem mục "Tái lập").

Nguyên tắc diễn giải:
- Đây là micro-benchmark (vòng lặp số học, đệ quy, mảng/sàng, map, set, sort, chuỗi UTF-8, stream, JSON, SHA-256), **không** đại diện cho mọi workload.
- Kết quả phụ thuộc máy, phiên bản công cụ, cấu hình build và cách triển khai từng bài.
- Các khối số liệu dưới đây là ảnh chụp lịch sử theo từng mốc đo; cần đọc kèm phiên bản/mốc commit/điều kiện máy ghi trong từng khối. Ảnh chụp nhanh `v0.9.0` ở mục kế tiếp đo trên máy tương đối yên tĩnh (loadavg ~1,1) nhưng vẫn là đo tham khảo, không thay mốc lịch sử R174 (9/12).

## Ảnh chụp `0.12.0` — 12 bài, `runs=5` (`ST-1299`, 2026-12-18, có tải nền)

- Mốc mã `5cb26b675` (`[ST-1299]`, đã rebase lên `74888fb83`; đo từ worktree dựa `49ad3ea94`); binary release tại thời điểm đo vẫn in `vis 0.11.0` (chưa bump `0.12.0`), sha256 `375c8d4f50f2f16e44f019da6a410ac2fd9d3cd8780a8b14cd0309ad92a9607f`.
- Đo lúc `2026-12-18T13:24:59Z–13:25:07Z` trên máy `ps` (`Linux 7.0.0-44-generic x86_64`, CPU `12th Gen Intel(R) Core(TM) i5-1235U`, 12 lõi), ghim `taskset -c 2`, `runs=5`, `warmup=1`. Loadavg trước/sau `3.09/3.69/3.41` → `2.77/3.60/3.38` (có tải nền từ các worktree/công việc khác, không hoàn toàn yên tĩnh); `python 3.14.4`, `rustc 1.100.1 (20ddd0171 2026-11-25)` tại `/home/ps/.cargo/bin/rustc`.
- Tái lập: `taskset -c 2 ./bin/vis-bench-compare --bin ./target/release/vis --rustc /home/ps/.cargo/bin/rustc --runs 5 --warmup 1 --json`.
- Log thô ngoài repo: `/home/ps/vislogs/bench-0120-final2-st1299.json` sha256 `291386b588d7f493127a00b5cff6c2a501592f4c7026803317a575950eac86e3`; các lượt lặp cùng điều kiện `bench-0120-final1-st1299.json` (`aedf8228…`), baseline trước patch `bench-0120-base-st1299.json` (`8ac7736e…`) và `bench-0120-base-rerun{1,2}-st1299.json` (`0e6bdf16…`, `b83a0edc…`). Đơn vị ms, cột `rt/wall`; tỉ số tính trên `runtime_ms` median.

| Bài | vis-interp (rt/wall) | vis-vm (rt/wall) | python (rt/wall) | rust (rt/wall) | vm/python | vm/rust |
|---|---:|---:|---:|---:|---:|---:|
| fib_iter | 123.172 / 126.074 | 6.333 / 8.962 | 11.483 / 21.112 | 0.610 / 2.245 | **0.55x** | 10.38x |
| fib_rec | 375.974 / 378.989 | 20.067 / 22.740 | 21.984 / 31.671 | 0.707 / 2.336 | **0.91x** | 28.38x |
| json_roundtrip | 8.460 / 11.459 | 4.812 / 7.796 | 4.080 / 18.957 | skip | 1.18x | - |
| map_build | 1.609 / 19.954 | 1.562 / 12.648 | 0.944 / 14.098 | 0.539 / 3.834 | 1.65x | 2.90x |
| map_lookup | 88.174 / 91.115 | 8.678 / 11.474 | 18.331 / 28.893 | 4.962 / 6.839 | **0.47x** | 1.75x |
| set_ops | 1.649 / 4.437 | 0.246 / 2.962 | 0.177 / 9.352 | 0.167 / 1.870 | 1.39x | 1.47x |
| sha256_hash | 1.518 / 3.977 | 0.519 / 2.971 | 0.827 / 11.577 | skip | **0.63x** | - |
| sieve | 36.145 / 38.929 | 1.829 / 4.618 | 1.993 / 11.336 | 0.067 / 1.703 | **0.92x** | 27.30x |
| sort_records | 23.206 / 26.081 | 1.001 / 3.754 | 1.132 / 20.899 | 0.056 / 1.757 | **0.88x** | 17.87x |
| str_concat | 14.244 / 16.769 | 0.771 / 3.274 | 1.421 / 10.494 | 0.033 / 1.710 | **0.54x** | 23.36x |
| str_transform | 7.365 / 10.158 | 0.695 / 3.340 | 1.359 / 10.565 | 0.734 / 2.340 | **0.51x** | 0.95x |
| stream_pipeline | 19.585 / 22.368 | 1.557 / 4.286 | 1.545 / 11.294 | 0.141 / 1.829 | 1.01x | 11.04x |

- **Runtime VM/Python**: VM nhanh hơn Python **8/12** bài (`fib_iter`, `fib_rec`, `map_lookup`, `sha256_hash`, `sieve`, `sort_records`, `str_concat`, `str_transform`); chậm hơn `json_roundtrip` 1.18x, `map_build` 1.65x, `set_ops` 1.39x, `stream_pipeline` 1.01x. Geomean `runtime_ms` VM toàn 12 bài: **1.851 ms**.
- **Wall VM/Python**: VM nhanh hơn ở **12/12** bài (`wall_median_ms` 2.96–22.74 ms so với 9.35–31.67 ms của Python), chủ yếu nhờ không khởi động interpreter/compile mỗi tiến trình.
- **Tối ưu `ST-1299`** (0 `unsafe`, 0 dependency mới, giữ `VBC1 VERSION = 2`, `Value` 32 B, API/ABI):
  - `set_ops`: `SetAddIncLoop` đặt trước sức chứa `items` + chỉ mục băm một lần (`VisSet::reserve_cho_chen`/`HashIndex::reserve_to`, trần 65 536) thay vì rehash tăng dần 8→…→n. A/B xen kẽ `taskset -c 2` (`n=31`): `0.309 → 0.280 ms` (**−9.39%**, min −10.92%); đo nặng 100 vòng (`n=11`): `13.651 → 10.958 ms` (**−19.73%**).
  - `json_roundtrip`: nhánh `Json` được kiểm tra trước ở encoder (`tai_json`), cache 7 `Name` của cây `Json` theo thread-local, `zero_dau` quét chuỗi trong vòng riêng không cờ trạng thái; bỏ gọi `MapIndex::dung` vô ích khi map nhỏ < 8 khoá. A/B xen kẽ (`n=31`): `4.640 → 4.433 ms` (**−4.46%**, min −3.85%); đo nặng 10 vòng (`n=11`): `48.680 → 46.705 ms` (**−4.06%**).
  - `map_build`/`map_lookup`: hàm băm `Str`/`Path` kiểu word 8 byte (`as_chunks::<8>()`, 0 `unsafe`, giữ hợp đồng `eq ⇒ cùng băm`, `bam_str == bam_khoa(Str)`; có test độ dài ≤8, >8, UTF-8). A/B xen kẽ (`n=15`): `map_lookup` `8.284 → 8.111 ms` (**−2.09%**), `map_build` `1.470 → 1.440 ms` (**−2.04%**); đo lại `n=31`: `map_build` −1.24% (min −0.83%), và các lần đo nặng dao động −0.23%…−7.75% ⇒ cải thiện `map_build` **nhỏ/không ổn định >2%**, không tuyên bố vượt trội; phần lớn thời gian còn lại là cấp phát bản sao khoá `String` cho map.
  - **Guard/giới hạn trung thực**: A/B xen kẽ VM 12 bài (`n=15`, log `/home/ps/vislogs/ab-st1299-final-all12.json` sha256 `ca15b7f0…`) cho thấy các bài khác trong nhiễu ±2% (`fib_iter` +0.27%, `fib_rec` −0.45%, `sha256_hash` +0.52%, `sort_records` +0.28%, `str_concat` +1.79%, `stream_pipeline` −0.77%); `sieve` +5.72% ở lượt `n=15` nhưng đo lại `n=31` còn +0.10% (nhiễu). Riêng `str_transform` chậm hơn +1.49% (`n=15`), +4.05% (`n=31`), +2.85% (`n=101`, min +3.04%) dù không sửa đường nóng chuỗi — nghi **layout/codegen drift** ngoài đường nóng (cùng loại R173 ghi nhận cho `sha256_hash`), giữ làm rủi ro mở cần theo dõi chứ không nhận là không có hồi quy. Một phần nhỏ biến động đến từ tải nền `loadavg ~1–3.7` và các bài <1 ms.
  - **Parity**: stdout sha256 khớp **12/12** giữa baseline mọi lượt và bản tối ưu, cho cả `vis-interp` và `vis-vm` (và các engine khác); log `/home/ps/vislogs/st1299-stdout-parity.txt` (`ALL_MATCH=True`). `./bin/vis-bench-compare --self-test` PASS 12 case × 5 engine.
  - **Cổng**: `cargo test -p vis-core -p vis-runtime -p vis-vm -p vis-interp` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`chay=94611`, seed `3523158054`, 86.9 s); `cargo fmt --all -- --check` PASS; `cargo clippy -p vis-core -p vis-vm --all-targets -- -D warnings` PASS. Log ngoài repo: `/home/ps/vislogs/st1299-{tests-final,visdiff,clippy,selftest}.log`.

## Ảnh chụp nhanh `v0.9.0` — 12 bài, `runs=5` (2026-12-18, máy `ps` yên tĩnh)

- Mốc mã `5d41763c` (trên `v0.9.0`), binary release `vis 0.9.0` sha256 `f8ed6de2…`; `runs=5`, `warmup=2`, ghim `taskset -c 2`; loadavg trước/sau `1,10 / 1,09` (máy yên tĩnh).
- VM thắng Python ở `runtime_ms` **8/12** bài: `fib_iter` 0,54×, `fib_rec` 0,91×, `map_lookup` 0,47×, `sha256_hash` 0,69×, `sieve` 0,86×, `str_concat` 0,53×, `str_transform` 0,47×, `stream_pipeline` 0,97×; chậm hơn `json_roundtrip` 1,23×, `map_build` 1,54×, `set_ops` 1,88×, `sort_records` 1,02×. Mốc lịch sử R174 ghi **9/12** bài thắng ([`R174-viscript.md`](../agent/reports/R174-viscript.md)); `docs/SPEC.md` giữ mốc 9/12 đó.
- Tái lập: `taskset -c 2 ./bin/vis-bench-compare --bin ./target/release/vis --runs 5 --warmup 2 --json`; log thô ngoài repo `/home/ps/vislogs/bench-v090-quiet.json` sha256 `7b6644bc…` (MD `43886d64…`); lần chạy có tải nền hơn `/home/ps/vislogs/bench-v090.json` sha256 `96c58541…` cũng đạt 8/12.

## Đo lại sau Sóng 150 — 11 bài, `runs=5` (2026-12-12)

Mốc `eff55240` (sau `ST-698`), release sạch `vis 0.4.0` sha256 `7677d8c1…`; máy `ps`
i5-1235U; ghim một nhân `taskset -c 2`; loadavg trước/sau `1,92 / 1,78`; `runs=5`,
`warmup=2`. Đơn vị ms, cột `rt/wall`; tỉ số tính trên `runtime_ms` median.

| Bài | vis-vm (rt/wall) | python (rt/wall) | rust (rt/wall) | vm/python | vm/rust |
|---|---:|---:|---:|---:|---:|
| fib_iter | 6,045 / 8,520 | 10,808 / 21,798 | 0,555 / 2,180 | **0,56x** | 10,89x |
| fib_rec | 21,102 / 23,622 | 20,120 / 29,316 | 0,550 / 2,127 | 1,05x | 38,37x |
| json_roundtrip | 5,769 / 8,496 | 3,743 / 17,777 | skip | 1,54x | - |
| map_lookup | 8,624 / 11,081 | 17,327 / 26,524 | 6,765 / 10,058 | **0,50x** | 1,27x |
| set_ops | 0,353 / 2,966 | 0,196 / 10,468 | 0,167 / 1,792 | 1,80x | 2,11x |
| sha256_hash | 0,572 / 3,003 | 0,826 / 11,317 | skip | **0,69x** | - |
| sieve | 1,877 / 7,224 | 1,964 / 11,015 | 0,065 / 1,792 | **0,96x** | 28,88x |
| sort_records | 1,285 / 4,063 | 1,098 / 20,925 | 0,060 / 1,801 | 1,17x | 21,42x |
| str_concat | 0,823 / 3,112 | 1,418 / 10,371 | 0,033 / 1,622 | **0,58x** | 24,94x |
| str_transform | 3,006 / 5,607 | 1,350 / 10,379 | 0,849 / 2,580 | 2,23x | 3,54x |
| stream_pipeline | 1,959 / 4,361 | 1,526 / 10,918 | 0,126 / 1,963 | 1,28x | 15,55x |

- **Runtime**: VM nhanh hơn Python ở **5/11** bài (`fib_iter` 0,56x, `map_lookup` 0,50x,
  `sha256` 0,69x, `sieve` 0,96x, `str_concat` 0,58x); gần bằng `fib_rec` 1,05x và
  `sort_records` 1,17x. Chậm hơn ở `str_transform` 2,23x, `set_ops` 1,80x (tuyệt đối
  0,35 ms), `json_roundtrip` 1,54x, `stream_pipeline` 1,28x.
- **Wall**: VM nhanh hơn Python **11/11** bài vì không phải khởi động interpreter/compile
  mỗi lần; cách đo này phản ánh trải nghiệm chạy CLI, còn `runtime` phản ánh thân tính toán.
- **So Rust `-O`**: Rust vẫn dẫn 1,27x (`map_lookup`) đến 38x (`fib_rec`); thời gian compile
  Rust 124–381 ms/bài chưa tính vào `runtime`.
- Đây là ảnh chụp micro-benchmark, không phải cam kết hiệu năng; máy đo có loadavg ~1,8 nên
  các bài dưới 1 ms (`set_ops`, `sha256`) dao động mạnh hơn. Tái lập:
  `taskset -c 2 ./bin/vis-bench-compare --runs 5 --warmup 2 --markdown`.

## Sóng 147–150 — FastOp RAM trên benchmark vi mô (2026-12-12)

Các superinstruction + `get_str` trong `vis-vm` (RAM-only, **không** đổi VBC1) đo trên `ps`
i5-1235U, release, `taskset -c 2`, `median 7–9`, engine `vis-vm`, `--no-cache`:

| Bài | Trước | Sau | Thay đổi | Lát |
|---|---:|---:|---:|---|
| `trim-matches` (2M scalar) | 22 ms | 8 ms | **−63,6%** | F3 bitmap BMP |
| `mapbench` (100k) | 16 ms | 5 ms | **−68,8%** | F5 gộp 10 lệnh |
| `map_lookup` (100k) | 21 ms | 8 ms | **−61,9%** | F6 + `get_str` |
| `opt-bench` (100k) | 20 ms | 8 ms | **−60,0%** | F4 + F7 + `get_str` |
| `fib_iter` (200k) | 7 ms | 5 ms | **−28,6%** | F8 rotate local |
| `opt-bench` (sau F10) | 8 ms | 7 ms | **−12,5%** (wall −11,8%) | F10 `IterNext;StoreLocal` |
| `mapbench` (sau F11) | 7,66 ms wall | 7,26 ms wall | **−5,2%** | F11 scratch khoá + `get_str` |
| `listbench` / `writebench` / `sieve` / `fib_rec` | — | — | **0,0%** | đối chứng |

- Sau F3–F7, các bài vi mô còn lại: `mapbench` 5 ms, `trim-matches` 8 ms, `opt-bench` 8 ms,
  `map_lookup` 8 ms, `fib_iter` 5–6 ms, `opt-bench` 7 ms; `fib_rec` ~20 ms (đệ quy, chưa tối ưu thêm — ROI thấp).
- F10 đo lại `fib_iter` 2M vòng: wall 44,6→45,0 ms (**+1,0%**, nhiễu layout, dưới ngưỡng 2%).
- Mọi bài giữ **stdout không đổi**; `vis-diff 100000` `lech=0` sau từng lát.
- `str_concat_var` (`s = s + t` với `t` là biến, 1e5 × 10 ký tự): **3375–3408 ms → 4–5 ms**
  (VM, `--no-cache`, median 3) — fast-op `AddLocalLocalAssign` nhánh `Str` (ST-613/VD-680);
  engine thông dịch không đổi (~5310 ms), xem `docs/han-che-ngon-ngu.md` §10.
- Bảng này là benchmark vi mô nội bộ, **không** thay bộ 11 bài so sánh đa ngôn ngữ bên dưới.

## Bổ sung 2026-12-13 — `map_build` (`ST-709`)

Bài thứ 12: dựng map 20.000 cặp `(k, v)` bằng `map.from_entries` (VM) so với `dict(pairs)`
(Python) và `HashMap::from_iter` (Rust). Chỉ đo **thân dựng map** (đồng hồ trong chương trình),
không tính dựng list cặp; `runs=5`, `warmup=1`, `taskset -c 2`, HEAD `c136a8b2`.

| Engine | runtime median (ms) | wall median (ms) |
|---|---:|---:|
| vis-vm | 2 | 17,343 |
| python | 0,902 | 13,381 |
| rust | 0,623 | 4,157 |

Tỉ số `vm/python = 2,22x`, `vm/rust = 3,21x`. Đây là bài **bất lợi** cho ViScript (map `Value`
32 B + chỉ mục băm, Python `dict` tối ưu C); mục đích là khoá hồi quy cho `map.from_entries`,
không phải tuyên bố thắng. Tái lập: `./bin/vis-bench-compare --only map_build --runs 5`.

## Sóng 116 — bộ 11 bài (2026-12-09)

Sóng 116 thêm bài `str_concat` (nối chuỗi trong vòng lặp) và tối ưu `s = s + "..."` bằng
`FastOp::StrAppendConstLocal` (nối tại chỗ, không clone `String` mỗi vòng). Đo trên `ps`
i5-1235U, `taskset -c 6`, `runs=7`, `warmup=2`, engine `vis-vm`, so với HEAD Sóng 115
`06597413`.

| Bài | Sóng 115 (ms) | Sóng 116 (ms) | Thay đổi |
|---|---:|---:|---:|
| `fib_iter` | 10,440 | 10,579 | +1,3% |
| `fib_rec` | 35,708 | 35,627 | −0,2% |
| `json_roundtrip` | 8,092 | 8,014 | −1,0% |
| `map_lookup` | 30,941 | 31,863 | +3,0% (nhiễu, không vá) |
| `set_ops` | 0,611 | 0,544 | −11,0% |
| `sha256_hash` | 0,805 | 0,815 | +1,2% |
| `sieve` | 2,616 | 2,627 | +0,4% |
| `sort_records` | 1,855 | 1,852 | −0,2% |
| **`str_concat` (mới)** | **129,025** | **1,485** | **−98,8%** |
| `str_transform` | 4,418 | 4,440 | +0,5% |
| `stream_pipeline` | 2,797 | 2,823 | +0,9% |

- **10 bài cũ**: geomean **−0,6%** (trung tính; `set_ops` −7,9…−11,0% tùy lần đo, các bài còn lại trong nhiễu).
- **`str_concat`**: loại bỏ O(n²) do `format!("{a}{b}")` + clone `String` mỗi vòng; sau patch là amortized O(n). Đây là ca hồi quy hiệu năng thực tế của mã người dùng, không phải micro-optimization thuần benchmark.
- **Ghi chú**: `map_lookup` không có patch ≥5% (đo in-process 2M lookup vis ≈ Python; nút thắt là cấp phát key nội suy); `json_roundtrip` chỉ nhận micro `EnumArgs::One/Zero` (−2,3% ở lần 11 vòng), direct-decode 3–6% được hoãn.
- **Parity**: stdout sha256 của 11/11 bài không đổi; `./bin/vis-bench-compare --self-test` PASS 11 case × 5 engine.

## Môi trường đo (Sóng 110, chính thức)

| Trường | Giá trị |
|---|---|
| Ngày đo (UTC) | 2026-12-09T03:38:56Z |
| Máy | Linux 7.0.0-44-generic x86_64 |
| CPU | 12th Gen Intel(R) Core(TM) i5-1235U (12 lõi) |
| Loadavg (trước / sau) | 0.99 / 1.00 (yên tĩnh, < 2.0) |
| Git HEAD | `0eb82b36` (Sóng 110, sau ST-419b) |
| ViScript | `vis 0.1.0` (release, sha256 `1aa6fb44d1a1f71d684230901ba13338e1a77f08cc9d5a8741357dd254bee510`) |
| Python | `Python 3.14.4` |
| Rust | `rustc 1.100.0 (0ef1bc386 2026-11-09)` |
| Số lần chạy | `runs=5`, `warmup=1` |

## Kết quả Sóng 110 (median, vis-vm)

Đơn vị: ms. `vis-vm/python` và `vis-vm/rust` là tỉ số `runtime_ms median` của `vis-vm` chia cho engine kia (lớn hơn 1 nghĩa là ViScript VM chậm hơn ở bài đó).

| Bài | vis-vm (rt/wall) | python (rt/wall) | rust (rt/wall) | compile rust | vis-vm/python | vis-vm/rust | Trước Sóng 109 (rt/wall) | Cải thiện rt |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| fib_iter | 9.918 / 12.303 | 12.201 / 25.351 | 1.029 / 1.822 | 80.539 | 0.81x | 9.64x | 65.212 / 68.043 | 6.58x |
| fib_rec | 29.039 / 31.418 | 20.556 / 29.613 | 1.063 / 1.890 | 78.625 | 1.41x | 27.32x | 209.428 / 212.187 | 7.21x |
| json_roundtrip | 9.112 / 11.929 | 6.948 / 28.251 | skip (stdlib 2 chiều) | - | 1.31x | - | 8.765 / 11.439 | 0.96x |
| map_lookup | 22.401 / 24.830 | 18.369 / 28.183 | 7.859 / 8.778 | 207.857 | 1.22x | 2.85x | 58.624 / 61.412 | 2.62x |
| set_ops | 1.289 / 3.764 | 0.211 / 11.814 | 0.309 / 1.047 | 188.212 | 6.11x | 4.17x | 2.592 / 5.114 | 2.01x |
| sha256_hash | 1.196 / 3.210 | 0.918 / 15.451 | skip (stdlib 2 chiều) | - | 1.30x | - | 2.303 / 5.386 | 1.93x |
| sieve | 4.269 / 6.778 | 3.036 / 16.519 | 0.094 / 0.821 | 98.333 | 1.41x | 45.41x | 27.247 / 30.111 | 6.38x |
| sort_records | 2.725 / 5.561 | 1.247 / 22.429 | 0.088 / 0.884 | 201.703 | 2.19x | 30.97x | 3.954 / 6.728 | 1.45x |
| str_transform | 6.965 / 9.376 | 1.494 / 14.586 | 1.189 / 1.988 | 211.350 | 4.66x | 5.86x | 7.905 / 10.053 | 1.13x |
| stream_pipeline | 5.081 / 7.537 | 1.756 / 13.754 | 0.233 / 1.014 | 100.874 | 2.89x | 21.81x | 22.744 / 25.442 | 4.48x |

## Đối chiếu S108 → S109 → S110 (cùng máy `ps` i5-1235U)

Ba lần đo liên tiếp trên cùng máy, cùng harness (`runs=5`, `warmup=1`), khác nhau ở mã nguồn: S108 (`b9ac4cb1`, log `st417c`), S109 (`d1923e19`, log `st418d`), S110 (`0eb82b36`, log `st419b`). `rustc` của host được nâng từ `1.93.1` lên `1.100.0` từ sau S109, nên cột `rust`/`compile rust` của S110 không so trực tiếp với hai cột trước; cột `vis-vm` và `python` vẫn cùng điều kiện.

| Bài | S108 (rt/wall) | S109 (rt/wall) | S110 (rt/wall) | S110/S108 | S110/S109 |
|---|---:|---:|---:|---:|---:|
| fib_iter | 75.000 / 78.632 | 65.212 / 68.043 | 9.918 / 12.303 | 7.56x | 6.58x |
| fib_rec | 245.000 / 248.594 | 209.428 / 212.187 | 29.039 / 31.418 | 8.44x | 7.21x |
| json_roundtrip | 9.000 / 12.086 | 8.765 / 11.439 | 9.112 / 11.929 | 0.99x | 0.96x |
| map_lookup | 65.000 / 68.174 | 58.624 / 61.412 | 22.401 / 24.830 | 2.90x | 2.62x |
| set_ops | 26.000 / 29.101 | 2.592 / 5.114 | 1.289 / 3.764 | 20.17x | 2.01x |
| sha256_hash | 2.000 / 6.142 | 2.303 / 5.386 | 1.196 / 3.210 | 1.67x | 1.93x |
| sieve | 28.000 / 30.720 | 27.247 / 30.111 | 4.269 / 6.778 | 6.56x | 6.38x |
| sort_records | 3.000 / 6.607 | 3.954 / 6.728 | 2.725 / 5.561 | 1.10x | 1.45x |
| str_transform | 9.000 / 12.009 | 7.905 / 10.053 | 6.965 / 9.376 | 1.29x | 1.13x |
| stream_pipeline | 24.000 / 26.661 | 22.744 / 25.442 | 5.081 / 7.537 | 4.72x | 4.48x |

Kỹ thuật tạo bước nhảy S110 (`ST-419a`/`ST-419b`, VD-501):

- **Khung phẳng** (`ST-419a`): ngăn xếp toán hạng `st_base` và kho `locals` phẳng (`local_base`/`local_len`) trên `Th`, `Frame::loop_ends: Option<Box<HashMap>>` chỉ cấp khi thật cần, pool `reusable_th` cho callback, `Span` dựng lười ở cold path — giảm cấp phát và sao chép mỗi lần gọi.
- **`budget_fast_w` + fast-path `Th::exec`** (`ST-419a`): trừ ngân sách bằng số học nguyên tương đương 100% với đường cũ, `if !self.methods.is_empty()`, `ten_str` 0-alloc; fast-path `CallMethod` (`list.push`/`len`, `map.get`, `set.has`/`add`/`len`), `Index`/`Set` cho `List[Int]`, `Interp(n)` ghi thẳng 1 `String`.
- **Superinstruction `FastOp` trong RAM** (`ST-419a`): dựng một lần từ `f.code` + `decoded_consts` + `budget_fast_w`, **0 đổi VBC1 `VERSION = 2`**; rơi về `orig_pc` chạy từng lệnh gốc khi gặp bất kỳ ngoại lệ/tràn/sai kiểu/hết budget ⇒ giữ parity 100% (`vis-diff 100k lech=0`, stdout sha256 khớp 5 engine).
- **Kiểm toán `ST-419b`**: vá `Instr::BindLocal` bị bỏ sót ở 3 điểm phân tích capture (`closure_mirrors`, `tach_dich`, kiểm “slot bị chạm” của `SkipDeadCapturePrologue`) và thêm **7 test biên** (fallback budget/captured ngắn, `ListPushLocal` tự đẩy + CoW, `MapGetCoalesceInt` phân biệt `None`/thiếu key, tràn số `BinAddRet`/`MulLocalLocalRet`/`RemLocalConstEqConstRet` rơi về trap chuẩn, `CapturedEnv::Shared` read-only vs `Owned` + writeback); không đổi hiệu năng, củng cố tính đúng.

## So sánh ngắn Trước / Sau (Sóng 109 → Sóng 110)

- **Nhóm vòng lặp/đệ quy/sàng/stream tăng tốc 4.5–7.2x**: `fib_iter` 65.212 → 9.918 ms (6.58x), `fib_rec` 209.428 → 29.039 ms (7.21x), `sieve` 27.247 → 4.269 ms (6.38x), `stream_pipeline` 22.744 → 5.081 ms (4.48x). Trung bình nhân `runtime_ms` toàn bộ 10 bài: **15.521 → 5.717 ms (2.71x)**; so với S108 là **19.981 → 5.717 ms (3.49x)**.
- **Nhóm cấu trúc dữ liệu cải thiện 1.1–2.6x**: `map_lookup` 58.624 → 22.401 ms (2.62x), `set_ops` 2.592 → 1.289 ms (2.01x), `sha256_hash` 2.303 → 1.196 ms (1.93x), `sort_records` 3.954 → 2.725 ms (1.45x), `str_transform` 7.905 → 6.965 ms (1.13x).
- **`vis-vm` vượt Python ở `runtime_ms` bài `fib_iter` (0.81x)** và thắng `wall_ms` **9/10 bài** (bài còn lại `fib_rec` 31.418 vs 29.613 ms, chênh 6%); so với Rust `-O` còn 2.85x–45.41x ở các bài có nguồn Rust.
- **Hồi quy nhẹ duy nhất**: `json_roundtrip` 8.765 → 9.112 ms (0.96x, +0.35 ms tuyệt đối) — nằm trong biên nhiễu giữa hai lần đo, không phải hồi quy cấu trúc; ghi nhận để theo dõi ở sóng sau.
- **VM nhanh hơn interp trên cả 10 bài** (interp 2.7–349.7 ms so với VM 1.2–29.0 ms), không hồi quy hành vi.
- **Parity**: `stdout` sha256 khớp tuyệt đối giữa 5 engine ở cả 10 bài; `VIS_DIFF_N=100000 ./bin/vis-diff` cho `lech=0` (95.471/100.000 chương trình chạy được, seed 3523158054); `fuzz_mutate` + `worker_leak_it` 50k sạch.

## Kết quả Sóng 109 (tham chiếu lịch sử)

Đo trên cùng máy `ps` lúc 2026-12-09T01:22:02Z, HEAD `d1923e19`, `vis` sha256 `5384e773ca916fc6a6024a9c1fc7d328c14c5689f61729a99af89ee68c61a524`, loadavg 1.62 / 1.04. Đơn vị: ms. `vis-vm/python` và `vis-vm/rust` là tỉ số `runtime_ms median` của `vis-vm` chia cho engine kia.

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

## Nhận xét khách quan

- Bước nhảy S110 đến từ **thay đổi kiến trúc** (khung phẳng + `budget_fast_w` + superinstruction `FastOp`, `ST-419a`) chứ không phải vi tối ưu lẻ: nhóm vòng lặp/đệ quy/sàng/stream nhanh 4.5–7.2x, nhóm cấu trúc dữ liệu 1.1–2.6x. So với S109, trung bình nhân `runtime_ms` giảm 2.71x; so với S108 giảm 3.49x.
- So với Python 3: VM đã **nhanh hơn** ở `runtime_ms` bài `fib_iter` (0.81x), tiệm cận ở `map_lookup` (1.22x), `sha256_hash` (1.30x), `json_roundtrip` (1.31x), `fib_rec`/`sieve` (1.41x); còn chậm 2.2x–6.1x ở `sort_records`/`str_transform`/`stream_pipeline`/`set_ops`. Ở `wall_ms`, VM thắng 9/10 bài nhờ khởi động nhẹ.
- So với Rust `-O`: khoảng cách còn 2.85x–45.41x (kỳ vọng cho VM ngôn ngữ script có budget/GC); `json_roundtrip` và `sha256_hash` không so được vì Rust `std` không có sẵn thư viện tương ứng.
- `wall_ms` được công bố cùng `runtime_ms` để minh bạch chi phí tiến trình/khởi động.

## Môi trường đo (Sóng 111, chính thức)

| Trường | Giá trị |
|---|---|
| Ngày đo (UTC) | 2026-12-09T04:48:42Z |
| Máy | Linux 7.0.0-44-generic x86_64 |
| CPU | 12th Gen Intel(R) Core(TM) i5-1235U (12 lõi) |
| Loadavg (trước / sau) | 1.80 / 1.67 (yên tĩnh, < 2.0) |
| Git HEAD | `049a9d96` (Sóng 111, sau ST-420c) |
| ViScript | `vis 0.1.0` (release, sha256 `a260723a03b5a54f32142d4044e7c03ec682ee41e442a9d1aca757971b649561`) |
| Python | `Python 3.14.4` |
| Rust | `rustc 1.93.1 (01f6ddf75 2026-02-11)` |
| Số lần chạy | `runs=5`, `warmup=1` |

## Kết quả Sóng 111 (median, vis-vm)

Đơn vị: ms. So với Sóng 110, geomean `runtime_ms` giảm từ 5.717 → 5.300 ms (−7.3%); `set_ops` 1.289 → 1.092 ms, `str_transform` 6.965 → 4.523 ms, `fib_rec` 29.039 → 24.700 ms, `sort_records` 2.725 → 2.623 ms. `fib_iter` tiệm cận Python (0.99x).

| Bài | vis-vm (rt/wall) | python (rt/wall) | rust (rt/wall) | compile rust | vis-vm/python | vis-vm/rust |
|---|---:|---:|---:|---:|---:|---:|
| fib_iter | 10.674 / 13.054 | 10.762 / 19.675 | 1.092 / 1.928 | 145.868 | 0.99x | 9.77x |
| fib_rec | 24.700 / 27.248 | 20.303 / 29.126 | 1.216 / 2.040 | 132.255 | 1.22x | 20.31x |
| json_roundtrip | 7.797 / 10.541 | 3.775 / 18.980 | skip (stdlib 2 chiều) | - | 2.07x | - |
| map_lookup | 21.796 / 24.674 | 19.223 / 30.745 | 6.910 / 7.722 | 261.110 | 1.13x | 3.15x |
| set_ops | 1.092 / 3.454 | 0.210 / 12.771 | 0.321 / 1.109 | 294.613 | 5.20x | 3.40x |
| sha256_hash | 1.289 / 4.201 | 0.845 / 14.212 | skip (stdlib 2 chiều) | - | 1.53x | - |
| sieve | 4.483 / 6.523 | 2.018 / 13.518 | 0.110 / 0.901 | 163.195 | 2.22x | 40.75x |
| sort_records | 2.623 / 5.111 | 1.196 / 26.265 | 0.091 / 0.892 | 241.905 | 2.19x | 28.82x |
| str_transform | 4.523 / 6.854 | 1.431 / 12.934 | 1.503 / 2.317 | 238.184 | 3.16x | 3.01x |
| stream_pipeline | 5.214 / 7.373 | 1.742 / 12.615 | 0.230 / 1.150 | 172.726 | 2.99x | 22.67x |

Kỹ thuật tạo bước nhảy Sóng 111 (`ST-420a`/`ST-420b`/`ST-420c`, VD-503):

- **ST-420a**: tra chữ ký `std.*` O(1) qua `kiem_by_id` (bỏ quét 177 hàm mỗi lời gọi); dispatch `std.*` chỉ-đọc trên lát `&[Value]` (`call_std_slice`) với fast-path VM tại `Instr::CallBuiltin` (0 `pop_n`, 0 `Vec`); `char_count` ASCII O(1) + đếm byte không-continuation; `hex_lower` SHA-256 ghi stack `[u8; 64]`; JSON mã hoá **một lượt** (`json_strict` phát hiện NaN/Inf ngay khi ghi, `decode_strict_boc` gộp `zero_dau` + parse + bọc `Json`, `esc_into` 0 cấp phát trung gian).
- **ST-420b**: `IdHash` + finalizer `mix64` cho `MapIndex`/`SetIndex` (phân bố bucket tốt hơn); `VisSet::contains` thoát sớm ở phần tử khớp đầu tiên; `intersect`/`diff` gom thẳng + `from_unique` dựng chỉ mục **một lần**; `union` `reserve`; `VisMap::get_str` tra khoá `str` không dựng `Value::Str`; `sap_xep_theo_khoa` so `int` trực tiếp.
- **ST-420c**: `Frame` gom `captured`/`writeback`/`loop_ends` vào `Option<Box<FrameExtras>>`, khung thường còn 6 trường nóng (56 byte thay vì ~128); truy cập qua accessor `captured()`/`writeback()`/`loop_ends_mut()`.

> **Đo lại 2026-12-12 (`ST-521a`/`VD-614`)**: nhánh `char_count` ngoài ASCII bằng bộ lọc byte
> đã bị thay bằng `chars().count()` — trên `str.repeat("ế", 250000)` 2000 vòng (50M scalar):
> release **51 → 13 ms** (~3,9×), debug **1227 → 13 ms** (~94×). ASCII vẫn giữ `s.len()` O(1);
> phương thức `str.len` giữ nguyên (`chars().count()`) vì đo release không cải thiện.>
> **Đo lại 2026-12-12 (`ST-522a`/`VD-615`)**: fast-path ASCII cho `str.slice`/`str.char_at` —
> release hậu tố 1M×2000 **1490 → 93 ms** (~16×), chuỗi Việt +3,5%, worst +4,6%; debug hậu tố
> **19,0 → 1,82 s** (~10,6×), worst +28% (chỉ binary debug).

Parity: `VIS_DIFF_N=100000 ./bin/vis-diff` cho `lech=0` (95.471/100.000 chương trình chạy được, seed 3523158054); `fuzz_mutate` + `worker_leak_it` sạch; clippy `-D warnings` toàn workspace PASS.

## Đối chiếu S108 → S109 → S110 → S111 (cùng máy `ps` i5-1235U)

| Bài | S108 (rt) | S109 (rt) | S110 (rt) | S111 (rt) | S111/S108 | S111/S110 |
|---|---:|---:|---:|---:|---:|---:|
| fib_iter | 75.000 | 65.212 | 9.918 | 10.674 | 7.03x | 0.93x |
| fib_rec | 245.000 | 209.428 | 29.039 | 24.700 | 9.92x | 1.18x |
| json_roundtrip | 9.000 | 8.765 | 9.112 | 7.797 | 1.15x | 1.17x |
| map_lookup | 65.000 | 58.624 | 22.401 | 21.796 | 2.98x | 1.03x |
| set_ops | 26.000 | 2.592 | 1.289 | 1.092 | 23.81x | 1.18x |
| sha256_hash | 2.000 | 2.303 | 1.196 | 1.289 | 1.55x | 0.93x |
| sieve | 28.000 | 27.247 | 4.269 | 4.483 | 6.25x | 0.95x |
| sort_records | 3.000 | 3.954 | 2.725 | 2.623 | 1.14x | 1.04x |
| str_transform | 9.000 | 7.905 | 6.965 | 4.523 | 1.99x | 1.54x |
| stream_pipeline | 24.000 | 22.744 | 5.081 | 5.214 | 4.60x | 0.97x |

## Môi trường đo (Sóng 112, chính thức)

| Trường | Giá trị |
|---|---|
| Ngày đo (UTC) | 2026-12-09T06:24:46Z |
| Máy | Linux 7.0.0-44-generic x86_64 |
| CPU | 12th Gen Intel(R) Core(TM) i5-1235U (12 lõi) |
| Loadavg (trước / sau) | 0.67 / 0.72 (yên tĩnh; emulator Android đã tắt) |
| Git HEAD | `536ab0be` (Sóng 112, sau ST-424) |
| ViScript | `vis 0.1.0` (release, sha256 `17441d56f6b8f2f21ab977d5e2aece264171ddf12eeddfc80adaf343bb56e7db`) |
| Python | `Python 3.14.4` |
| Rust | `rustc 1.100.0 (0ef1bc386 2026-11-09)` |
| Số lần chạy | `runs=5`, `warmup=1` |

## Kết quả Sóng 112 (median, 5 engine)

Đơn vị: ms. `interp/vm` là tỉ số `vis-interp` chia `vis-vm` (càng lớn càng cho thấy chọn engine quan trọng). `vm/python`/`vm/rust` là tỉ số `runtime_ms` của `vis-vm` chia engine kia.

| Bài | vis-interp (rt/wall) | vis-vm (rt/wall) | vis-vm-cached (rt/wall) | python (rt/wall) | rust (rt/wall) | interp/vm | vm/python | vm/rust |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| fib_iter | 118.347 / 121.083 | 10.122 / 12.524 | 10.248 / 12.979 | 10.596 / 19.028 | 1.233 / 2.109 | 11.69x | 0.96x | 8.21x |
| fib_rec | 336.460 / 338.750 | 25.020 / 27.484 | 25.323 / 27.082 | 20.242 / 29.155 | 1.233 / 2.272 | 13.45x | 1.24x | 20.29x |
| json_roundtrip | 10.800 / 13.585 | 9.324 / 12.528 | 9.072 / 11.951 | 3.740 / 17.141 | skip (stdlib 2 chiều) | 1.16x | 2.49x | - |
| map_lookup | 82.102 / 84.691 | 22.417 / 24.947 | 22.886 / 24.972 | 17.465 / 26.927 | 7.031 / 8.018 | 3.66x | 1.28x | 3.19x |
| set_ops | 14.696 / 17.302 | 0.669 / 3.070 | 0.673 / 3.122 | 0.190 / 12.051 | 0.330 / 1.201 | 21.97x | 3.52x | 2.03x |
| sha256_hash | 2.980 / 5.658 | 1.208 / 4.419 | 1.277 / 4.490 | 0.832 / 11.651 | skip (stdlib 2 chiều) | 2.47x | 1.45x | - |
| sieve | 40.291 / 42.865 | 3.874 / 6.525 | 4.694 / 8.090 | 1.981 / 11.629 | 0.134 / 1.136 | 10.40x | 1.96x | 28.91x |
| sort_records | 26.557 / 29.400 | 2.110 / 4.811 | 1.997 / 4.421 | 1.133 / 20.758 | 0.093 / 0.994 | 12.59x | 1.86x | 22.69x |
| str_transform | 10.538 / 12.932 | 5.133 / 7.658 | 5.965 / 8.882 | 1.377 / 11.965 | 1.724 / 3.088 | 2.05x | 3.73x | 2.98x |
| stream_pipeline | 24.205 / 26.100 | 2.955 / 5.239 | 2.913 / 5.176 | 1.690 / 12.412 | 0.352 / 1.595 | 8.19x | 1.75x | 8.39x |

Kỹ thuật tạo bước nhảy Sóng 112 (`ST-421a..d`, `ST-422..424`, VD-505):

- **ST-421a**: `.stream()` **chia sẻ** `Rc<Vec<Value>>` của nguồn (0 copy, CoW giữ đúng ảnh chụp cũ); `take(0)` chốt `done` lúc dựng; bỏ clone closure mỗi phần tử; `FrameExtras` cấp lười (`None` khi không capture/writeback) — bớt 1 `malloc`/callback; `list.sort` bớt 1 lần copy.
- **ST-421b**: 5 `FastOp` mới — `SetAddLocal`, `SetHasLocalJumpFalse`, `RemLocalConstAssign`, `DivRemConstAssign`, `AddModConstAssign` (giữ đúng `steps`/`budget`, rơi về chuẩn khi sai kiểu/tràn/số âm).
- **ST-421c**: `fast_interp` tự viết itoa (0 `core::fmt`) + `with_capacity` sát sức chứa; `str.len()` ASCII fast-path.
- **ST-421d**: `VisMap::insert` băm **một lần**; `VisSet`/`VisMap::clone` giữ chỉ mục băm (memcpy thay vì băm lại N phần tử sau CoW).
- **ST-422**: tách `Frame`/`FrameExtras`/`CapturedEnv` sang `vm/frame.rs`; `vm.rs` 1.042 → 914 dòng.
- **ST-423**: `eval_vm_func_1_fast` cho lambda 1 đối số dạng `*Ret` (bỏ cả prologue capture, 0 `Th`/0 khung/0 `Box`), charge `steps`/`budget`/`dinh` y hệt; +5 unit test biên.
- **ST-424**: tách `FastOp`/`CmpKind` sang `vm/fast_op.rs` giữ R1 ≤ 1.000 dòng; 8/8 cổng + đo lại.

## So sánh S111 → S112 (official, cùng máy & quy trình)

| Bài | S111 (rt) | S112 (rt) | Δ |
|---|---:|---:|---:|
| fib_iter | 10.674 | 10.122 | −5,2% |
| fib_rec | 24.700 | 25.020 | +1,3% |
| json_roundtrip | 7.797 | 9.324 | +19,6% |
| map_lookup | 21.796 | 22.417 | +2,8% |
| set_ops | 1.092 | 0.669 | **−38,7%** |
| sha256_hash | 1.289 | 1.208 | −6,3% |
| sieve | 4.483 | 3.874 | **−13,6%** |
| sort_records | 2.623 | 2.110 | **−19,6%** |
| str_transform | 4.523 | 5.133 | +13,5% |
| stream_pipeline | 5.214 | 2.955 | **−43,3%** |
| **geomean** | **5.300** | **5.096** | **−3,8%** |

`json_roundtrip`/`str_transform` nhích xấu trong bảng official là **nhiễu lập lịch P/E-core** (đo không ghim CPU): A/B ghim 1 nhân P cho `json` +1,0% và `str_transform` −4,2% (xem bảng dưới). Bảng official giữ nguyên quy ước "không ghim CPU" để so sánh được với S108–S111.

## Hiệu ứng thực (A/B ghim 1 nhân P, 11 vòng, min-of-median)

Cùng binary gốc `61138b2a` (dựng debuginfo) và binary Sóng 112, chạy xen kẽ trên **một nhân P** để loại nhiễu lịch:

| Bài | Trước | Sau | Δ |
|---|---:|---:|---:|
| fib_iter | 6.877 | 6.990 | +1,6% |
| fib_rec | 20.526 | 20.704 | +0,9% |
| json_roundtrip | 5.627 | 5.682 | +1,0% |
| map_lookup | 17.834 | 17.778 | −0,3% |
| set_ops | 623 | 447 | **−28,3%** |
| sha256_hash | 669 | 526 | **−21,4%** |
| sieve | 2.597 | 2.432 | −6,4% |
| sort_records | 1.638 | 1.281 | **−21,8%** |
| str_transform | 2.808 | 2.691 | −4,2% |
| stream_pipeline | 3.532 | 1.983 | **−43,9%** |
| **geomean 10 bài** | | | **−14,4%** (bản scale 10×: −15,3%) |

## Nhận xét khách quan (Sóng 112)

- **Chọn engine quan trọng hơn mọi tối ưu vi mô**: `vis-interp` chậm hơn `vis-vm` **1,16×–22×** (geomean ~7×). Từ `v0.1.1`, `vis run`/`vis test` mặc định **VM (+cache)**; `--interp` là engine tham chiếu/debug. Bảng dưới đo trực tiếp `vis-vm`; cột `vis-interp` giữ để so sánh engine.
- **KPI Sóng 112**: geomean official **5,096 ms** (mục tiêu ≤ 3,8 ms — **chưa đạt**; đo ghim nhân cho thấy mức thật ~2,4 ms cho 6/10 bài nhưng quy ước công bố là không ghim); `runtime_ms` thắng Python **1/10** (fib_iter 0,96×; map_lookup 1,28× và fib_rec 1,24× đã tiệm cận); `wall_ms` thắng Python **10/10**.
- **Còn chậm hơn Python** tập trung ở: `set_ops` 3,52× (hash index), `str_transform` 3,73× (split/replace cấp phát), `json_roundtrip` 2,49× (dựng cây 2 lượt), `sieve` 1,96× (dispatch + bit/list), `sort_records` 1,86× (record 5 alloc + closure). Đó là các ST tiếp theo của Chặng 1–2.
- **Bất biến giữ nguyên**: 0 `unsafe`, 0 dep Cargo mới, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `R8 = 37/40`, max `src/` 996 dòng, `BLOCK_COUNT = 31`.

## Tái lập trên máy của bạn

Yêu cầu: Python 3, Rust toolchain (có `rustc`), và binary `vis`.

```sh
# dựng binary release
cargo build --release -p vis-cli --bin vis

# tự kiểm parity stdout 12/12 (nhanh)
./bin/vis-bench-compare --self-test --bin target/release/vis

# đo đầy đủ (giống lần công bố) và xuất JSON/Markdown
mkdir -p /tmp/visbench
bin/vis-lock -- ./bin/vis-bench-compare --bin target/release/vis --runs 5 --warmup 1 --json > /tmp/visbench/bench.json
bin/vis-lock -- ./bin/vis-bench-compare --bin target/release/vis --runs 5 --warmup 1 --markdown > /tmp/visbench/bench.md
```

Ghi chú: giữ máy yên tĩnh (`loadavg < 2.0`) khi so sánh số; không ghim CPU. Kết quả thô của lần công bố Sóng 110 nằm ngoài repo tại thư mục log cá nhân `st419b-bench-compare.{json,md}` kèm `.sha256` (`json` sha256 `e0316f20…6cdb563c`, `md` sha256 `e7415137…effdfedd`); lần đo Markdown lặp lại cho kết quả tương đương (ví dụ `fib_iter` 10.102 ms, `fib_rec` 31.653 ms).
