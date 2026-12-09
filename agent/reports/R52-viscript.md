<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R52 — Báo cáo ViScript (Sóng 118 · `std.env` + `std.io`)

- **Round:** R52
- **HEAD:** `87d13c1f`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-432a..b` trên `plan/std-sys-a` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 118 mở nhóm API chạm OS đầu tiên của Chặng 1: `std.env` (7 hàm) và `std.io`
(3 hàm), qua hai trait host mới `EnvHost`/`IoHost` cộng accessor mặc định `None`
trên `Host`. Native CLI cài `EnvHostNative`/`IoHostNative`; WASI/không host trả
`VS0604` nhất quán với `fs`/`net`/`db`. API-STD 208 → **218 hàm**, `MODULES` 15.

Cặp subagent Beam/Iceman đã đối chiếu trước khi code. Iceman khuyến nghị tách `std.io`
sang sóng sau vì lo buffer/worker; quyết định giữ cả hai nhưng chốt ranh giới rõ:
`eprint*` ghi **stderr thật** (không đụng buffer `stdout`), worker `>1` chưa mang host
nên `std.env/io` trả `VS0604` (cùng giới hạn fs/net ở worker), env non-UTF8 không làm
panic/không trap dữ liệu.

## 2. Kết quả A/B

Sóng này không đo hiệu năng (chỉ thêm trait + stdlib, không chạm FastOp/VM/VBC1).
`cargo test --workspace` PASS xác nhận không hồi quy; `vis-diff 100k lech=0` xác nhận
hai engine vẫn tương đương trên toàn bộ chương trình sinh.

## 3. Thay đổi

- **`ST-432a`**:
  - `crates/vis-core/src/host/{env,io}.rs`: `EnvHost` (get/has/vars/os/arch/home_dir/
    temp_dir) + `IoHost` (eprint/eprintln/is_tty), `&mut self`, không `Send/Sync`.
  - `Host::env()/io()` mặc định `None`; `vis-host-native::{env,io}` cài native:
    `var_os`/`vars_os` (không panic non-UTF8), `HOME`/`USERPROFILE`,
    `temp_dir` trả `Result`, stderr `write_all`, `stdout().is_terminal()`.
  - `std.env`: `get -> str?`, `has -> bool`, `vars -> map[str,str]` (sắp tên),
    `os/arch -> str`, `home_dir -> str?`, `temp_dir -> Result[str, Error]`.
  - `std.io`: `eprint/eprintln -> Result[(), Error]`, `is_tty -> bool` (stdout).
- **`ST-432b`**:
  - Wiring `_sys` cho interp (`run_with_hosts_caps_sys`,
    `run_async_with_hosts_caps[_backend]_sys`) và VM (`run_with_full_hosts_caps_sys`,
    `run_async_with_full_hosts_caps[_backend]_sys`); hàm cũ giữ chữ ký, delegate `None, None`.
  - CLI truyền `EnvHostNative`/`IoHostNative` cho cả hai engine, sync + async;
    worker `>1` giữ `None` ⇒ `VS0604` (ghi rõ).
  - Test: unit `st420a_tests` (vars sắp tên, biến rỗng, lỗi `temp_dir`/stderr ⇒ `Err`,
    thiếu host ⇒ `VS0604`), CLI parity `stdlib_it/env_io.rs`, cập nhật
    `std_fs_bao_st27` (CLI + stdlib_it) vì `std.io` không còn hoãn.
  - Tài liệu: `SPEC` §8.3, `COMPATIBILITY`, `README`, `CHEAT-SHEET`, `API-STD` 218.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS** (gồm `fuzz_mutate`, `worker_leak_it`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 66,2 s).
- `./bin/vis-targets --wasm`: **PASS** (WASI conformance 400×2, 0 hỏng).
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows `vis-remote psvn` gate: **PASS** (`exit=0`, log đầy đủ
  `/home/ps/vislogs/s118-psvn-gate-full.log`).

## 5. Ghi chú

- `Host` vẫn object-safe: chỉ thêm method trả `Option<&mut dyn ...>`, không generic.
- `std.env.vars` bỏ mục non-UTF8 và sắp theo tên; `has` vẫn `true` cho biến có mặt
  nhưng giá trị không đọc được — `get` trả `None`, người dùng phân biệt được.
- `std.io.eprint*` không đi qua buffer `stdout` nên không phá tính tất định của `print`;
  `is_tty` chỉ xét stdout, pipe/CI ⇒ `false`.
- Worker `>1` và WASI chưa cài host ⇒ `VS0604`; đây là giới hạn có chủ đích của sóng,
  không phải lỗi im lặng.

## 6. Việc tiếp theo

- **Sóng 119 `plan/std-http-v2`**: `HttpResp`, `http.request`, `post/post_json/put/patch/
  delete/get_resp`, gzip/chunked, `cap[Net]`, SSRF/redirect an toàn; E2E mock TCP;
  chuẩn bị mốc **`v0.2.0`**.
- Các API còn lại của Chặng 1 (`std.proc`, `read_stdin`, `time.sleep_ms`) sau khi chốt
  thiết kế timeout/cancel/frame.
