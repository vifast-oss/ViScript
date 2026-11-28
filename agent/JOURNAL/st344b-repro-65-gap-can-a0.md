<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-344b — repro-first `#65`: LSP completion chỉ receiver đơn giản — **TÁI LẬP gap**, giữ nợ `mở`, HOLD chờ A0, KHÔNG sửa mã

- **Nhánh** `plan/st344b`, worktree `/home/ps/viswt/st344b`, HEAD
  `7e1434f8dc2e00e349ccc31d6e62732525b5f110` (`[ST-00] VD-348: chot Song 32 (dong #52/#64, so
  36/159) + VD-349 mo Song 33`). Nền theo lệnh `main` `fbc775d4` (`[ST-00] QUEUE: them 4 hang
  ST-344a..d`, VD-349) — commit đó là **con** của HEAD (worktree đứng ở cha, cùng mẫu ST-334b).
  Cây sạch trước khi ghi journal; **không** đụng repo chính, **không** merge/push/tag,
  **không** sửa `agent/SO-NO.md` / `DECISIONS.md` / `QUEUE.md` / SPEC (VD-279).
- **Lane**: journal này + log/drivers **ngoài repo** (R7): `/home/ps/vislogs/st344b-build.log`,
  `/home/ps/vislogs/st344b-repro65-driver.py`, `/home/ps/vislogs/st344b-repro-65.log`,
  `/home/ps/vislogs/st344b-repro65-mod/*.vis`, `/home/ps/vislogs/st344b-gate.log`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** diff `vis-diff`,
  **không** cập nhật sổ nợ. R8 giữ **39/40**.
- **Môi trường**: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` ⇒
  `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` (`/usr/bin/cargo` là 1.93.1 ⇒ **không** dùng).
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st344b`
  (**đĩa**, không tmpfs `/tmp`). Đĩa **17 G → 15 G** sau build, **15 G → 12 G** sau gate
  (> ngưỡng dừng 5 G).

## 1. Repro — completion sau receiver phức tạp qua `vis lsp --stdio`

Build **trong worktree**: `cargo build -p vis-cli --bin vis` ⇒ `BUILD_EXIT=0` (27,07 s; log
`/home/ps/vislogs/st344b-build.log`, sha256
`1f3c0b211d2632e68767ba65c46b49e3073df206c320ea34a3b17152f575fe8c`). Binary
`/home/ps/viswt/st344b/target/debug/vis`, sha256
**`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`** — trùng hệt các lát
ST-336b/341a/342b/343b ⇒ cùng nguồn, build tái lập được.

Driver `/home/ps/vislogs/st344b-repro65-driver.py` (mẫu `st342a-repro-driver.py`), log đầy đủ
`stdout(raw)/stderr/exit` + sha binary + nội dung từng ca: `/home/ps/vislogs/st344b-repro-65.log`
(sha256 `ce72434339c5afb236febd1b788a11d19d012c38aa3fa8e436123cf613c19f44`,
`DRIVER_EXIT=0`). Khung `Content-Length`/JSON-RPC 2.0 y hệt helper
`crates/vis-lsp/tests/lsp_it/lsp/lsp_part1.rs`; mỗi ca gửi `initialize` + `didOpen` + `completion`
ngay sau dấu chấm cuối, rồi đóng stdin (EOF exit). Nguồn nằm trong
`/home/ps/vislogs/st344b-repro65-mod/*.vis` (ngoài repo). Mọi ca `exit=0`, `stderr` rỗng,
1 frame `publishDiagnostics`/ca (chỉ `VS0201 mong định danh` do biểu thức `x.` cố tình dở —
đúng thiết kế sentinel của ST-91, không ảnh hưởng completion).

Preamble dùng chung (để receiver có tập thành viên rõ ràng):
`type P:` { `x: int`, `ten: str` } + `impl Show for P:` { `fn show(self) -> str` }.

| Ca | Receiver | exit | Completion labels | verdict |
|---|---|---|---|---|
| A (baseline) | `p.` (`let p: P`) | 0 | **`["show","ten","x"]`** — kind `2/5/5`, detail `fn show(self) -> str` / `ten: str` / `x: int` | `MEMBER_SCOPED` ✅ |
| B | `(p).` | 0 | 55 mục fallback: `Err, None, Ok, Some, alias, and, …, print, …, while, with` | `FALLBACK_GENERIC` ❌ |
| C | `id(p).` (`f().`, `fn id(v: P) -> P`) | 0 | **y hệt B** — 55 mục fallback, không có `show`/`ten`/`x` | `FALLBACK_GENERIC` ❌ |
| D | `list[P]` (`let xs: list[P] = […]`) | 0 | `[]` | `EMPTY` ❌ |
| E | `Opt[P]` (`let o: Option[P] = None`) | 0 | `[]` | `EMPTY` ❌ |
| F | `a.b.` (`let a: Q`, `Q.p: P`) | 0 | **y hệt B** — 55 mục fallback | `FALLBACK_GENERIC` ❌ |
| G (đối chứng) | `list[int]` (`let xs: list[int]`) | 0 | `[]` | `EMPTY` (kiểu đã biết, không bảng thành viên) |

*(#65 viết `Opt[P]`; cú pháp ngôn ngữ là `Option[P]`/`P?` — `crates/vis-types/src/tyck/vd238.rs`;
ca E dùng `Option[P]`. D/E đo ở dạng biến có nhãn kiểu generic, vì `list[P].`/`Opt[P].` không phải
biểu thức hợp lệ để đứng làm receiver — ghi rõ để A0 không hiểu nhầm phạm vi.)*

**Kết quả repro**: baseline A chứng minh completion sau `.` **có** cơ chế lọc thành viên đúng
(khớp ST-340b `lsp_completion_sau_cham_dung_truong` / `_co_phuong_thuc`). Nhưng B/C/F rơi về
**fallback toàn bộ 55 mục** (item + biến + builtin + từ khoá) thay vì `show`/`ten`/`x`; D/E rơi về
**rỗng**. ⇒ **tái lập đúng dòng nợ #65**: receiver phức tạp không mở thành viên. Không rơi vào
nhánh “đã hỗ trợ” ⇒ **không** commit `da ho tro`, **không** đề xuất A0 đóng hết hạn.

## 2. Đọc mã giải thích (**không sửa**)

1. `crates/vis-lsp/src/features/goi_y.rs:65-85` — `nhan_sau_cham(text, byte)` chỉ chấp nhận **một
   định danh** ngay trước dấu chấm cuối (`a.`/`a.xy`): ký tự ngay trước `.` không phải
   `[alnum|_]` ⇒ trả `None`. Với `(p).`, `id(p).`, `a.p.` ký tự đó là `)` ⇒ `None`.
2. `goi_y_thanh_vien` (`:90-118`) lấy tên đó rồi tra trong `tv.kieu_bien`; `goi_y_module`
   (`:124-168`) chỉ xử lý `std.`/`module.` từ bảng `FUNCS`. Cả hai `None` ⇒ `ds_goi_y`
   (`:176-212`) trả **toàn bộ** item/biến/`BUILTIN_VALUE_NAMES`/`KEYWORDS` lọc theo tiền tố —
   chính là 55 mục ở B/C/F. Khi tìm được kiểu nhưng không có bảng thành viên (`list[P]`, `P?`,
   `str`) ⇒ trả `Some(vec![])` — chính là `[]` ở D/E/G (khớp test
   `lsp_completion_sau_cham_kieu_khong_ho_tro`).
3. `crates/vis-lsp/src/analysis/thanh_vien.rs:137-157` — `tu_van_ban_sua` chỉ chèn sentinel
   `__vis` rồi lex/parse/lower lại (`p.` → `p.__vis`); `gom` (`:160+`) chỉ gom `kieu_bien` từ
   param/`let` có nhãn/đối số hàm — **không** suy kiểu kết quả gọi hàm, field-chain, hay type
   param generic. Nên dù cây hợp lệ, `nhan_sau_cham` vẫn chặn receiver phức tạp ở bước 1.
4. Vế còn lại của #65 (`impl` cho alias/enum chưa mở thành viên, chưa có bảng phương thức
   `std.str`) không được đo trực tiếp trong lát tối thiểu này; ghi nhận là **nợ vẫn mở**, không
   tuyên bố đã xử lý (tránh lặp sai ở #28/#50 — A0 đã chốt completion/hover field cơ bản).

## 3. Blast radius — **DỪNG HOLD cho Builder**

Vá #65 không phải sửa lỗi cơ học: phải (a) thay `nhan_sau_cham` bằng parser receiver biểu thức
(ngoặc, gọi hàm, chain `.`), (b) suy kiểu tĩnh cho kết quả gọi hàm/field-chain/generic trong
`thanh_vien.rs` (có thể đụng HIR/`TypeTable`), (c) định nghĩa bảng thành viên cho `list[P]`/
`Opt[P]`/`std.str` và mở `impl` cho alias/enum, (d) sửa/ thêm test trong
`crates/vis-lsp/tests/lsp_it/`, kèm hệ quả SPEC/chẩn đoán. Đây là **mở rộng năng lực LSP**,
quyết định thiết kế thuộc Agent 0. Theo lệnh: gap LSP ⇒ **KHÔNG tự đổi LSP**; blast radius lớn ⇒
**DỪNG HOLD**. Builder dừng: **0 dòng mã đổi**, không test mới, không diff (`VIS_DIFF_N` không
chạy vì 0 đổi mã), không đụng sổ nợ/DECISIONS/QUEUE/SPEC, không merge/push/tag.

**Trạng thái**: **HOLD** — nợ `#65` (`agent/SO-NO.md:152`, nguồn `R14 §5`) **giữ nguyên `mở`**;
chờ A0 chọn hướng ở §5. Không tự tuyên bố liên quan/đóng #42/#50 (đã đóng ở ST-342a/ST-341a,
phạm vi khác — module-aware/hover field cơ bản).

## 4. Cổng xác nhận (`/home/ps/vislogs/st344b-*.log`)

| Kiểm | Kết quả | sha256 log / ghi chú |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, 27,07 s | `/home/ps/vislogs/st344b-build.log` — `1f3c0b211d2632e68767ba65c46b49e3073df206c320ea34a3b17152f575fe8c`; binary `decdc567…` |
| Repro 7 ca × `lsp --stdio` (stdout/stderr/exit + sha binary + nguồn) | A xanh, B/C/F fallback, D/E/G rỗng ⇒ **gap tái lập** | `/home/ps/vislogs/st344b-repro-65.log` — `ce72434339c5afb236febd1b788a11d19d012c38aa3fa8e436123cf613c19f44` |
| `./vis-dev gate --fast` | **PASS exit 0** — `--- fmt/clippy/luật R1..R10/DAG 5 tầng/DAG self-test/toolchain/release/self-test case âm/build/doc-examples/readme-examples: OK`; nextest **3956 passed / 4 skipped**, doc-tests OK, `vis-dev gate --fast: PASS` | `/home/ps/vislogs/st344b-gate.log` — `4190a065a47024c0d07b006cbf2149667b68c0b759adca9ced9565efc8eb4826` |
| R8 (VD-290) | **39/40** — `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = **39**; 2 case âm self-test “bị bắt” (`ok 16`, `ok 18`) | không tệp cấp 1 mới |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **KHÔNG chạy** — lệnh cấm diff khi 0 đổi mã (`VD-289`); `lech` = N/A | — |
| Cây làm việc | sạch trước/sau (chỉ thêm journal này); `git diff --stat` rỗng | 0 dòng mã sản phẩm |

Binary sau gate sha256 `02d1feec165b85c4ab49c98bae9469b00fdcecfdf0b6efd90576d81e169f14d7`
khác binary repro chỉ vì `vis-dev` build `--workspace` (`bin/vis-dev:601`) trong khi repro build
`-p vis-cli --bin vis`; **nguồn không đổi** (`git status` sạch, HEAD nguyên `7e1434f8`). `ST-309`
vẫn `BLOCKED`; `VD-289` tiếp diễn.

## 5. Đề xuất Agent 0 (không tự áp)

Giữ nợ `#65` **mở**, đưa vào task riêng/Sóng sau với các quyết định bắt buộc:

1. **Phạm vi receiver**: có muốn mở rộng completion sau `.` cho `(x).`, `f().`, `a.b.` không? Nếu có,
   chốt cơ chế suy kiểu (Biểu thức → kiểu tĩnh) và nguồn thành viên; nếu không, đóng **riêng vế này**
   dạng “đúng thiết kế/hết hạn” nhưng phải ghi rõ fallback 55 mục là hành vi hiện tại (để không lặp
   tranh cãi như #28/#42/#50/#64).
2. **Generic `list[P]`/`Opt[P]`**: hiện trả `[]` (kiểu đã biết, không bảng thành viên). Quyết định có
   nên gợi ý phương thức lõi (`get`/`first`/…)/thành viên `P` hay giữ rỗng có chủ đích.
3. **`impl` cho alias/enum + bảng phương thức `std.str`**: chưa đo trực tiếp trong lát tối thiểu —
   cần A0 xác nhận đây còn là nợ thật hay đã được xử lý ở nợ khác trước khi đóng/mở riêng.

Builder không tự đóng/mở số nợ, không merge/push/tag phát hành.
