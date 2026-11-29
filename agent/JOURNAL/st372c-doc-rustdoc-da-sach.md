<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-372c — docs-only: audit rustdoc `vis-cli`/`vis-fmt`/`vis-loader` — **đã sạch**

- **Nhánh** `plan/st372c`, worktree `/home/ps/viswt/st372c`, HEAD `b6bb7562`, nền giao việc
  `main` `85960ed7` (`[ST-00] QUEUE: them 4 hang ST-372a..d (VD-406)`). Trong phiên, `main`
  địa phương tiến tới `574e1ac1` (`[REVIEW] merge ST-372d`) — hơn HEAD đúng **3 commit**
  (`git rev-list --count HEAD..main`), diff `HEAD..main` chỉ **5 tệp tài liệu**
  (`agent/ACTIVE.md`, `agent/JOURNAL/st372d-cap-nhat-head-85960ed7.md`, `agent/QUEUE.md`,
  `agent/ROADMAP.md`, `agent/STATE.md`) — **không** chạm crate hay doc-comment nào ⇒ mã nguồn
  3 crate ở đúng nền giao việc. `git status` sạch trước và trong suốt phiên. **Không** đụng
  repo chính `/home/ps/ViScript`, **không** merge/push/tag.
- **Lane**: docs-only, disjoint với `ST-372a/b/d`. **0 dòng mã sản phẩm**, **0 test mới**,
  **0 crate/dep mới**, **0 tệp `.rs` cấp 1 mới**, **0 `#![allow(...)]` mới**, **không đụng
  code/API/dep**.
- **Kết luận nhiệm vụ**: **đã sạch từ đầu** ⇒ theo lệnh giao việc **KHÔNG sửa bất kỳ
  doc-comment nào**. Số intra-doc link hỏng cần sửa: **0**. Tệp duy nhất được commit là
  journal này.
- **Thống kê doc-comment hiện có** (đếm bằng `grep` trên `crates/<crate>/src/**/*.rs`,
  **35 tệp**): dòng `///` + `//!` = **699** (`vis-cli` **428**, `vis-fmt` **36**,
  `vis-loader` **235**); mẫu link nội bộ dạng `` [`…`] `` = **42** (`13` / `4` / `25`),
  rustdoc soát **hợp lệ cả 42**. Thuộc tính `allow(...)` có sẵn = **8** (chủ yếu
  `#[allow(dead_code)]` và 1 `#![allow(dead_code)]` tại
  `vis-loader/src/semver.rs`) — **không phải** `#![allow]` rustdoc mới, có từ trước,
  **không thêm/không đổi**.
- **Đĩa**: đầu **12 G**, cuối **7,9 G** (các lane Sóng 61 cùng build) — luôn > ngưỡng dừng
  **5 G** ⇒ không HOLD. `TMPDIR=/dev/shm/st372c-tmp` (tmpfs riêng **7,0 G** trống, không ăn
  đĩa `root`).

## 1. Lệnh chạy TRƯỚC (baseline, bắt buộc)

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-fmt -p vis-loader --no-deps
```

- Toolchain **1.100.0** (`PATH=/home/ps/.cargo/bin:$PATH` ⇒ `cargo 1.100.0 (3acc79c0c 2026-11-05)`,
  `rustdoc 1.100.0`, đúng `rust-toolchain.toml`/MSRV `rust-version = "1.100.0"`),
  `CARGO_BUILD_JOBS=2`, `TMPDIR` như trên.
- Kết quả: **rc = 0**, **0 warning / 0 error** (2 dòng khớp `warning|error` trong log chỉ là
  tên crate `thiserror`/`thiserror-impl`, không phải cảnh báo thật). Cả 3 crate đều có dòng
  `Documenting …` thật — **không phải kết quả cache** — và sinh
  `target/doc/vis_cli/index.html and 4 other files`.
- Log: `/home/ps/vislogs/st372c-doc-before.log`
  sha256 `7e5d37effb602892b1e8f13c983989f3b1560de645ca43b471f98f44db1c2d64`.
- Vì baseline đã sạch ⇒ **0 thay đổi tài liệu/doc-comment**.
- Không chạy lại doc sau gate: baseline đã **rc 0/0 warning** và gate **không đổi mã**; bỏ qua
  lần verify thừa để tiết kiệm đĩa (đang **7,9 G**).

## 2. Cổng lát này

| Kiểm | Kết quả | Log |
|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-fmt -p vis-loader --no-deps` (baseline) | **rc 0 / 0 warning / 0 error** | `/home/ps/vislogs/st372c-doc-before.log` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `/home/ps/vislogs/st372c-fmt.log` |
| `./vis-dev gate --fast` | **PASS, rc 0** | `/home/ps/vislogs/st372c-gate-fast.log` |

- sha256 bổ sung: `st372c-fmt.log`
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (tệp rỗng ⇒ 0 dòng),
  `st372c-gate-fast.log`
  `882fe6d242edb33713763f52f9a15cb57b041a5c0670a1cbe19acc7c07aa385c`
  (`GATE_RC=0` cũng ghi tại `/home/ps/vislogs/st372c-gate-fast.exit`).
- **Gate chi tiết** (rc 0): chọn cargo `/home/ps/.cargo/bin/cargo` **1.100.0**; `fmt` OK,
  `clippy` OK, `luật R1..R10` OK, `vis-dag-check` OK + DAG self-test OK, `toolchain` PASS,
  `release` PASS, self-test case âm OK, `vis explain` OK, `report-check` PASS + fixture âm PASS,
  `build` OK, `doc-examples` OK, `readme-examples` OK, `vis-dev check` **PASS**.
- **L0 test**: `cargo-nextest` **3973 tests run: 3973 passed (2 slow), 4 skipped**,
  `Summary [ 115.158s]` ⇒ đúng baseline **3973** (không phải 3971). Kết thúc
  `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- **Không chạy `vis-diff`**: lane docs-only, **0 dòng mã đổi**, không đụng compiler/runtime/VM
  (VD-289) ⇒ `lech` = **N/A**, không phải `0` đo được.

## 3. Bàn giao

- Commit: `[ST-372c] doc: xac minh rustdoc -D warnings da sach (0 link hong)`.
- **Không** merge/push/tag; repo chính nguyên vẹn. Worktree/nhánh dọn theo VD-288 sau khi A0 chốt.
- Tài liệu **không tự đóng nợ**; chỉ báo cáo kết quả kiểm chứng, A0 quyết cuối.
