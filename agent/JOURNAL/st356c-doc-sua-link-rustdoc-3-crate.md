<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-356c — sửa link rustdoc 3 crate (`vis-bytecode`/`vis-vm`/`vis-host-native`): **2 link, đã xanh** (docs-only)

- **Nhánh** `plan/st356c`, worktree `/home/ps/viswt/st356c`. Đề bài ghi nền `main 362ea63a`;
  HEAD checkout ban đầu là `4c596d25` (`[ST-00] VD-372: chot Song 44 ... + VD-373 mo Song 45`)
  — **1 commit trước** nền đề bài. `362ea63a` (`[ST-00] QUEUE: them 4 hang ST-356a..d (VD-373)`)
  là con trực tiếp của `4c596d25` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm). Đã **fast-forward
  con trỏ nhánh** trong worktree lên đúng nền đề bài (`git merge --ff-only main`; nhánh không có
  commit riêng ⇒ ff thuần, **không** tạo merge commit, **không** đụng repo chính, **không** merge
  vào `main`, **không** push/tag). Mọi cổng chạy tại HEAD `362ea63a`.
- **Lane**: journal này + **2 dòng doc-comment** + 4 log (`/home/ps/vislogs/st356c-{doc-before,doc,fmt,gate}.log`).
  **0** dòng mã sản phẩm, **0** đổi code/API, **0** dep (DAG giữ nguyên), **0** tệp `.rs` cấp 1
  mới (R8), **không** `#![allow(...)]` mới, **không** đụng SPEC/sổ nợ/QUEUE (ngoài lần ff-only nền
  đề bài), **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-bytecode`, `vis-vm`, `vis-host-native` — đúng tên đề bài, đều tồn tại trong
  `crates/`; cả 3 được `Documenting` thật ở lượt baseline lẫn lượt kiểm chứng (target riêng) ⇒
  không phải cache.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `TMPDIR=/home/ps/vistmp/st356c-tmp` (thư mục riêng
  cùng đĩa `/dev/nvme0n1p2`, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`. `CARGO_TARGET_DIR` riêng
  (`target-doc-before` / `target-doc-final`) cho lượt doc để log thể hiện đủ 3 crate và loại cache;
  đã xoá 2 target tạm sau khi xong. Đĩa đầu **15 G** → cuối **8,8 G** (> ngưỡng dừng 5 G).

## 1. Repro-first — chạy lệnh trước, có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st356c-doc-before.log`, **rc 101**, HEAD
`362ea63a`, `CARGO_TARGET_DIR=/home/ps/vistmp/st356c-tmp/target-doc-before` riêng):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-bytecode -p vis-vm -p vis-host-native --no-deps
```

Cả 3 crate đều `Documenting`, nhưng `vis-vm` trả **2 error** (`-D rustdoc::broken-intra-doc-links`
implied bởi `-D warnings`), kèm `could not document 'vis-vm'` ⇒ **rc 101**:

| # | `file:dòng` | Link hỏng | Nguyên nhân | Cách sửa theo đề bài |
|---|---|---|---|---|
| 1 | `crates/vis-vm/src/vm/host.rs:19` | `[`run`]` (`no item named 'run' in scope`) | `run` **là item public**, được re-export ở gốc crate (`lib.rs:137-138` `pub use vm::{run, ...}`), nhưng doc-comment trong `vm::host` gọi tên trần ⇒ **sai path** | đổi thành `[`crate::run`]` (khớp convention `[`crate::run_with_fs`]` đã có ở `host.rs:89`) |
| 2 | `crates/vis-vm/src/vm_frame.rs:8` | `[`call_builtin_frame`]` (`no item named 'call_builtin_frame' in scope`) | `call_builtin_frame` là `pub(crate)` (`vm_frame.rs:249`), **không** nằm trong `pub use` tại `lib.rs:141-144` ⇒ **item private** (không được rustdoc mặc định render) | đổi thành code span `` `call_builtin_frame` `` |

Không có link nào "resolve thật" để bỏ qua: cả 2 đều là link nội bộ hỏng thật, đã được repro
bằng log trước khi sửa.

## 2. Sửa doc-comment tối thiểu (2 dòng)

Chỉ đúng 2 dòng doc-comment, trong `crates/vis-vm/`:

- `src/vm/host.rs:19`: `/// Như [`run`] nhưng …` → `/// Như [`crate::run`] nhưng …`
- `src/vm_frame.rs:8`: `//! qua [`call_builtin_frame`] — …` → `//! qua `call_builtin_frame` — …`

**Số link rustdoc đã sửa: 2** (1 public sai path → `crate::...`; 1 private → code span).
Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep, không thêm
tệp `.rs` cấp 1 (R8). `git diff --stat`: 2 tệp, 2 dòng thêm / 2 dòng xoá.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `362ea63a`, target riêng) | **rc 101** — 2 error thật (xem mục 1) | `st356c-doc-before.log` | `81f1073882ebb9b2fe9789a93e43719e10ba8ffa8c7fbaccba52b80361a2dff4` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (kiểm chứng, target sạch `target-doc-final`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st356c-doc.log` | `510de8893349ac7b15c605092cae71c16df9d413bcaeef4b5bd4f1a730b60f22` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 byte) | `st356c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD `362ea63a`) | **rc 0 — PASS**: `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm), toolchain PASS (1.100.0), self-test case âm OK, report-check **37 báo cáo / 524 hàng QUEUE**, doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples **20/20**, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped**, doc-test OK + `gate --fast: PASS` | `st356c-gate.log` | `80eaf6e891f7c77d384bd38aa54aa39eaa4b351796ee0965032ffb2657631509` |

Log đặt tại `/home/ps/vislogs/st356c-{doc-before,doc,fmt,gate}.log`.
**Doc exit cuối cùng: 0** (số link sửa 2; đã chạy lại sau sửa ⇒ không còn gì phải chạy lại).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff` (đề bài
cấm vì doc-only). Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Lưu ý cho A0: nhánh đã được fast-forward lên đúng nền đề bài `362ea63a`, commit này
đổi đúng 2 dòng doc-comment trong `vis-vm` + journal, không ảnh hưởng code/API/cổng, có thể
cherry-pick/merge vào `main` không xung đột nếu cần.
