<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-369c — docs-only: kiểm chứng rustdoc `-D warnings` cho `vis-conformance`/`vis-syntax`/`vis-diag` — **đã sạch**

- **Nhánh** `plan/st369c`, worktree `/home/ps/viswt/st369c`, nền giao việc `main` `6667c2d9`
  (`[ST-00] QUEUE: them 4 hang ST-369a..d (VD-400)`). Worktree ban đầu đứng ở `a044b1e3`
  (cha trực tiếp của `6667c2d9`, **0 commit riêng**, `git status` sạch) ⇒ đã `git reset --hard
  6667c2d9` để đúng nền (khác biệt duy nhất: 4 hàng QUEUE `ST-369a..d`, **không** chạm crate
  hay doc-comment nào). **Không** đụng repo chính `/home/ps/ViScript`, **không** merge/push/tag
  vào `main`.
- **Lane**: docs-only, disjoint với `ST-369a/b/d`. **0 dòng mã sản phẩm**, **0 test mới**,
  **0 crate/dep mới**, **0 `#![allow(...)]`**, **0 tệp `.rs` cấp 1 mới**, **không đụng code/API**.
- **Kết luận nhiệm vụ**: **đã sạch từ đầu** ⇒ theo lệnh giao việc **KHÔNG sửa bất kỳ
  doc-comment nào**. Số doc-comment bị hỏng/link hỏng cần sửa: **0**. Số dòng doc-comment hiện
  có trong 3 crate: **449**; số mẫu link nội bộ dạng `` [`…`] `` được rustdoc soát: **67**, tất cả
  hợp lệ.
- **Đĩa**: đầu **7,3 G**, thấp nhất **6,1 G**, cuối **8,6 G** (> ngưỡng dừng 5 G ⇒ không HOLD).
- **Sự cố ngoài lane**: trong lúc chạy cổng, worktree/nhánh bị ngoại bộ dọn mất (lúc `git worktree
  list` từ repo chính không còn `st369c`, `plan/st369c` không tồn tại, `main` đã có `[REVIEW] merge
  ST-369d`). Tệp journal này đã được sao lưu `/tmp/opencode/st369c-journal.md`, sau đó lane được
  dựng lại đúng nền bằng `git worktree add -b plan/st369c /home/ps/viswt/st369c 6667c2d9` và journal
  được khôi phục nguyên vẹn. **Không** merge/push, **không** sửa tệp tracked nào của repo chính.

## 1. Lệnh chạy TRƯỚC (baseline, bắt buộc)

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-conformance -p vis-syntax -p vis-diag --no-deps
```

- Toolchain **1.100.0** (`rustup run 1.100.0 cargo`, đúng `rust-toolchain.toml`/MSRV),
  `CARGO_BUILD_JOBS=2`, `TMPDIR=/dev/shm/st369c-tmp` (đĩa riêng tmpfs, không ăn đĩa `root`).
- Kết quả: **rc = 0**, **0 warning / 0 error**; cả 3 crate đều có dòng `Documenting …` thật
  (không phải kết quả cache), sinh `target/doc/vis_conformance/index.html` + 4 tệp khác.
- Log: `/home/ps/vislogs/st369c-doc-before.log`
  sha256 `96f2341c957c3a25533b1534e294855f92531dc870987e6cdd3db1e69baa4057`.
- Vì baseline đã sạch ⇒ **0 thay đổi tài liệu/doc-comment**, journal này là tệp duy nhất được
  commit.

## 2. Cổng lát này

| Kiểm | Kết quả | Log |
|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-conformance -p vis-syntax -p vis-diag --no-deps` | **rc 0 / 0 warning / 0 error** | `/home/ps/vislogs/st369c-doc-before.log` |
| `cargo fmt --all -- --check` | **rc 0**, sạch | `/home/ps/vislogs/st369c-fmt.log` |
| `./vis-dev gate --fast` | **PASS**, rc 0 | `/home/ps/vislogs/st369c-gate.log` |

- Gate chi tiết: chọn cargo `/home/ps/.cargo/bin/cargo` **1.100.0**; `fmt` OK, `clippy` OK,
  `toolchain` OK, `release` OK, `build` OK, `doc-examples` OK (31 khối: 26 xanh + 5 ngoại lệ đỏ
  đúng), `readme-examples` OK (20/20).
- **L0 test: nextest 3973/3973 PASS, 4 skipped** (66 binary, 1 slow) — đúng baseline **3973**
  sau merge `#99`; doc-test **5 passed / 0 failed / 1 ignored**.
- Sau khi dựng lại worktree (nền/mã nguồn không đổi), chạy lại doc + fmt: **rc 0 / 0 warning /
  0 error** và **rc 0**; log `/home/ps/vislogs/st369c-doc-verify.log` sha256
  `b685da622d1ddc88caf1584540fb6829970bf5d4942b57cf0cd68673a5e4d198`,
  `/home/ps/vislogs/st369c-fmt-verify.log` sha256
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (tệp rỗng).
- sha256 bổ sung: `st369c-fmt.log` `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
  (tệp rỗng → không có dòng nào), `st369c-gate.log`
  `3c6429da90e1a12221ad250ae285c0cf881d067b7bf1458f464174d5b1b63699`.
- **Không chạy `vis-diff`**: lane docs-only, **0 dòng mã đổi**, không đụng compiler/runtime/VM
  (VD-289) ⇒ `lech` = **N/A**, không phải `0` đo được.

## 3. Bàn giao

- Commit: `[ST-369c] doc: xac minh rustdoc -D warnings da sach (0 link hong)`.
- **Không** merge/push/tag; repo chính nguyên vẹn. Worktree/nhánh dọn theo VD-288 sau khi A0 chốt.
- Tài liệu **không tự đóng nợ**; chỉ báo cáo kết quả kiểm chứng, A0 quyết cuối.
