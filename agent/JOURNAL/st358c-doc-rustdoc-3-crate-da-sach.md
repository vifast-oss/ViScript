<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-358c — rustdoc 3 crate (`vis-conformance`/`vis-syntax`/`vis-diag`): **đã sạch, 0 link sửa** (docs-only)

- **Nhánh** `plan/st358c`, worktree `/home/ps/viswt/st358c`. Đề bài ghi nền `main 0027b0a1`;
  HEAD checkout ban đầu là `f1411e3a` (`[ST-00] VD-376: chot Song 46 (dong #100/#102, #23 giu mo,
  so 11/184) + VD-377 mo Song 47`) — **1 commit trước** nền đề bài. `0027b0a1`
  (`[ST-00] QUEUE: them 4 hang ST-358a..d (VD-377)`) là con trực tiếp của `f1411e3a` và chỉ đổi
  `agent/QUEUE.md` (4 dòng thêm, đúng 4 lát `ST-358a..d`). Đã **fast-forward con trỏ nhánh** trong
  worktree lên đúng nền đề bài (`git merge --ff-only main`; nhánh không có commit riêng ⇒ ff thuần,
  **không** tạo merge commit, **không** đụng repo chính, **không** merge vào `main`, **không**
  push/tag). Mọi cổng chạy tại HEAD `0027b0a1`.
- **Lane**: journal này + 4 log (`/home/ps/vislogs/st358c-{doc-before,doc,fmt,gate}.log`).
  **0** dòng doc-comment đổi, **0** dòng mã sản phẩm, **0** đổi code/API, **0** dep (DAG giữ nguyên),
  **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không** đụng SPEC/sổ nợ/QUEUE
  (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff` (đề bài cấm vì
  doc-only). Không sửa gì vì baseline đã sạch — đúng chỉ thị "nếu sạch thì journal 'đã sạch',
  KHÔNG sửa".
- **Tên crate**: `vis-conformance`, `vis-syntax`, `vis-diag` — đúng tên đề bài, đều tồn tại trong
  `crates/`; cả 3 được `Documenting` thật ở **cả hai** lượt (target riêng, sạch) ⇒ không phải cache.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `TMPDIR=/home/ps/vistmp/st358c-tmp` (thư mục riêng
  cùng đĩa `/dev/nvme0n1p2`, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`. `CARGO_TARGET_DIR` riêng
  (`target-doc-before` / `target-doc-final` / `target-gate`) cho các lượt để log thể hiện đủ 3 crate
  và loại cache; đã xoá 3 target tạm sau khi xong (còn 75 M rác test của gate trong TMPDIR). Đĩa đầu
  **14 G** → đáy **8,4 G** lúc chạy gate → lại **11 G** sau dọn (đều > ngưỡng dừng 5 G).

## 1. Repro-first — chạy lệnh trước (không sửa gì trước khi có lỗi thật)

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st358c-doc-before.log`, **rc 0**, HEAD
`0027b0a1`, `CARGO_TARGET_DIR=/home/ps/vistmp/st358c-tmp/target-doc-before` riêng):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-conformance -p vis-syntax -p vis-diag --no-deps
```

Cả 3 crate đều `Documenting` (`grep -c '^ Documenting'` = **3**), `Finished ... in 3.40s`, sinh
`index.html` cho cả 3, **0 error / 0 warning** (đã quét log bằng
`grep -iE 'warning|error|broken|unresolved'` ⇒ không có dòng nào).
`-D rustdoc::broken-intra-doc-links` implied bởi `-D warnings` ⇒ không có link nội bộ hỏng thật
để repro cũng như để sửa. Kết luận: **đã sạch**, bỏ qua bước sửa doc-comment.

## 2. Sửa doc-comment tối thiểu — **không cần sửa**

Không có `file:dòng` nào để sửa. **Số link rustdoc đã sửa: 0** (0 public sai path → `crate::...`,
0 private → code span). `git diff --stat` với nội dung sản phẩm: rỗng. Lệnh cấm đều không vi phạm:
không `#![allow(...)]`, không đổi code/API, không thêm dep, không thêm tệp `.rs` cấp 1 (R8).

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `0027b0a1`, target sạch `target-doc-before`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st358c-doc-before.log` | `5444167ec6ce78dae8c1a1cf5e12eb10169a219d6e29c43a2d451cdfd63382c1` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (kiểm chứng, target sạch `target-doc-final`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st358c-doc.log` | `b4728b59dca8eda3f8decf9b7a07f6f93fdd9f6f4acd8f48a9cbe9e23bb2cb81` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng — sha của tệp rỗng) | `st358c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD `0027b0a1`) | **rc 0 — PASS**: `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm), toolchain PASS (1.100.0), self-test case âm OK, report-check **37 báo cáo / 532 hàng QUEUE**, doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples **20/20**, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped**, doc-test OK + `gate --fast: PASS` | `st358c-gate.log` | `a3f74b5d2d3cc6bb87915d1f5850838cf1a48f3d2bee5493366d0e3862752356` |

Log đặt tại `/home/ps/vislogs/st358c-{doc-before,doc,fmt,gate}.log`.
**Doc exit cuối cùng: 0** (số link sửa 0; baseline đã sạch nên không còn gì phải chạy lại).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff` (đề bài
cấm vì doc-only). Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Lưu ý cho A0: nhánh đã được fast-forward lên đúng nền đề bài `0027b0a1`; commit này
chỉ thêm journal, **không đổi mã/doc-comment nào**, không ảnh hưởng code/API/cổng, có thể
cherry-pick/merge vào `main` không xung đột nếu cần.
