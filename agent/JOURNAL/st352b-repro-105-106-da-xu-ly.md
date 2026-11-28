<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-352b — Repro-first `#105`/`#106`: `HSym` builtin + `RecDef`/`FieldDef` prelude `Span(0,0)` — **đúng thiết kế / hết hạn**, đề xuất A0 đóng kèm caveat

- **Nhánh** `plan/st352b`, worktree `/home/ps/viswt/st352b`, HEAD
  `b6ebdde9b7b87be297b542aacd83dc7e74ad0919` (`[ST-00] VD-364: chot Song 40 … + VD-365 mo Song 41`).
  Nền giao `main` `999f1db8` (`[ST-00] QUEUE: them 4 hang ST-352a..d (VD-365)`); worktree được tạo ở
  `b6ebdde9` = **cha trực tiếp** của nền (`git merge-base HEAD main` = HEAD, `git diff --name-only
  HEAD..main` chỉ `agent/QUEUE.md`). **Không** đụng repo chính, **không** merge/push/tag.
- **Lane** (R7 — driver/nguồn/log nằm **ngoài repo**): driver
  `/home/ps/vislogs/st352b-repro-105-106.sh`, 8 ca `/home/ps/vislogs/st352b-repro97/`,
  log `/home/ps/vislogs/st352b-repro-105-106.log` (bản lượt đầu `-first.log`).
  `TMPDIR` `/home/ps/vistmp/st352b-tmp`, `CARGO_TARGET_DIR` `/home/ps/vistmp/st352b-target`
  (đều là **đĩa**, không tmpfs); log gate `/home/ps/vislogs/st352b-gate-fast.log`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**, **không** đụng
  `agent/SO-NO.md` (`#105`/`#106` giữ nguyên `mở` cho A0 — VD-279/VD-289), **không** cập nhật
  `DECISIONS`/`QUEUE`/SPEC, **không** diff (không đổi mã).
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` (`/usr/bin/cargo` 1.93.1 ⇒ **không** dùng); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa **14 G → 8,3 G** sau build + repro + gate (**> ngưỡng dừng 5 G**).
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40**.

## 1. Repro (binary debug dựng trong worktree)

`cargo build -p vis-cli --bin vis` (profile dev) → `BUILD_EXIT=0` (**65 s**, log
`/home/ps/vislogs/st352b-build.log`). Binary `/home/ps/vistmp/st352b-target/debug/vis` sha256
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** — **trùng hệt** baseline
ST-347b/ST-348a/ST-349a/ST-350b/ST-351b ⇒ cùng nguồn, build tái lập được. Log repro sha256
**`312b91b53c6d3a4ae1c6d7bb1fafe6c042457838c584671c2211aa4b67899a53`** (driver `.sh` sha
`6fedf9c9f3a93bab1803c4f39cc7f1d43b711532bee7caf4a0e5fd9456eaffee`) — stdout/stderr/exit thô,
nguồn ca, lệnh gọi, sha binary.

Ca đích: `.vish` dùng **builtin** (`echo`/`lines`/`take`/`len`), **prelude type** (`Option[int]`,
`Result[int, str]`, bản ghi `FileEntry`) và **chữ ký lệnh** (`cmd_sigs`/`cmdsig`: `take`, `lines`,
pipeline `|`), chạy `vis check --json`. Mọi khai báo đặt **trước** stage đầu tiên (luật `.vish`).

| ca | nội dung | exit | chẩn đoán (`file`, `line:col`, mã) | `file=0` / `1:1` |
|---|---|---:|---|---|
| `clean` | `let o: Option[int]` + `let r: Result[int,str]` + `echo… \| lines \| take 1` | 0 | `[]` | không |
| `err-call` | `Some("s")` sai kiểu + `take "x"` không nối khe | 1 | tệp chính `3:14 VS0603`, `2:22 VS0412` | không |
| `err-arity` | `take([1, 2])` thiếu đối số | 1 | tệp chính `2:5 VS0412` | không |
| `err-field` | `let e: FileEntry = {name: "x"}` thiếu trường | 1 | tệp chính `2:20 VS0412` (lỗi **tại chỗ gọi**, không phải `FieldDef.span`) | không |
| `ok-field` | `FileEntry` đúng 4 trường + `e.size` | 0 | `[]` | không |
| `multifile` | `main.vis`: `use ./util` + `Option` + `len`; `util.vish`: `1 + "a"` | 1 | **`util.vish:3:5 VS0414`**, tệp chính `[]` (đúng #97) | không |
| `script` | `.vis`: `Option[int]` + `Result[int,str]` + `Ok/Some` | 0 | `[]` | không |
| `builtin-val` | `.vis`: `len("abc")` (HSym `Builtin`) | 1 | `3:7 VS0201` (từ khoá `type`, không liên quan) — `len` ở `2` sạch | không |

`8/8` ca: **không có** chẩn đoán nào mang `file=0` hay `1:1`; mọi lỗi đều rơi đúng tệp/dòng của
**chỗ gọi**. Đối chiếu ST-351b (`#97` đóng): ca `multifile` tái lập đúng hành vi đã khoá — lỗi tyck
của module phụ mang `util.vish`, tệp chính rỗng.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#105` (`SO-NO.md:192`, `R23 §6 · ST-122`) và `#106` (`SO-NO.md:193`) là **câu hỏi biểu diễn**, không
phải lỗi hành vi có thể tái lập bằng `check --json`:

1. **`#105` — `HSym` builtin `Span::new(0,0)`**: `declare_builtins`
   (`crates/vis-types/src/lower/co_so.rs:275-290`) dựng **`một**` bảng ký hiệu dùng chung cho mọi
   đơn vị; builtin **không thuộc tệp nào** → `mod_of = u16::MAX` đã là sentinel "không có module",
   `span` chỉ là placeholder. `HSym.span` được tiêu thụ ở **LSP inlay hint** cho `HStmt::Var` do
   người dùng khai (`crates/vis-lsp/src/features/inlay_hint.rs:401-402`), **không** dùng cho chẩn
   đoán gọi builtin: `tyck/expr/goi.rs:31-43` báo lỗi tại `span` của **node gọi**, và
   `lower/cmd/args.rs:82-86` báo `VS0602` tại `node.span`. Ca `builtin-val`/`err-call` xác nhận.
2. **`#106` — `RecDef`/`FieldDef` prelude + `cmdsig` `file=0`**: các bản ghi `FileEntry`/
   `FileEntryLong`/`ProcEntry` khai **trong Rust** (`crates/vis-hir/src/prelude.rs:76-83`), không có
   tệp nguồn ⇒ `file = 0` là giá trị trung tính. Chỗ duy nhất đọc `FieldDef.span` trong chẩn đoán là
   `tyck/expr/phu.rs:478` ("thiếu trường bắt buộc"); với literal bản ghi, `kieu_text`
   (`lower/cmd/text.rs:165-192`) **chỉ** gán `Type::Record(prelude)` khi **đúng bộ trường**, nên
   ca thiếu trường rơi vào `VS0412` tại chỗ gọi (ca `err-field`) — không phát ra span `0,0`.
   `cmdsig`'s `HParam`/default mang `Span::new(0,0)` trong bảng **tĩnh**, nhưng khi chép vào HIR,
   `mac_dinh_theo_tep(d, self.file)` (`lower/cmd/args.rs:17-27`) **đổi `file` sang tệp đang hạ**;
   đây chính là phần ST-122/VD-127 đã xử lý cho node tổng hợp (đối chiếu journal ST-351b).
3. **`audit_span`** (`crates/vis-loader/src/audit_span.rs`) quét **node HIR** do lower sinh từ CST
   (đúng phạm vi VD-127: 65 → 0 node sai `file`); nó **không** quét `Symbols`/`TypeTable` vì các
   bảng đó là dữ liệu dùng chung, **không có tệp sinh ra để đối chiếu**. Đây là ranh giới thiết kế,
   không phải chỗ audit bị bỏ sót.

**Caveat (ghi để A0 cân nhắc, KHÔNG tự mở nợ/sửa mã)**:

- `#105`/`#106` văn phòng gốc là *"cần chốt `Option<Span>`/`u16::MAX`"* — tức **đề xuất thay đổi
  biểu diễn**, chưa được A0 quyết. Repro chỉ chứng minh **không có chẩn đoán sai tệp**; nếu A0 chọn
  chuyển sang `Option<Span>` hoặc dùng `u16::MAX` làm sentinel `file`, đó là **thiết kế mới** (đụng
  `Span`, `HParam`, `FieldDef`, `CmdSig`, loader và SPEC) ⇒ phải mở task riêng, **không** gộp vào đây.
- Blast radius của ý "sửa" là **toàn hệ** (thay kiểu `Span` ở mọi crate + SPEC) ⇒ theo điều kiện
  DỪNG HOLD, Builder **không** tự đổi `TypeTable`/`SPEC`; giữ nguyên dòng `mở` trong `SO-NO.md`.
- Chỉ kiểm đường `check --json` (đúng yêu cầu repro-first); `run`/`run --vm` đã được
  `span_tep.rs`/audit ST-122 khoá trong gate. Không mở nợ LSP (`#98` VS3) hay bytecode (`#99` mở).
- `#103` vẫn giữ mở cho lát `ST-352a` repro riêng; không gộp `#105`/`#106` vào `#97`.

## 3. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (log `/home/ps/vislogs/st352b-gate-fast.log` sha256
**`da2ac7fa654d878a13d0dd4b2f31ab2681fdb114b871621a224773b75d4717fd`**): fmt / clippy /
R1..R10 / self-test case âm / toolchain / build / doc-examples / readme-examples / báo cáo R*
đều OK; nextest **3965 run / 3965 passed / 4 skipped** (64,120 s) + doc-test 0 fail; R8 **39/40**;
`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

**Kiểm chứng 0 đổi mã**: `git status --short` rỗng và `git diff --stat` rỗng trước khi commit
journal này (chỉ có commit `[ST-352b]` mang đúng tệp journal). **Không** chạy `vis-diff` vì không
đổi mã. Đĩa cuối **8,3 G** (> ngưỡng dừng 5 G).

## 4. Đề xuất A0

Đóng `#105`/`#106` dạng **đúng thiết kế / hết hạn** (builtin/prelude không thuộc tệp nào ⇒
`Span(0,0)` là placeholder trung tính; mọi chẩn đoán rơi đúng chỗ gọi; `Option<Span>`/`u16::MAX`
là đề xuất biểu diễn mới, không phải lỗi) kèm 4 caveat mục 2. Giữ nguyên `agent/SO-NO.md` cho A0
cập nhật theo VD-279. Không sửa HIR/lower/span/TypeTable/SPEC, không mở/đóng nợ khác, không diff,
không merge/push.
