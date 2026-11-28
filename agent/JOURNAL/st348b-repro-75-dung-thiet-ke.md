<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-348b — Repro-first `#75`: quét sổ mã chỉ `src` — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st348b`, worktree `/home/ps/viswt/st348b`, HEAD
  `703e2f43a8e26fe234764524cf1077edb72c0953` (`[ST-00] VD-356: chot Song 36 (dong #80/#74, so
  30/165) + VD-357 mo Song 37`). Nền giao theo lệnh `main` `5aa4eff4`; tại lúc đo, `main` cục bộ đã
  tiến tới `0e23e9f7` và `git merge-base main HEAD` = HEAD ⇒ nhánh vẫn bám đúng mốc, `ahead=0`,
  **0 dòng mã đổi**. **Không** đụng repo chính, **không** merge/push/tag.
- **Lane**: journal này + log **ngoài repo** (R7): `/home/ps/vislogs/st348b-repro-grep.log`,
  `/home/ps/vislogs/st348b-repro-rules.log`, `/home/ps/vislogs/st348b-repro-soma-test.log`,
  `/home/ps/vislogs/st348b-repro-scope.log`, `/home/ps/vislogs/st348b-gate-fast.log`; `TMPDIR` đĩa
  `/home/ps/vislogs/st348b-tmp`. **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng
  `agent/SO-NO.md` (`#75` giữ nguyên `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật
  `agent/DECISIONS.md`/`QUEUE.md`/`SPEC*`, **không** chạy `vis-diff`.
- **Môi trường**: `rustc`/`cargo 1.100.0` lấy từ `/home/ps/.cargo/bin` (`rust-toolchain.toml` ghim kênh
  `1.100.0`; `/usr/bin/cargo` 1.93.1 **không** dùng vì < `rust-version` 1.100.0),
  `RUSTUP_TOOLCHAIN=1.100.0`, `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR` **đĩa** không
  tmpfs. Đĩa **16 G → 9,3 G** sau gate (> ngưỡng dừng 5 G; **không** HOLD vì disk).

## 1. Repro (repro-first)

### 1.1 Công cụ quét mã trong repo

`grep -rn 'crates/\*/src\|DU_PHONG' bin/ test/ crates/` → `GREP_EXIT=0`, chỉ **một** tệp chứa cả hai
đối tượng: `crates/vis-conformance/tests/misc_api_it/so_ma.rs` (được khai `#[path]` trong
`crates/vis-conformance/tests/lib_api_it.rs:85-86`). Log `/home/ps/vislogs/st348b-repro-grep.log`
(sha256 `ac7a59ffbb62b6fa62ab4abcb462b0e3c794ef78d87f33e1e4fe20b682276af7`).

Đọc `so_ma.rs` — thiết kế tự chứng minh ngay trong mã:

- doc đầu tệp: `A` = literal `"VS0xxx"` quét từ `crates/*/src/**/*.rs`; `B` = `vis_diag::all_codes()`;
  khoá `A ⊆ B` + `B \ A == DU_PHONG` **đúng thứ tự sổ**.
- `la_nguon_san_pham()` lọc `c.windows(3)` theo `crates/<crate>/src` ⇒ **chỉ** tệp nguồn sản phẩm;
  comment: *“Tệp `.rs` thuộc **mã nguồn sản phẩm** … **không** phải test.”*
- `quet_a()` chỉ bắt literal `"VS0ddd"` **đúng 3 chữ số, đóng bằng `"`** ⇒ không bắt chuỗi có đuôi
  như `"VS0000 stdout khác kỳ vọng"`.
- `const DU_PHONG: &[&str] = &[];` kèm lý do: *“Hiện **rỗng** vì `B \ A` rỗng (32/32 mã đều được
  dùng)”*; test (d) `du_phong_rong_va_co_ly_do` khoá `DU_PHONG.is_empty()`.

### 1.2 Chạy lệnh có sẵn trong worktree

| Kiểm | Lệnh | Kết quả | log / sha256 |
|---|---|---|---|
| 4 ca `so_ma` | `cargo test -p vis-conformance --test lib_api_it so_ma -- --nocapture` | **4/4 ok**, `SOMA_TEST_EXIT=0` (`a_la_tap_con_cua_b`, `b_tru_a_dung_du_phong`, `moi_ma_du_ba_ngon_ngu`, `du_phong_rong_va_co_ly_do`; +1 ca `vd259_frame2` dính filter) | `st348b-repro-soma-test.log` · `3de8ddc029ffac48b8052bd0b62f30529f5a5586a4c9f0b427e0c39952a61699` |
| Luật R1..R10 | `./vis-dev rules` | `--- rules: OK`, `RULES_EXIT=0` (toolchain 1.100.0) | `st348b-repro-rules.log` · `9c94035dcac60d543b20829fd4d405e92b497890e2cf4aee677c992719a768b6` |
| Phạm vi quét | `find … -path '*/src/*.rs'` + `grep -ohE '"VS0[0-9]{3}"'` | **427** tệp `src` được quét · `A` = **57** literal · `B` = **57** hàng `API-CODES.txt` · `B\A = ∅` | `st348b-repro-scope.log` · `b5ea2e7ab192c6fd02528f1c8bbaa4b14ed7e1f26678738c9c8fe1d9c35e4a4a` |

Chi tiết phạm vi (`st348b-repro-scope.log`): `VS0000` (2 tệp test), `VS0801` (2), `VS0999` (1) **chỉ**
xuất hiện ở test/script và có **0** literal đơn trong `src`; `VS0605` có 9 tệp test + **1** literal đơn
trong `src` (`crates/vis-diag/src/books.rs:376 short: "VS0605"`) nhưng là **mã hợp lệ trong sổ** nên
`A ⊆ B` vẫn xanh. Đây đúng là hành vi “cố ý không bắt literal giả trong test” mà `STATE-2026-11-22.md`
§5 mục 5 ghi.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#75` (`agent/SO-NO.md:162`, nguồn `R16 §5`, còn `mở`) gồm 3 vế; repro cho thấy cả 3 đều thuộc diện
đúng thiết kế hoặc đã hết hạn:

1. **“Chỉ quét `crates/*/src/**`, không quét test/script/`build.rs`” — cố ý, có chủ đích.**
   `QUEUE.md:1776` (ST-96 `DONE`, Agent 0 phê chuẩn 2026-11-14) ghi nguyên: *“Nợ: phép quét **cố ý**
   chỉ phủ `crates/*/src/**/*.rs`; `DU_PHONG` rỗng; chưa đối chiếu tài liệu/spec (ngoài quyền)”*.
   `agent/archive/state/STATE-2026-11-22.md:645` nhấn: *“cố ý để không bắt literal giả trong test”*.
   `R16-viscript.md` §5 liệt `#75` trong nhóm **“lỗ hổng còn mở (nợ có chủ đích)”**. Mở rộng sang
   test/script/`build.rs` sẽ bắt các chuỗi kỳ vọng/fixture (`VS0000 stdout khác kỳ vọng`,
   `format!("VS{:04}", 1)`…) như mã thật ⇒ **làm đỏ sai**; đây là boundary của phép kiểm, không phải gap.
2. **“`DU_PHONG` rỗng” — đúng thiết kế.** `VD-112` (`DECISIONS.md:857`) chốt *“mọi mã trong sổ phải
   được dùng hoặc được khai là **dự phòng** trong danh sách có lý do (test tự động)”*. Repro đo `B\A=∅`
   (57/57 mã đều dùng) nên `DU_PHONG = &[]` là hệ quả đúng; const có lý do và test (b)/(d) khoá chặt
   (thêm mã mới mà không dùng ⇒ đỏ). Không có mã dự phòng nào bị bỏ sót.
3. **“Chưa đối chiếu mã trong tài liệu/spec” — đã hết hạn.** Tại ST-96 vế này được ghi **“ngoài quyền”**;
   nay `bin/vis-dev:299-358` có **R10 (ST-317c, nợ #75)**: sổ `agent/API-CODES.txt` phải khớp bảng
   `docs/SPEC.md` §7.2 (cùng tập mã, cùng mức error/warning, không trùng hàng, câu “đóng băng N mã”
   bằng số hàng thật). Comment trong mã ghi rõ *“đây là vế còn thiếu của #75 (code ↔ tài liệu đặc tả)”*.
   `./vis-dev rules` chạy ở §1.2 ra **OK** ⇒ vế đối chiếu tài liệu/spec đã được implement và xanh.

**Blast radius = 0** (không đổi mã, không đụng sổ nợ/fixture/API/SPEC, gate xanh) ⇒ **không** vào diện
DỪNG HOLD; cũng không có gap cần A0 vá gấp. Theo lệnh giao, Builder **giữ `#75` nguyên trạng `mở`**
và chỉ đề xuất A0 đóng.

**Đề xuất A0** (không tự áp): đóng `#75` dạng **“đúng thiết kế / hết hạn”**. Gợi ý dòng thay thế trong
`agent/SO-NO.md` §4:

> …đúng thiết kế / hết hạn — phép quét `so_ma.rs` **cố ý** chỉ phủ `crates/*/src/**/*.rs` để không bắt
> literal giả trong test/script/`build.rs` (`QUEUE.md` ST-96, `STATE-2026-11-22` §5, `R16 §5`); `DU_PHONG`
> rỗng là hệ quả của `B\A=∅` (57/57 mã dùng hết) và được const + test (b)/(d) khoá. Repro ST-348b
> (`HEAD 703e2f43`, 427 tệp src, `A=B=57`, `so_ma` 4/4, log `st348b-repro-{grep,rules,soma-test,scope}.log`):
> `VS0000/0801/0999` chỉ ở test/script (0 literal đơn trong src). Vế “đối chiếu tài liệu/spec” (từng
> “ngoài quyền” ở ST-96) **đã hết hạn** nhờ R10/ST-317c kiểm `API-CODES.txt` ↔ `SPEC.md` §7.2 trong
> `vis-dev rules` (**OK**, log `st348b-repro-rules.log`). Gate `3965/3965`, 4 skip, R8 39/40,
> **0 dòng mã đổi**, không nợ mới.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đụng `crates/**`, **không** đụng
  `agent/SO-NO.md`/`DECISIONS.md`/`QUEUE.md`/`SPEC*`, **không** merge/push/tag.
- **Không diff `vis-diff`** (0 đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài,
  không lặp 3× full gate.
- Nguồn/repro + log nằm **ngoài repo** (`/home/ps/vislogs/st348b-*.log`, `/home/ps/vislogs/st348b-tmp`)
  theo R7 ⇒ không thêm tệp vào cây; R8 giữ **39/40** trước và sau gate.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Repro grep + đọc công cụ | `GREP_EXIT=0`, 1 tệp `so_ma.rs` | `/home/ps/vislogs/st348b-repro-grep.log`, sha `ac7a59ff…` |
| Repro 4 ca `so_ma` | 4/4 ok, `SOMA_TEST_EXIT=0` | `/home/ps/vislogs/st348b-repro-soma-test.log`, sha `3de8ddc0…` |
| Repro luật (R10 đối chiếu spec) | `rules: OK`, `RULES_EXIT=0` | `/home/ps/vislogs/st348b-repro-rules.log`, sha `9c94035d…` |
| Repro phạm vi | 427 tệp src · `A=B=57` · `B\A=∅` | `/home/ps/vislogs/st348b-repro-scope.log`, sha `b5ea2e7a…` |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (19:06:56Z→19:11:35Z) | `/home/ps/vislogs/st348b-gate-fast.log`, sha256 `8739c574f44044f4d02e30f8c604674ea729314973b0a4411ec4b72579fde138` |
| L0 nextest | **3965/3965 passed, 4 skipped** (`Summary [88.546s]`), 0 failed | cùng log gate; `fmt/clippy/luật R1..R10/DAG 5 tầng + self-test/build/doc-examples/readme-examples` đều **OK** |
| Báo cáo | `report-check: PASS (37 báo cáo, 488 hàng QUEUE phủ đủ)` | cùng log gate |
| R8 (VD-290) | **39/40** (`find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = **39** trước và sau; self-test ca âm `ok 16`/`ok 18` bị bắt) | `VD-290` |
| `vis-diff` | **không chạy** — 0 đổi mã | `VD-289` chế độ phát triển kiến trúc |
| Cây làm việc | sạch trước gate; sau gate chỉ thêm journal này; 0 tệp `crates/`, 0 fixture, 0 dòng mã sản phẩm | — |

Môi trường cổng: `PATH="$HOME/.cargo/bin:$PATH"`, `RUSTUP_TOOLCHAIN=1.100.0` (cargo/rustc 1.100.0),
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st348b-tmp` (đĩa). Đĩa
đầu/cuối **16 G → 9,3 G** (> ngưỡng dừng 5 G). `ST-309` vẫn `BLOCKED`, **không** tag phát hành.
