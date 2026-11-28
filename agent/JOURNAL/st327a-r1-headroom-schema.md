<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-327a — R1 headroom: tách `stdlib/sqlite/schema.rs` sang `schema/` submodule

- **Ngày**: 2026-11-28 · **Vai**: Builder (Agent 2) · **Nhánh**: `plan/st327a`
- **Worktree**: `/home/ps/viswt/st327a` — **không** chạm repo chính, **không** merge/push.
- **Nền**: worktree gốc ở `741a2935` (`[ST-00] VD-314: chốt Song 15 …`); `main` hiện ở
  `52579a63` chỉ thêm **1 commit QUEUE doc** (`[ST-00] QUEUE: them 4 hang ST-327a..d (VD-315)`)
  lên chính `741a2935` — không có mã sản phẩm nào bị bỏ lỡ (đã kiểm `git merge-base main HEAD`).
- **Nguồn**: `agent/QUEUE.md` hàng ST-327a (VD-315) — R1 headroom `schema.rs` 853 → < 800.
- **Trạng thái**: mã + 6 cổng **PASS**; chờ Gatekeeper (Agent 1) audit.

## 0. TL;DR

Move **nguyên văn** 4 module con (`sqliteidxexists`, `sqlitejournal`, `sqlitepk`, `sqliteschema`)
từ `schema.rs` sang 4 tệp `stdlib/sqlite/schema/<tên>.rs`; `schema.rs` thành **barrel** với 4 dòng
`#[path = "schema/<tên>.rs"] pub(crate) mod <tên>;`. **Giữ nguyên cây module** (không thêm cấp
`conn_impl::tls` như ST-326a) ⇒ **0 hiệu chỉnh tầm nhìn**, 0 API đổi, 0 unsafe, 0 opcode/VBC1/
cache/API_STD 167 đổi, 0 binary test cấp 1 mới.

| Tệp | Trước | Sau |
|---|---:|---:|
| `stdlib/sqlite/schema.rs` | 853 | **16** (< 800) |
| `schema/sqliteidxexists.rs` | — | 258 |
| `schema/sqlitejournal.rs` | — | 244 |
| `schema/sqlitepk.rs` | — | 97 |
| `schema/sqliteschema.rs` | — | 241 |

## 1. Churn trước (điều kiện dừng bước 1)

```
git log --since='2026-08-30' --oneline -- crates/vis-runtime/src/stdlib/sqlite/schema.rs | wc -l  → 2
```

| Chỉ số | Giá trị | Ngưỡng | Kết luận |
|---|---:|---:|---|
| Churn 90 ngày | **2** (`fcecb5e6` ST-317a, `c04fee99` ST-313b) | > 15 ⇒ DỪNG | **2 ≤ 15 → tiếp tục** |
| Disk lúc vào việc | 26 G | < 5 G ⇒ DỪNG | OK |
| R8 trước/sau | **39 / 40** | > 40 ⇒ DỪNG | OK, 0 `.rs` cấp 1 mới |

Khác `ST-325b` (churn 23 ⇒ DỪNG): đây là vùng ổn định, không xung đột merge với nhánh đang mở.

## 2. Move nguyên văn & hiệu chỉnh cơ học duy nhất

Script tách/dựng lại tại `/home/ps/vislogs/st327a-{split,verify,verify-tokens,token-diff}.py`,
bản gốc lưu tại `/home/ps/vislogs/st327a-schema.rs.before`
(`sha256 f900dd645658d48e0ff0d6cc3c56a96fd402c6c1eecc617bc76771c820d576dc`, 853 dòng).

1. **Trước fmt**: dựng lại `schema.rs` từ 4 tệp con (đóng gói `pub(crate) mod … {}` + indent 4)
   → **BYTE-IDENTICAL** với bản gốc (853/853 dòng).
2. **Sau `cargo fmt --all`**: do dedent 4space, rustfmt gộp lại một vài dòng. Token-diff (bỏ comment
   + whitespace) cho thấy 2 tệp có khác biệt **duy nhất**: 3 nhánh `match` được rustfmt gói trong
   `{ … }` và bỏ dấu phẩy đuôi (`sqlitejournal` 1 nhánh, `sqliteschema` 2 nhánh) — **tương đương
   ngữ nghĩa**, không đổi token nào khác. `sqliteidxexists`/`sqlitepk`: **TOKEN-IDENTICAL**.
3. **R3**: thêm dòng `// SPDX-License-Identifier: MIT OR Apache-2.0` đầu mỗi tệp con (lần gate đầu
   FAIL đúng 4 dòng R3, đã vá rồi gate xanh). Đây là comment, không đổi token.

`pub(crate) use sqlite::schema::{sqliteidxexists, sqlitejournal, sqlitepk, sqliteschema};` trong
`stdlib.rs:40` và 5 đường gọi trong `dispatch/sqlite.rs` **giữ nguyên nguyên văn** — module vẫn là
con trực tiếp của `schema`, nên `pub fn chay` vẫn có vùng nhìn thấy như cũ.

## 3. Cổng (mọi lệnh trong worktree)

`PATH=/home/ps/scripture/bin:/home/ps/.cargo/bin:$PATH` (wrapper khoá target + shim rustup),
`TMPDIR=/home/ps/vislogs/st327a-tmp` (đĩa nvme, không tmpfs), `CARGO_BUILD_JOBS=2`,
`CARGO_PROFILE_DEV_DEBUG=0`, toolchain `cargo 1.100.0 (3acc79c0c 2026-11-05)`, **không clean**.
Log `/home/ps/vislogs/st327a-*.log`, sha256 (16 đầu).

| Lệnh | Kết quả | Log · sha256 |
|---|---|---|
| `cargo fmt --all -- --check` | **rc 0** (sau 1 lần `cargo fmt --all`) | `fmt.log` · `2819e38b20d0705ede` |
| `cargo test -p vis-runtime -p vis-cli` | **rc 0 — 2113 ca, 0 failed** | `test.log` · `e6ca2b5faca257c3c` |
| `./vis-dev gate --fast` | **PASS — 3955/3955, 4 skipped**; R1..R10 OK, clippy OK | `gate-fast.log` · `390c07c2536c6b99c` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **rc 0 — `lech=0`**, 7/7 ca, 94425 chạy, 140.2 s | `diff.log` · `74c0250ab54c7c85` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **rc 0, 0 warning** | `clippy.log` · `058686ee49f009ff` |
| `cargo test -p vis-conformance --test lib_api_it api_std_khop_code` | **1/1 PASS** | `api-std.log` · `8a408b6a409ee84a` |

Ghi chú flake: lần chạy `cargo test` đầu tiên fail ca
`vd260_semantics3::if_let_some_van_chay_hai_engine` do tệp tạm trong `TMPDIR` biến mất
(`No such file or directory`, race transient); chạy lại ca đơn (`test-retry.log`) **PASS**, chạy lại
toàn bộ **PASS 2113/2113**. Không liên quan tới thay đổi mã (chỉ move module stdlib sqlite).

Disk cuối **17 G** > 5 G (cargo build tiêu ~9 G từ 26 G). R1 cứng ≤ 1500: 0 vi phạm; tệp lớn nhất
vẫn `vm_frame.rs` 958. R8 **39/40**, riêng `vis-cli/tests` **8/15** — không tệp `.rs` cấp 1 mới.

## 4. Phạm vi / luật

- `git status`: chỉ `schema.rs` (sửa) + 4 tệp mới trong `schema/` + journal này.
- Không đụng `agent/QUEUE.md`/`STATE.md`/`DECISIONS.md`/`ROADMAP.md` (việc của Agent 0).
- Không merge/push, không đụng repo chính `/home/ps/ViScript`. VD-289 tiếp diễn (không soak/fuzz
  8h/3× full gate).

## 5. Commit

`[ST-327a] R1 headroom: tach schema.rs` — 1 tệp sửa + 4 tệp con mới + journal này.

## 6. Đề xuất cho Agent 0 / Gatekeeper

Chấp nhận move thuần tuý này (tương tự `ST-322a`/`ST-323a`/`ST-324c`/`ST-326a`), audit bản gốc
đối chiếu byte trước fmt + 3 nhánh match được rustfmt gói, rồi chốt `[ST-00]` docs-only riêng
(VD-279). Không tag, không merge khi chưa có audit.
