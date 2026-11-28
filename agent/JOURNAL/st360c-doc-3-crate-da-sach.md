<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-360c — rustdoc 3 crate (`vis-cli`/`vis-fmt`/`vis-loader`): **đã sạch, 0 link sửa** (docs-only)

- **Nhánh** `plan/st360c`, worktree `/home/ps/viswt/st360c`. Đề bài ghi nền `main 1bdecfc4`;
  HEAD checkout ban đầu là `e7858891` (`[ST-00] VD-380: chot Song 48 ... + VD-381 mo Song 49`)
  — **1 commit trước** nền đề bài. `1bdecfc4` (`[ST-00] QUEUE: them 4 hang ST-360a..d (VD-381)`)
  là con trực tiếp của `e7858891` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm). Đã **fast-forward
  con trỏ nhánh** trong worktree lên đúng nền đề bài (`git merge --ff-only 1bdecfc4`; nhánh không
  có commit riêng ⇒ ff thuần, **không** tạo merge commit; **không** đụng repo chính — `main` vẫn
  ở `1bdecfc4` và không bị động vào — **không** merge vào `main`, **không** push/tag). Mọi cổng
  chạy lại từ đầu tại HEAD `1bdecfc4`.
- **Lane**: journal này + 4 log (`/home/ps/vislogs/st360c-{doc-before,doc,fmt,gate}.log`).
  **0** dòng doc-comment đổi, **0** dòng mã sản phẩm, **0** đổi code/API, **0** dep (DAG giữ nguyên),
  **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không** đụng SPEC/sổ nợ/QUEUE
  (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff` (đề bài cấm vì
  doc-only). Không sửa gì vì baseline đã sạch — đúng chỉ thị "nếu sạch thì journal 'đã sạch',
  KHÔNG sửa".
- **Tên crate**: `vis-cli`, `vis-fmt`, `vis-loader` — đúng tên đề bài, đều tồn tại trong
  `crates/`; cả 3 được `Documenting` thật ở **cả hai** lượt (target riêng, sạch) ⇒ không phải cache.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `RUSTUP_TOOLCHAIN=1.100.0`),
  `TMPDIR=/home/ps/vistmp/st360c-tmp` (thư mục riêng cùng đĩa `/dev/nvme0n1p2`, **không** phải
  tmpfs), `CARGO_BUILD_JOBS=2`. `CARGO_TARGET_DIR` riêng (`target-doc-before` / `target-doc-final`
  / `gate-target`) cho 3 lượt để log thể hiện đủ 3 crate và loại cache. Đĩa đầu **14 G** → cuối
  **6,9 G** (> ngưỡng dừng 5 G); đã xoá 3 target tạm + thư mục TMPDIR sau khi xong.

## 1. Repro-first — chạy lệnh trước (không sửa gì trước khi có lỗi thật)

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st360c-doc-before.log`, **rc 0**, HEAD
`1bdecfc4`, `CARGO_TARGET_DIR=/home/ps/vistmp/st360c-tmp/target-doc-before` riêng):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-fmt -p vis-loader --no-deps
```

Cả 3 crate đều `Documenting`, `Finished ... in 13.56s`, sinh `index.html` cho cả 3, **0 error /
0 warning** (quét log bằng `grep -iE 'warning|error|broken|unresolved|failed'` ⇒ chỉ khớp tên
crate `thiserror`, không có dòng lỗi/cảnh báo thật). `-D rustdoc::broken-intra-doc-links` implied
bởi `-D warnings` ⇒ không có link nội bộ hỏng thật để repro cũng như để sửa. Kết luận: **đã sạch**,
bỏ qua bước sửa doc-comment.

## 2. Sửa doc-comment tối thiểu — **không cần sửa**

Không có `file:dòng` nào để sửa. **Số link rustdoc đã sửa: 0** (0 public sai path → `crate::...`,
0 private → code span). `git diff` với nội dung sản phẩm: rỗng. Lệnh cấm đều không vi phạm:
không `#![allow(...)]`, không đổi code/API, không thêm dep, không thêm tệp `.rs` cấp 1 (R8).

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `1bdecfc4`, target sạch `target-doc-before`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st360c-doc-before.log` | `055544ab81ac0bc399c3ea28ac25a84ca52b4fe913dd0cb35b30234219c400c4` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (kiểm chứng, target sạch `target-doc-final`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st360c-doc.log` | `f7ed199da0c9f047952ca0e3a318e30a8e16c31c1c2846bece548271a8d3fecb` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 dòng diff) | `st360c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD `1bdecfc4`, `CARGO_TARGET_DIR=/home/ps/vistmp/st360c-tmp/gate-target`) | **rc 0 — PASS**: `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm), toolchain PASS (1.100.0), self-test case âm OK, report-check **37 báo cáo / 540 hàng QUEUE**, doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples **20/20** xanh, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped**, doc-test OK + `gate --fast: PASS` | `st360c-gate.log` | `be1aecb9bb81b31ffa53b04e0de6eebf67f1f7306a71beaf52eeb520702117ac` |

Log đặt tại `/home/ps/vislogs/st360c-{doc-before,doc,fmt,gate}.log`.
**Doc exit cuối cùng: 0** (số link sửa 0; baseline đã sạch nên không còn gì phải chạy lại).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff` (đề bài
cấm vì doc-only). Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Lưu ý cho A0: nhánh đã được fast-forward lên đúng nền đề bài `1bdecfc4`; commit này
chỉ thêm journal, **không đổi mã/doc-comment nào**, không ảnh hưởng code/API/cổng, có thể
cherry-pick/merge vào `main` không xung đột nếu cần.
