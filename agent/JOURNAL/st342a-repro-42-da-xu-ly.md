<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-342a — Repro-first `#42`: completion/hover đã **module-aware** qua `use ./util` ⇒ **không tái lập lỗi**

- **Nhánh** `plan/st342a`, worktree `/home/ps/viswt/st342a`, HEAD `a9770812fdcb86d11d1cae3ebafed9c060f00e3f`. Worktree tách từ `a9770812` = cha của `main` `ea84523a` (`main` chỉ thêm 4 dòng QUEUE `ST-342a..d`; `git diff main...HEAD` rỗng ⇒ **cùng mã nguồn**). Cây sạch trước/sau. **Không** đụng repo chính, **không** merge/push.
- **Lane**: journal này + `/home/ps/vislogs/st342a-repro-42.log`, `/home/ps/vislogs/st342a-build.log`, `/home/ps/vislogs/st342a-gate-*.log`, script driver `/home/ps/vislogs/st342a-repro-driver.py` (ngoài repo theo R7). **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng sổ nợ (`agent/SO-NO.md` giữ `#42` nguyên trạng `mở` để A0 đóng), **không** cập nhật QUEUE.

## 1. Repro (binary debug trong worktree)

Build `cargo build -p vis-cli --bin vis` ⇒ `BUILD_EXIT=0` (2026-11-28T17:33:39Z→17:34:08Z, 28,78 s). Binary `/home/ps/viswt/st342a/target/debug/vis`, sha256
**`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`** — trùng binary của ST-339a/ST-340b ⇒ cùng nguồn, build tái lập được.

Môi trường: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)`); `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st342a-tmp` (**đĩa**, không phải tmpfs `/tmp`). Đĩa đầu **17 G → 16 G** (> ngưỡng dừng 5 G).

**Ca tối thiểu** — drive trực tiếp `vis lsp --stdio` bằng script ngoài repo `/home/ps/vislogs/st342a-repro-driver.py` (R7), đóng khung `Content-Length` + JSON-RPC 2.0 y hệt helper `crates/vis-lsp/tests/lsp_it/lsp/lsp_part1.rs`, gửi `initialize` + `didOpen` + 2 request rồi đóng stdin (EOF ⇒ exit 0). Cả hai tệp `main` **và** `util.vis` đều **có trên đĩa** trong `/home/ps/vislogs/st342a-repro-mod` (ngoài repo); parser đếm `Content-Length` theo **byte** (UTF-8) nên diagnostics tiếng Việt không làm lệch khung. Log tổng hợp (sha binary + tệp nguồn + input frame + stdout/stderr/exit + parsed result): `/home/ps/vislogs/st342a-repro-42.log` (sha256 `3b471f2e2db55102e92a07d1223fd5dd6795b32e7ae9e92ada0db5b35cfd6d5c`).

| Request | Tệp mở (`text`) | Vị trí | Kết quả (frame stdout) | Kết luận |
|---|---|---|---|---|
| `textDocument/completion` (id 2) | `use ./util` · `fn main():` · `    ti` | dòng 3, cột 6 (ngay sau `ti`) | `[{"label":"tinh","kind":3,"detail":"util: fn tinh(x: int) -> int"}]` | **Đúng 1 item từ module khác** `./util` (kind 3), detail tiền tố `util:` — không phải item tệp chính |
| `textDocument/hover` (id 3) | `use ./util` · `fn main():` · `    print(tinh(1))` | dòng 3, cột 10 (trên `tinh`) | `{"contents":{"kind":"markdown","value":"```vis\nutil: fn tinh(x: int) -> int\n```"},"range":{start(3,10),end(3,14)}}` | **Hover markdown lấy chữ ký từ module** `util`, range đúng từ `tinh` |

- `exit = 0`, `stderr` rỗng (đường thành công sạch). `capabilities.completionProvider.triggerCharacters = ["."]`.
- `didOpen` tệp completion publish **2** diagnostics `VS0301` cho tiền tố `ti` chưa hoàn chỉnh (dòng 3, cột 4–6) — đúng hành vi type-check tệp đang mở, **không** phải lỗi module; tệp hover publish **0** diagnostic. Chẩn đoán module đi riêng qua `analysis/module.rs` (đường `#26`/ST-84) và **không** thay thế completion/hover.
- Đây chính là hành vi được khoá bởi test có sẵn `lsp_completion_thay_ham_module` và `lsp_hover_ham_module` (`crates/vis-lsp/tests/lsp_it/lsp/lsp_part2.rs:151,174`, ST-84/VD-109), cộng `lsp_completion_module_chi_item_pub` (ST-316b/`#48`). Nguồn: `crates/vis-lsp/src/analysis/module.rs` — `goi_y_module()` (:73) chỉ lấy item `pub`, gắn tiền tố `nguon:` cho detail (:89), hợp item module vào danh sách gợi ý (:150–176); `crates/vis-lsp/src/features/goi_y.rs` — `ds_goi_y()` (:176), `gia_tri_hover()` dùng `kq.items` (:355–360).

## 2. Kết luận: **đã xử lý — KHÔNG tái lập lỗi**

`#42` (`SO-NO.md:129`, nguồn `R12 §5`, còn `mở`) gồm hai vế, **cả hai đều đã hỗ trợ** trong binary hiện hành:

1. **Completion module-aware** — `use ./util` + `ti` ⇒ đúng `tinh` (kind 3, `util: fn tinh(x: int) -> int`). Phép đo §1 khớp `lsp_completion_thay_ham_module` (ST-84) và `lsp_completion_module_chi_item_pub` (ST-316b): chỉ item `pub` của module khác lọt vào gợi ý, detail mang tên module nguồn.
2. **Hover module-aware** — `tinh(1)` ⇒ markdown chữ ký `util: fn tinh(x: int) -> int`, range `(3,10)–(3,14)`. Khớp `lsp_hover_ham_module` (ST-84).
3. Vế *“chỉ chẩn đoán đi đường module”* của `#42` là mô tả **cũ**: chẩn đoán module-aware có thật (`analysis/module.rs`, ST-80/`VD-108`), nhưng completion/hover cũng đã đi cùng đường nạp module từ **ST-84 (`VD-282`)** — nơi `#26` (nợ liên quan được `#42` trích dẫn) đã đóng với nội dung *“completion/hover module-aware thấy `pub` của `use ./x` + `std.*`”*. Các nợ LSP cận kề cũng đã đóng: `#28` (ST-340b/`VD-342`, completion sau `.` + hover field), `#50` (ST-341a/`VD-344`, hover field). Blast radius = **0** (không đổi mã, không đụng sổ nợ) ⇒ **không** vào diện DỪNG HOLD, **không** có gap LSP cần A0 vá gấp.

Theo đúng quy tắc lệnh giao — *“Nếu đã module-aware ⇒ không tái lập, KHÔNG sửa mã”* — verdict là **đã xử lý / hết hạn**.

**Đề xuất A0**: đóng `#42` dạng **“hết hạn / đã xử lý”** — căn cứ repro §1 (completion `tinh` kind 3 từ `use ./util`, hover markdown `util: fn tinh(x: int) -> int`, exit 0/stderr rỗng) + nguồn/test ST-84/ST-316b. Gợi ý dòng thay thế: *“…đã xử lý/hết hạn — completion/hover đã module-aware từ ST-84 (`VD-282`): `use ./util` gợi ý đúng item `pub` `tinh` (kind 3, detail `util: fn …`), hover trả chữ ký markdown có nguồn `util`; repro ST-342a xác nhận trên binary debug cùng nguồn `decdc567…`. `#26` (nợ liên quan) đã đóng cùng đợt; `#28`/`#50` đóng riêng. Chẩn đoán tệp phụ theo file-id vẫn là nợ `#98` (đóng VS3 có phạm vi) — KHÔNG tuyên bố publish chẩn đoán mọi tệp module.”* Lệnh giao yêu cầu **đề xuất A0** nên giữ nợ nguyên trạng `mở`.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/vis-lsp/**`, **không** đụng `agent/SO-NO.md`, **không** cập nhật QUEUE, **không** merge/push.
- **Không chạy `vis-diff`** (không đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài, không lặp 3× full gate.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T17:35:19Z) | `/home/ps/vislogs/st342a-gate-20261128T173519Z.log`, sha256 `51272d99cfd389457098767df9cfc1446c8b9430b072eed0a18dbb7ac1469c1c` |
| L0 nextest | **3956/3956 passed, 4 skipped** (99,495 s, 0 failed) | dòng `Summary` của log gate |
| `vis-dev check` (fmt/clippy/R1..R10/self-test/build/doc-examples) | **PASS** (clippy OK, `vis-dag-check` 23 crate / 5 tầng / 0 cạnh cấm, report-check 37 báo cáo / 464 hàng QUEUE) | cùng log gate |
| R8 | **39/40** (0 binary cấp 1 mới; `vis-cli/tests` cấp 1 = **8** ≤ 15) | `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = 39 |
| `vis-diff` | **không chạy** (không đổi mã) | `VD-289` chế độ phát triển kiến trúc |

Môi trường cổng: `PATH=/home/ps/.cargo/bin`, `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st342a-tmp-gate` (đĩa). Đĩa đầu cổng **17 G → cuối 11 G** (> ngưỡng dừng 5 G).
