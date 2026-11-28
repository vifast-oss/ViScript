<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-332c — repro-first nợ `#48`: `is_pub` chỉ giữ cho `fn` — **KHÔNG tái lập** (hết hạn: đã giữ cờ `pub` cho mọi item từ ST-316b)

- **Nhánh** `plan/st332c`, worktree `/home/ps/viswt/st332c`, HEAD `9a0903ccb4380a31395254887e19a4b7771db112`
  (`[ST-00] VD-324: chot Song 20 … + VD-325 mo Song 21`). `main` hiện `2c9e1f17693d73ce8c4038995271ef6cbf6423b0`,
  `merge-base(HEAD, main) = 9a0903cc` ⇒ HEAD là **ancestor**, worktree tách trước 3 commit review của A0.
  **Không** đụng repo chính, **không** merge/push/rebase, **không** sửa `agent/SO-NO.md` /
  `agent/DECISIONS.md` (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, 0 test mới, 0 tệp `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận self-test `ok 16/18` bị bắt). Trước commit `git status` sạch,
  `git diff --stat` rỗng.
- **Môi trường**: cargo/rustc **1.100.0** (`rust-toolchain.toml`; cargo trên PATH `/usr/bin/cargo` là
  1.93.1 nên dùng `$HOME/.cargo/bin/cargo` 1.100.0 qua `vis_find_cargo`), `CARGO_BUILD_JOBS=2`,
  `TMPDIR=/home/ps/vislogs/tmpst332c` (đĩa, không tmpfs), `CARGO_TARGET_DIR` mặc định
  `<worktree>/target`. Đĩa đầu **23 G**, cuối **17 G** (> ngưỡng dừng 5 G; không đụng ngưỡng).
- **Binary repro**: dựng **trong worktree** bằng `cargo build -p vis-cli --bin vis -j2`,
  `BUILD_EXIT=0` (`/home/ps/vislogs/st332c-repro-build.log`, sha256
  `94e11f2cfb225df3ee65ba4cb3f49e0e2368ab1e1a9bd2cf11e1a65307ce2038`); sha256 binary lúc repro
  `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`, sau `gate --fast` (build lại
  cùng nguồn) `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`.

## 1. Repro (ca tối thiểu nằm ngoài repo tại `/home/ps/vislogs/tmpst332c/repro48/`)

Module phụ `util.vis` có **`pub fn cong`**, **`type BiMat`** (bản ghi), **`enum Mat`**,
**`pub const HANG_PUB`**, **`const HANG_KIN`** — tức các item không `pub` đúng như mô tả `#48`.
Tệp chính `main.vis` = `use ./util` + `fn main(): print(1)`, driver bơm khung JSON-RPC
`initialize` → `textDocument/didOpen` → `textDocument/completion` thẳng vào `vis lsp --stdio`
(không dùng test/sem làm thay thế). stdout/stderr/exit/sha binary ghi trọn tại
`/home/ps/vislogs/st332c-repro-lsp.log` (sha256
`118c83a4aaeaef49d0d3c1829ea9e40b27136c7092b3f4f9d92c3c5858d4af7c`).

| Ca | Vị trí con trỏ | Exit | stderr | Kết quả completion |
|---|---|---|---|---|
| **A — tiền tố rỗng** | dòng 3, cột 4 (`    print(1)`) | **0** | rỗng | có `cong`, `HANG_PUB`; **không** có `BiMat`, `Mat`, `HANG_KIN` |
| **B — tiền tố `HANG_`** | dòng 3, cột 9 (`    HANG_`) | **0** | rỗng | **chỉ** `HANG_PUB` (`kind 21`, `detail util: const HANG_PUB: int`); **không** có `HANG_KIN` |

`REPRO=NO`: item không `pub` của module phụ **không lọt** vào gợi ý, kể cả khi gõ trùng tiền tố.
Không có lệch để vá ⇒ **không sửa mã**, không mở rộng HIR/SPEC, không cần HOLD
(blast radius = 0). Test canonical `lsp::part2::lsp_completion_module_chi_item_pub` (phủ cả 6 loại
item fn/type/enum/alias/const/trait) chạy riêng **1/1 pass**, 157 filtered, `TEST_EXIT=0`
(`/home/ps/vislogs/st332c-repro-test.log`, sha256
`be07df789e047f6e23a04af54a68750576a562fc871686d8e69d9c0894dd2341`).

## 2. Bằng chứng độc lập (đọc mã/lịch sử, không sửa)

- `crates/vis-hir/src/hir/item.rs:111,181,196,218,230,249` — `pub is_pub: bool` có trên
  **`HFn`, `HRec`, `HEnum`, `HAlias`, `HConst`, `HTrait`**; comment từng chỗ ghi rõ
  **"ST-316b (`#48`) — có `pub` không (LSP chỉ gợi ý item `pub` của module khác)"**.
  Không còn nhánh "chỉ `fn` mới có cờ".
- `crates/vis-types/src/lower/khai_bao.rs:237,305,464,534,580,604,627` — lowering gán `is_pub` từ
  token `pub` cho cả 6 loại item, không chỉ `fn`.
- `crates/vis-lsp/src/analysis/module.rs:73-90` — `goi_y_module` lọc `HItem::Fn/Rec/Enum/Alias/
  Const/Trait` theo `is_pub`; `None` ⇒ item bị bỏ. `Extern`/`Impl`/`Use` không có cờ, nằm ngoài `#48`.
- `crates/vis-lsp/tests/lsp_it/lsp/lsp_part2.rs:731-800` — test khoá hành vi
  `lsp_completion_module_chi_item_pub` (6 pub hiện / 6 non-pub bị chặn), xanh trong gate.
- **Nguồn gốc**: commit `da5590e3 [ST-316b] #199 lowering O(N) + #48 is_pub + #7 Eq long + …`
  (VD-292/VD-293, audit `089b9f4c` PASS, A0 `APPROVED`). Nợ `#48` tại `agent/SO-NO.md:135` vẫn ghi
  `mở` ⇒ **stale** (đã sửa từ ST-316b nhưng chưa được đóng bằng văn bản A0). Đây là nợ **hết hạn**,
  cùng dạng `#7`/`#145` đã xử lý ở ST-330a/ST-325c — không phải feature gap.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st332c-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2, TMPDIR đĩa | `94e11f2cfb225df3ee65ba4cb3f49e0e2368ab1e1a9bd2cf11e1a65307ce2038` |
| Repro LSP 2 ca (exit/stdout/stderr + sha binary) | `REPRO=NO`, exit 0/0, stderr rỗng | `118c83a4aaeaef49d0d3c1829ea9e40b27136c7092b3f4f9d92c3c5858d4af7c` |
| Test canonical ST-316b | 1/1 pass, 157 filtered, exit 0 | `be07df789e047f6e23a04af54a68750576a562fc871686d8e69d9c0894dd2341` |
| `./vis-dev gate --fast` | **PASS exit 0**, nextest **3955/3955 (4 skipped)**, `--- fmt: OK`, `--- clippy: OK`, `--- luật R1..R10: OK`, doc-test OK | `6eca071f5f1b52b8dff2547a0b25f812d75bc0ba4f247ed56bbc878da17cec10` |

Clippy nằm **trong** `gate --fast` — không chạy riêng. **Không chạy `vis-diff`**: lát này **không đổi
dòng mã sản phẩm** (không chạm compiler/runtime/VM) theo điều kiện cổng VD-289/VD-290. Chỉ commit
tệp journal này; `git diff --stat` của mã sản phẩm rỗng.

## 4. Đề xuất Agent 0

- Đóng nợ **`#48` dạng "hết hạn"** tại `agent/SO-NO.md:135`: căn cứ §1 — completion module chỉ trả
  item `pub` (2 ca LSP, exit 0/0, stderr rỗng, test canonical 1/1), §2 — fix có từ `da5590e3`
  (ST-316b/VD-292/VD-293, audit PASS). Sửa dòng 135 thành `đóng ở ST-316b` — **do Agent 0 thực hiện**
  (VD-279: Builder không tự sửa sổ nợ/DECISIONS).
- Không tuyên bố gì về các nợ LSP khác (`#49`, `#50`, `#65`) hay phần `Extern`/`Impl`/`Use` chưa có cờ
  `pub`: lát này chỉ phủ `#48`.
- Không merge/push, không tag phát hành; VD-289 tiếp diễn. Không nợ mới từ lát này.
