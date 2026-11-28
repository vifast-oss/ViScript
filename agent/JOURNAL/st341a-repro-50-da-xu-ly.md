<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-341a — Repro-first `#50`: hover field bản ghi (`p.x`) **đã hỗ trợ** ⇒ **không tái lập lỗi**

- **Nhánh** `plan/st341a`, worktree `/home/ps/viswt/st341a`, HEAD `867639c1015f8d0b0e9b350638caf00283c38b78` (nền `main` `867639c1`). Cây sạch trước/sau. **Không** đụng repo chính, **không** merge/push.
- **Lane**: journal này + `/home/ps/vislogs/st341a-repro-50.log`, `/home/ps/vislogs/st341a-build.log`, `/home/ps/vislogs/st341a-gate-20261128T171957Z.log`, script driver ngoài repo `/home/ps/vislogs/st341a-repro-driver.py` (R7). **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng sổ nợ (`agent/SO-NO.md` giữ `#50` nguyên trạng `mở` để A0 đóng), **không** cập nhật QUEUE.

## 1. Repro (binary debug trong worktree)

Build: `cargo build -p vis-cli --bin vis` → `BUILD_EXIT=0` (2026-11-28T17:18:41Z→17:19:04Z, 23,33 s). Binary `/home/ps/viswt/st341a/target/debug/vis`, sha256
**`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`** — **trùng hệt** binary của ST-340b/ST-339a ⇒ cùng nguồn, build tái lập được.

Môi trường: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)`); `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st341a-tmp` (**đĩa**, không phải tmpfs `/tmp`). Đĩa đầu **15 G → 15 G** sau build, **14 G → 10 G** sau gate (> ngưỡng dừng 5 G).

**Ca tối thiểu** — drive trực tiếp `vis lsp --stdio` bằng script ngoài repo `/home/ps/vislogs/st341a-repro-driver.py` (R7), đóng khung `Content-Length` (đếm theo **byte**, không phải theo ký tự — `trường của` có ký tự đa byte) + JSON-RPC 2.0 y hệt helper `crates/vis-lsp/tests/lsp_it/lsp/lsp_part1.rs`, gửi `initialize` + `didOpen(typ P)` + `hover` trên `p.x` (+ completion sau `p.` làm đối chứng) rồi đóng stdin (EOF ⇒ exit 0). Log tổng hợp (sha binary + input frame + stdout/stderr/exit + parsed result): `/home/ps/vislogs/st341a-repro-50.log`, sha256 `84da585b301927e3ff9d298aa37373dfb140d1b4983d43b4563037f09cbfaa56`.

| Request | Tệp mở (`text`) | Vị trí | Kết quả (stdout frame) | Kết luận |
|---|---|---|---|---|
| `textDocument/hover` (id 3) | `type P:` / `x: int`, `ten: str` / `fn f(p: P) -> int: p.x` | dòng 5, cột 6 (trên `x`) | `{"contents":{"kind":"markdown","value":"**x**: int\n\ntrường của `P`"},"range":{start(5,6),end(5,7)}}` | **Hover field** có kiểu + chủ sở hữu + range đúng từ |
| `textDocument/completion` (id 2, đối chứng) | `type P:` … `fn main(): let p: P = {…}` … `    p.` | dòng 5, cột 6 | `[{"label":"ten",...},{"label":"x","kind":5,...}]` | Completion theo kiểu receiver, đúng 2 field (không lẫn `let`/`fn`); trùng ST-340b |

- `exit = 0`, `stderr` rỗng (đường thành công sạch). `capabilities.hoverProvider = true`, `completionProvider.triggerCharacters = ["."]`.
- Hành vi này được khoá bởi nguồn `crates/vis-lsp/src/features/goi_y.rs:272` (`hover_truong`) và test `lsp_hover_truong_int` (`lsp_part2.rs:357`) / `lsp_hover_truong_str` (`lsp_part2.rs:375`) — bổ sung từ **ST-100**. Phép đo hôm nay khớp byte-for-byte với ST-340b (#28) dù sắp xếp thứ tự request khác.

## 2. Kết luận: **đã xử lý — KHÔNG tái lập lỗi**

`#50` (`SO-NO.md:137`, nguồn `R13 §5`, còn `mở`) mô tả: *“Hover chưa field (ST-84): hover biến/hàm có; field bản ghi/chấm chưa.”* Ca tối thiểu theo lệnh giao — hover trên `p.x` (field bản ghi) — **đã hỗ trợ**, phép đo §1 khớp nguồn/test có sẵn:

1. **Hover field bản ghi** — `hover_truong()` (`goi_y.rs:272`) trả `**x**: int` + “trường của `P`” với range đúng từ `x`; test `lsp_hover_truong_int/str` xanh. Đây là phần ST-100 đã làm từ lâu, không còn gap.
2. **Trùng phạm vi với `#28`** — `#28` đã được A0 đóng ở **ST-340b** (`VD-342`) với cùng phép đo (hover `p.x` ⇒ `**x**: int / trường của P`, binary cùng sha `decdc567…`). `#50` là vế hover của cùng phát hiện ST-84; không tồn tại lỗi độc lập cần vá.
3. **Không mở nợ mới**, **không tự đổi LSP**, **không** đụng `crates/vis-lsp/**`.

Theo đúng quy tắc lệnh giao — *“Nếu đã hỗ trợ hover field (ST-100) ⇒ không tái lập, KHÔNG sửa mã”* — verdict là **đã xử lý / hết hạn**. Blast radius = **0** (không đổi mã, không đụng sổ nợ) ⇒ **không** vào diện DỪNG HOLD, **không** có gap LSP cần A0 vá gấp.

**Đề xuất A0**: đóng `#50` dạng **“hết hạn / đã xử lý”** (gộp tham chiếu với `#28` đã đóng ở ST-340b/`VD-342`). Gợi ý dòng thay thế: *“…đã xử lý/hết hạn — hover field bản ghi có kiểu + chủ sở hữu (`hover_truong`, ST-100, `lsp_hover_truong_int/str`, `goi_y.rs:272`); repro ST-341a `p.x` ⇒ `**x**: int / trường của P`, range (5,6)-(5,7), exit 0/stderr rỗng, binary sha `decdc567…` trùng ST-340b. Trùng phạm vi vế hover của `#28` (đã đóng VD-342) — KHÔNG mở nợ mới.”* Lệnh giao yêu cầu **đề xuất A0** nên giữ nợ nguyên trạng `mở`.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/vis-lsp/**`, **không** đụng `agent/SO-NO.md`, **không** cập nhật QUEUE, **không** merge/push.
- **Không diff `vis-diff`** (không đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài, không lặp 3× full gate.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T17:19:57Z→17:23:42Z) | `/home/ps/vislogs/st341a-gate-20261128T171957Z.log`, sha256 `454f1d74fcf2f93885dba3e0cd67541f38cbcc25d4c6a4e4d92e10054207085a` |
| L0 nextest | **3956/3956 passed, 4 skipped** (127,143 s, 0 failed) | dòng `Summary` của log gate |
| R8 | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = 39 trước và sau gate; 0 tệp cấp 1 mới) | `VD-290` |
| `vis-diff` | **không chạy** (không đổi mã) | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước/sau (`git status --short` rỗng, `git diff --stat` rỗng) | 0 dòng mã sản phẩm |

Môi trường cổng: `PATH=/home/ps/.cargo/bin` (cargo 1.100.0), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st341a-tmp-gate` (đĩa). Đĩa đầu/cuối **14 G → 10 G** (> ngưỡng dừng 5 G).
