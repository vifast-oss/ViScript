<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-332a — repro-first nợ `#4`: thân `impl` chưa tyck đầy đủ — **KHÔNG tái lập** (hết hạn: đã tyck toàn thân từ VD-262)

- **Nhánh** `plan/st332a`, worktree `/home/ps/viswt/st332a`, HEAD `9a0903ccb4380a31395254887e19a4b7771db112`
  (`[ST-00] VD-324: chot Song 20 … + VD-325 mo Song 21`; nền `main` `2c9e1f17693d73ce8c4038995271ef6cbf6423b0`
  theo lệnh — trong lúc chạy `main` đã tiến tới `8f179908` `[REVIEW] merge ST-332d`; `merge-base(HEAD, main) = HEAD`
  ⇒ HEAD là ancestor của `main`). **Không** đụng repo chính, **không** merge/push, **không** sửa
  `agent/SO-NO.md` / `agent/DECISIONS.md` (VD-279).
- **Lane**: journal + repro. **Không đổi dòng mã sản phẩm nào**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận 2 self-test case âm “bị bắt”), `git status` sạch trước khi commit.
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH` + `RUSTUP_TOOLCHAIN=1.100.0`;
  `/usr/bin/cargo` là 1.93.1 nên **không** dùng), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/tmp-st332a` (đĩa, không tmpfs). Đĩa đầu **23 G** → cuối **20 G**
  (> ngưỡng dừng 5 G, không đụng ngưỡng).
- **Binary repro**: dựng **trong worktree** (`cargo build --jobs 2 -p vis-cli --bin vis`),
  `BUILD_EXIT=0` (`/home/ps/vislogs/st332a-build.log`, sha256
  `6a3e658a837cf49f1934bb52fe93ce0a40da0cc73afb754223d11511cee81d9c`). Lúc repro binary có sha256
  `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`; sau `gate --fast`
  (vis-dev build lại cùng nguồn, `DEBUG=0`) sha256
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`.

## 1. Repro — đúng ca tối thiểu yêu cầu

Log đầy đủ stdout/stderr/exit + sha binary + sha từng nguồn:
`/home/ps/vislogs/st332a-repro-run.log` (sha256
`a0d7341ba8f020158b8ab40f95a2cfd6939f52751a4e272e71f33711d17b2729`; script
`/home/ps/vislogs/st332a-repro-run.sh`). Các ca nằm **ngoài repo** tại `/home/ps/vislogs/st332a-*.vis`.

Mỗi ca là **`impl` có thân chứa biểu thức/khai báo KHÔNG phải đích gán, kiểu sai** — đúng điều kiện
đề bài #4 (không phải `self.x = v` đã được ST-56b kiểm từ trước):

| Ca (tệp, sha256) | Vị trí sai trong thân method | `vis check` | `vis run` | `vis run --vm --no-cache` |
|---|---|---|---|---|
| **`st332a-repro-let.vis`** `f2d8eb5d…` | `let y: int = "sai"` | **1**, `VS0412 7:22 khai báo \`let\`: cần \`int\`, được \`str\`` | **2**, cùng `VS0412 7:22` | **2**, **byte-bằng** interp |
| **`st332a-repro-call.vis`** `b1d34365…` | `return doi("sai")` (hàm `doi(x: int)`) | **1**, `VS0412 10:20 đối số: cần \`int\`, được \`str\`` | **2**, cùng `VS0412 10:20` | **2**, **byte-bằng** interp |
| **`st332a-repro-expr.vis`** `75ba62da…` | biểu thức rời `1 + "sai"` | **1**, `VS0414 7:9 toán tử \`+\`: \`int\` và \`str\` không cùng kiểu/đơn vị` | **2**, cùng `VS0414 7:9` | **2**, **byte-bằng** interp |
| **đối chứng** `st332a-control.vis` `9455e77d…` | `let y: int = 2` + `doi(y) + 1` (đúng kiểu) | **0** `ok 1` | **0**, in `3` | **0**, in `3` — **byte-bằng** interp |

**Kết luận repro**: cả 3 dạng **khai báo `let` / gọi hàm / biểu thức rời** sai kiểu trong thân phương thức
`impl` **đều bị tyck bắt** (`VS0412`/`VS0414`, check exit 1 — run & VM exit 2 cùng thông điệp, byte-bằng).
Đối chứng đúng kiểu chạy sạch 0/0/0 và in `3` giống hệt hai engine. Triệu chứng `#4` (“chỉ kiểm đích
gán”) **KHÔNG tái lập**. Không có lệch để vá ⇒ **không sửa mã**, không mở lane tyck, không tạo test,
blast radius = 0 ⇒ **không HOLD**.

**Ổn định sau gate**: lặp lại cả 12 lệnh với binary sau `gate --fast` (sha `b669ebc9…`) cho **kết quả y
hệt** — `/home/ps/vislogs/st332a-repro-postgate.log`, sha256
`1e1013bfac4a6efc97c4c3a9d1407e734e8776a05875bfef79721709f3835ea4`. Không treo, không panic.

## 2. Giải thích (đọc mã/lịch sử, không sửa)

- `crates/vis-types/src/tyck/phuong_thuc.rs:116-149` — `kiem_impl_than` đi **toàn thân** phương thức
  với ngữ cảnh hàm: `generic_scope`, kiểu tham số/`self` (`set_ty`/`set_mutable`), giá trị mặc định,
  kiểu trả (`cur_ret`), `loop_depth = 0`, `in_value = false`, use-set riêng; rồi `self.kiem_than(&m.body,
  &ret, m.span)` ⇒ mọi `HStmt::Var`/`HStmt::Expr`/`HStmt::Return` đi qua `kiem_expr` + `coerce_e`.
  `bo_qua_gan_pt = true` chỉ lược **chẩn đoán trùng** ở đích gán (đã do lượt `kiem_impl` kiểm từ
  ST-56b), **vẫn kiểm biểu thức hai bên** (`mod.rs:621-632`).
- `crates/vis-types/src/tyck/mod.rs:479` — `HItem::Impl(im) => self.kiem_impl_than(im)` trong `kiem_item`,
  tức thân method được kiểm ở **lượt kiểm** như hàm cấp tệp.
- Khoá hành vi có sẵn: `crates/vis-cli/tests/lang_it/vd262_method.rs` — `tra_ve_sai_kieu_trong_phuong_thuc_bi_tu_choi`
  (`-> int` mà trả `"sai"` ⇒ `VS0412`), `ten_la_trong_phuong_thuc_bi_tu_choi` (`VS0301`),
  `break_ngoai_vong_trong_phuong_thuc_bi_tu_choi` (`VS0412`), …; gate chạy xanh cả nhóm.
- **Nguồn gốc fix**: commit `240c2a0b [VD-262][method] checker kiểm thân phương thức impl: luồng
  break/continue, tên lạ, kiểu trả` (21/11/2026); `git log --follow phuong_thuc.rs` còn thấy
  `88dac799 [VD-268]` và `cd007f96 [ST-312c]`. Nợ `#4` ở `agent/SO-NO.md:91` vẫn ghi `mở` ⇒ **stale**:
  triệu chứng đã hết hạn, chưa được đóng bằng văn bản A0. Đây là nợ **hết hạn**, không phải feature gap
  và không phải “đúng thiết kế” (đúng là hệ quả của fix VD-262 đã có).

## 3. Cổng xác nhận (log `/home/ps/vislogs/st332a-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (`BUILD_EXIT=0`, 1.100.0, jobs=2, TMPDIR đĩa) | OK | `6a3e658a837cf49f1934bb52fe93ce0a40da0cc73afb754223d11511cee81d9c` |
| Repro 4 ca × 3 lệnh (stdout/stderr/exit + sha binary) | `VS0412`/`VS0414`, check 1 / run 2 / VM 2; đối chứng 0/0/0 in `3`; byte-bằng 4/4 | `a0d7341ba8f020158b8ab40f95a2cfd6939f52751a4e272e71f33711d17b2729` |
| Repro lặp với binary sau gate | byte-bằng 12/12 | `1e1013bfac4a6efc97c4c3a9d1407e734e8776a05875bfef79721709f3835ea4` |
| `./vis-dev gate --fast` | **PASS exit 0** — `--- fmt: OK`, `--- clippy: OK`, `--- luật R1..R10: OK`, `--- DAG self-test: OK`, `--- self-test case âm: OK`, build OK, nextest **3955 passed / 4 skipped**, doc-tests OK; R8 **39/40** | `35e3d2fca50513bc701718a8b79ebc6c12102e559c71cc8ff2badb4ccf3edbe2` |

Clippy **nằm trong** `gate --fast` (`--- clippy: OK`) — không chạy riêng. **Không chạy `vis-diff`**: lát
này **không đổi dòng mã sản phẩm** (không chạm compiler/runtime/VM), theo điều kiện cổng VD-289/VD-290;
repro chỉ đọc/so sánh hành vi. `git status` sạch, `git diff --stat` rỗng trước khi commit journal.

## 4. Đề xuất Agent 0

- Đóng nợ **`#4` dạng "hết hạn / đã tyck toàn thân"** trong `agent/SO-NO.md` (`SO-NO.md:91`): căn cứ
  §1 — `let y: int = "sai"`, `doi("sai")` và `1 + "sai"` trong thân method `impl` cho `check 1` /
  `run 2` / `VM 2` với `VS0412`/`VS0414` byte-bằng, đối chứng đúng kiểu `0/0/0` in `3`, ổn định ×2
  binary; §2 — `kiem_impl_than` có từ `240c2a0b` (VD-262, 21/11) kèm nhóm test `vd262_method` đã xanh
  trong gate. Gợi ý dòng sổ: *“đóng ở ST-332a — hết hạn: thân `impl` đã tyck toàn thân từ VD-262;
  `let`/gọi hàm/biểu thức sai kiểu trong method bị `VS0412`/`VS0414`, check 1 / run 2 / VM 2 byte-bằng,
  đối chứng 0/0/0”*.
- **Không** tuyên bố gì về các nợ `impl`/trait khác (`#5`/`#6`, receiver `self` định kiểu đầy đủ) hay
  chỉnh `SO-NO.md`/`DECISIONS.md` — Builder **không** tự sửa sổ nợ/DECISIONS (VD-279). Không mở nợ mới
  từ lát này. Không merge/push, không tag phát hành; VD-289 tiếp diễn, `ST-309` vẫn `BLOCKED`.
