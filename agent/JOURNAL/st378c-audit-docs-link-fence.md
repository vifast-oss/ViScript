<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-378c — docs-only: audit `docs/*.md` link nội bộ + code-fence nhất quán — **7 fence lệch đã sửa, link/anchor sạch**

Agent 2 (Builder) · **2026-11-29** · Sóng 67 / `VD-418` mục 3 · lane **docs-only**, disjoint với
`ST-378a/b/d` · worktree `/home/ps/viswt/st378c`, nhánh `plan/st378c`, nền giao việc `main`
`f899b6a3`; HEAD worktree `56ddd37a` = `[ST-00] VD-417: chot Song 66 + VD-418 mo Song 67`,
cha trực tiếp của `main` (`git rev-list --count HEAD..main` = **1**, diff chỉ tài liệu sổ).
**Không** đụng repo chính `/home/ps/ViScript`, **không** merge/push/tag, **không** đổi sổ
(`QUEUE.md`, `DECISIONS.md`, `SO-NO.md`, `ACTIVE.md`, `STATE.md`, `ROADMAP.md` — đây là phần của
lane d), **không tự đóng nợ** (A0-owned). Journal này là **tệp mới riêng lane c** trong
`agent/JOURNAL/`, không đụng tệp `st378d-*` hay bất kỳ tệp `agent/` có sẵn nào.

Trọng tâm (VD-418 mục 3): audit 7 tệp `docs/*.md` theo 3 trục — (1) link tương đối tới tệp/code
tồn tại, (2) code-fence có ngôn ngữ + cặp mở/đóng đúng, (3) anchor nội bộ.

## 1. Kết luận

**Có 7 fence lệch thật (mở không có ngôn ngữ) — đã sửa tối thiểu.** **0 link hỏng thật**, **0
anchor hỏng**, **0 cặp fence mở/đóng say lệch**. **0 dòng mã sản phẩm**, **0 test mới**, **0
crate/dep mới**, **0 tệp `.rs` cấp 1 mới**, **0 `#![allow(...)]` mới**, **không** đổi code/API/dep,
**không** chạy `vis-diff` (docs-only).

| Kiểm | Kết quả |
|---|---|
| Link tương đối (sau khi loại bỏ false-positive từ cú pháp EBNF/trong inline-code) | **0 hỏng** |
| Anchor nội bộ `[text](#...)` ↔ heading slug | **0 hỏng** (68+10+99 heading được đối chiếu) |
| Code-fence: cặp mở/đóng cùng ký tự, cùng độ dài, không rác sau dòng đóng | **55 fence, 0 lệch** |
| Code-fence: ngôn ngữ ở dòng mở | **7 thiếu → đã thêm** |
| `./vis-dev gate --fast` | **PASS, rc 0 — 3973/3973 passed, 4 skipped** (khớp baseline) |

## 2. Phạm vi + phát hiện

7 tệp markdown được quét: `R30-MAU-2026-11-18.md` (0 fence), `README.md` (0), `SPEC-lex.md` (1),
`SPEC.md` (20), `ViScript-thiet-ke.md` (32), `audit-conclusion-2026-11-29.md` (0),
`design-66-cache.md` (2) — **55 fence** tổng.

7 dòng mở fence thiếu ngôn ngữ (đều là opener thật, closer tương ứng ở L182/L102/L680/L900/L970/
L990/L1442; xác nhận bằng liệt kê toàn bộ fence — không phải dòng đóng bị nhầm):

| Tệp | Dòng | Nội dung khối | Gán |
|---|---|---|---|
| `docs/SPEC-lex.md` | 121 | 60 ca lex `42 => INT(42)` … | `text` |
| `docs/SPEC.md` | 100 | bảng dấu câu `( ) [ ] { } …` | `text` |
| `docs/ViScript-thiet-ke.md` | 673 | EBNF `pipeline := stage …` (§9.3) | `ebnf` |
| `docs/ViScript-thiet-ke.md` | 887 | sơ đồ đường xử lý `└─` (§14.1) | `text` |
| `docs/ViScript-thiet-ke.md` | 964 | ví dụ chẩn đoán `error[VS0412]` (§14.6) | `text` |
| `docs/ViScript-thiet-ke.md` | 978 | sơ đồ khung ViShell `┌───┐` (§15) | `text` |
| `docs/ViScript-thiet-ke.md` | 1248 | bản EBNF gốc v1 `file := NEWLINE* item* EOF` | `ebnf` |

Nhãn dùng **đúng quy ước đã có** trong chính các tệp này (`text`, `ebnf`, `vis`, `vish-session`,
`rust`, `toml`) — không nhãn lạ. Diff cuối: **3 tệp / +7 −7** (mỗi dòng chỉ thêm nhãn sau "```").

Lưu ý false-positive: ban đầu bộ lọc báo 17 "link hỏng" như `_?[0-9]`, `args`, `x:`, `xs:`,
`capacity` — tất cả là cú pháp bracket của EBNF/code nằm trong inline-code/backtick (ví dụ
`fn first[T](xs: list[T])`), **không phải markdown link**. Đã loại bằng cách bỏ inline-code và
bỏ các dòng nằm trong fence trước khi trích link; rà soát thêm không có reference-style link
`[x][ref]` hay `<a href>` nào.

## 3. Lệnh chạy + log

Môi trường: `PATH=/home/ps/scripture/bin:$HOME/.cargo/bin:$PATH` (wrapper giữ khoá target →
`cargo 1.100.0`), `TMPDIR=/home/ps/vislogs/st378c-tmp` (riêng), `CARGO_BUILD_JOBS=2`,
toolchain **1.100.0** (`cargo 1.100.0 (3acc79c0c 2026-11-05)`, `rustc 1.100.0 (0ef1bc386
2026-11-09)` — khớp `rust-toolchain.toml`/MSRV `rust-version`). Không đặt `RUSTUP_TOOLCHAIN`
(rustup không nằm trên PATH; đã chọn cargo thật qua wrapper).

```
python3 /tmp/opencode/docs_audit.py            # audit link / fence / anchor
TMPDIR=/home/ps/vislogs/st378c-tmp CARGO_BUILD_JOBS=2 \
  PATH=/home/ps/scripture/bin:$HOME/.cargo/bin:$PATH \
  ./vis-dev gate --fast
```

Gate log các mốc: `--- fmt: OK`, `--- clippy: OK`, `vis-dag-check: OK — 23 crate / 5 tầng,
0 cạnh cấm`, `# toolchain: PASS`, `--- doc-examples: OK (31 khối: 26 xanh + 5 ngoại lệ đỏ đúng;
12 fixture QD §7.1..7.3)`, `vis-dev check: PASS`, `--- L0 test: cargo-nextest (song song) +
doc-test`, `Summary [66.239s] 3973 tests run: 3973 passed, 4 skipped`, `--- L0 test: OK`,
`vis-dev gate --fast: PASS`, `GATE_EXIT=0`. Doc-test: 5 passed / 1 ignored, 0 failed.

| Log | rc | sha256 |
|---|---|---|
| `/home/ps/vislogs/st378c-docs-audit.log` (kết quả cuối: sạch) | 0 | `33ab75261fad2b16c1cfedd3ebcccb0066ebefbffe20ece0d62e749ee4b422e7` |
| `/home/ps/vislogs/st378c-gate-fast.log` | 0 | `d100986d6d25a82ffbdcf765973410244a695535ed13d51745995d11dbfa0170` |

- **Không chạy `vis-diff`**: lane docs-only, 0 dòng mã sản phẩm đổi ⇒ `lech` = **N/A**
  (VD-289), không phải số đo được.
- **Đĩa**: đầu **13 G**, cuối **8,2 G** (`target/` mới 2,0 G, bị bỏ qua bởi git) — vẫn **>
  ngưỡng dừng 5 G** ⇒ không HOLD.

## 4. Bàn giao

- Commit: `[ST-378c] doc: them nhan ngon ngu cho 7 fence trong docs (link/anchor sach)`.
- **Không** merge/push/tag; repo chính nguyên vẹn. Worktree/nhánh dọn theo VD-288 sau khi A0
  chốt.
- Tài liệu **không tự đóng nợ**; chỉ báo cáo kết quả audit + 7 sửa tối thiểu, A0 quyết cuối.
