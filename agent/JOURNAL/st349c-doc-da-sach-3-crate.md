<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-349c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st349c`, worktree `/home/ps/viswt/st349c`. Đề bài ghi nền `main 33fe0306`;
  HEAD checkout ban đầu là `cabc9e4f` (`[ST-00] VD-358: chot Song 37 ... + VD-359 mo Song 38`)
  — **1 commit trước** nền đề bài. `33fe0306` (`[ST-00] QUEUE: them 4 hang ST-349a..d (VD-359)`)
  là nền đúng. Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài
  (`git rebase 33fe0306`; nhánh không có commit riêng ⇒ ff, không tạo merge commit, **không** đụng
  repo chính, **không** merge vào `main`, **không** push/tag). `git diff --name-only cabc9e4f HEAD`
  chỉ chạm `agent/QUEUE.md` ⇒ **0 dòng mã** khác nhau giữa nền và HEAD. Mọi cổng cuối chạy lại tại
  HEAD `33fe0306`.
- **Lane**: journal này + 5 log (`/home/ps/vislogs/st349c-{doc-before,doc-fresh,doc-final,fmt,gate}.log`).
  **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ nguyên), **0** tệp `.rs` cấp 1 mới
  (R8), **không** `#![allow(...)]` mới, **không** đổi code/API, **không** đụng SPEC/sổ nợ/QUEUE
  (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-cli`, `vis-http`, `vis-plugin-host` — đúng tên đề bài, đều tồn tại trong
  `crates/`; cả 3 được `Documenting` thật ở lượt baseline lẫn lượt fresh-target (target sạch ⇒
  không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `TMPDIR=/home/ps/tmp/st349c` (đĩa `/dev/nvme0n1p2`,
  thư mục riêng, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`.
  Đĩa đầu **16 G** → cuối **7,9 G** (> ngưỡng dừng 5 G; target tạm fresh-doc 220 M đã xoá sau kiểm).
  UTC `2026-11-28 19:25` (T7 `04:25` JST 2026-11-29 — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st349c-doc-before.log`, **rc 0**, HEAD ban đầu
`cabc9e4f`):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-http -p vis-plugin-host --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error** thật.
  `grep -niE '^error|^warning|: error|: warning|error\[|warning:|unresolved|broken'` không trả kết
  quả (chỉ khớp 3 dòng `cmd:`/`Compiling thiserror`). **Không có `file:dòng` nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ. Đề bài
  ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR=/home/ps/tmp/st349c/target-fresh-doc` riêng ⇒ vẫn
  **rc 0 / 0 warning / 0 error**, cả 3 crate `Documenting` lại (16,48 s); thư mục target tạm đã xoá
  sau khi kiểm. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm nhiều lần — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"):
không đổi doc-comment nào, kể cả dạng code span (item private) hay `crate::...` (item public sai
path). `git status` sạch sau các cổng. **Số link rustdoc đã sửa: 0** (không có link cần sửa).
Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `cabc9e4f`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st349c-doc-before.log` | `67cdba3337354758ee43e7d121ba9d69f1baa78f03d440c0b95a971160d8f334` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (fresh target) | **rc 0**, 3 crate `Documenting` lại, 0 warning / 0 error | `st349c-doc-fresh.log` | `e7561da99acef017e6ea2ba8b441ebc1c25459a75f6ab46c6ff0e0216dece9a6` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `33fe0306`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st349c-doc-final.log` | `a6c15b8f9409c47b3bf012f9c0f18e208e9c4b33453186491bc491cd65cf0b6f` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st349c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối `33fe0306`) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/doc-examples 31 khối/readme-examples 20/20), report-check **37 báo cáo / 496 hàng QUEUE**, L0 nextest **3965 passed / 4 skipped** (112,474 s), doc-test OK | `st349c-gate.log` | `809dbaf769be6dea34f80b2647762b0f9134b0fbe3526cf395128a2ec2cb0ec7` |

Log đặt tại `/home/ps/vislogs/st349c-{doc-before,doc-fresh,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0:
nhánh đã được fast-forward lên đúng nền đề bài `33fe0306`, commit này chỉ docs-only (journal),
không ảnh hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
