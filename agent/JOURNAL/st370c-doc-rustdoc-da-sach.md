<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-370c — docs-only: audit rustdoc `vis-plugin-macros`/`vish-edit`/`vish-term` — **đã sạch**

- **Nhánh** `plan/st370c`, worktree `/home/ps/viswt/st370c`, HEAD `7a62191d`, nền giao việc
  `main` `b92db898` (`[ST-00] QUEUE: them 4 hang ST-370a..d (VD-402)`). `main` `b92db898` chỉ
  hơn HEAD đúng **4 hàng QUEUE** (`git diff --stat HEAD..main` ⇒ `agent/QUEUE.md | 4 ++++`),
  **không** chạm crate hay doc-comment nào ⇒ mã nguồn 3 crate ở đúng nền. `git status` sạch
  trước và trong suốt phiên. **Không** đụng repo chính `/home/ps/ViScript`, **không** merge/push/tag.
- **Lane**: docs-only, disjoint với `ST-370a/b/d`. **0 dòng mã sản phẩm**, **0 test mới**,
  **0 crate/dep mới**, **0 `#![allow(...)]`**, **0 tệp `.rs` cấp 1 mới**, **không đụng code/API**.
- **Kết luận nhiệm vụ**: **đã sạch từ đầu** ⇒ theo lệnh giao việc **KHÔNG sửa bất kỳ
  doc-comment nào**. Số link/doc-comment hỏng cần sửa: **0**. Tệp duy nhất được commit là
  journal này.
- **Thống kê doc-comment hiện có** (đếm bằng `grep` trên `crates/<crate>/src/**/*.rs`):
  dòng `///` + `//!` = **306** (`vis-plugin-macros` **26**, `vish-edit` **63**, `vish-term` **217**);
  mẫu link nội bộ dạng `` [`…`] `` = **47** (`0` / `10` / `37`), rustdoc soát **hợp lệ cả 47**;
  thuộc tính `allow(...)` trong 3 crate = **0** (không thêm, không có sẵn).
- **Đĩa**: đầu **13 G**, cuối **9,3 G** (các lane Sóng 59 cùng build) — luôn > ngưỡng dừng **5 G**
  ⇒ không HOLD. `TMPDIR=/dev/shm/st370c-tmp` (tmpfs riêng **7,1 G** trống, không ăn đĩa `root`).

## 1. Lệnh chạy TRƯỚC (baseline, bắt buộc)

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-plugin-macros -p vish-edit -p vish-term --no-deps
```

- Toolchain **1.100.0** (`PATH=/home/ps/.cargo/bin:$PATH` ⇒ `cargo 1.100.0 (3acc79c0c 2026-11-05)`,
  `rustc 1.100.0 (0ef1bc386 2026-11-09)`, đúng `rust-toolchain.toml`/MSRV),
  `CARGO_BUILD_JOBS=2`, `TMPDIR` như trên.
- Kết quả: **rc = 0**, **0 warning / 0 error** (đếm dòng `warning|error` trong log = **0**).
  Cả 3 crate đều có dòng `Documenting …` thật — **không phải kết quả cache** — và sinh
  `target/doc/vis_plugin_macros/index.html and 2 other files`.
- Log: `/home/ps/vislogs/st370c-doc-before.log`
  sha256 `855b92c53703ddc54ebfa03757a720634d42b3af0216fee6ee5836e0f5dce53e`.
- Vì baseline đã sạch ⇒ **0 thay đổi tài liệu/doc-comment**.

## 2. Cổng lát này

| Kiểm | Kết quả | Log |
|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-plugin-macros -p vish-edit -p vish-term --no-deps` (baseline) | **rc 0 / 0 warning / 0 error** | `/home/ps/vislogs/st370c-doc-before.log` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `/home/ps/vislogs/st370c-fmt.log` |
| `./vis-dev gate --fast` | **PASS, rc 0** (lần chạy lại; xem §3) | `/home/ps/vislogs/st370c-gate-r2.log` |
| doc verify sau gate | **rc 0 / 0 warning / 0 error** (cache, không đổi mã) | `/home/ps/vislogs/st370c-doc-verify.log` |

- sha256 bổ sung: `st370c-fmt.log`
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (tệp rỗng ⇒ 0 dòng),
  `st370c-gate.log` `8bd79a29f907f1d64c7f45d2d9c3478da092ae52ebab94b2477e386b6f9d1ec4`
  (lần 1 — race hạ tầng, §3), `st370c-gate-r2.log`
  `302b1faf9241ed78768a582afa1d96407c0ecdb2427fc6ed994b91e45c394213`,
  `st370c-doc-verify.log` `47cb5d4484eb26145e24c2cdd01c21be371a6c92c450baecf9e1f261bcff2599`.
- **Gate chi tiết** (lần r2): chọn cargo `/home/ps/.cargo/bin/cargo` **1.100.0**; `fmt` OK,
  `clippy` OK, `luật R1..R10` OK, `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm) + DAG
  self-test OK, `toolchain` PASS, `release` PASS, self-test case âm OK, `vis explain` OK,
  `report-check` **PASS (37 báo cáo, 576 hàng QUEUE phủ đủ)** + fixture âm PASS, `build` OK,
  `doc-examples` **OK (31 khối: 26 xanh + 5 ngoại lệ đỏ đúng; 12 fixture QD §7.1..7.3)**,
  `readme-examples` **20/20**, `vis-dev check` **PASS**.
- **L0 test**: `cargo-nextest` **3973 tests run: 3973 passed (1 slow), 4 skipped**, 66 binary,
  **105,459 s** ⇒ đúng baseline **3973** sau merge `#99` (không phải 3971). doc-test: **5 passed /
  0 failed / 1 ignored**. Kết thúc `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- **Không chạy `vis-diff`**: lane docs-only, **0 dòng mã đổi**, không đụng compiler/runtime/VM
  (VD-289) ⇒ `lech` = **N/A**, không phải `0` đo được.

## 3. Sự cố hạ tầng đã phân loại (KHÔNG phải lỗi lane, KHÔNG sửa mã)

- Lần gate đầu (`/home/ps/vislogs/st370c-gate.log`) **rc = 1**, dừng ở
  `--- báo cáo fixtures: FAIL`: `not ok 3 - fixture bad-status bị bắt nhưng sai lý do`
  (4 fixture còn lại xanh; `report-check` bản thân vẫn **PASS 37/576**).
- Nguyên nhân: `test/report/run_fixtures.sh` ghi kết quả ra **`/tmp/vrepfx.out` cố định**.
  Các lane Sóng 59 chạy đồng thời (`st370a` gate kết thúc **10:33:20**, trùng lặp với lần gate
  của lane này **10:33:20**) ⇒ fixture của lane kia ghi đè tệp dùng chung giữa lúc
  `check_report.py` của lane này chạy và lúc `grep` lý do ⇒ "bắt đúng nhưng sai lý do".
- Bằng chứng độc lập: **cùng lỗi** trong `/home/ps/vislogs/st370a-gate-fast.log` (`not ok 3`),
  và lỗi tương tự ở fixture số 5 trong `/home/ps/vislogs/st323b-gate-fast-race.log`
  (`not ok 5 - fixture bad-project bị bắt nhưng sai lý do`) ⇒ race đã biết, không phải hồi quy
  doc. `git status` sạch, **0 tệp tracked bị đổi** trước khi gate chạy.
- Xử lý: **không sửa** `run_fixtures.sh` (ngoài lane docs-only, thuộc hạ tầng/A0), chờ lane
  kia kết thúc rồi **chạy lại đúng 1 lần** ⇒ `st370c-gate-r2.log` **rc 0 / PASS**, cả 5 fixture
  xanh. Đây là phân loại **T-INFRA**, không phải flake mã sản phẩm; không có thay đổi nào để tác
  động vào kết quả.

## 4. Bàn giao

- Commit: `[ST-370c] doc: xac minh rustdoc -D warnings da sach (0 link hong)`.
- **Không** merge/push/tag; repo chính nguyên vẹn. Worktree/nhánh dọn theo VD-288 sau khi A0 chốt.
- Tài liệu **không tự đóng nợ**; chỉ báo cáo kết quả kiểm chứng, A0 quyết cuối.
