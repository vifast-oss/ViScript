<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-341c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st341c`, worktree `/home/ps/viswt/st341c`. HEAD checkout ban đầu `867639c1`
  (`[ST-00] VD-342: chot Song 29 (dong #28, giu #23, so 42/153) + VD-343 mo Song 30`).
  Đề bài ghi nền `main 7cda2d9f`; thực tế `main` hơn nhánh đúng **1** commit docs-only
  (`7cda2d9f [ST-00] QUEUE: them 4 hang ST-341a..d (VD-343)`, `HEAD` là ancestor của `main`).
  Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài `7cda2d9f`
  (không tạo merge commit, **không** đụng repo chính, **không** merge/push/tag).
- **Lane**: journal này + 4 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ
  nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`, **không** đụng
  SPEC/sổ nợ/QUEUE, **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-diag`, `vis-core`, `vis-fmt` — đúng tên đề bài, đều tồn tại trong `crates/`.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/tmp-st341c` (đĩa `/dev/nvme0n1p2`, không phải tmpfs),
  `CARGO_BUILD_JOBS=2`. Đĩa đầu **15 G** → cuối **10 G** (> ngưỡng dừng 5 G).
  UTC `2026-11-28 17:19` (khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st341c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-diag -p vis-core -p vis-fmt --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error**
  (`grep -ci warning` = 0, `grep -ci error` = 0), sinh doc index. Không có `file:dòng` nào để sửa.
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ.
  Đề bài ghi các crate này đã kiểm ở `ST-328d`/`ST-336c`/`ST-338c`; baseline xác nhận sạch
  ngay từ đầu.
- Kiểm tra chéo: `grep -rnE '#!\[allow|broken_intra_doc_links|allow\(rustdoc'` trên
  `crates/{vis-diag,vis-core,vis-fmt}/src` không trả kết quả — **không** có cơ chế nào che warning.
- Để loại trừ cache, chạy lại với `CARGO_TARGET_DIR` riêng
  `/home/ps/vislogs/tmp-st341c/target-fresh-doc` (log `st341c-doc-before-fresh.log`): vẫn
  **rc 0 / 0 warning / 0 error**. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm ở ST-328d/ST-336c/ST-338c — nếu đã sạch thì journal
'đã sạch', KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit
docs-only"): không đổi doc-comment nào, kể cả dạng code span hay `crate::...`. `git status` sạch
sau các cổng. Số link rustdoc đã sửa: **0** (không có link cần sửa). Không vi phạm lệnh cấm:
không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước) | **rc 0**, 0 warning / 0 error | `st341c-doc-before.log` | `e638cd6ad235e29dde223444922bac34b61dffeafe950f37e7593c158f8fe326` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (target riêng, đối chiếu) | **rc 0**, 0 warning / 0 error | `st341c-doc-before-fresh.log` | `6bf4bc8af4b8d40d67d67c27635c10aa7219257e8aaa0512e5c5957046007159` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st341c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật/DAG/self-test/toolchain/release/doc-examples 31 khối; readme-examples **20/20**), report-check **37 báo cáo / 464 hàng QUEUE**, L0 nextest **3956 passed / 4 skipped**, doc-test OK | `st341c-gate.log` | `03eb2ec8977e864dcf090bf2ff36aea2bcd4123aed370905c66532b5dd06bfbf` |

Log đặt tại `/home/ps/vislogs/st341c-{doc-before,doc-before-fresh,fmt,gate}.log`.

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nhánh đã được
fast-forward lên `main 7cda2d9f` đúng nền đề bài, commit này chỉ docs-only (journal), không ảnh
hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
