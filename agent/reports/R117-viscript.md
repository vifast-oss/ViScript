<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R117 — Báo cáo ViScript (Sóng toolchain · nâng ghim 1.100.0 → 1.100.1)

- **Round:** R117
- **HEAD:** `e1e8f570`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-497a..b` trên `plan/std-toolchain-1101` — không đổi mã sản phẩm.
  API-STD giữ **317**/26, `API-CODES` giữ 57.

## 1. Tóm tắt

Nâng toolchain phát triển của dự án từ Rust **1.100.0 lên 1.100.1** (bản stable mới nhất;
manifest stable ngày 27/11/2026 — con số "0.101.0" trong manifest là phiên bản nội bộ của
cargo, không phải rustc). Mặc định của rustup trên cả hai máy `ps`/`psvn` đã là 1.100.1 từ
trước sóng này; sóng này đồng bộ mọi chỗ ghim trong repo:

- `rust-toolchain.toml` (channel + comment), `rust-version` của workspace gốc và của
  `vis-host-wasm`, fallback trong `bin/_vis-toolchain.sh`.
- Hạ tầng: `infra/linux/Dockerfile` (`rust:1.100.1-bookworm`), `infra/windows/setup.ps1`
  (kèm hash rustc `20ddd0171` của 1.100.1) + `measure.sh` + `setup.md`.
- Tài liệu sống: README, CONTRIBUTING. Harness giả lập: `test/release/run.sh`.
- Giữ nguyên ghi chép lịch sử (BENCHMARKS đo ở 1.100.0, ADR, QUEUE cũ).

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `rustc --version` trong thư mục dự án | 1.100.1 (`20ddd0171`) cả hai máy |
| `test/toolchain/run.sh` | PASS (channel khớp rust-version) |
| `test/release/run.sh` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` dưới 1.100.1 | PASS ngay lượt đầu, không lint mới |
| `vis-targets --wasm` | PASS sau khi bổ sung std target chéo cho toolchain mới trên `ps` |

Ghi chú vận hành: toolchain 1.100.1 mới cài lúc đầu thiếu std của các target chéo
(`x86_64-pc-windows-msvc`, `wasm32-*`, `aarch64-apple-darwin`) nên `vis-targets` đỏ
"can't find crate for core" — đã `rustup target add` đủ 4 target như bản 1.100.0 và chạy lại xanh.

## 3. Thay đổi

- 11 tệp ghim phiên bản (liệt kê ở mục 1); `agent/DECISIONS.md` — `VD-581`;
  `QUEUE` **937**; index **570**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** (gồm smoke trong cổng).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (1.100.1).
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS** (sau bổ sung std target).
- `./bin/vis-bench-compare --self-test`: **PASS**.
- psvn `./vis-dev gate --fast`: **PASS** 4364/4364.

## 5. Kiểm chứng subagent

Thiết kế sóng (`ses_da20a222c...`): danh sách điểm chạm được đối chiếu lại toàn bộ bằng grep
trước khi áp; không còn chỗ ghim sống nào ở 1.100.0 ngoài lịch sử.

## 6. Việc tiếp theo

- **S185 error-policy:** `base64`/`json.encode` về `Result`, overflow `VS0507`,
  `take/drop` âm thành trap, `parse_query` thứ tự chèn (giữ `build_query` sắp khoá).
- **S186 parser recovery** theo Đường A (VD thay VD-35).
