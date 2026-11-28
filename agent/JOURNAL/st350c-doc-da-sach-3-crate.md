<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-350c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st350c`, worktree `/home/ps/viswt/st350c`. Đề bài ghi nền `main 58977522`;
  HEAD checkout ban đầu là `62f72906` (`[ST-00] VD-360: chot Song 38 ... + VD-361 mo Song 39`)
  — **1 commit trước** nền đề bài. `58977522` (`[ST-00] QUEUE: them 4 hang ST-350a..d (VD-361)`)
  là nền đúng. Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài
  (`git rebase 58977522`; nhánh không có commit riêng ⇒ ff, không tạo merge commit, **không** đụng
  repo chính, **không** merge vào `main`, **không** push/tag). `git diff --name-only 62f72906 HEAD`
  chỉ chạm `agent/QUEUE.md` ⇒ **0 dòng mã** khác nhau giữa nền và HEAD. Mọi cổng cuối chạy lại tại
  HEAD `58977522`.
- **Lane**: journal này + 5 log (`/home/ps/vislogs/st350c-{doc-before,doc-fresh,doc-final,fmt,gate}.log`).
  **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ nguyên), **0** tệp `.rs` cấp 1 mới
  (R8), **không** `#![allow(...)]` mới, **không** đổi code/API, **không** đụng SPEC/sổ nợ/QUEUE
  (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-http`, `vis-lsp`, `vis-pkg` — đúng tên đề bài, đều tồn tại trong
  `crates/`; cả 3 được `Documenting` thật ở lượt baseline lẫn lượt fresh-target (target sạch ⇒
  không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `TMPDIR=/home/ps/tmp/st350c` (đĩa `/dev/nvme0n1p2`,
  thư mục riêng, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`.
  Đĩa đầu **15 G** → cuối **8,7 G** (> ngưỡng dừng 5 G; target tạm fresh-doc đã xoá sau kiểm).
  UTC `2026-11-28 19:36` (T7 `04:36` JST 2026-11-29 — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st350c-doc-before.log`, **rc 0**, HEAD ban đầu
đã ff lên `58977522`):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-http -p vis-lsp -p vis-pkg --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error** thật.
  `grep -niE ': error|: warning|error\[|warning:|unresolved|broken|link'` không trả kết quả
  (không có dòng nào khớp). **Không có `file:dòng` nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ. Đề bài
  ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR=/home/ps/tmp/st350c/target-fresh-doc` riêng ⇒ vẫn
  **rc 0 / 0 warning / 0 error**, cả 3 crate `Documenting` lại; thư mục target tạm đã xoá sau khi
  kiểm. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm nhiều lần — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"):
không đổi doc-comment nào, kể cả dạng code span (item private) hay `crate::...` (item public sai
path). `git status` sạch sau các cổng. **Số link rustdoc đã sửa: 0** (không có link cần sửa).
Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `58977522`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st350c-doc-before.log` | `54aae35fe1514229f27ee4554e80456560c2b11de6147629dc1c588534fd5f35` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (fresh target) | **rc 0**, 3 crate `Documenting` lại, 0 warning / 0 error | `st350c-doc-fresh.log` | `2dfa07c8ca54824f76dc37a10669ff72b3be0ce2eea708c69dc4e4bb0b7e3ef8` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `58977522`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st350c-doc-final.log` | `0099b3c3250068953d1a837e46eca0319c59021fd11cf015feb24f983d0d5320` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 byte) | `st350c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối `58977522`) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/doc-examples 31 khối/readme-examples 20/20), report-check **37 báo cáo / 500 hàng QUEUE**, L0 nextest **3965 passed / 4 skipped**, doc-test OK | `st350c-gate.log` | `fb7ca4f4e03c97aaf275f8b117f64e5a43a2613fcf7f29ece14bf91709762e54` |

Log đặt tại `/home/ps/vislogs/st350c-{doc-before,doc-fresh,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0:
nhánh đã được fast-forward lên đúng nền đề bài `58977522`, commit này chỉ docs-only (journal),
không ảnh hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
