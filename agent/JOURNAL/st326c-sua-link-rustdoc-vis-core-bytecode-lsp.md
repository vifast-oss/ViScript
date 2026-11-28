<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-326c — sửa link rustdoc hỏng trong `vis-core` / `vis-bytecode` / `vis-lsp`

- **Nhánh**: `plan/st326c`, nền `main` = `7194bbb6`; worktree `/home/ps/viswt/st326c`.
  **Không** đụng repo chính, **không** merge/push (VD-279).
- **Lane**: doc-comment **only** trong 3 crate `vis-bytecode`, `vis-core`, `vis-lsp`.
  **Không** đổi code/API, **không** dùng `#![allow(...)]`, **không** thêm dependency (giữ DAG
  23 crate / 5 tầng), **không** chạy `vis-diff` (doc-only).
- **Môi trường**: PATH `/home/ps/.cargo/bin` → cargo/rustc/rustdoc **1.100.0** (`/usr/bin/cargo`
  1.93.1 quá cũ, không dùng), `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/st326c-tmp` (đĩa).
  Đĩa đầu **28 G**, cuối **19 G** (> ngưỡng dừng 5 G).

## 1. Đỏ-trước (reproduce trong worktree)

`RUSTDOCFLAGS="-D warnings" cargo doc -p vis-core -p vis-bytecode -p vis-lsp --no-deps`
cho **rc 101**. Vì rustdoc dừng ở crate đầu fail, phải chạy **2 lượt** để thấy hết:
`st326c-doc-before.log` (vis-bytecode, 10 lỗi) rồi `st326c-doc-iter2.log` (vis-core, 6 lỗi).
Tổng **16 link hỏng**, liệt kê đúng theo log đỏ:

| # | Vị trí | Item / lý do | Cách sửa |
|---|---|---|---|
| 1 | `vis-bytecode/src/decode.rs:239` | `INSTRUMENTED_VERSION` — không import trong `decode` | `crate::format::INSTRUMENTED_VERSION` |
| 2 | `vis-bytecode/src/fee.rs:6` | `FeeKind` — không ở scope module-doc | `crate::fee::FeeKind` |
| 3 | `vis-bytecode/src/fee.rs:9` | `verify_fee` — không ở scope module-doc | `crate::fee::verify_fee` |
| 4 | `vis-bytecode/src/fee.rs:20` | `EVENT_TABLE_VERSION` — không ở scope module-doc | `crate::fee::EVENT_TABLE_VERSION` |
| 5 | `vis-bytecode/src/fee.rs:21` | `WEIGHT_TABLE_VERSION` — không ở scope module-doc | `crate::fee::WEIGHT_TABLE_VERSION` |
| 6 | `vis-bytecode/src/fee.rs:91` | `INSTRUMENTED_VERSION` — thiếu `crate::format::` | `crate::format::INSTRUMENTED_VERSION` |
| 7 | `vis-bytecode/src/lib.rs:6` | `format` — nhập nhằng module/macro | `mod@format` |
| 8 | `vis-bytecode/src/lib.rs:7` | `encode` — nhập nhằng fn/module | `encode()` |
| 9 | `vis-bytecode/src/lib.rs:7` | `decode` — nhập nhằng fn/module | `decode()` |
| 10 | `vis-bytecode/src/lib.rs:12` | `format` — nhập nhằng module/macro | `mod@format` |
| 11 | `vis-core/src/host/db.rs:12` | `FsHost` — không import trong `host::db` | `crate::host::FsHost` |
| 12 | `vis-core/src/host/db.rs:12` | `NetHost` — không import trong `host::db` | `crate::host::NetHost` |
| 13 | `vis-core/src/host/fs.rs:76` | đích ghi `crate::stdlib::DAU_QUYEN` — không có module `stdlib` | `crate::host::DAU_QUYEN` |
| 14 | `vis-core/src/host/fs.rs:419` | `phan_tich_glob` — hàm private | code span `phan_tich_glob` |
| 15 | `vis-core/src/value/mod.rs:14` | `ten` — module private | code span `ten` |
| 16 | `vis-core/src/value/mod.rs:15` | `lit` — module private | code span `lit` |

### Đối chiếu ứng viên READ-ONLY của planner

Planner đoán 4 link, đã xác nhận bằng log đỏ trước khi sửa:

- `vis-core/src/host/fs.rs:407` `[FsHost::walk]` — **resolve được**, KHÔNG sửa (không có trong log lỗi).
- `vis-core/src/host/fs.rs:419` `[phan_tich_glob]` — **xác nhận hỏng**, đã sửa (mục 14).
- `vis-bytecode/src/fee.rs:91` `[INSTRUMENTED_VERSION]` — **xác nhận hỏng**, đã sửa (mục 6).
- `vis-lsp/src/features/semantic_tokens.rs:26` `[SemTok::loai]` — **resolve được**, KHÔNG sửa
  (`vis-lsp` document sạch ngay từ lượt 2; `SemTok::loai` tồn tại, plain link hợp lệ).

Ngoài ra log đỏ còn chỉ ra 12 link planner không liệt kê (mục 1–5, 7–13, 15–16) ⇒ sửa theo đúng
phạm vi doc-comment của 3 crate, không mở rộng sang crate khác.

Các link khác cùng đoạn **resolve được nên giữ nguyên**: `[`VERSION`]` và
`[`load_verified_with_fee`]` trong `fee.rs` module-doc; `[`decode::DecodeError`]` trong `lib.rs`.

## 2. Patch (doc-only, 14 dòng / 6 tệp)

| Tệp | Số link | Dạng sửa |
|---|---:|---|
| `vis-bytecode/src/decode.rs` | 1 | path đầy đủ |
| `vis-bytecode/src/fee.rs` | 5 | path đầy đủ (4) + path module (1) |
| `vis-bytecode/src/lib.rs` | 4 | `mod@` (2) + `()` (2) |
| `vis-core/src/host/db.rs` | 2 | path đầy đủ |
| `vis-core/src/host/fs.rs` | 2 | sửa đích explicit (1) + code span (1) |
| `vis-core/src/value/mod.rs` | 2 | code span (2) |

`git diff --stat`: 6 files, **14 insertions / 14 deletions**. `cargo fmt --all -- --check`
không reformat thêm gì (log rỗng). Văn bản mô tả, hành vi, chữ ký, `pub use`/API giữ nguyên.

## 3. Cổng (log `/home/ps/vislogs/st326c-*.log`)

| Cổng | Kết quả | sha256 log |
|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc …` (trước) | **rc 101**, 16 link hỏng (2 lượt) | `7b1710227f6e4c1b512f7ef84d6073a085cfc1834284f067a8785608f930f2d1` |
| `RUSTDOCFLAGS="-D warnings" cargo doc …` (sau) | **rc 0**, **0 warning / 0 error**, sinh 3 `target/doc/*/index.html` | `102424665c2740303a2de3acbdba1b0b4c160c353aa5b7c349c5ca4b43ca3dc2` |
| `cargo fmt --all -- --check` | **rc 0**, log rỗng | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **rc 0 PASS** — R1..R10 OK, DAG 23 crate/5 tầng, self-test 20/20, doc-examples OK, L0 **3952/3952 passed, 4 skipped** | `20642a2846010b08b404c43c1cd879fc13f99d89052ef883ca362c0d72e56036` |

Không chạy `vis-diff` (doc-only).

## 4. Kết luận

Lane doc-only hoàn tất: **16 link trước → 0 link hỏng sau**, `cargo doc` exit 0 / 0 warning,
mọi cổng xanh. Commit `[ST-326c]` trên `plan/st326c`; **không** merge/push, chờ Gatekeeper/Agent 0.
