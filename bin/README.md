<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Công cụ trong `bin/`

| Tệp | Việc | Ai dùng |
|---|---|---|
| `vis` | chạy chương trình `.vis` (shim gọi `crates/vis-cli`) | mọi người |
| `vis-dev` | cổng phát triển: `check`, `gate --fast`, `core-test`, `nightly`, `doc-examples`, `rules` | người đóng góp |
| `vis-docs-check` | cổng tài liệu: liên kết tương đối, index archive/DECISIONS, trần `STATE`/`ROADMAP`/`HOST`/`SO-NO` (`--self-test`) | người đóng góp |
| `vis-state-check` | đối chiếu số liệu sống (`API-STD`, `API-CODES`, QUEUE, R8, tệp `src/` lớn nhất) với `ACTIVE`/`STATE`/`ROADMAP`, phiên bản 3 điểm/4 nơi, số SPEC/WASI/bench, token tài liệu lỗi thời (ST-885), mốc phiên bản Cargo trên tài liệu phát hành + chặn tuyên bố phiên bản cũ hiện hành (ST-1247); là R11 của `vis-dev rules` (`--root`, `--quiet`) và có parity-guard chống test parity VM–VM tái phát (ST-1012) | người đóng góp |
| `vis-release` | build + stage artifact phát hành `vis` + đóng gói `channel-*.json`/`SHA256SUMS` (không kèm `test-child`); **`visup` build riêng** `cargo build --release -p vis-up --bin visup --features net-sig` | phát hành |
| `vis-release-assets` | lắp 13 asset từ stage 4 host + `.vsix` có sẵn (kiểm sha/size–channel, Identity vsix, `date`, `SHA256SUMS` 12 dòng; fail-closed); không build/tag/push | phát hành |
| `vis-diff` | so sánh kết quả hai lần chạy (differential) | kiểm thử |
| `vis-parity-sem` | chạy toàn bộ `test/sem` (`.out`/`.err`) trên **cả interp và VM**, so exit/stdout/mã lỗi; lệch ⇒ exit 1 (`--filter`, `--jobs`, `--with-conformance`) | kiểm thử |
| `vis-bench` | đo `test/bench/*.vis` trên binary release: interp + VM (mặc định), median/p90 + sha256, `--json` | đo hiệu năng |
| `vis-bench-compare` | so sánh `test/bench/compare/*` giữa ViScript (interp/VM/VM-cached), Python 3 và Rust (`--json`/`--markdown`, `--self-test`) | đo hiệu năng so sánh |
| `vis-dag-check` | khoá DAG 5 tầng: cấm cạnh xuôi tầng / cùng tầng sai DAG (24 crate) | kiểm thử / kiến trúc |
| `vis-vscode-check` | kiểm định ngoại tuyến extension VS Code (`package.json`, grammar TextMate, `extension.js`) | kiểm thử / công cụ |
| `vis-vscode-pack` | đóng gói `.vsix` ngoại tuyến tái lập SHA-256 (`--verify`) | phát hành / công cụ |
| `vis-soak` | chạy lặp nhiều vòng để tìm lỗi chập chờn | kiểm thử |
| `vis-lock` | giữ khoá `~/.vifast-measure.lock` khi đo thời gian (macOS không có `flock`) | đo hiệu năng |
| `vis-remote` | chạy lệnh trên máy `mps`/`psvn` qua ssh (máy chủ đạo `ps` chạy tại chỗ), log ngoài repo, đọc mã thoát từ tệp | đo đa nền |
| `vis-linux` | chạy cổng trong container Linux | đo đa nền |
| `vis-targets` | kiểm crate `vis-host-*` theo nền; `--wasm` đo lại runtime WASI (mặc định chỉ in mốc lần cuối, không giả vờ vừa đo) | kiểm thử |
| `vis-host-suite` | bộ kiểm host (Linux/Windows) | kiểm thử |
| `vis-wasm-sem` | chạy bộ ngữ nghĩa `test/sem` trên `wasm32-wasip1` (tự build khi wasm thiếu/cũ; `--allow-fail`/`--allow-oracle-drift` chỉ để ghi nợ) | kiểm thử |
| `vis-wasm-suite` | smoke suite `vis-host-wasm` trên `wasm32-wasip1` (tự build khi wasm thiếu/cũ; `--no-build` để dùng bản có sẵn) | kiểm thử |
| `vis-wasm-conformance` | chạy `test/conformance/**` trên `wasm32-wasip1` cho **cả interp + VM** (self-check cờ lạ/engine) | kiểm thử |
| `vis-gc-targets` | canh đĩa ≥10/15 GB, dọn `target/` worktree đã merge/cũ (mặc định dry-run) | vận hành |
| `vis-jobs` | liệt kê/kiểm tiến trình nền; `--protect <pid>` khi cố ý giữ | vận hành |
| `vis-status` | bảng điều khiển nhanh HEAD/đĩa/target/job/journal | vận hành |
| `vis-gate-windows` | `--quick`/`--full` chạy cổng Windows qua `vis-remote` | kiểm thử |
| `vis-gate-macos` | `--quick`/`--full`/`--dry-run`/`--self-test` chạy cổng macOS arm64 qua `vis-remote mps` (HEAD guard + `vis-lock`, Python 3.9+) | kiểm thử |
| `_vis-toolchain.sh` | helper nội bộ: chọn cargo/rustup và biến môi trường cho các script khác | nội bộ |

Quy ước: mọi script có header SPDX `#`, log mang mã task (`ST-##`), không ghi đè log cũ.

**Mã thoát & chống PASS giả (`ST-314a`, 2026-11-25)**: `vis-wasm-sem` exit **1** khi có ca FAIL
hoặc khi `--filter` không khớp ca nào (`--allow-fail` chỉ để ghi nhận nợ đã biết, không dùng cho
cổng); `vis-wasm-suite`/`vis-wasm-conformance` coi **0 ca chạy** là FAIL; `vis-wasm-conformance` assert cả ca `.trap` (exit ≠ 0 + stdout + mã trong stderr); `vis-gate-windows` so HEAD repo máy đích với HEAD cục bộ (lệch ⇒ exit 6, `VIS_GATE_WINDOWS_ALLOW_HEAD_MISMATCH=1` để override); `vis-wasm-suite` chỉ định
`--runtime <tên>` mà thiếu runtime ⇒ exit **2**; `vis-remote` xoá marker `.exit` cũ trước mỗi lần
chạy và chỉ đọc marker trong phần log mới; `vis-gc-targets`/`vis-jobs` từ chối dọn/OK khi `df`/`ps`
lỗi; `vis-dev` từ chối cờ lạ thay vì bỏ qua.

**Phát hành (VD-259)**: `crates/vis-cli` có bin test-support `test-child`; Cargo không cho ẩn bin
khỏi `cargo build --release`/`cargo install` mà vẫn giữ `CARGO_BIN_EXE_test-child`. Vì vậy **không**
phát hành bằng `cargo build --release` trần. Dùng `./bin/vis-release` (hoặc tường minh
`cargo build --release -p vis-cli --bin vis`); `test/release/run.sh` canh metadata `release-bins`
và chứng minh staging không chứa `test-child`.
