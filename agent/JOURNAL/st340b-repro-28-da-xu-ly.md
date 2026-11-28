<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-340b — Repro-first `#28`: completion sau `.` theo ngữ cảnh + hover field **đã hỗ trợ** ⇒ **không tái lập lỗi**

- **Nhánh** `plan/st340b`, worktree `/home/ps/viswt/st340b`, HEAD `f2a5d5f1c117cbd528d7117562b0a5c50cad1c69` (worktree tách từ `f2a5d5f1` = cha của `main` `ef157fd9`). Cây sạch trước/sau. **Không** đụng repo chính, **không** merge/push.
- **Lane**: journal này + `/home/ps/vislogs/st340b-repro-*.log`, `/home/ps/vislogs/st340b-gate-*.log`, script driver `/home/ps/vislogs/st340b-repro-driver.py` (ngoài repo, R7). **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng sổ nợ (`agent/SO-NO.md` giữ `#28` nguyên trạng `mở` để A0 đóng), **không** cập nhật QUEUE.

## 1. Repro (binary debug trong worktree)

Build: `cargo build -p vis-cli --bin vis` → `BUILD_EXIT=0` (2026-11-28T17:05:28Z→17:06:53Z, 1m24s). Binary `/home/ps/viswt/st340b/target/debug/vis`, sha256
**`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`** (trùng binary của ST-339a ⇒ cùng nguồn, build tái lập được).

Môi trường: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)`); `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st340b-tmp` (**đĩa**, không phải tmpfs `/tmp`). Đĩa đầu **18 G → cuối 11 G** (> ngưỡng dừng 5 G).

**Ca tối thiểu** — drive trực tiếp `vis lsp --stdio` bằng script ngoài repo `/home/ps/vislogs/st340b-repro-driver.py` (R7), đóng khung `Content-Length` + JSON-RPC 2.0 y hệt helper `crates/vis-lsp/tests/lsp_it/lsp/lsp_part1.rs`, gửi `initialize` + `didOpen` + 2 request rồi đóng stdin (EOF ⇒ exit 0). Log tổng hợp (sha binary + input frame + stdout/stderr/exit + parsed result): `/home/ps/vislogs/st340b-repro-28.log`.

| Request | Tệp mở (`text`) | Vị trí | Kết quả (stdout frame cuối) | Kết luận |
|---|---|---|---|---|
| `textDocument/completion` (id 2) | `type P:` … `fn main(): let p: P = {…}` … `    p.` | dòng 5, cột 6 (ngay sau `p.`) | `[{"label":"ten","kind":5,"detail":"ten: str"},{"label":"x","kind":5,"detail":"x: int"}]` | **Đúng 2 trường của `P`** (kind 5), **không** lẫn `let`/`fn`/`match`/`print`/`len` ⇒ completion **theo ngữ cảnh kiểu** |
| `textDocument/hover` (id 3) | `type P:` … `fn f(p: P) -> int: p.x` | dòng 5, cột 6 (trên `x`) | `{"contents":{"kind":"markdown","value":"**x**: int\n\ntrường của `P`"},"range":{start(5,6),end(5,7)}}` | **Hover field** có kiểu + chủ sở hữu + range đúng từ |

- `exit = 0`, `stderr` rỗng (đường thành công sạch). `capabilities.completionProvider.triggerCharacters = ["."]` — server khai báo trigger `.`.
- Đây là cùng hành vi được khoá bởi test có sẵn `lsp_completion_sau_cham_dung_truong` (chỉ `ten`/`x`, kind 5, detail kiểu), `lsp_completion_sau_cham_co_phuong_thuc`, `lsp_completion_sau_cham_khong_ro_kieu_fallback`, `lsp_hover_truong_int`/`lsp_hover_truong_str` trong `crates/vis-lsp/tests/lsp_it/lsp/lsp_part2.rs`, và nguồn `crates/vis-lsp/src/features/goi_y.rs` (`goi_y_thanh_vien`, `hover_truong`, `goi_y_module`).

## 2. Kết luận: **đã xử lý — KHÔNG tái lập lỗi**

`#28` (`SO-NO.md:115`, nguồn `R11 §5` + `R12 §5`, còn `mở`) mô tả ba vế; **ca tối thiểu theo lệnh giao** (completion sau `.` trên bản ghi + hover field) đều **đã hỗ trợ**, phép đo §1 khớp nguồn/test có sẵn:

1. **Completion sau `.` theo kiểu** — `goi_y_thanh_vien()` (`goi_y.rs:92-126`) tra kiểu tĩnh của receiver rồi lọc trường/phương thức theo kiểu; `p.` ⇒ đúng `{ten, x}` (kind 5) thay vì lọc tiền tố trên mọi item. Vế này đã đóng riêng ở **ST-91** (`#49`).
2. **Hover field** — `hover_truong()` (`goi_y.rs:272-290`) ⇒ `**x**: int` + “trường của `P`”, range đúng từ. Nguồn là ST-100 (bổ sung `hover_truong`, `hover_ky_hieu`); test `lsp_hover_truong_int/str` xanh.
3. **“Biến gộp mọi phạm vi”** — vế này vẫn đúng với thiết kế hiện tại: `gom_bien()` (`phan_tich.rs:292-341`) gom phẳng mọi `HStmt::Let`/`Var` kể cả trong `if`/`for`/`while`/`block` vào `KetQua.bien`. Đây là đặc điểm completion không-scoped, nằm **ngoài ca tối thiểu** và đã được các nợ khác theo dõi (`#65`/`#66`/`#81`); **không** mở nợ mới, **không** đổi mã trong task này. (A0 có thể tách riêng nếu muốn đưa completion theo phạm vi vào roadmap.)

Theo đúng quy tắc lệnh giao — *“Nếu đã hỗ trợ completion theo ngữ cảnh/hover field ⇒ không tái lập”* — verdict là **đã xử lý / hết hạn**. Blast radius = **0** (không đổi mã, không đụng sổ nợ) ⇒ **không** vào diện DỪNG HOLD, **không** có gap LSP cần A0 vá gấp.

**Đề xuất A0**: đóng `#28` dạng **“hết hạn / đã xử lý”** — căn cứ repro §1 (completion `{ten, x}` kind 5, hover `**x**: int` + “trường của `P`”, exit 0/stderr rỗng) + ba nguồn mã/test trên. Gợi ý dòng thay thế: *“…đã xử lý/hết hạn — completion sau `.` lọc trường/phương thức theo kiểu tĩnh receiver (`goi_y_thanh_vien`, ST-91/`#49`), hover field có kiểu + chủ sở hữu (`hover_truong`, ST-100, `lsp_hover_truong_int/str`); repro ST-340b `p.` ⇒ `[ten, x]` kind 5, `p.x` ⇒ `**x**: int / trường của P`, exit 0. Vế 'biến gộp mọi phạm vi' là completion không-scoped hiện tại (`gom_bien`), nằm ngoài ca tối thiểu, theo dõi tiếp ở `#65`/`#66`/`#81` — KHÔNG tuyên bố đã có completion theo phạm vi.”* Lệnh giao yêu cầu **đề xuất A0** nên giữ nợ nguyên trạng.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/vis-lsp/**`, **không** đụng `agent/SO-NO.md`, **không** cập nhật QUEUE, **không** merge/push.
- **Không diff `vis-diff`** (không đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài, không lặp 3× full gate.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T17:07:45Z) | `/home/ps/vislogs/st340b-gate-20261128T170745Z.log`, sha256 `36e27e83343395a61529a907d6e38c3d17d7a6d72118cc1423eee13aff4d0b4f` |
| L0 nextest | **3956/3956 passed, 4 skipped** (108,515 s, 0 failed) | dòng `Summary` của log gate |
| R8 | **39/40** (0 binary cấp 1 mới; `vis-cli/tests` cấp 1 = **8** ≤ 15) | `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = 39 |
| `vis-diff` | **không chạy** (không đổi mã) | `VD-289` chế độ phát triển kiến trúc |

Môi trường cổng: `PATH=/home/ps/.cargo/bin` (cargo 1.100.0), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st340b-tmp-gate` (đĩa). Đĩa đầu/cuối **18 G → 11 G** (> ngưỡng dừng 5 G).
