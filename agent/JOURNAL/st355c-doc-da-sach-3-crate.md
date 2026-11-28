<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-355c — kiểm chứng rustdoc 3 crate (`vis-plugin-host`/`vis-plugin-abi`/`vis-loader`): **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st355c`, worktree `/home/ps/viswt/st355c`. Đề bài ghi nền `main f9710a4a`;
  HEAD checkout ban đầu là `f2f7d6f1` (`[ST-00] VD-370: chot Song 43 ... + VD-371 mo Song 44`)
  — **1 commit trước** nền đề bài. `f9710a4a` (`[ST-00] QUEUE: them 4 hang ST-355a..d (VD-371)`)
  là con trực tiếp của `f2f7d6f1` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm). Đã **fast-forward
  con trỏ nhánh** trong worktree lên đúng nền đề bài (`git merge --ff-only f9710a4a`; nhánh
  không có commit riêng ⇒ ff thuần, **không** tạo merge commit, **không** đụng repo chính,
  **không** merge vào `main`, **không** push/tag). Mọi cổng chạy tại HEAD `f9710a4a`.
- **Lane**: journal này + 4 log (`/home/ps/vislogs/st355c-{doc-before,doc,fmt,gate}.log`).
  **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ nguyên), **0** tệp `.rs` cấp 1
  mới (R8), **không** `#![allow(...)]` mới, **không** đổi code/API, **không** đụng SPEC/sổ
  nợ/QUEUE (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff`
  (doc-only).
- **Tên crate**: `vis-plugin-host`, `vis-plugin-abi`, `vis-loader` — đúng tên đề bài, đều tồn
  tại trong `crates/`; cả 3 được `Documenting` thật ở lượt baseline (target riêng) lẫn lượt
  kiểm chứng (target mặc định worktree) ⇒ không phải cache.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `TMPDIR=/home/ps/vistmp/st355c-tmp` (thư mục riêng
  cùng đĩa `/dev/nvme0n1p2`, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`. Đĩa đầu **15 G** →
  cuối **11 G** (> ngưỡng dừng 5 G; target tạm baseline đã xoá sau kiểm). UTC
  `2026-11-28 20:56` (T7 `05:56` JST 2026-11-29 — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st355c-doc-before.log`, **rc 0**, HEAD
`f9710a4a`, `CARGO_TARGET_DIR=/home/ps/vistmp/st355c-tmp/target-doc-before` riêng để log thể
hiện đủ 3 crate và loại cache):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-plugin-host -p vis-plugin-abi -p vis-loader --no-deps
```

- Cả **3 crate** đều `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error** thật.
  `grep -niE 'error|warning|unresolved|broken|private intra-doc|file:'` không trả kết quả.
  **Không có `file:dòng` nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ, không
  có item private bị link trực tiếp, không có item public sai path. Baseline xác nhận sạch ngay
  từ đầu. Lượt kiểm chứng thứ hai tại target mặc định worktree cũng **rc 0 / 0 warning / 0 error**
  (log `st355c-doc.log`). Kết luận: **đã sạch thật** (số link rustdoc cần sửa: **0**).

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Nếu đã sạch thì journal 'đã sạch', KHÔNG sửa"; "Link resolve thật ⇒ không
sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"): không đổi doc-comment nào, kể cả dạng code
span (item private) hay `crate::...` (item public sai path). `git status` sạch sau các cổng.
**Số link rustdoc đã sửa: 0** (không có link cần sửa). Không vi phạm lệnh cấm: không
`#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `f9710a4a`, target riêng) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st355c-doc-before.log` | `7f2a61e3bee09f2090437f8ba43fba99e2bf530985c68a18840b1676fcda343b` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (kiểm chứng, target worktree) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st355c-doc.log` | `4ba84afb48ba3cd79161a1c900102d21070394f90f9bd1906f82bd042b5ace75` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 byte) | `st355c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD `f9710a4a`) | **rc 0 — PASS**: `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm), toolchain PASS (1.100.0), report-check **37 báo cáo / 520 hàng QUEUE**, self-test case âm OK, doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples **20/20**, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped**, doc-test OK | `st355c-gate.log` | `bd64d3112a8c31c9e0bd04bbd8318db22490e9e7b0209a4fa2a3ef88e2738da0` |

Log đặt tại `/home/ps/vislogs/st355c-{doc-before,doc,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0:
nhánh đã được fast-forward lên đúng nền đề bài `f9710a4a`, commit này chỉ docs-only (journal),
không ảnh hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
