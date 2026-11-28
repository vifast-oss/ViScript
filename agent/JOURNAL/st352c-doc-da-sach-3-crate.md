<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-352c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st352c`, worktree `/home/ps/viswt/st352c`. Đề bài ghi nền `main 999f1db8`;
  HEAD checkout ban đầu là `b6ebdde9` (`[ST-00] VD-364: chot Song 40 ... + VD-365 mo Song 41`)
  — **1 commit trước** nền đề bài (commit duy nhất của `main` hơn nhánh là `999f1db8`
  `[ST-00] QUEUE: them 4 hang ST-352a..d (VD-365)`, chỉ đổi `agent/QUEUE.md`). Đã **fast-forward
  con trỏ nhánh** trong worktree lên đúng nền đề bài (`git rebase 999f1db8`; nhánh không có commit
  riêng ⇒ ff, không tạo merge commit, **không** đụng repo chính, **không** merge vào `main`,
  **không** push/tag). Trạng thái sạch cả trước lẫn sau ff. Mọi cổng dưới chạy tại HEAD `999f1db8`.
- **Lane**: journal này + 4 log (`/home/ps/vislogs/st352c-{doc-before,doc-final,fmt,gate}.log`).
  **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ nguyên), **0** tệp `.rs` cấp 1 mới
  (R8), **không** `#![allow(...)]` mới, **không** đổi code/API, **không** đụng SPEC/sổ nợ/QUEUE,
  **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-runtime`, `vis-diag`, `vis-bytecode` — đúng tên đề bài, đều tồn tại trong
  `crates/`; cả 3 được `Documenting` thật ở lượt baseline (log `doc-before`) ⇒ không phải cache
  docs. Lượt `doc-final` chạy lại HEAD cuối (cache còn nóng ⇒ chỉ in `Finished`, không in lại
  dòng `Documenting`, nhưng baseline đã chứng minh biên dịch/doc lại toàn phần).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `rust-toolchain.toml`), `TMPDIR=/home/ps/tmp/st352c`
  (đĩa `/dev/nvme0n1p2`, thư mục riêng, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa đầu **16 G** → cuối **12 G** (> ngưỡng dừng 5 G).
  UTC `2026-11-28 20:08` (T7 `05:08` JST 2026-11-29 — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st352c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-runtime -p vis-diag -p vis-bytecode --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error** thật.
  `grep -niE ': error|: warning|error\[|warning:|unresolved|broken.intra.doc.link|cannot find'`
  trên log ⇒ **NONE** (không một dòng lỗi nào; thậm chí không có dòng khớp nhầm như `hashlink`).
  **Không có `file:dòng` nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ. Đề bài
  ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Kết luận: **đã sạch thật** ngay từ đầu, không cần lượt fresh-target riêng (baseline đã in
  `Checking`/`Documenting` cho cả 3 crate + dependency ⇒ tự biên dịch lại, không phải cache).

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Nếu đã sạch thì journal 'đã sạch', KHÔNG sửa"; "Link resolve thật ⇒ không sửa";
"Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"): không đổi doc-comment nào, kể cả dạng code span
(item private) hay `crate::...` (item public sai path). `git status --short` sạch sau các cổng.
**Số link rustdoc đã sửa: 0** (không có link cần sửa). Không vi phạm lệnh cấm: không
`#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `999f1db8`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st352c-doc-before.log` | `16d78984406150a4bf6f8bc590f1819b2cb1b70402bc5a4bea483d677e565f41` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `999f1db8`) | **rc 0**, 0 warning / 0 error | `st352c-doc-final.log` | `520b49d4dc2500486f1bc3305e971574b1d5a0f23b908d1c42bcf39f46d340a7` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 byte) | `st352c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối `999f1db8`) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/doc-examples), report-check **37 báo cáo / 508 hàng QUEUE**, L0 nextest **3965 passed / 4 skipped**, doc-test OK | `st352c-gate.log` | `195df91ebf1098cc9a6ef5a56e7b004a690657de31290b721da90c21875c3bf0` |

Log đặt tại `/home/ps/vislogs/st352c-{doc-before,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không `vis-diff`, không tag,
không update QUEUE/sổ nợ. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge
(không tự dọn ở đây). Lưu ý cho A0: nhánh đã được fast-forward lên đúng nền đề bài `999f1db8`,
commit này chỉ docs-only (journal), không ảnh hưởng cổng, có thể cherry-pick/merge vào `main`
không xung đột nếu cần.
