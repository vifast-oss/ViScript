<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-354c — kiểm chứng rustdoc 3 crate (`vis-hir`, `vis-types`, `vis-interp`): **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st354c`, worktree `/home/ps/viswt/st354c`. Đề bài ghi nền `main eb6fe82a`;
  HEAD checkout ban đầu là `c06b51d8` (`[ST-00] VD-368: chot Song 42 ... + VD-369 mo Song 43`)
  — **1 commit trước** nền đề bài. `eb6fe82a` (`[ST-00] QUEUE: them 4 hang ST-354a..d (VD-369)`)
  là nền đúng, là con trực tiếp của `c06b51d8` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm). Đã
  **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài (`git merge --ff-only
  eb6fe82a`; nhánh không có commit riêng ⇒ ff thuần, **không** tạo merge commit, **không** đụng
  repo chính, **không** merge vào `main`, **không** push/tag). `git diff --name-only HEAD
  eb6fe82a` rỗng ⇒ **0 dòng mã** khác nhau giữa nền và HEAD checkout. Mọi cổng chạy tại HEAD
  `eb6fe82a`.
- **Lane**: journal này + 4 log (`/home/ps/vislogs/st354c-{doc-before,doc-fresh,fmt,gate}.log`).
  **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ nguyên), **0** tệp `.rs` cấp 1
  mới (R8), **không** `#![allow(...)]` mới, **không** đổi code/API, **không** đụng SPEC/sổ
  nợ/QUEUE (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff`
  (doc-only).
- **Tên crate**: `vis-hir`, `vis-types`, `vis-interp` — đúng tên đề bài, đều tồn tại trong
  `crates/`; cả 3 được `Documenting` thật ở lượt baseline lẫn lượt fresh-target (target riêng
  ⇒ không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `TMPDIR=/home/ps/vistmp/st354c-tmp` (thư mục riêng
  cùng đĩa `/dev/nvme0n1p2`, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`. Đĩa đầu **16 G** →
  cuối **12 G** (> ngưỡng dừng 5 G; target tạm fresh/before-doc đã xoá sau kiểm). UTC
  `2026-11-28 20:41` (T7 `05:41` JST 2026-11-29 — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st354c-doc-before.log`, **rc 0**, HEAD
`eb6fe82a`, target riêng để log thể hiện đủ 3 crate):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-hir -p vis-types -p vis-interp --no-deps
```

- Cả **3 crate** đều `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error** thật.
  `grep -niE 'error|warning|unresolved|broken|private intra-doc'` không trả kết quả. **Không có
  `file:dòng` nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ,
  không có item private bị link trực tiếp, không có item public sai path. Đề bài ghi các crate
  này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR` riêng
  (`/home/ps/vistmp/st354c-tmp/target-fresh-doc`) ⇒ vẫn **rc 0 / 0 warning / 0 error**, cả 3
  crate `Documenting` lại; thư mục target tạm đã xoá sau khi kiểm. Kết luận: **đã sạch thật**
  (số link rustdoc cần sửa: **0**).

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Nếu đã sạch thì journal 'đã sạch', KHÔNG sửa"; "Link resolve thật ⇒ không
sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"): không đổi doc-comment nào, kể cả dạng
code span (item private) hay `crate::...` (item public sai path). `git status` sạch sau các
cổng. **Số link rustdoc đã sửa: 0** (không có link cần sửa). Không vi phạm lệnh cấm: không
`#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `eb6fe82a`, target riêng) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st354c-doc-before.log` | `92a7fa543e9f495f6e0771921aec30223b08056ea4389ddf1c3f133db84337c3` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (fresh target, loại cache) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st354c-doc-fresh.log` | `87b9b899f04159db38021b1b89a6252c864fd3381981e67c88274c9aa4cedd8e` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 byte) | `st354c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD `eb6fe82a`) | **rc 0 — PASS**: `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm), toolchain PASS (1.100.0), report-check **37 báo cáo / 516 hàng QUEUE**, self-test case âm OK, doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples **20/20**, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped**, doc-test OK | `st354c-gate.log` | `101f9982e12b3594c9ad90647c2658a03583743c98971e821858d9eedd6af22a` |

Log đặt tại `/home/ps/vislogs/st354c-{doc-before,doc-fresh,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0:
nhánh đã được fast-forward lên đúng nền đề bài `eb6fe82a`, commit này chỉ docs-only (journal),
không ảnh hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
