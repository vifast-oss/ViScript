<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-364b — rustdoc `-D warnings`: `vis-pkg` / `vis-plugin-host` **đã sạch** (docs-only)

- **Nhánh** `plan/st364b`, worktree `/home/ps/viswt/st364b`. Đề bài ghi nền `main 4918b8cf`,
  nhưng HEAD làm việc thực tế là `f48930ce` (= tip `main` hiện tại, `4918b8cf` **không** phải
  tổ tiên — đã kiểm `git merge-base --is-ancestor`). Cây sạch trước khi ghi journal.
  **Không** đụng repo chính, **không** merge, **không** push/tag.
- **Lane disjoint**: **KHÔNG** đụng `crates/vis-lsp/` (lane của ST-364a); journal này + 4 log
  `/home/ps/vislogs/st364b-*.log`. **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs`
  cấp 1 mới, **không** `#![allow(...)]`, **không** đổi code/API, **không** chạy `vis-diff`
  (đề bài doc-only, VD-289), **không** soak/fuzz/3× full gate.
- Môi trường: toolchain `1.100.0` (`rustc 1.100.0 (0ef1bc386 2026-11-09)`,
  `PATH=/home/ps/.cargo/bin`), `CARGO_BUILD_JOBS=2`,
  `TMPDIR=/home/ps/vislogs/st364b-tmp` (**đĩa** nvme, không tmpfs).

## 1. Lấy lỗi thật TRƯỚC khi sửa

Chạy đúng lệnh đề bài:

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-pkg -p vis-plugin-host --no-deps
```

- Lần 1 (target mặc định của worktree): **rc 0**, 31 dòng log; `grep -nE
  '^(error|warning)(\[|:)|broken.intra.doc|unresolved link|private intra|unresolved'` → **0 dòng**.
  Log có `Documenting vis-plugin-host`, `Documenting vis-pkg`, `Finished`, `Generated` —
  **2/2 crate được rustdoc thật**.
- Lần 2 (để loại trừ cache/replay warning), `CARGO_TARGET_DIR=/home/ps/vislogs/st364b-target-fresh`
  — **build fresh**, **rc 0**, cùng `Documenting` 2/2 crate, **0** dòng `error`/`warning`/link hỏng.
  Thư mục target fresh đã xóa ngay sau verify để tiết kiệm đĩa.
- Số link: **30** intra-doc link dạng `` [`...`] `` trong doc-comment (`///`/`//!`) của 2 crate;
  tất cả **resolve thật** (không có link hỏng nào dưới `-D warnings`).

**Kết luận: 0 link hỏng, 0 warning, doc exit 0/0.** Theo đề bài ("nếu sạch thì journal 'đã
sạch', KHÔNG sửa") ⇒ **không sửa doc-comment nào**, không thêm `crate::...`, không đổi code span.

## 2. Cổng sau khi xác nhận sạch

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-pkg -p vis-plugin-host --no-deps` (lần 1) | **exit 0 / 0 warning / 0 link hỏng**, 2/2 crate | `st364b-doc-before.log` (31 dòng) | `881be39679b1bb030cd21c7c179d3218d11dbbe43a7c1d51aba00477c3f5b02d` |
| `... cargo doc ...` (fresh target, verify lại) | **exit 0 / 0 warning / 0 link hỏng**, 2/2 crate | `st364b-doc-fresh.log` (31 dòng) | `d5bf111afcf13b1a02a3b91867082788b165270edbf49b9bac13d2a884e2e5f4` |
| `cargo fmt --all -- --check` | **OK** (rc 0, log rỗng 0 byte) | `st364b-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **PASS** (rc 0; `3965 tests run: 3965 passed, 4 skipped`, `--- L0 test: OK`, `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`) | `st364b-gate.log` (4356 dòng) | `2169972be827e143afbc6dbb65c300046171bceda9a8bee2e18fab456f5ef5fb` |

Đĩa đầu **12 G** → cuối **8.9 G** (`df -h /home/ps`), luôn **> ngưỡng dừng 5 G**, không phải
dừng giữa chừng.

## 3. Blocker / việc còn lại

Không blocker. Không có link rustdoc cần sửa; commit này chỉ journal (docs-only), nằm thẳng trên
nền đề bài nên merge/cherry-pick vào `main` không xung đột. Chờ A0 review/merge; worktree & nhánh
dọn theo VD-288 **sau khi** merge (không tự dọn ở đây).
