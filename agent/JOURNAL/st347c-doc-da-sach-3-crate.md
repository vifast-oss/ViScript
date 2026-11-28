<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-347c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st347c`, worktree `/home/ps/viswt/st347c`. Đề bài ghi nền `main cf6c5902`;
  HEAD checkout ban đầu là `6cccb611` (`[ST-00] VD-354: chot Song 35 ... + VD-355 mo Song 36`)
  — **1 commit trước** nền đề bài. `cf6c5902` (`[ST-00] QUEUE: them 4 hang ST-347a..d (VD-355)`)
  là nền đúng, `main` hiện đã hơn lên `029c9ef`. Đã **fast-forward con trỏ nhánh** trong worktree
  lên đúng nền `cf6c5902` (`git rebase cf6c5902`; nhánh không có commit riêng ⇒ ff, không tạo
  merge commit, **không** đụng repo chính, **không** merge vào `main`, **không** push/tag).
  Mọi cổng cuối chạy lại tại HEAD `cf6c5902`.
- **Lane**: journal này + 5 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ
  nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không** đổi code/API,
  **không** đụng SPEC/sổ nợ/QUEUE (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không**
  chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-cli`, `vis-fmt`, `vis-loader` — đúng tên đề bài, đều tồn tại trong `crates/`;
  cả 3 được `Documenting` thật ở lượt baseline lẫn lượt cuối (target sạch ⇒ không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/st347c-tmp` (đĩa `/dev/nvme0n1p2`, thư mục riêng, **không** phải tmpfs),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `-j 2`. Đĩa đầu **16 G** → cuối **9,7 G**
  (> ngưỡng dừng 5 G; thư mục TMPDIR ~119 M, target tạm fresh-doc đã xoá sau kiểm).
  UTC `2026-11-28 18:55` (T7 `03:55` JST 2026-11-29 — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st347c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-fmt -p vis-loader --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error** thật.
  `grep -inE '^error|^warning|: error|: warning|error\[|warning:|unresolved|broken'` không trả
  kết quả. **Không có `file:dòng` nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ. Đề bài
  ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR` riêng `/home/ps/vislogs/st347c-tmp/target-fresh-doc`
  ⇒ vẫn **rc 0 / 0 warning / 0 error**, cả 3 crate được `Documenting` lại (34,36 s); thư mục
  target tạm đã xoá sau khi kiểm. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm nhiều lần — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"):
không đổi doc-comment nào, kể cả dạng code span (item private) hay `crate::...` (item public
sai path). `git status` sạch sau các cổng. Số link rustdoc đã sửa: **0** (không có link cần sửa).
Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st347c-doc-before.log` | `03945ef045c7292fb3578b52ccfdc9437d379d4997e7035068836f66322211c3` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (lượt giữa, trước ff) | **rc 0**, 0 warning / 0 error | `st347c-doc-after.log` | `7f5589d281c0f5fd113971f2def8dc242657a16f999da8f05ad9bc63cda043e0` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `cf6c5902`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st347c-doc-final.log` | `7ef35f8983abf7b703c1da00e8f0d388be7df1c32cdb15a81a6ca809b9258e96` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st347c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối `cf6c5902`) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/release/doc-examples/readme-examples), report-check **37 báo cáo / 488 hàng QUEUE**, L0 nextest **3965 passed / 4 skipped** (76,246 s), doc-test OK | `st347c-gate.log` | `123f95fd12e9d02f7461ed35caeac98a7eb2d371677c36fbd801faacc636b540` |

Log đặt tại `/home/ps/vislogs/st347c-{doc-before,doc-after,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0:
nhánh đã được fast-forward lên đúng nền đề bài `cf6c5902`, commit này chỉ docs-only (journal),
không ảnh hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
