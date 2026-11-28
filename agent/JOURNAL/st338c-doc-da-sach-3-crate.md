<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-338c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st338c`, worktree `/home/ps/viswt/st338c`. HEAD checkout ban đầu `421a4d3a`
  (`[ST-00] VD-336: chot Song 26 (dong #38/#41, so 47/148) + VD-337 mo Song 27`).
  Đề bài ghi nền `main 11daa587`; thực tế `main` hơn nhánh đúng **1** commit docs-only
  (`11daa587 [ST-00] QUEUE: them 4 hang ST-338a..d (VD-337)`, `HEAD` là ancestor của `main`,
  `merge-base = 421a4d3a`). **Không** đổi con trỏ nhánh, **không** đụng repo chính,
  **không** merge/push/tag.
- **Lane**: journal này + 4 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG 23
  crate/5 tầng giữ nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`,
  **không** đụng SPEC/sổ nợ/QUEUE, **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: đã đối chiếu `ls crates/` — `vis-fmt`, `vis-loader`, `vis-plugin-macros` đều tồn
  tại, đúng tên đề bài, không cần `cargo metadata`.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vistmp` (đĩa `/dev/nvme0n1p2`, không phải tmpfs — `/tmp` là tmpfs 7,2 G),
  `CARGO_BUILD_JOBS=2`. Đĩa đầu **19 G** → cuối **14 G** (> ngưỡng dừng 5 G).
  UTC `2026-11-28 16:34` (khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st338c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-fmt -p vis-loader -p vis-plugin-macros --no-deps
```

- Cả **3 crate** đều được `Documenting` (`vis-plugin-macros`, `vis-fmt`, `vis-loader`) rồi
  `Finished` — **0 warning / 0 error** (`grep -ci warning` = 0, `grep -ci error` = 0).
  Không có `file:dòng` nào để sửa.
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ.
  Các bản sửa link từ `ST-335c` (commit trước đó) đã nằm trong lịch sử nhánh, nên cả 3 crate
  sạch ngay từ baseline; `ST-336c`/`ST-337c` cũng đã xác nhận sạch cho các bộ crate khác.
- Kiểm tra chéo: `grep -rnE` trên cả 3 thư mục crate không thấy `#![allow(rustdoc...)]`,
  `allow(broken_intra_doc_links)` hay `allow(invalid_html_tags)` — **không** có cơ chế nào che
  warning.
- Để loại trừ cache, chạy `cargo clean -p vis-fmt -p vis-loader -p vis-plugin-macros`
  (9 tệp, 1,7 KiB) rồi doc lại (log `st338c-doc-after.log`): vẫn **rc 0 / 0 warning / 0 error**,
  cả 3 crate được `Documenting` lại. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate đã kiểm ở ST-335c/ST-336c — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"): không đổi doc-comment nào, kể cả
dạng code span hay `crate::...`. `git status` sạch sau các cổng. Số link rustdoc đã sửa: **0**
(không có link cần sửa). Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API,
không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước) | **rc 0**, 0 warning / 0 error | `st338c-doc-before.log` | `cadec6495a19caf391869131bad61eb6cf7e18ff9df65b860e2cc645cdb52124` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (sau clean, đối chiếu) | **rc 0**, 0 warning / 0 error | `st338c-doc-after.log` | `bead2b654100cf496c5e877e68f8391d36e4a1b6007a1755275e953e6fe9b036` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st338c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/R1..R10/DAG 5 tầng/self-test/toolchain/release/doc-examples 31 khối: 26 xanh + 5 đỏ đúng; readme-examples 20/20), report-check **37 báo cáo / 448 hàng QUEUE**, L0 nextest **3956 passed / 4 skipped**, doc-test OK | `st338c-gate.log` | `8c68b5a91f2b62f014df30cfe001338bf43157d598c3e49ed261f7b07d4296e8` |

Log đặt tại `/home/ps/vislogs/st338c-{doc-before,doc-after,fmt,gate}.log`.

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nền nhánh là
`421a4d3a`, kém `main` đúng 1 commit QUEUE (`11daa587`) — commit này chỉ docs-only, không ảnh
hưởng cổng; A0 có thể cherry-pick vào `main` không xung đột nếu cần.
