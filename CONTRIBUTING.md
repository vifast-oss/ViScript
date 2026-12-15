<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Góp ý & phát triển ViScript

Cảm ơn bạn muốn đóng góp! Dưới đây là những việc tối thiểu để thay đổi được nhận.

## 1. Cài đặt

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./bin/vis-release   # build + stage target/vis-release/vis (CHỈ vis, không test-child)
./vis run web/server/static/content/examples/xin-chao.vis
```

Cần: Rust `1.100.1` (ghim tại `rust-toolchain.toml`, kèm `rustfmt` và `clippy`), `python3` (cho bộ kiểm báo cáo và `test/readme-examples.py`), `git`.

## 2. Trước khi gửi thay đổi

Chạy **cổng bắt buộc** (khoảng 3–5 phút trên máy thường):

```sh
./vis-dev gate --fast
```

Cổng kiểm: định dạng (`cargo fmt`), `cargo clippy --workspace --all-targets -- -D warnings`, luật cấu
trúc **R1–R10** (`./vis-dev rules`), kiến trúc **DAG 5 tầng / 24 crate** (`./bin/vis-dag-check`),
`rustdoc -D warnings`, `readme-examples`, `vis-vscode-check`, ca âm tự kiểm, `vis explain`, fixture
báo cáo, `doc-examples`, build, đóng gói phát hành (`test/release/run.sh`), và **toàn bộ test**
(`cargo test --workspace`).

Chỉ gửi khi cổng **PASS**. Không sửa kỳ vọng/ngưỡng của test để lấy xanh.

Thay đổi chạm feature/dependency/nền tảng: chạy thêm `./vis-dev core-test` (cấu hình
`--no-default-features`, target riêng nên không đua với gate default) và `./bin/vis-targets`.

Thay đổi chạm **compiler/runtime/VM** (lowerer, codegen, VM, thư viện chuẩn): chạy thêm hai bước
đối chiếu, cả hai phải **0 lệch**:

```sh
VIS_DIFF_N=100000 ./bin/vis-diff            # chương trình sinh tự động: interp ≡ VM
./bin/vis-parity-sem --with-conformance --jobs 8   # test/sem + test/conformance: interp ≡ VM
```

Hai bước này **không** nằm trong `gate --fast` (tốn hàng trăm tiến trình); `vis-parity-sem` lệch
in `not ok - <tệp>` và exit 1, còn 0 ca khớp `--filter` là exit 2 (chống PASS rỗng).

## 3. Quy ước

- **Commit**: `[ST-###] <tóm tắt tiếng Việt có dấu UTF-8>` (hoặc `[ST-00]` cho thay đổi tài liệu/kiến trúc).
- **Không** `unsafe` (R2), **không** thêm crate ngoài allowlist giấy phép, **không** `#[ignore]`/`#[should_panic]`.
- Mỗi tệp có header SPDX (R3): `//` cho Rust, `#` cho shell/`.vis`/`.toml`, `<!-- -->` cho Markdown.
- Tệp mã nguồn ≤ 1.500 dòng (luật R1; hướng tới ≤ 1.000 dòng trong `src/`).
- Luật chống phình test binary **R8**: tổng số tệp `.rs` cấp 1 trong `crates/*/tests/` ≤ 40 (`crates/vis-cli/tests ≤ 15`); ca tích hợp mới đặt vào thư mục con `tests/<domain>/` và gắn vào aggregator đã có.
- Thay đổi hành vi ngôn ngữ phải có **ca đỏ-trước** (test viết trước, đỏ, rồi mới sửa).

## 4. Quyết định thiết kế

Thay đổi lớn (cú pháp, kiểu, API chuẩn) cần một mục `VD-##` trong [`agent/DECISIONS.md`](agent/DECISIONS.md)
và task tương ứng trong [`agent/QUEUE.md`](agent/QUEUE.md). Đọc [`AGENTS.md`](AGENTS.md) và [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) trước khi sửa mã.

## 5. Báo lỗi

Mở issue kèm: mã lỗi (`VSxxxx`), tệp `.vis` tối thiểu tái hiện, kết quả mong đợi, kết quả thực tế,
và đầu ra `./vis explain <mã>`.
