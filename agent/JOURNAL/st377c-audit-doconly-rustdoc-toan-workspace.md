<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-377c — docs-only: audit rustdoc/format toàn workspace — **ĐÃ SẠCH, KHÔNG SỬA**

Agent 2 (Builder) · **2026-11-29** · Sóng 66 / `VD-416` · lane **docs-only**, disjoint với
`ST-377a/b/d` · worktree `/home/ps/viswt/st377c`, nhánh `plan/st377c`, nền giao việc
`main` `3abe1115`. HEAD worktree `8f6feec5` là cha trực tiếp của `main` (`git rev-list --count
HEAD..main` = **1**; diff `HEAD..main` chỉ **1 tệp tài liệu** `agent/QUEUE.md` — mở 4 hàng
`ST-377a..d`). Lane docs-only nên diff QUEUE **không** chạm crate hay doc-comment nào ⇒ mã
các crate đúng nền giao việc. **Không** đụng repo chính `/home/ps/ViScript`, **không**
merge/push/tag, **không** đổi sổ (`QUEUE.md`, `DECISIONS.md`, `SO-NO.md`), **không** đụng
`docs/SPEC*`, **không tự đóng nợ** (A0-owned).

Trọng tâm lane này (VD-416): các crate đã kiểm ở sóng trước (`ST-371c`:
`vis-conformance`/`vis-core`/`vis-plugin-host`; `ST-372c`: `vis-cli`/`vis-fmt`/`vis-loader`;
`ST-373c`: `vis-bytecode`/`vis-vm`/`vis-host-native`; `ST-374c`: 14 crate còn lại) ⇒ chạy
lại **tổng hợp toàn workspace** để xác nhận sạch, kèm `cargo fmt --all -- --check`.

## 1. Kết luận

**Đã sạch.** Không phát hiện link hỏng thật hay lỗi format ⇒ **không sửa gì** ngoài journal
này. **0 dòng mã sản phẩm**, **0 test mới**, **0 crate/dep mới**, **0 tệp `.rs` cấp 1 mới**,
**0 `#![allow(...)]` mới**, **không** đổi code/API/dep, **không** chạy `vis-diff` (docs-only).

| Kiểm | Kết quả |
|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | **rc 0 / 0 warning / 0 error**, 23/23 crate được document |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) |
| `./vis-dev gate --fast` | **PASS, rc 0** — 3973 tests run: 3973 passed, 4 skipped (khớp baseline) |

## 2. Thống kê doc-comment (đếm bằng `grep` trên `crates/**/src/**/*.rs` + `vis-host-linux/src/**/*.rs`)

| Chỉ số | Số |
|---|---|
| Tệp `.rs` trong `src/` (429 tệp) | **429** |
| Dòng doc-comment `///` + `//!` (không tính `tests/`) | **11171** |
| Dòng doc-comment `///` + `//!` (kể cả `tests/`) | **20270** |
| Mẫu link nội bộ `` [`…`] `` trong doc-comment | **727** |
| Mẫu link nội bộ `` [`…`] `` trong mọi tệp `.rs` | **739** |
| `#![allow(...)]` cấp crate có sẵn (**giữ nguyên, không thêm/không đổi**) | **4** |

Rustdoc chạy với `-D warnings` (= kéo `-D rustdoc::broken-intra-doc-links`) soát hợp lệ
**toàn bộ 727 link** trong doc-comment; **0 link hỏng**. Link `landlock::RestrictionStatus`
đã sửa ở ST-374c vẫn đúng sau khi chạy lại tổng hợp.

## 3. Lệnh chạy + log

Môi trường chung: `PATH=/home/ps/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`,
`TMPDIR=/dev/shm/st377c-tmp` (tmpfs riêng **7,1 G** trống, không ăn đĩa `root`),
`CARGO_BUILD_JOBS=2`, toolchain **1.100.0** (`rustc 1.100.0 (0ef1bc386 2026-11-09)`,
`cargo 1.100.0 (3acc79c0c 2026-11-05)` — đúng `rust-toolchain.toml`/MSRV `rust-version`).

```
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps -j 2
cargo fmt --all -- --check
TMPDIR=/dev/shm/st377c-tmp CARGO_BUILD_JOBS=2 RUSTUP_TOOLCHAIN=1.100.0 ./vis-dev gate --fast
```

| Log | rc | sha256 |
|---|---|---|
| `/home/ps/vislogs/st377c-doc-after.log` | **0** (`st377c-doc-after.exit`) | `32cd7a557f585aa6db715bb68ac986a2979579efa234c20b405f15780c6d5cb5` |
| `/home/ps/vislogs/st377c-fmt.log` (rỗng, 0 byte) | **0** (`st377c-fmt.exit`) | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `/home/ps/vislogs/st377c-gate-fast.log` | **0** (`st377c-gate-fast.exit`) | `308b2e72dae331a63ed320c2fa0400c82fb64d80c1df46fb227a84d31f8f7735` |

- Doc log: 23 dòng `Documenting …` (đủ 23 member workspace), kết thúc
  `Generated …/target/doc/vis_bytecode/index.html and 26 other files`; `Finished dev … in 16.53s`.
  Hai dòng khớp `grep -iE 'warning|error'` là **tên crate** `thiserror`/`thiserror-impl`,
  **không phải** warning/error thật.
- Gate log: `toolchain: PASS` (rust-version 1.100.0 khớp rust-toolchain.toml), `--- L0 test:
  OK`, `vis-dev gate --fast: PASS`. `Summary [113.427s] 3973 tests run: 3973 passed (1 slow),
  4 skipped` ⇒ đúng baseline **3973**, không phải 3971.
- **Không chạy `vis-diff`**: lane docs-only, 0 dòng mã/products đổi ⇒ `lech` = **N/A**
  (VD-289), không phải 0 đo được.
- **Đĩa**: đầu **13 G**, cuối **10 G** (> ngưỡng dừng **5 G**) ⇒ không HOLD.

## 4. Bàn giao

- Commit: `[ST-377c] doc: xac nhan toan workspace rustdoc/fmt sach (0 link hong)`.
- **Không** merge/push/tag; repo chính nguyên vẹn. Worktree/nhánh dọn theo VD-288 sau khi A0
  chốt.
- Tài liệu **không tự đóng nợ**; chỉ báo cáo kết quả kiểm chứng, A0 quyết cuối.
