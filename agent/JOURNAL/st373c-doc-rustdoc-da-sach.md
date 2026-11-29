<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-373c — docs-only: audit rustdoc `vis-bytecode`/`vis-vm`/`vis-host-native` — **đã sạch**

- **Nhánh** `plan/st373c`, worktree `/home/ps/viswt/st373c`, HEAD `514d382a`, nền giao việc
  `main` `d05aa349` (`[ST-00] QUEUE: them 4 hang ST-373a..d (VD-408)`). HEAD hơn/kém `main`
  đúng **1 commit** (`git rev-list --count HEAD..main`), diff `HEAD..main` chỉ **1 tệp tài liệu**
  (`agent/QUEUE.md`) — **không** chạm crate hay doc-comment nào ⇒ mã nguồn 3 crate ở đúng nền
  giao việc. `git status` sạch trước và trong suốt phiên. **Không** đụng repo chính
  `/home/ps/ViScript`, **không** merge/push/tag.
- **Lane**: docs-only, disjoint với `ST-373a/b/d`. **0 dòng mã sản phẩm**, **0 test mới**,
  **0 crate/dep mới**, **0 tệp `.rs` cấp 1 mới**, **0 `#![allow(...)]` mới**, **không đụng
  code/API/dep**.
- **Kết luận nhiệm vụ**: **đã sạch từ đầu** ⇒ theo lệnh giao việc **KHÔNG sửa bất kỳ
  doc-comment nào**. Số intra-doc link hỏng cần sửa: **0**. Tệp duy nhất được commit là
  journal này.
- **Thống kê doc-comment hiện có** (đếm bằng `grep` trên `crates/<crate>/src/**/*.rs`, **77
  tệp**): dòng `///` + `//!` = **2387** (`vis-bytecode` **678**/22 tệp, `vis-vm` **296**/10 tệp,
  `vis-host-native` **1413**/45 tệp); mẫu link nội bộ dạng `` [`…`] `` = **184** (`73` / `23` /
  `88`), rustdoc soát **hợp lệ cả 184**. Thuộc tính `allow(...)` có sẵn = **12** (`0` / `8` / `4`,
  chủ yếu `#[allow(dead_code)]`) — **không phải** `#![allow]` rustdoc mới, có từ trước,
  **không thêm/không đổi**.
- **Đĩa**: đầu **12 G**, cuối **7,9 G** (các lane Sóng 62 cùng build) — luôn > ngưỡng dừng
  **5 G** ⇒ không HOLD. `TMPDIR=/home/ps/vislogs/st373c-tmp` (thư mục tạm riêng ngoài repo,
  không ăn `target/`; cùng mẫu với `st373b`).

## 1. Lệnh chạy TRƯỚC (baseline, bắt buộc)

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-bytecode -p vis-vm -p vis-host-native --no-deps
```

- Toolchain **1.100.0** (`PATH=/home/ps/.cargo/bin:$PATH` ⇒ `cargo 1.100.0 (3acc79c0c 2026-11-05)`,
  `rustdoc 1.100.0`, đúng `rust-toolchain.toml`/MSRV `rust-version = "1.100.0"`),
  `CARGO_BUILD_JOBS=2`, `TMPDIR` như trên.
- Kết quả: **rc = 0**, **0 warning / 0 error** (1 dòng khớp `warning|error` trong log chỉ là
  dòng header tự ghi `# RUSTDOCFLAGS=-D warnings …` của chính phiên này, không phải cảnh báo
  thật). Cả 3 crate đều có dòng `Documenting …` thật — **không phải kết quả cache** — và sinh
  `target/doc/vis_bytecode/index.html and 2 other files`.
- Log: `/home/ps/vislogs/st373c-doc-before.log`
  sha256 `e3cff990339633156c76d06e8fe25d2489b8ec30fb6499df85838e65a2900ed0`.
- Vì baseline đã sạch ⇒ **0 thay đổi tài liệu/doc-comment**.

## 2. Cổng lát này

| Kiểm | Kết quả | Log |
|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-bytecode -p vis-vm -p vis-host-native --no-deps` (baseline) | **rc 0 / 0 warning / 0 error** | `/home/ps/vislogs/st373c-doc-before.log` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `/home/ps/vislogs/st373c-fmt.log` |
| `./vis-dev gate --fast` | **PASS, rc 0** | `/home/ps/vislogs/st373c-gate-fast.log` |

- sha256 bổ sung: `st373c-fmt.log`
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (tệp rỗng ⇒ 0 dòng),
  `st373c-gate-fast.log`
  `849924d44123b54ec1d18c0fe71e15fbca6bf8338d0d0f08ab7828ab6b9253ec`
  (`GATE_RC=0` cũng ghi tại `/home/ps/vislogs/st373c-gate-fast.exit`).
- **Gate chi tiết** (rc 0): chọn cargo `/home/ps/.cargo/bin/cargo` **1.100.0**; `fmt` OK,
  `clippy` OK, `luật R1..R10` OK, `vis-dag-check` OK + DAG self-test OK, `toolchain` PASS,
  `release` PASS, self-test case âm OK, `vis explain` OK, `report-check` PASS (37 báo cáo,
  588 hàng QUEUE phủ đủ) + fixture âm PASS, `build` OK, `doc-examples` OK (31 khối: 26 xanh
  + 5 ngoại lệ đỏ đúng; 12 fixture QD §7.1..7.3), `readme-examples` OK, `vis-dev check` **PASS**.
- **L0 test**: `cargo-nextest` **3973 tests run: 3973 passed, 4 skipped**,
  `Summary [ 64.602s]` ⇒ đúng baseline **3973** (không phải 3971; nhánh chưa gộp thêm diff
  code nào so với nền). Kết thúc `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- **Không chạy `vis-diff`**: lane docs-only, **0 dòng mã đổi**, không đụng compiler/runtime/VM
  (VD-289) ⇒ `lech` = **N/A**, không phải `0` đo được.
- **Không chạy lại doc sau gate**: baseline đã **rc 0/0 warning** và gate **không đổi mã**; bỏ
  qua lần verify thừa để tiết kiệm đĩa (đang **7,9 G**).

## 3. Bàn giao

- Commit: `[ST-373c] doc: xac minh rustdoc -D warnings da sach (0 link hong)`.
- **Không** merge/push/tag; repo chính nguyên vẹn. Worktree/nhánh dọn theo VD-288 sau khi A0 chốt.
- Tài liệu **không tự đóng nợ**; chỉ báo cáo kết quả kiểm chứng, A0 quyết cuối.
