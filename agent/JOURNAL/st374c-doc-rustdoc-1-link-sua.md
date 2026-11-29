<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-374c — docs-only: audit rustdoc 14 crate chưa kiểm — **1 link hỏng thật, đã sửa**

- **Nhánh** `plan/st374c`, worktree `/home/ps/viswt/st374c`, HEAD `efce0433`, nền giao việc
  `main` `e3e29767` (`[ST-00] VD-409 …`). Trong phiên `main` tiến thêm **1 commit**
  (`git rev-list --count HEAD..main` = **1**), diff `HEAD..main` chỉ **1 tệp tài liệu**
  (`agent/QUEUE.md`) — **không** chạm crate hay doc-comment nào ⇒ mã nguồn các crate ở đúng
  nền giao việc. **Không** đụng repo chính `/home/ps/ViScript`, **không** merge/push/tag.
- **Lane**: docs-only, disjoint với `ST-374a/b/d`. **0 dòng mã sản phẩm**, **0 test mới**,
  **0 crate/dep mới**, **0 tệp `.rs` cấp 1 mới**, **0 `#![allow(...)]` mới**, **không đụng
  code/API/dep**. Thay đổi duy nhất là **1 dòng doc-comment** (xem §2).
- **Tự xác định crate CÒN LẠI** từ `Cargo.toml` workspace (23 member), trừ 9 crate đã kiểm ở
  các sóng trước (`ST-371c`: `vis-conformance`/`vis-core`/`vis-plugin-host`; `ST-372c`:
  `vis-cli`/`vis-fmt`/`vis-loader`; `ST-373c`: `vis-bytecode`/`vis-vm`/`vis-host-native`)
  ⇒ **14 crate**: `vis-hir`, `vis-http`, `vis-runtime`, `vis-diag`, `vis-syntax`, `vis-types`,
  `vis-interp`, `vis-pkg`, `vis-lsp`, `vish-edit`, `vis-plugin-abi`, `vis-plugin-macros`,
  `vish-term`, `vis-host-linux`.
- **Kết luận nhiệm vụ**: baseline có **1 intra-doc link hỏng thật**
  (`vis-host-linux/src/sandbox.rs:16`, ``[`RestrictionStatus`]`` không ở trong scope) ⇒ đã sửa
  **tối thiểu** bằng cách định danh đầy đủ ``[`landlock::RestrictionStatus`]`` (là re-export
  công khai tại crate root của `landlock 0.4.7`, đúng kiểu `restrict_self()` trả). Sau sửa:
  **0 link hỏng**, doc **rc 0 / 0 warning** cho cả 14 crate.
- **Thống kê doc-comment hiện có** (đếm bằng `grep` trên `src/**/*.rs` của 14 crate, **291
  tệp**): dòng `///` + `//!` = **6979**; mẫu link nội bộ dạng `` [`…`] `` = **391**, rustdoc
  soát hợp lệ **toàn bộ 391** (kể cả link vừa sửa). Thuộc tính `allow(...)` có sẵn = **23**,
  là `#[allow(dead_code)]` và tương tự có từ trước — **không phải** `#![allow]` rustdoc mới,
  **không thêm/không đổi**.
- **Đĩa**: đầu **12 G**, cuối **8,8 G** (các lane Sóng 62 cùng build) — luôn > ngưỡng dừng
  **5 G** ⇒ không HOLD. `TMPDIR=/dev/shm/st374c-tmp` (tmpfs riêng **7,0 G** trống, không ăn
  đĩa `root`), `CARGO_BUILD_JOBS=2`.

## 1. Lệnh chạy TRƯỚC (baseline, bắt buộc)

```bash
RUSTDOCFLAGS="-D warnings" cargo doc \
  -p vis-hir -p vis-http -p vis-runtime -p vis-diag -p vis-syntax -p vis-types \
  -p vis-interp -p vis-pkg -p vis-lsp -p vish-edit -p vis-plugin-abi \
  -p vis-plugin-macros -p vish-term -p vis-host-linux --no-deps -j 2
```

- Toolchain **1.100.0** (`PATH=/home/ps/.cargo/bin:$PATH` ⇒ `cargo 1.100.0 (3acc79c0c 2026-11-05)`,
  `rustdoc 1.100.0`, đúng `rust-toolchain.toml`/MSRV `rust-version = "1.100.0"`).
- Kết quả: **rc = 101** (`DOC_RC=101`). Lỗi thật duy nhất:
  `error: unresolved link to RestrictionStatus` tại `vis-host-linux/src/sandbox.rs:16:31`,
  kèm `note: -D rustdoc::broken-intra-doc-links implied by -D warnings` và
  `error: could not document vis-host-linux` (build failed, waiting for other jobs).
- Log: `/home/ps/vislogs/st374c-doc-before.log`
  sha256 `2f3c8c8f22b2a897972337ca905592f3cf49992c2d3c2020b2a0faa4a1dc9305`
  (`DOC_RC` tại `st374c-doc-before.exit`).

## 2. Sửa doc-comment tối thiểu + verify

- `vis-host-linux/src/sandbox.rs:16`: `` [`RestrictionStatus`] `` → `` [`landlock::RestrictionStatus`] ``.
  Chọn định danh đầy đủ thay vì bỏ link: type này là re-export công khai tại
  `landlock::RestrictionStatus` (`landlock 0.4.7/src/lib.rs:115`) và đúng là kiểu mà
  `RulesetCreated::restrict_self()` trả (`ruleset.rs:968`), nên link vừa hỏng vừa giữ được
  ý nghĩa. **Không** dùng `#![allow(...)]`.
- Chạy lại đúng lệnh §1: **rc = 0**, **0 warning / 0 error** (log không có dòng nào khớp
  `warning|error`). Cả 14 crate đều sinh `index.html`; dòng tổng
  `Generated target/doc/vis_diag/index.html and 15 other files` (16 crate có doc, gồm 14
  crate đích + 2 fuzz target `vis_lex_fuzz`/`vis_parse_fuzz` vốn đã nằm trong target/doc).
- Log: `/home/ps/vislogs/st374c-doc-after.log`
  sha256 `bb331802a2fd7c5135e61db8fd91e88731a12da5a39768dc7d83ce9738e006d3`
  (`DOC_RC=0` tại `st374c-doc-after.exit`).

## 3. Cổng lát này

| Kiểm | Kết quả | Log |
|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (sau sửa) | **rc 0 / 0 warning / 0 error** | `/home/ps/vislogs/st374c-doc-after.log` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `/home/ps/vislogs/st374c-fmt.log` |
| `./vis-dev gate --fast` | **PASS, rc 0** | `/home/ps/vislogs/st374c-gate-fast.log` |

- sha256 bổ sung: `st374c-fmt.log`
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (tệp rỗng ⇒ 0 dòng),
  `st374c-gate-fast.log`
  `9b35a84cad3441a231ab47525fbbfc95c5e63ae71ae3ef6857b367fd88a3d906`
  (`GATE_RC=0` cũng ghi tại `/home/ps/vislogs/st374c-gate-fast.exit`).
- **Gate chi tiết** (rc 0): chọn cargo `/home/ps/.cargo/bin/cargo` **1.100.0**; `fmt` OK,
  `clippy` OK, `luật R1..R10` OK, `vis-dag-check` OK + DAG self-test OK (23 crate / 5 tầng,
  0 cạnh cấm), `toolchain` PASS, `release` PASS, self-test case âm OK, `vis explain` OK,
  `report-check` PASS (37 báo cáo, 592 hàng QUEUE phủ đủ) + fixture âm PASS, `build` OK,
  `doc-examples` OK (31 khối: 26 xanh + 5 ngoại lệ đỏ đúng; 12 fixture QD §7.1..7.3),
  `readme-examples` OK (20/20 khối xanh), `vis-dev check` **PASS**.
- **L0 test**: `cargo-nextest` **3973 tests run: 3973 passed, 4 skipped**,
  `Summary [ 86.072s]` ⇒ đúng baseline **3973** (không phải 3971). Kết thúc
  `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- **Không chạy `vis-diff`**: lane docs-only, **0 dòng mã/products đổi** (chỉ 1 dòng
  doc-comment), không đụng compiler/runtime/VM (VD-289) ⇒ `lech` = **N/A**, không phải `0`
  đo được.
- **Không chạy lại doc sau gate**: gate **không đổi mã**, nên giữ nguyên kết quả verify §2;
  bỏ qua lần verify thừa để tiết kiệm đĩa (đang **8,8 G**).

## 4. Bàn giao

- Commit: `[ST-374c] doc: sua 1 intra-doc link hong (landlock::RestrictionStatus), 14 crate sach`.
- **Không** merge/push/tag; repo chính nguyên vẹn. Worktree/nhánh dọn theo VD-288 sau khi A0 chốt.
- Tài liệu **không tự đóng nợ**; chỉ báo cáo kết quả kiểm chứng, A0 quyết cuối.
