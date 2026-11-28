<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-331b — repro-first `#76`: allowlist `cap[Proc]` — **đã canonical (ST-123), không tái lập**

- **Nhánh** `plan/st331b`, worktree `/home/ps/viswt/st331b`, HEAD `0361234f`
  (`[ST-00] VD-322: chot Song 19 ...`); nền theo lệnh giao việc `main` `975ecdad`. **Không** đụng repo
  chính, **không** merge/push, **không** sửa `agent/SO-NO.md` (VD-279 — trạng thái nợ thuộc Agent 0),
  **0 dòng mã sản phẩm**, **0 tệp test mới** (R8 giữ **39/40**: đếm
  `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = 39).
- **Môi trường**: toolchain ghim **1.100.0** (`rust-toolchain.toml`, `cargo 1.100.0 (3acc79c0c)`),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st331b-tmp` (đĩa,
  không tmpfs). Đĩa đầu **24 G**, cuối **18 G** (> ngưỡng dừng 5 G).
- **Binary repro** dựng **trong worktree**: `cargo build --bin vis --bin test-child`, `EXIT_BUILD=0`
  (`/home/ps/vislogs/st331b-build.log`, sha256
  `77ace8b3be4c89d7a0c51520435a7fc5545335b950bf9181dda8aa1e0c16e2ca`). `target/debug/vis` sha256
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`; bản sao giả `echo` (từ
  `target/debug/test-child`) sha256 `480e6999e6c82521e29f5978551c6852d655f361a12b6f54d18108548987839b`.
- Lần chạy đầu gõ nhầm đường dẫn tương đối sau `cd` vào thư mục tạm ⇒ `EXIT=127` (không phải kết quả
  repro); đã chạy lại với đường dẫn tuyệt đối, log cuối ghi rõ `REASON=...` ở đầu.

## 1. Repro tối thiểu (`/home/ps/vislogs/st331b-repro-76.log`, sha256
`0c61257d364671482ade24fd8e6ee37eeb8a5cce5470e787556a072344b6b602`)

Grant: `--grant p=echo` (không có `/` ⇒ phân giải qua `PATH` **một lần lúc khởi động** thành
`/usr/lib/cargo/bin/coreutils/echo`, tức `/usr/bin/echo` đã canonicalize). Mọi ca ghi
stdout/stderr/exit + sha binary; chạy **cả interp lẫn `--vm --no-cache`**, so byte.

| Ca | Lệnh trong `.vish` | interp | VM | Kết luận |
|---|---|---|---|---|
| **A** (tấn công) | `/home/ps/vislogs/st331b-repro-work/bin/echo echo COPIED_BINARY_SHOULD_BE_BLOCKED` — bản sao `test-child` **cùng basename `echo`, đường dẫn khác** | **exit 2**, stdout rỗng, stderr `error VS0604: [quyền] lệnh \`…/bin/echo\` không nằm trong allowlist của \`cap[Proc]\` (đã cấp: /usr/lib/cargo/bin/coreutils/echo)` | **byte y hệt** | **Bị chặn đúng** — basename không còn được dùng để khớp |
| **B** (đối chứng xanh) | `echo ALLOWED_BY_CANON` | exit **0**, stdout `ALLOWED_BY_CANON\n` (17 B) | byte y hệt | canonical khớp ⇒ chạy, không làm hỏng ca hợp lệ |
| **C** (đối số) | `echo ARGS_NOT_LIMITED TU-DO-1 TU-DO-2` | exit **0**, stdout `ARGS_NOT_LIMITED TU-DO-1 TU-DO-2\n` (33 B) | byte y hệt | đối số **không** bị allowlist giới hạn — đúng thiết kế đã chốt (§2) |
| **D** (dạng `:`) | grant `p=/usr/bin/echo:/usr/bin/true` + `echo ALLOWED_BY_CANON` | exit **2**, stderr `vis run: \`--grant p=/usr/bin/echo:/usr/bin/true\`: không phân giải được \`/usr/bin/echo:/usr/bin/true\`: No such file or directory (os error 2)` | — | từ chối rõ ràng, không im lặng nhận — đúng thiết kế đã chốt (§2) |

**Kết luận repro**: **không tái lập** vế bảo mật của `#76`. Với hai đường cùng basename `echo`,
binary ngoài allowlist bị chặn ở **`VS0604` / exit 2 / stdout rỗng** ở **cả hai engine**; không có
lệch interp↔VM, không rò thực thi. Hai vế còn lại của `#76` (không giới hạn đối số, không hỗ trợ
`:`) là **hành vi đã được A0 chốt** tại `ST-97`/`VD-112`, không phải lệch mới ⇒ **không HOLD**, không
cần quyết định bảo mật mới cho lát này.

## 2. Vì sao không phải gap mới (đọc mã, không sửa)

- `crates/vis-host-native/src/quyen/mod.rs:227-243` — mỗi giá trị `--grant` của cap `Proc` được
  `phan_giai_lenh(v, goc)` **một lần lúc khởi động** thành đường dẫn tuyệt đối đã canonicalize;
  `allow_proc` chứa **đường dẫn đó**, không chứa basename.
- `crates/vis-host-native/src/quyen/path.rs:36-113` — `phan_giai_lenh`: giá trị có `/` ⇒ join `goc`
  rồi `canonicalize`; giá trị không có `/` ⇒ dò `PATH` (chỉ nhận tệp có bit thực thi) rồi
  `canonicalize`; `chuan_lenh` dùng **cùng luật** cho lệnh sắp chạy.
- `crates/vis-host-native/src/ngoai.rs:72-119` — `Runner::chay_raw`: bỏ qua basename, so
  `d.as_path() == Path::new(g)` trên **mọi** phần tử allowlist (hai phía đều canonical); không khớp
  ⇒ `VS0604` exit 2 **trước khi spawn**; nếu khớp thì `Command::new(p)` exec đúng đường đã kiểm
  (ST-314a, loại TOCTOU đổi `PATH`/symlink giữa kiểm và chạy).
- Quyết định gốc: **`VD-130(c)`/`ST-123`** (`agent/DECISIONS.md:938`) — *"`--grant` cho Proc so
  khớp ĐƯỜNG DẪN TUYỆT ĐỐI ĐÃ CANONICALIZE, không so basename"*; **`VD-291`/`ST-314a`** chốt phân
  giải PATH một lần. Vế "khớp basename" của `#76` (viết tại `R16` `2026-11-14`, `SO-NO.md:163`)
  đã **hết hạn** trước lát này. Test hiện hữu `crates/vis-host-native/tests/security_it/grant_proc_canon.rs`
  (ca `sao_chep_trung_ten_bi_chan`, `symlink_canonicalize_hai_phia`, `grant_ten_tran_phan_giai_path`)
  đã khoá luật đó; không cần thêm test.
- **`ST-97`/`VD-112`** (`agent/QUEUE.md:1782-1786`, `agent/DECISIONS.md:857-860`) đã A0-duyệt:
  dạng chọn là **lặp `--grant p=<lệnh>`** — *"không dùng `:` vì lệnh có thể chứa `:`"*; allowlist
  áp cho **tên chương trình**, **không** cho đối số; không grant ⇒ không giới hạn (tương thích).
  Ca C/D chỉ xác nhận hành vi đã chốt; đổi chúng là đổi thiết kế ⇒ cần VD mới, **ngoài phạm vi**
  repro-first này ⇒ **không sửa**.

## 3. Cổng (`/home/ps/vislogs/st331b-gate-fast.log`, sha256
`7700110d0a7b099267b0176ee2ae9a693c0d1726e148c0a3da20d72e1820e013`)

`./vis-dev gate --fast` **PASS exit 0**: `--- fmt: OK`, `--- clippy: OK`, `--- luật R1..R10: OK`,
DAG 23 crate / 5 tầng + self-test OK, `report-check: PASS (37 báo cáo, 420 hàng QUEUE)`,
`vis-dev check: PASS`, build + doc-examples + readme-examples OK, `--- L0 test: OK`.
Tổng `test result: ok` = **3960 passed / 5 ignored** (= **3955** test L0 với **4 skip** + 5 doc-test,
1 doc-test ignored) — khớp mốc 3955/4 skip của Sóng 19. `EXIT_GATE=0`.
Clippy **đã nằm trong gate** (`--- clippy: OK`) nên không chạy riêng. **Không** chạy `vis-diff`: lát
không đổi dòng mã nào ở compiler/runtime/VM (VD-289); repro đã so trực tiếp interp ≡ VM byte-equal
ở §1. `git status` sạch trước khi commit; R8 **39/40**.

## 4. Đề xuất Agent 0

- Đóng nợ **`#76`** (`agent/SO-NO.md:163`, `mở → đóng`) dạng **"hết hạn / đúng thiết kế"**: vế
  *khớp basename* đã bị `ST-123`/`VD-130(c)` thay bằng canonical absolute, chứng minh bằng ca A
  (`VS0604`, exit 2, stdout rỗng, interp ≡ VM); vế *không giới hạn đối số* và *không hỗ trợ `:`*
  là thiết kế A0-chốt tại `ST-97`/`VD-112` (ca C/D), không phải lỗi cần vá.
- **Không** mở nợ mới, **không** HOLD, **không** sửa mã/product test, **không** merge/push/tag,
  **không** tuyên bố phát hành; VD-289 tiếp diễn. Lát này chỉ phủ `#76`.
