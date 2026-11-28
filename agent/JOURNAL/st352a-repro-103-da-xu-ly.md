<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-352a — Repro-first `#103`: Span tổng hợp `file=0` — **trùng `#97` / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st352a`, worktree `/home/ps/viswt/st352a`, HEAD
  `b6ebdde9b7b87be297b542aacd83dc7e74ad0919` (`[ST-00] VD-364: chot Song 40 … + VD-365 mo Song 41`).
  Nền giao `main` `999f1db8b3bb18b9e409229e5c1bee20cdf96abb`; `git merge-base HEAD main` = HEAD ⇒
  HEAD là **tổ tiên trực tiếp** của nền; `git diff --stat main..HEAD` chỉ gồm **docs**
  (`ACTIVE.md`, `JOURNAL/st352d-…`, `QUEUE.md`, `ROADMAP.md`, `STATE.md`) — **0 dòng mã sản phẩm**.
  **Không** đụng repo chính, **không** merge/push/tag, **không** rebase.
- **Lane** (R7 — mọi nguồn/driver/log nằm **ngoài repo**): driver
  `/home/ps/vislogs/st352a-repro-103.sh` (sha256
  `36a1038c8e591c0ad0039039e736d23959a75e1fb7ddbd2d27587f422f2f0fa8`), 5 ca đa tệp
  `/home/ps/vislogs/st352a-repro103/`, log repro `/home/ps/vislogs/st352a-repro-103.log` (sha256
  `d59e8bc64da85ec40b9ee5740b44b809ebb5e3aad3145f8dcdd7aab9c8bbbf3c`, kèm `.sha256`), log gate
  `/home/ps/vislogs/st352a-gate-fast.log` (sha256
  `c6a6c147dd816f583b63a5e8bcf868a0bf63dfc39c270cf4f862b8afed7be1b7`, kèm `.sha256`).
  `TMPDIR` `/home/ps/vistmp/st352a-tmp`, `CARGO_TARGET_DIR` `/home/ps/vistmp/st352a-target`
  (đều là **đĩa**, ngoài repo). **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong
  repo**, **không** đụng `agent/SO-NO.md` (`#103` giữ nguyên `mở` để A0 đóng — VD-279/VD-289),
  **không** cập nhật `DECISIONS`/`QUEUE`/SPEC, **không** chạy `vis-diff` (không đổi mã).
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` (đường dẫn thẳng
  `/home/ps/.rustup/toolchains/1.100.0-…/bin` cho repro; `RUSTUP_TOOLCHAIN=1.100.0` +
  `/home/ps/.cargo/bin` cho gate — `/usr/bin/cargo` 1.93.1 **không** dùng);
  `CARGO_BUILD_JOBS=2`. Đĩa **16 G → 13 G** sau build + repro, **→ 9,5 G** sau gate (**> ngưỡng dừng
  5 G** — không bao giờ chạm ngưỡng).
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40**.

## 1. Repro độc lập (binary debug dựng trong worktree)

`cargo build -p vis-cli --bin vis` (profile dev, từ worktree) → `BUILD_EXIT=0` (**34,96 s**).
Binary `/home/ps/vistmp/st352a-target/debug/vis` sha256
**`7278a589e34bdfe94ad541b1db16779fffc0db70176ca115cf985a88d6485d2a`**. Log repro chứa stdout /
stderr / exit thô, lệnh gọi, nguồn 5 ca, sha binary và bảng tự phân tích.

Ca tối thiểu — `main.vis` (tệp chính, `Span.file = 0`) + `use ./util`, `util.vish` chứa lỗi tyck
rơi **đúng node do lower sinh ra**:

```vis
use ./util
print(0)
```

```vis
cmd tinh() -> int:
    1 + "a"
```

Năm biến thể node tổng hợp (y hệt ST-351b): thân `cmd` (`cmd-than`), item `.vish` (`item-khai`),
closure trong `where` (`where-closure`), vị từ ngầm `it` (`where-it`), nhóm `( … )` (`nhom`).
Nguồn ca **byte-identical** với ST-351b (sha từng tệp khớp, ví dụ `main.vis`
`c73076c4f02d41797b9dcc4f7cb3adc8048c0ded9adfb51b18e628e23af30682`). `vis check --json` cho
**5/5 ca**:

| ca | exit | `file` mang chẩn đoán | tệp chính | vị trí / mã |
|---|---:|---|---|---|
| `cmd-than` | 1 | `util.vish` | `diagnostics: []` | `2:5` `VS0414` |
| `item-khai` | 1 | `util.vish` | `diagnostics: []` | `2:5` `VS0414` |
| `where-closure` | 1 | `util.vish` | `diagnostics: []` | `2:26` `VS0414` |
| `where-it` | 1 | `util.vish` | `diagnostics: []` | `2:67` `VS0414` |
| `nhom` | 1 | `util.vish` | `diagnostics: []` | `2:7` `VS0414` |

Ví dụ stdout thô (ca `cmd-than`):

```json
{"ok":false,"files":[{"file":"/home/ps/vislogs/st352a-repro103/cmd-than/main.vis","diagnostics":[]},{"file":"util.vish","diagnostics":[{"code":"VS0414","line":2,"col":5,"severity":"error","message":"toán tử `+`: `int` và `str` không cùng kiểu/đơn vị"}]}]}
```

Đối chứng TAP cùng ca: `not ok 1 - …/cmd-than/main.vis (util.vish:2:5)` + `# VS0414 2:5 …` —
**không** có `(main.vis:…)`. Bảng tự phân tích cuối log: `SUMMARY: 5/5 pass; bad=[]`,
`ANALYSIS_EXIT=0`.

**Đối chiếu ST-351b** (`/home/ps/vislogs/st351b-repro-97.log`, VD-364 đóng `#97`): cùng 5 ca, cùng
exit, cùng mã `VS0414`, cùng vị trí `(2,5)/(2,5)/(2,26)/(2,67)/(2,7)`, cùng `file:"util.vish"`,
tệp chính rỗng. Binary khác sha (`9793fe48…` → `7278a589…`) chỉ do đường dẫn worktree/target khác,
**hành vi chẩn đoán hệt nhau**. ⇒ `#103` **same-as-`#97`**.

Đọc đúng mô tả: `file = 0` là **`Span.file` nội bộ** = tệp chính (`file_id` cấp tiền tự, xem
`audit_span.rs`/ST-122 §0), còn JSON `check --json` in **tên tệp tương đối**; kết quả quan sát là
chẩn đoán mang `file:"util.vish"`, không phải `file:"…/main.vis"`. **Không có chẩn đoán nào về tệp
chính** ⇒ không tái lập được dạng nợ "node module có `Span.file = 0 ⇒ báo sang tệp chính`".

## 2. Kết luận: **trùng `#97` / đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#103` (`agent/SO-NO.md:190`, nguồn `R22 §5`: *"Span tổng hợp `file=0` — node do lower sinh vẫn mặc
định tệp chính; chưa audit hết"*) là **rủi ro đã được xử lý** và đã được A0 chốt ở **VD-364 / ST-351b**
cho `#97` (mô tả gần như từng chữ). Bằng chứng kế thừa:

1. **VD-127** giao ST-122 đúng nội dung "audit" của `#97`: `agent/QUEUE.md` — *"test duyệt HIR
   fixture đa tệp + sửa các chỗ sinh node"*, nghiệm thu *"0 node module phụ có file=0; ≥4 ca mới
   chẩn đoán rơi trên node tổng hợp ở module phụ, JSON+TAP đúng tệp/dòng, cả interp và --vm"*.
   Commit `9d3d9f94` ghi **audit 65 → 0 node sai file, 5 ca đa tệp đúng tệp/dòng**.
2. **Mã hiện hành** là bằng chứng: `crates/vis-loader/src/audit_span.rs` tự duyệt **mọi** fixture
   đa tệp dưới `test/`, so `span.file` của từng node với id tệp khai item (bộ đếm `file_0_sai`),
   phủ cả 27 chỗ dựng span tổng hợp đã liệt kê trong `JOURNAL/st122-span-tep.md` §2 (nay dùng
   `.with_file(self.file)` / `parse_file(..., self.file)` / `lex_file(..., self.file)` trong
   `lower/than.rs`, `lower/khai.rs`, `lower/cmd.rs`, `lower/sugar.rs`, `lower/chieu.rs`).
3. **Test khoá hành vi** `crates/vis-cli/tests/cli_it/span_tep.rs`: 5 ca `check --json` + TAP +
   `run` + `run --vm` + đối chiếu tệp đơn, khẳng định chẩn đoán nằm ở `mod.vish` và tệp chính rỗng.
   5 ca repro ở mục 1 trùng từng ca (đổi tên module thành `util.vish`).
4. **ST-351b / VD-364** đã repro riêng `#97` và đóng dạng *hết hạn/đúng thiết kế kèm caveat*, đồng
   thời ghi rõ *"`#103` trùng nội dung giữ mở để repro riêng"* — chính là việc làm ở đây.

**Caveat (ghi để A0 cân nhắc, KHÔNG tự mở nợ/sửa mã)**:
- `#103` đề xuất đóng **cùng dạng** `#97` (hết hạn, sổ stale). Không tự sửa sổ.
- `#105`/`#106` (`SO-NO.md:192-193`) là **nợ khác, giữ mở**: `HSym` builtin và `RecDef`/`FieldDef`
  prelude/`cmdsig` vẫn `Span::new(0,0)`/bảng dùng chung, nằm ngoài phạm vi node HIR do lower sinh
  khi hạ tệp — ST-122 §2 mục 27 ghi rõ **không sửa**. Đang do **ST-352b** xử lý; không gộp vào `#103`.
- Chỉ kiểm chứng đường `check --json` + TAP (đúng yêu cầu repro-first); `run`/`run --vm` đã được
  `span_tep.rs` khoá trong gate. Không mở nợ LSP/bytecode khác.
- Giữ nguyên dòng `agent/SO-NO.md` `#103 = mở` cho A0 cập nhật theo VD-279.

## 3. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (`GATE_EXIT=0`, log
`/home/ps/vislogs/st352a-gate-fast.log` sha256
`c6a6c147dd816f583b63a5e8bcf868a0bf63dfc39c270cf4f862b8afed7be1b7`): fmt / clippy / R1..R10 /
DAG / self-test case âm / toolchain / release / build / doc-examples / readme-examples / báo cáo R*
đều OK; nextest **3965 run / 3965 passed / 4 skipped** (73,038 s) + doc-test 0 fail;
`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

**Kiểm chứng 0 đổi mã**: `git status --short` rỗng và `git diff --stat` rỗng trước khi commit
journal này; `git diff --stat main..HEAD` chỉ docs (không có tệp `crates/`, `bin/`, `test/`).
**Không** chạy `vis-diff` vì không đổi mã. Đĩa cuối **9,5 G** (> ngưỡng dừng 5 G).

## 4. Đề xuất A0

Đóng `#103` dạng **trùng `#97` / đúng thiết kế / hết hạn** (đã xử lý bởi VD-127/ST-122, A0 đã chốt
`#97` ở VD-364, sổ stale), kèm caveat mục 2 — đặc biệt giữ `#105`/`#106` mở cho ST-352b. Giữ nguyên
`agent/SO-NO.md` cho A0 cập nhật theo VD-279. Không sửa HIR/lower/span, không mở/đóng nợ khác,
không diff, không merge/push.
