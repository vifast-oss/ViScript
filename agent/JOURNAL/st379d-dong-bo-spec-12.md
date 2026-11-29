<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-379d — docs gắn mã thật: đồng bộ `docs/SPEC.md` §12 — **1 mục stale đã sửa, 3 mục đã sạch, chốt ranh giới `v1.0`/`v1.1+`**

Agent 2 (Builder) · **2026-11-29** · Sóng 68 / `VD-419` §3+§5 / `VD-421` §4 · lane **docs-only**,
disjoint với `ST-379a/b/c` · worktree `/home/ps/viswt/st379d`, nhánh `plan/st379d`, nền giao việc
`main` `ea850c59`; HEAD worktree trước commit vẫn là `ea850c59` — **không đuổi hash HEAD**
(`VD-419` §2.3). **Không** đụng repo chính `/home/ps/ViScript`, **không** merge/push/tag,
**không** sửa sổ (`QUEUE.md`, `DECISIONS.md`, `SO-NO.md`, `ACTIVE.md`, `STATE.md`, `ROADMAP.md`)
và **không tự đóng nợ**. Journal này là **tệp mới riêng lane d**, không đụng tệp `agent/` có sẵn.

## 1. Kết luận

**Có đúng 1 mục stale trong §12 — đã sửa tối thiểu.** Ba mục theo chỉ thị A0 (`#9`, `#66`, `#99`)
**vốn đã sạch**: đã đóng từ các Sóng 53–56, không xuất hiện trong bảng §12 dưới dạng tuyên bố
"chưa có", nên **không sửa**. Ranh giới `v1.0`/`v1.1+` **chưa có** trong §12 — đã bổ sung §12.1.

| Kiểm | Kết quả |
|---|---|
| Chữ ký `main` (`ST-321a`) | **STALE** → bỏ khỏi bảng §12, ghi luật thật vào §9.2 |
| `#9` map `Var(1)` (`ST-365a`/`VD-392`) | **đã sạch**, 0 đổi |
| `#66` cache LSP (`ST-364a`/`VD-390`) | **đã sạch**, 0 đổi |
| `#99` `Span.file_id` (`ST-367a`/`VD-397`) | **đã sạch**, 0 đổi |
| Ranh giới `v1.0`/`v1.1+` (`VD-419` §5) | **thiếu** → thêm §12.1 |
| `./vis-dev gate --fast` | **PASS, rc 0 — 3973/3973 passed, 4 skipped** (khớp baseline) |
| R10 / doc-examples | R1..R10 **OK**; doc-examples **OK** (31 khối, 26 xanh + 5 ngoại lệ đỏ đúng; 12 fixture) |

**0 dòng mã sản phẩm**, **0 test mới**, **0 crate/dep**, **0 tệp `.rs` cấp 1**, **0 `#![allow]`**,
**không** chạy `vis-diff` (docs-only ⇒ `lech` = N/A theo `VD-289`), **không tag** (`ST-309` BLOCKED).

## 2. Audit chi tiết (đối chiếu mã thật, chỉ đọc)

1. **`main` chữ ký — STALE.** §12 cũ ghi *"Không kiểm chặt: 0 tham số, hoặc 1 tham số nhận
   `list[str]`; >1 tham số thiếu đối số runtime"*. Mã thật `crates/vis-types/src/tyck/main_sig.rs`
   (`ST-321a`/`#200`/`#201`, `VD-306`) đã tyck tĩnh một nguồn cho cả interp lẫn VM: không `cap` ⇒
   tham số non-`cap` đầu phải `list[str]`, các tham số sau phải có `default`; có `cap` ⇒ tối đa một
   tham số non-`cap` `list[str]`; sai ⇒ `VS0412`/`VS0401`, `vis check` exit 2 trước khi chạy. Đã
   xác nhận `crates/vis-diag/src/books.rs` (`TYPE_CODES[0]=VS0401`, `[4]=VS0412`) + 5 ca
   `test/conformance/lang/main_sig/`. Hành động: **xoá dòng khỏi bảng** (đã xong ⇒ không còn thuộc
   §12 "phần chưa đặc tả") và thay cross-ref stale ở §9.2 bằng luật đúng kèm nguồn/test.
2. **`#9` (Var(1) map) — đã sạch.** `agent/SO-NO.md:96` ghi đóng ở `ST-365a` (`VD-392`,
   `get_or`/`remove` `Ty::Str → Var(1)`, `VS0412_TOTAL_HITS=0`, diff `lech=0`); `API-STD.txt:61/68/69/73`
   khớp; §4.9 (`SPEC.md:589–592`) đã nêu map CoW + thứ tự chèn. §12 không có dòng "khoá chỉ `str`"
   hay "`sort_by` dùng `Ty::FnKhoa`". **0 đổi.**
3. **`#66` (cache LSP) — đã sạch.** `SO-NO.md:153` ghi đóng ở `ST-364a` (`VD-390`, cache
   `ThanhVien`, 55,73× → 1,28×); mã thật `crates/vis-lsp/src/analysis/thanh_vien.rs:31–45`. Dòng
   §12 `vis lsp chi tiết giao thức` nói về đặc tả JSON-RPC, **không** nói cache — không stale. **0 đổi.**
4. **`#99` (`Span.file_id`) — đã sạch.** `SO-NO.md:186` ghi đóng ở `ST-367a` (`VD-397`, VBC1
   bump); mã thật `crates/vis-bytecode/src/format.rs:136–145`, `encode.rs:108`, `decode.rs:203`,
   `verify.rs:369`. Dòng §12 `Error.span` nói về kiểu `str?` của **giá trị Error** (VD-231),
   khác bytecode `Span` — không stale. **0 đổi.**
5. **Ranh giới `v1.0`/`v1.1+` — bổ sung §12.1.** Theo `VD-419` §5: hoãn chính thức sang `v1.1+`/VS4
   = 16 mục VS3 trong `SO-NO.md` §5, `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười,
   `datetime`/`instant`, `vis.toml`/MVS/`sum.vifast.org`/proxy, `vis.lock` parent-walk (`#31`);
   `VD-419` §2 cấm mở lại `FIX có điều kiện VS3` khi chưa có ADR đổi API/SPEC riêng. §12.1 cũng ghi
   rõ 3 mục Sóng 69 (`int(x)`/`float(x)`, enum tiền tố `Shape.Circle(r)`, completion LSP sau `.`,
   `ST-380a/b/c`) **không** nằm trong danh sách hoãn — tránh đọc nhầm là v1.0 từ bỏ toàn bộ §12.

## 3. Diff, lệnh chạy và log

Diff cuối: **1 tệp** `docs/SPEC.md` — §9.2 +5/−1, §12 −1 dòng stale + 1 dòng intro cập nhật
(giữ nguyên hash lịch sử `c4337ce`, **không** đuổi HEAD), thêm §12.1 (10 dòng) + journal mới.

Môi trường gate: `TMPDIR=/home/ps/vislogs/st379d-tmp` (riêng), `CARGO_BUILD_JOBS=2`,
`PATH=/home/ps/scripture/bin:$HOME/.cargo/bin:$PATH` ⇒ `cargo 1.100.0 (3acc79c0c)`,
`rustc 1.100.0 (0ef1bc386)`; không đặt `RUSTUP_TOOLCHAIN`, không override `CARGO_TARGET_DIR`
ở lần chạy cuối.

```
./vis-dev gate --fast    # baseline 3973/3973, ghi số thực
```

| Log | rc | sha256 |
|---|---|---|
| `/home/ps/vislogs/st379d-spec-audit.log` | 0 | `05a04b809dd198d708443fadafb7e92ce188b1c3bd5a78ecb8b17c9470ce6784` |
| `/home/ps/vislogs/st379d-gate-fast.log` | 0 | `2cf379224855334ddbb45f07aec77dd5e7631b81c15fd01d4995101c14d6eb2d` |
| `/home/ps/vislogs/st379d-gate-fast-attempt1-target-gone.log` (FAIL hạ tầng) | 1 | `4dc6aee1fd808b7f7e185fc9dfc9564f049976f05b47db45b2f86656298a2b93` |

Lần 1 thử tái dùng `st378c/target` (mã `crates/`/`bin/`/`test/` byte-bằng `f899b6a3`) để tiết kiệm
đĩa; **A0 chạy VD-288 GC xoá target đó giữa chừng** ⇒ rustc `couldn't create a temp dir`, 0 lỗi
docs. Lần 2 chạy lại với target riêng ⇒ PASS. Các mốc: `--- fmt: OK`, `--- clippy: OK`,
`--- luật R1..R10: OK`, `vis-dag-check: OK — 23 crate / 5 tầng, 0 cạnh cấm`, `# toolchain: PASS`,
`--- doc-examples: OK (31 khối: 26 xanh + 5 ngoại lệ đỏ đúng; 12 fixture)`, `vis-dev check: PASS`,
`--- L0 test: OK`, `Summary [68.556s] 3973 tests run: 3973 passed, 4 skipped`,
doc-test **5 passed / 1 ignored / 0 failed**, `GATE_EXIT=0`.

**Đĩa**: đầu **8,0 G** ⇒ thấp nhất **5,5 G** ⇒ luôn > ngưỡng dừng **5 G** ⇒ không HOLD.

## 4. Bàn giao

- Commit: `[ST-379d] docs: dong bo SPEC.md §12` (2 tệp: `docs/SPEC.md` + journal này).
- **Không** merge/push/tag; repo chính nguyên vẹn; worktree/nhánh dọn theo `VD-288` sau khi A0 chốt.
- Tài liệu **không tự đóng nợ**: chỉ báo cáo 1 mục stale đã sửa + 3 mục đã sạch; A0 quyết cuối.
- `ST-309` giữ **BLOCKED**, không tag; `vis-diff` **N/A** (docs-only).
