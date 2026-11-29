<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-366c — rustdoc `-D warnings`: `vis-diag` / `vis-loader` / `vis-plugin-abi` **đã sạch** (docs-only)

- **Nhánh** `plan/st366c`, worktree `/home/ps/viswt/st366c`. Nền đề bài ghi `main 10a7f651`;
  HEAD làm việc thực tế là `24c28ece` (`[ST-00] VD-392: chot Song 54 ...`) — cây sạch trước khi
  ghi journal (`git status --porcelain` rỗng). **Không** đụng repo chính, **không** merge,
  **không** push/tag.
- **Lane disjoint**: **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới,
  **không** `#![allow(...)]`, **không** đổi code/API, **không** chạy `vis-diff` (đề bài doc-only,
  VD-289), **không** soak/fuzz/3× full gate. Chỉ journal này + 4 log `/home/ps/vislogs/st366c-*.log`.
- Môi trường: toolchain `1.100.0` (`rustc 1.100.0 (0ef1bc386 2026-11-09)`,
  `PATH=/home/ps/.cargo/bin`), `CARGO_BUILD_JOBS=2`,
  `TMPDIR=/home/ps/vislogs/st366c-tmp` (**đĩa** nvme, không tmpfs).

## 1. Lấy lỗi thật TRƯỚC khi sửa

Chạy đúng lệnh đề bài:

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-diag -p vis-loader -p vis-plugin-abi --no-deps
```

- Lần 1 (target mặc định của worktree): **rc 0**, 23 dòng log; `grep -nEi
  'warning|error|broken|unresolved|rustdoc'` → **0 dòng**. Log có `Documenting vis-diag`,
  `Documenting vis-loader`, `Documenting vis-plugin-abi`, `Finished`, `Generated` —
  **3/3 crate được rustdoc thật**.
- Lần 2 (để loại trừ cache/replay warning), `CARGO_TARGET_DIR=/home/ps/vislogs/st366c-target-fresh`
  — **build fresh**, **rc 0**, cùng `Documenting` 3/3 crate, **0** dòng `error`/`warning`/link hỏng.
  Thư mục target fresh đã xóa ngay sau verify để tiết kiệm đĩa.
- Số link: **58** intra-doc link dạng `` [`...`] `` trong doc-comment (`///`/`//!`) của 3 crate
  (`vis-diag` 28, `vis-loader` 28, `vis-plugin-abi` 2); tất cả **resolve thật** (không có link
  hỏng nào dưới `-D warnings`).

**Kết luận: 0 link hỏng, 0 warning, doc exit 0/0.** Theo đề bài ("nếu sạch thì journal 'đã
sạch', KHÔNG sửa") ⇒ **không sửa doc-comment nào**, không thêm `crate::...`, không đổi code span.

## 2. Cổng sau khi xác nhận sạch

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-diag -p vis-loader -p vis-plugin-abi --no-deps` (lần 1) | **exit 0 / 0 warning / 0 link hỏng**, 3/3 crate | `st366c-doc-before.log` (23 dòng) | `9df788bf11fb14014b542f868bd160940e678ba8454bd1ee7bd5a1655705a239` |
| `... cargo doc ...` (fresh target, verify lại) | **exit 0 / 0 warning / 0 link hỏng**, 3/3 crate | `st366c-doc-fresh.log` (23 dòng) | `d98727a15fb9dff8a6ceb7a8c82b89c73649bf533da0d542b3d802972e3fa3e1` |
| `cargo fmt --all -- --check` | **OK** (rc 0, log rỗng 0 byte) | `st366c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **PASS** (rc 0; `3971 tests run: 3971 passed, 4 skipped`, `--- L0 test: OK`, `vis-dev gate --fast: PASS`) | `st366c-gate.log` (4362 dòng) | `b4d30ec2eb724a788a598b3b386913db6ecb4df85faf71da2bf27e0399e4af4a` |

Đĩa đầu **8.0 G** → cuối **5.4 G** (`df -h /home/ps`), luôn **> ngưỡng dừng 5 G**, không phải
dừng giữa chừng.

## 3. Blocker / việc còn lại

Không blocker. Không có link rustdoc cần sửa; commit này chỉ journal (docs-only), nằm thẳng trên
nền đề bài nên merge/cherry-pick vào `main` không xung đột. Chờ A0 review/merge; worktree & nhánh
dọn theo VD-288 **sau khi** merge (không tự dọn ở đây).
