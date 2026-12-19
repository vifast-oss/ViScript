<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Bộ kiểm trong `test/`

| Thư mục / tệp | Nội dung |
|---|---|
| `std/` | ví dụ + kết quả mong đợi cho thư viện chuẩn (`.vis` + `.out`) |
| `conformance/` | corpus **dữ liệu** chạy cả interp và VM byte-by-byte (`crates/vis-conformance`): `.vis` + `.out` (stdout chính xác) / `.err` (ca lỗi **tĩnh**, mã chẩn đoán) / `.trap` (ca lỗi **lúc chạy**, mã chẩn đoán, exit ≠ 0) / `.exit` (mã thoát) / `.fmt` (fmt bất động). `.err` và `.trap` loại trừ nhau; `.skip-windows` = ca có kỳ vọng POSIX, bỏ qua trên Windows (corpus đếm riêng) |
| `doc-examples/` | khối ví dụ sinh từ `docs/ViScript-thiet-ke.md` (kiểm bằng `vis-dev doc-examples`); tên fixture là **slug ổn định** `doc-<tài-liệu>-<tiêu-đề>-<số-thứ-tự>.<ext>` (#151/ST-289), không theo số dòng |
| `report/` | `check_report.py` + `gen_report_json.py` + `gen_decisions_index.py` + fixture cho báo cáo đợt (`agent/reports/R##-viscript.json`) |
| `wasm/` | `st300-sem-native-baseline.sh` — tái lập baseline interp↔VM native cho `test/sem` |
| `bench/` | 11 bài đo nội bộ ViScript (`vis-bench`) và 11 bài so sánh đa ngôn ngữ (`bench/compare/`, dùng với `bin/vis-bench-compare`) |
| `fixtures/` | `run_fixtures.sh` — ca âm cho luật cấu trúc R1–R10 |
| `gate/` | danh sách từ khoá/cú pháp cấm `cu-cam.txt` (luật R6) và cấu hình cổng |
| `release/` | `run.sh` — canh artifact phát hành chỉ có `vis` (không `test-child`) |
| `toolchain/` | `run.sh` — pin `rust-version`/`rust-toolchain.toml`/hạ tầng khớp `Cargo.toml` |
| `visup/` | bộ kiểm script cài đặt `install.sh`/`install.ps1` và quy trình `visup` |
| `check/`, `cmd/`, `expr/`, `fmt/`, `host/`, `modules/`, `pkg/`, `plugin-wasi/`, `sem/` | fixture theo từng mảng chức năng |
| `cheatsheet/` | doc-test của `CHEAT-SHEET-ViScript.md` — mỗi `.vis` là một chương trình hoàn chỉnh từ ô ✔ (chạy bởi `crates/vis-cli/tests/cli_it/cheatsheet.rs`) |
| `readme-examples.py` | kiểm toàn bộ các khối mã ViScript trong `README.md` bằng `vis check` |
| `support/` | helper dùng chung cho test tích hợp (`vis_test_support.rs`) |
| `doc_excluded.rs` | danh sách khối ví dụ **không** chạy (được `include!` từ test) |

Chạy toàn bộ: `./vis-dev gate --fast` (hoặc `cargo test --workspace`).

Các suite e2e nằm tại crate chủ (`vis-lsp`, `vis-pkg`, `vis-loader`, `vis-host-native`,
`vis-plugin-host`, `vis-up`) và gọi binary `vis`/`test-child` của workspace qua
`test/support/vis_test_support.rs`; `cargo test --workspace` build sẵn hai binary đó. Chạy riêng
một package phải build trước: `cargo build -p vis-cli --bins` (hoặc đặt `VIS_BIN`/`VIS_TEST_CHILD`).

**Core không SQLite** (`--no-default-features`): dùng `./vis-dev core-test`. Lệnh này build
`vis`/`test-child` core vào **target riêng** (`target/core-test`, đổi bằng `VIS_CORE_TARGET_DIR`)
rồi mới chạy test, nên không giẫm lên `target/debug/vis` của gate default. Chạy
`cargo test -p vis-cli --no-default-features` **một mình** vẫn cần build core trước
(`cargo build -p vis-cli --no-default-features --bin vis --bin test-child`) — nếu không, nó có
thể dùng binary `vis` còn sót từ cấu hình default.

**Host POSIX thật** (Unix): `crates/vis-host-native/tests/host_posix_real.rs` chạy `/bin/echo`,
`/usr/bin/grep`, `/bin/sh -c "exit 3"`, `/usr/bin/printf` thật trên cả interp và VM. Nó nằm
trong `cargo test --workspace`, và `bin/vis-host-suite` gọi tường minh trên Unix (Windows bỏ qua,
dùng `test-child`).
