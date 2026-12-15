<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-032 — `assert_eq`/`assert_ne`/`assert_err`, `bench fn`/`vis bench` & `time.monotonic_ns`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-904` (Agent 0, 2026-12-15); thi công `ST-878` (tinh chỉnh theo `VD-902`) |
| **Căn cứ** | `VD-892` §Pha 5 (`ST-878`); `VD-129` (tương thích API); `SPEC.md` §3.1/§3.2/§9 |
| **Phạm vi** | **Additive**: thêm `time.monotonic_ns` (`API-STD` **456 → 457**, module giữ **29**); thêm 3 builtin `assert_*` (không thuộc `API-STD`); thêm cú pháp `bench fn` + lệnh `vis bench`; **0** `API-CODES` mới (`59`); **0** package Cargo mới, **0** `unsafe`; giữ `VBC1 VERSION = 2`, `Value = 32 B` |

---

## 1. Builtin kiểm thử `assert_eq` / `assert_ne` / `assert_err`

- `assert_eq(a, b[, msg])` so ngữ nghĩa bằng đúng `Value::eq_value` (cùng `==`); khác ⇒ trap
  `VS0501` (`exit 101`). `assert_ne(a, b[, msg])`: trái `==` phải ⇒ trap kèm `trái == phải = …`.
- Diff cấu trúc đệ quy khi `assert_eq` sai (tối đa **8** mục, có `… (còn khác biệt khác)`):
  - `$` gốc; list `$[i]` (kèm dòng `độ dài trái n ≠ phải m` nếu lệch);
  - map `$["k"]` (khoá sắp theo `show` tất định; thiếu ở phải/trái);
  - record `$.field` (sắp trường; thiếu ở phải/trái);
  - enum cùng tên/biến thể `$::Variant.i`; lệch biến thể/tên ⇒ in `trái = …, phải = …`;
  - `bytes` nêu vị trí byte đầu tiên khác; kiểu khác nhau ⇒ `trái = <show>, phải = <show>`.
- `assert_err(result[, msg])` chỉ chấp nhận `Result.Err`; `Ok(v)` ⇒ trap `assert_err thất bại… nhận
  Ok(v)`; giá trị không phải `Result` ⇒ trap `assert_err cần Result, được …`. Thông điệp tuỳ chọn
  `msg: str` được kiểm kiểu (`VS0412`/`VS0401`), chèn sau tên assert.
- Ba tên là builtin **chỉ gọi được** (`BUILTIN_GOI_DUOC`, `SIGS` min/max), không phải từ khoá;
  không phải `must_use`; hoạt động giống nhau ở interp và VM (cùng phép trap `VS0501`).

## 2. `bench fn` và `vis bench`

- Cú pháp: `bench fn <tên>():` — từ khoá mềm `bench` chỉ khi đứng đầu item và token kế là `fn`
  (như `test fn`); CST `BenchDecl`, HIR `FnKind::Bench`, không tham số, không kiểu trả, thân `suite`.
  Không được `vis run`/`vis test` chạy; được thấy `pub(pkg)` cùng gói (`use ./`, `../`) trong mọi
  tệp cùng gói (kể cả bench), còn xuyên `pkg.*`/gói khác vẫn bị `VS0301` (thay `pub(test)` đã bỏ
  ở `v0.7.0` theo `ADR-033`).
- `vis bench [--vm|--interp] [--strict-caps|--no-strict-caps] [--cap <spec>] [--filter <substr>]
  [--list] [--json] [--json-out <path>] [--warmup <N>] [--iters <N>] [--samples <N>] [thư mục|tệp]`
  (mặc định VM, quét `.vis` đệ quy, bỏ `.git`/`target`/`node_modules`/`.vis`/`vendor`).
- Cách đo **tất định**: mỗi mẫu là tiến trình con `vis run --no-cache --bench-entry <tên>
  --bench-warmup <W> --bench-iters <I> <tệp>` (giữ đường dẫn tệp gốc); bộ biến đổi trong bộ đệm
  đổi tên `bench fn` được chọn thành `__vis_bench_than`, đổi tên `fn main` sẵn có và sinh `fn main`
  chạy `W` vòng khởi động + `I` vòng đo bằng `time.monotonic_ns()` **bên trong tiến trình**, in
  `__VIS_BENCH_NS__=<ns>`. Không tính thời gian nạp/khởi động; bench tự `print` không lọt stdout.
- Mặc định `--warmup 2`, `--samples 5`; không `--iters` ⇒ hiệu chỉnh một lần (1 vòng) tới ~50 ms/
  mẫu (trần 50 triệu vòng); có `--iters` ⇒ cố định mọi mẫu. Kết quả mỗi bench: `min`/`median`/
  `p95` (thứ hạng gần nhất trên mẫu đã sắp)/`max`/`mean` ns/vòng. Thứ tự = tệp (sắp xếp) rồi thứ tự khai báo; `--filter` lọc theo tên bench hoặc
  đường dẫn hiển thị.
- Đầu ra bảng: `bench <tên> (<tệp>): iters=<n> samples=<s> min=<ns>ns median=<ns>ns p95=<ns>ns
  max=<ns>ns mean=<ns>ns`; `--json`/`--json-out`: `{"total","ok","failed","benchmarks":[
  {"name","file","ok","iters","samples","min_ns","median_ns","p95_ns","max_ns","mean_ns",
  "message"}]}`. `--list` in tên (hoặc
  `{"benchmarks":[…]}` với `--json`). Exit: `0` thành công, `1` có bench trap/lỗi, `2` lỗi dùng/
  không tìm thấy đường dẫn.
- `fn main` trong tệp vẫn được giữ (đổi tên khi chạy bench) nhưng không chạy.

## 3. `time.monotonic_ns() -> int`

- Thêm vào module `std/time` (14 hàm, thêm 1; module vẫn **29**): mốc đơn điệu cùng nguồn
  `Instant` với `time.monotonic_ms()`, đơn vị nano-giây; trả `int` (bão hoà theo `as_nanos() as i64`).
  Dùng cho đo độ phân giải dưới mili-giây và micro-benchmark; không liên quan giờ tường.

## 4. Kiểm chứng

- `crates/vis-cli/tests/stdlib_it/st878_assert_bench.rs`: 2 ca — `assert_eq/ne/err` parity
  interp ≡ VM (list lồng, map, record, enum, bytes/độ dài, thông điệp tuỳ chọn, lỗi kiểu/argc) và
  `vis bench` (interp + VM, `--list`, `--filter`, `--json`/`--json-out`, tự hiệu chỉnh iters,
  `vis test` không chạy bench, `vis fmt` giữ `bench fn`, bench lỗi ⇒ exit 1).
- `host_parity` gọi `time.monotonic_ns` (`HOST_69` 113→114); `stdid_tests` khoá `457/29`;
  `[ST-00]` regen `API-STD.txt` sau `VD-904`; cổng `gate --fast`, `vis-diff 100k` (`lech=0`),
  clippy workspace, `vis-targets --wasm`.
