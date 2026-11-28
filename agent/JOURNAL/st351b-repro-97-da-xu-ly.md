<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-351b — Repro-first `#97`: Span tổng hợp `file=0` — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st351b`, worktree `/home/ps/viswt/st351b`, HEAD
  `53811fd2ede5b4bf2254326d52a3a22df4589e0c` (`[ST-00] VD-362: chot Song 39 … + VD-363 mo Song 40`).
  Nền giao `main` `2309f031f183873ab17907b78e6dc3f82379e2e6`; `git merge-base HEAD main` = HEAD ⇒
  HEAD là **tổ tiên trực tiếp** của nền, `git diff --stat main...HEAD` **rỗng** ⇒ **0 dòng mã đổi**
  giữa nền và HEAD. **Không** đụng repo chính, **không** merge/push/tag.
- **Lane** (R7 — mọi nguồn/driver/log nằm **ngoài repo**): driver + 5 ca đa tệp
  `/home/ps/vislogs/st351b-repro-97.sh` + `/home/ps/vislogs/st351b-repro97/`, log
  `/home/ps/vislogs/st351b-repro-97.log` (+ `.sha256`). `TMPDIR` `/home/ps/vistmp/st351b-tmp`,
  `CARGO_TARGET_DIR` `/home/ps/vistmp/st351b-target` (đều là **đĩa**, không tmpfs); log gate
  `/home/ps/vislogs/st351b-gate-fast.log` (+ `.sha256`). **0 dòng mã sản phẩm**, **0 tệp
  `crates/`**, **0 fixture trong repo**, **không** đụng `agent/SO-NO.md` (`#97` giữ nguyên `mở`
  để A0 đóng — VD-279/VD-289), **không** cập nhật `DECISIONS`/`QUEUE`/SPEC, **không** diff.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` (`/usr/bin/cargo` 1.93.1 ⇒ **không** dùng); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa **15 G → 9,3 G** sau build + repro + gate (**> ngưỡng dừng
  5 G**).
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40**.

## 1. Repro (binary debug dựng trong worktree)

`cargo build -p vis-cli --bin vis` (từ worktree, profile dev) → `BUILD_EXIT=0` (**27,15 s**).
Binary `/home/ps/vistmp/st351b-target/debug/vis` sha256
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** — **trùng hệt** baseline
ST-347b/ST-348a/ST-349a/ST-350b ⇒ cùng nguồn, build tái lập được. Log repro
`/home/ps/vislogs/st351b-repro-97.log` sha256
**`b435d53b4f9d6ca3678b9e6b5b10317780aa3777d368b05d60fe08f7646df32e`** (driver `.sh` sha256
`e3933df469154e43c28692ae817db9ee2b0e03751e04f2f2317d310463fbc580`) — chứa stdout/stderr/exit
thô, lệnh gọi, nguồn ca, sha binary và bảng tự phân tích.

Ca tối thiểu (yêu cầu) — `main.vis` (tệp chính, `Span.file = 0`) + `use ./util`, `util.vish`
(module) chứa lỗi tyck rơi **đúng node do lower sinh ra**:

```vis
use ./util
print(0)
```

```vis
cmd tinh() -> int:
    1 + "a"
```

Năm biến thể node tổng hợp (đều lỗi `VS0414`, thân `util.vish`): thân `cmd` (`cmd-than`), item
`.vish` (`item-khai`), closure trong `where` (`where-closure`), vị từ ngầm `it` (`where-it`), nhóm
`( … )` (`nhom`). `vis check --json` cho **5/5 ca**:

| ca | exit | `file` mang chẩn đoán | tệp chính | vị trí / mã |
|---|---:|---|---|---|
| `cmd-than` | 1 | `util.vish` | `diagnostics: []` | `2:5` `VS0414` |
| `item-khai` | 1 | `util.vish` | `diagnostics: []` | `2:5` `VS0414` |
| `where-closure` | 1 | `util.vish` | `diagnostics: []` | `2:26` `VS0414` |
| `where-it` | 1 | `util.vish` | `diagnostics: []` | `2:67` `VS0414` |
| `nhom` | 1 | `util.vish` | `diagnostics: []` | `2:7` `VS0414` |

Ví dụ stdout thô (ca `cmd-than`):

```json
{"ok":false,"files":[{"file":"/home/ps/vislogs/st351b-repro97/cmd-than/main.vis","diagnostics":[]},{"file":"util.vish","diagnostics":[{"code":"VS0414","line":2,"col":5,"severity":"error","message":"toán tử `+`: `int` và `str` không cùng kiểu/đơn vị"}]}]}
```

Đối chứng TAP cùng ca: `not ok 1 - …/cmd-than/main.vis (util.vish:2:5)` + `# VS0414 2:5 …` —
**không** có `(main.vis:…)`. Bảng tự phân tích cuối log: `SUMMARY: 5/5 pass; bad=[]`,
`ANALYSIS_EXIT=0`. **Không có chẩn đoán nào về tệp chính** ⇒ không tái lập được dạng nợ
"node module có `Span.file = 0 ⇒ báo sang tệp chính`".

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#97` (`agent/SO-NO.md:184`, nguồn `R21 §5`: *"Span tổng hợp `file=0`: vài node do lower sinh dùng
`Span::new` mặc định ⇒ chẩn đoán có thể về tệp chính; chưa audit"*) là **rủi ro đã được xử lý** từ
**ST-122 / VD-127** — sổ nợ chưa được cập nhật nên còn hiện `mở`:

1. **VD-127** (quyết định có thẩm quyền, `agent/DECISIONS.md`) giao ST-122 đúng nội dung "audit"
   của `#97`: `agent/QUEUE.md:231` — *"test duyệt HIR fixture đa tệp + sửa các chỗ sinh node"*,
   nghiệm thu *"0 node module phụ có file=0; ≥4 ca mới chẩn đoán rơi trên node tổng hợp ở module
   phụ, JSON+TAP đúng tệp/dòng, cả interp và --vm"*. Commit `9d3d9f94` ghi rõ **audit 65 → 0
   node sai file, 5 ca đa tệp đúng tệp/dòng**.
2. **Mã hiện hành** là bằng chứng: `crates/vis-loader/src/audit_span.rs` tự duyệt **mọi** fixture
   đa tệp dưới `test/` (`moi_node_hir_mang_dung_file_cua_tep_sinh_ra_no`), so `span.file` của từng
   node với **id của tệp khai item** (có bộ đếm riêng `file_0_sai`), phủ cả 27 chỗ dựng span tổng
   hợp đã liệt kê trong `JOURNAL/st122-span-tep.md` §2. Các chỗ đó nay dùng `.with_file(self.file)`
   / `parse_file(..., self.file)` / `lex_file(..., self.file)` (xem `lower/than.rs`, `lower/khai.rs`,
   `lower/cmd.rs`, `lower/sugar.rs`, `lower/chieu.rs`).
3. **Test khoá hành vi** `crates/vis-cli/tests/cli_it/span_tep.rs`: 5 ca `check --json` + TAP +
   `run` + `run --vm` + đối chiếu tệp đơn, khẳng định chẩn đoán nằm ở `mod.vish` và tệp chính rỗng.
   Repro id 1–5 ở mục 1 trùng từng ca (đổi tên module thành `util.vish`, nội dung tương đương).

Lưu ý đọc đúng mô tả: `file = 0` là **`Span.file` nội bộ** = tệp chính (`file_id` cấp tiền tự,
xem `audit_span.rs`/ST-122 §0), còn JSON `check --json` in **tên tệp tương đối**; kết quả quan sát
được là chẩn đoán mang `file:"util.vish"`, không phải `file:"…-repro97/…/main.vis"`. Đây không phải
khoảng trống giữa mã và quyết định, mà là **nợ đã đóng mã nhưng sổ còn ghi mở**.

**Caveat (ghi để A0 cân nhắc, KHÔNG tự mở nợ/sửa mã)**:
- `#103` (`SO-NO.md:190`, `R22 §5`) mô tả **trùng** `#97` ("Span tổng hợp `file=0` … chưa audit
  hết"). Đề xuất A0 xét đóng **cả hai** cùng một dạng hết hạn; không tự sửa sổ.
- `#105`/`#106` (`SO-NO.md:192-193`) là **nợ khác, giữ mở**: `HSym` builtin và `RecDef`/`FieldDef`
  prelude/`cmdsig` vẫn `Span::new(0,0)`/bảng dùng chung, nằm ngoài phạm vi node HIR do lower sinh
  khi hạ tệp — ST-122 §2 mục 27 ghi rõ **không sửa**. Không gộp vào `#97`.
- Chỉ kiểm chứng đường `check --json` + TAP (đúng yêu cầu repro-first); `run`/`run --vm` đã được
  `span_tep.rs` khoá trong gate. Không mở nợ LSP (`#98` đã VS3) hay bytecode (`#99` giữ mở).
- Giữ nguyên dòng `agent/SO-NO.md` `#97 = mở` cho A0 cập nhật theo VD-279.

## 3. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (log `/home/ps/vislogs/st351b-gate-fast.log` sha256
**`e8982d06314c40b2bfbc1afaebd55ea2eb05e34bbdc320713c7a1dae38221797`**): fmt / clippy /
R1..R10 / DAG 5 tầng (23 crate, 0 cạnh cấm) / self-test case âm / toolchain / release / build /
doc-examples (31 khối: 26 xanh + 5 ngoại lệ đỏ đúng) / readme-examples / báo cáo R* (37 báo cáo,
500 hàng QUEUE) **đều OK**; nextest **3965 run / 3965 passed / 4 skipped** (79,934 s) + doc-test
0 fail; `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

**Kiểm chứng 0 đổi mã**: `git status --short` rỗng và `git diff --stat` rỗng trước khi commit
journal này (chỉ có commit `[ST-351b]` mang đúng tệp journal). **Không** chạy `vis-diff` vì không
đổi mã. Đĩa cuối **9,3 G** (> ngưỡng dừng 5 G).

## 4. Đề xuất A0

Đóng `#97` dạng **đúng thiết kế / hết hạn** (đã sửa bởi ST-122/VD-127, sổ stale), kèm 4 caveat
mục 2 — đặc biệt cân nhắc đóng luôn `#103` (trùng nội dung) và giữ `#105`/`#106` mở. Giữ nguyên
`agent/SO-NO.md` cho A0 cập nhật theo VD-279. Không sửa HIR/lower/span, không mở/đóng nợ khác,
không diff, không merge/push.
