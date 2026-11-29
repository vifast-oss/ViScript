<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-371c — docs-only: audit rustdoc `vis-conformance`/`vis-core`/`vis-plugin-host` — **đã sạch**

- **Nhánh** `plan/st371c`, worktree `/home/ps/viswt/st371c`, HEAD `ba2c6371`, nền giao việc
  `main` `d66411ee` (`[ST-00] QUEUE: them 4 hang ST-371a..d (VD-404)`). `main` hơn HEAD đúng
  **3 commit** (`git rev-list --count HEAD..main`), diff `HEAD..main` chỉ **5 tệp tài liệu**
  (`agent/ACTIVE.md`, `agent/JOURNAL/st371d-cap-nhat-head-d66411ee.md`, `agent/QUEUE.md`,
  `agent/ROADMAP.md`, `agent/STATE.md`) — **không** chạm crate hay doc-comment nào ⇒ mã nguồn
  3 crate ở đúng nền. `git status` sạch trước và trong suốt phiên. **Không** đụng repo chính
  `/home/ps/ViScript`, **không** merge/push/tag.
- **Lane**: docs-only, disjoint với `ST-371a/b/d`. **0 dòng mã sản phẩm**, **0 test mới**,
  **0 crate/dep mới**, **0 tệp `.rs` cấp 1 mới**, **0 `#![allow(...)]` mới**, **không đụng
  code/API/dep**.
- **Kết luận nhiệm vụ**: **đã sạch từ đầu** ⇒ theo lệnh giao việc **KHÔNG sửa bất kỳ
  doc-comment nào**. Số intra-doc link hỏng cần sửa: **0**. Tệp duy nhất được commit là
  journal này.
- **Thống kê doc-comment hiện có** (đếm bằng `grep` trên `crates/<crate>/src/**/*.rs`,
  **26 tệp**): dòng `///` + `//!` = **992** (`vis-conformance` **29**, `vis-core` **824**,
  `vis-plugin-host` **139**); mẫu link nội bộ dạng `` [`…`] `` = **74** (`0` / `60` / `14`),
  rustdoc soát **hợp lệ cả 74**. Thuộc tính `allow(...)` có sẵn = **2**
  (`vis-core/src/cookie.rs:29` `#[allow(dead_code)]`,
  `vis-plugin-host/src/wasi/sandbox.rs:301`
  `#[allow(clippy::permissions_set_readonly_false)]`) — **không phải** `#![allow]` rustdoc,
  có từ trước, **không thêm/không đổi**.
- **Đĩa**: đầu **12 G**, cuối **6,1 G** (các lane Sóng 60 cùng build) — luôn > ngưỡng dừng
  **5 G** ⇒ không HOLD. `TMPDIR=/dev/shm/st371c-tmp` (tmpfs riêng **7,1 G** trống, không ăn
  đĩa `root`).

## 1. Lệnh chạy TRƯỚC (baseline, bắt buộc)

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-conformance -p vis-core -p vis-plugin-host --no-deps
```

- Toolchain **1.100.0** (`PATH=/home/ps/.cargo/bin:$PATH` ⇒ `cargo 1.100.0 (3acc79c0c 2026-11-05)`,
  `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `rustdoc 1.100.0`, đúng `rust-toolchain.toml`/MSRV),
  `CARGO_BUILD_JOBS=2`, `TMPDIR` như trên.
- Kết quả: **rc = 0**, **0 warning / 0 error** (đếm dòng `warning|error` trong log = **0**).
  Cả 3 crate đều có dòng `Documenting …` thật — **không phải kết quả cache** — và sinh
  `target/doc/vis_conformance/index.html and 2 other files`.
- Log: `/home/ps/vislogs/st371c-doc-before.log`
  sha256 `9e2b246a9a6a0e9e56baa0a4e3620b235310c26fa94beddcd4432f0b53e246bf`.
- Vì baseline đã sạch ⇒ **0 thay đổi tài liệu/doc-comment**.
- Không chạy lại doc sau gate: baseline đã **rc 0/0 warning** và gate **không đổi mã**; bỏ qua
  lần verify thừa để tiết kiệm đĩa (đang **6,1 G**).

## 2. Cổng lát này

| Kiểm | Kết quả | Log |
|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-conformance -p vis-core -p vis-plugin-host --no-deps` (baseline) | **rc 0 / 0 warning / 0 error** | `/home/ps/vislogs/st371c-doc-before.log` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `/home/ps/vislogs/st371c-fmt.log` |
| `./vis-dev gate --fast` | **PASS, rc 0** | `/home/ps/vislogs/st371c-gate-fast.log` |

- sha256 bổ sung: `st371c-fmt.log`
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (tệp rỗng ⇒ 0 dòng),
  `st371c-gate-fast.log`
  `4f84e2b27f62d739dd71b25bb715209e242827b0a95fdf7a21eb9167f826b4b9`
  (`GATE_RC=0` cũng ghi tại `/home/ps/vislogs/st371c-gate-fast.exit`).
- **Gate chi tiết** (rc 0, chạy `2026-11-29T01:49:29Z`→`01:53:53Z`): chọn cargo
  `/home/ps/.cargo/bin/cargo` **1.100.0**; `fmt` OK, `clippy` OK, `luật R1..R10` OK,
  `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm) + DAG self-test OK, `toolchain` PASS
  (`rust-toolchain.toml` 1.100.0 khớp `rust-version`), `release` PASS, self-test case âm OK,
  `vis explain` OK, `report-check` **PASS (37 báo cáo, 580 hàng QUEUE phủ đủ)** + fixture âm
  PASS, `build` OK, `doc-examples` **OK (31 khối: 26 xanh + 5 ngoại lệ đỏ đúng; 12 fixture
  QD §7.1..7.3)**, `readme-examples` **20/20**, `vis-dev check` **PASS**.
- **L0 test**: `cargo-nextest` **3973 tests run: 3973 passed (1 slow), 4 skipped**, **66 binary**,
  **120,994 s** ⇒ đúng baseline **3973** (không phải 3971). doc-test: **5 passed /
  0 failed / 1 ignored**. Kết thúc `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- **Không chạy `vis-diff`**: lane docs-only, **0 dòng mã đổi**, không đụng compiler/runtime/VM
  (VD-289) ⇒ `lech` = **N/A**, không phải `0` đo được.

## 3. Bàn giao

- Commit: `[ST-371c] doc: xac minh rustdoc -D warnings da sach (0 link hong)`.
- **Không** merge/push/tag; repo chính nguyên vẹn. Worktree/nhánh dọn theo VD-288 sau khi A0 chốt.
- Tài liệu **không tự đóng nợ**; chỉ báo cáo kết quả kiểm chứng, A0 quyết cuối (VD-405).
