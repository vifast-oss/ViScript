<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# vis-host-wasm — host WASI cho ViScript (`v0.1.0`)

Workspace **riêng** (`0.1.0`, `exclude` khỏi workspace chính) chứa host WASI thật cho
`wasm32-wasip1` và runner **một tệp hoặc module đa tệp** `vis-wasm-run` (nối `vis-loader`).

## Phạm vi

| Thành phần | Việc làm |
|---|---|
| `fs::WasiFs` | `FsHost` chỉ trong **preopen**: đọc/ghi/list/walk/copy/rename/metadata; preopen `@ro` từ chối ghi; chặn `..`, symlink trỏ ra ngoài, đường dẫn ngoài preopen bằng `VS0604` |
| `dong_ho` | wall clock + monotonic qua `SystemTime`/`Instant` (WASI `clock_time_get`) |
| `stdio::Stdio` | ghi thật ra stdout/stderr, hoặc gom bộ đệm để test; broken pipe là lỗi trả về |
| `tu_choi::{TuChoiNet,TuChoiProc,TuChoiDb}` | từ chối rõ `net` / `proc` / `sqlite`, không panic |
| `runner::chay` / `chay_tep` | pipeline `parse → lower → tyck → (compile) → interp\|VM`; `chay_tep` nạp đa tệp bằng `vis-loader` (`use ./x`) |
| `src/bin/vis-wasm-run.rs` | binary chạy trên native và `wasm32-wasip1` |

Crate đặt `#![forbid(unsafe_code)]`; không dependency ngoài các crate lõi ViScript.

## Dùng

```bash
# native — một tệp hoặc đa tệp (`use ./util` đọc cạnh tệp chính)
cargo run --bin vis-wasm-run -- --interp --preopen /data=$PWD/data data/prog.vis
cargo run --bin vis-wasm-run -- --vm     --preopen /data=$PWD/data data/prog.vis

# wasm (khi có wasmtime CLI)
cargo build --release --target wasm32-wasip1
wasmtime run --dir "$PWD/data::/data" --env VIS_WASM_PREOPENS=/data \
  target/wasm32-wasip1/release/vis-wasm-run.wasm -- --interp /data/prog.vis
```

Cú pháp preopen: `guest[=host][@ro]`, lặp lại được. Không có `--preopen` ⇒ đọc
`VIS_WASM_PREOPENS` (`guest[:guest@ro…]`) và (trên wasm) mục `guest::host` do wasmtime chèn.
Không có preopen nào ⇒ `std.fs` bị từ chối **rõ** (`VS0604`), không panic.

Đường dẫn tương đối giải theo **preopen đầu tiên**; chương trình nhiều preopen nên dùng đường dẫn
tuyệt đối. Guard là **không gian người dùng** (canonicalize + kiểm thành phần), không phải Landlock;
hàng rào cứng trên WASI vẫn là preopen của runtime.

## Kiểm

```bash
cargo test                        # suite unit/integration native (preopen/deny/symlink/ro/clock/stdio/parity/đa tệp)
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-wasip1
../bin/vis-targets --wasm         # suite 28/28, vis-wasm-sem 390/390, vis-wasm-conformance 400×2
```

`bin/vis-wasm-suite` chọn runtime theo thứ tự `wasmtime` CLI → Python `wasmtime` → Node `node:wasi`;
thiếu cả ba ⇒ in `BLOCKED-ENV` (exit 0, trừ `--require-runtime`). Không tự tải binary nguồn lạ.
