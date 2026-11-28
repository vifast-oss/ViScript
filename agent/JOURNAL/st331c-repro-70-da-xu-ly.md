<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-331c — repro-first `#70`: `pass` nhận diện theo tên (ST-93b) — **đúng thiết kế / đã xử lý, không tái lập lỗi**

- **Nhánh** `plan/st331c`, worktree `/home/ps/viswt/st331c`, HEAD `0361234f`
  (`[ST-00] VD-322: chot Song 19 (dong #7/#46/#63, so 60/136) + VD-323 mo Song 20`); nền theo
  lệnh giao việc: `main` `975ecdad` (`[ST-00] QUEUE: them 4 hang ST-331a..d (VD-323)`), hậu duệ
  trực tiếp của HEAD này (**không** rebase). **Không** đụng repo chính, **không** merge/push,
  **không** sửa `agent/SO-NO.md` (VD-279), **không** đổi dòng mã sản phẩm nào, **không** tạo
  test/không `.rs` cấp 1 mới (R8 giữ **39/40**: 38 `crates/*/tests/*.rs` + 1
  `vis-host-linux/tests/*.rs`). Blast radius = 0 ⇒ **không HOLD**.
- **Lane**: journal + repro. `crates/vis-loader/src/modules/nap.rs`,
  `crates/vis-hir/src/hir/stmt.rs`, `crates/vis-types/src/tyck/expr/phu.rs` chỉ **đọc, không sửa**;
  `crates/vis-cli/tests/cli_it/vish_main.rs` giữ nguyên.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`, khớp
  `rust-toolchain.toml` — `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)`.
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st331c` (đĩa,
  không tmpfs). Đĩa đầu **24 G**, cuối **18 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** bằng `cargo build -p vis-cli --bin vis --bin test-child`,
  `BUILD_EXIT=0` (`/home/ps/vislogs/st331c-build.log`). Binary lúc repro:
  `target/debug/vis` sha256 `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`.
  Sau `gate --fast` binary build lại (cùng nguồn) thành
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`; repro lặp với binary cuối
  cho **kết quả y hệt** (§1 cuối).

## 1. Repro (ca tối thiểu, nằm ngoài repo tại `/home/ps/vislogs/tmp-st331c/repro70/`)

Mọi ca ghi stdout + stderr + exit + sha binary tại
`/home/ps/vislogs/st331c-repro-20261128T2350Z.log` (sha256
`248c1f0c96818dbbb528150913addcb9d1cf082868b6cf8d4fd19a196e7dd806`). Mỗi ca là tệp `.vish`:
`fn main(p: cap[Proc]):` + dòng thân dưới đây + dòng lệnh cấp tệp `echo hello`; chạy cả `vis check`
lẫn `vis run` (interp).

| Ca | Thân `main` | `vis check` | `vis run` (interp) | Kết luận |
|---|---|---|---|---|
| A | `pass;` | exit **1**, TAP `not ok 1`, `# VS0201 2:9 mong xuống dòng sau câu lệnh, thật \`;\`` | exit **2**, `pass_semi.vish:2:9: error VS0201: mong xuống dòng sau câu lệnh, thật \`;\`` | lỗi parser (dấu `;`), **không** phải vế ST-93b; vẫn bị từ chối |
| B | `pass` | exit **0**, TAP `ok 1 - pass_bare.vish` | exit **0**, stdout `hello\n` | **hợp lệ** — marker rỗng đúng thiết kế |
| C | `pass()` | exit **1**, `# VS0201 2:5 trong \`.vish\`, \`fn main\` chỉ dùng để khai \`cap\`; thân \`main\` không được chạy — chuyển câu lệnh ra cấp tệp hoặc dùng \`.vis\`` | exit **2**, cùng thông điệp tại `2:5` | lời gọi = câu lệnh thật ⇒ chặn đúng |
| D | `var pass: int` | exit **1**, `# VS0201 2:18 mong \`=\`, thật \`\n\`` | exit **2**, cùng thông điệp | lỗi parser (thiếu `=`), **không** phải vế ST-93b; vẫn bị từ chối |
| E (đối chứng) | `var pass: int = 1` | exit **1**, `# VS0201 2:5 ... chỉ dùng để khai \`cap\`...` | exit **2**, cùng thông điệp tại `2:5` | khai báo `var` = câu lệnh thật ⇒ chặn đúng |

**Ca biên bổ sung** (`/home/ps/vislogs/st331c-repro-extra.log`, sha256
`84634af35ed78e730e0f5d438a8d9ad2524652d13c9264828a1e06abb682bf0d`) — đúng vào hai cụm từ của
`#70` ("nhận diện theo tên" và "chưa có kiểm khai báo kiểu trong thân"):

| Ca | Kết quả |
|---|---|
| X1 `let pass = 1` cấp tệp + thân `main` chỉ `pass` | `check` exit **0** `ok 1`; `run` exit **0** stdout `hello` — `pass` vẫn là marker rỗng dù tên bị bind ở ngoài; đây là **đặc tả theo tên**, không có thực thi/cạnh tranh gì bị bỏ qua |
| X2 thân `main` có `type Pass:` / `x: int` | `check` exit **1** `# VS0201 2:5 mong biểu thức, thật \`type\` (KW)`; `run` exit **2** cùng thông điệp — "khai báo kiểu trong thân" **không thể viết được**, parser chặn |
| X3 thân `main` có `const pass = 1` | `check` exit **1** `# VS0201 2:5 mong biểu thức, thật \`const\` (KW)`; `run` exit **2** cùng thông điệp |
| X4 thân `main` `pass` rồi `var pass: int = 1` | `check` exit **1** `# VS0201 3:5 ... chỉ dùng để khai \`cap\`...`; `run` exit **2** — khai báo bị bắt **tại dòng khai báo**, không lọt qua marker `pass` ở dòng trước |

**Ổn định**: chạy lại A–E với binary sau gate
(`/home/ps/vislogs/st331c-repro-postgate.log`, sha256
`fbfd907714cae9346ce8985585fac87751582bec4f96442597e881fc95d9d860`) — exit
`check/run` = `1/2, 0/0, 1/2, 1/2, 1/2`, **y hệt** bản đầu, sha binary đổi đúng như ghi ở đầu.
Không treo, không panic; `check` và `run` cùng trỏ đúng `dòng:cột` và cùng mã `VS0201`.

**Kết luận repro**: **không tái lập lỗi**. Mọi câu lệnh thật trong thân `main` (gọi hàm, `var`,
`let`, `assert`, `print`, `const`, `type`) đều bị chặn `VS0201` ở **cả** `check` lẫn `run`; chỉ một
biểu thức trần `pass` được coi là rỗng — đúng thiết kế ST-93b. Không có ca nào chấp nhận nhầm
thân `main` có câu lệnh thật ⇒ **không sửa mã**.

## 2. Giải thích ngắn (đọc mã, không sửa)

- `crates/vis-loader/src/modules/nap.rs:344-381` — trong `Mode::Command`, nạp xong HIR thì tìm
  `HItem::Fn` tên `main`, rồi
  `f.body.iter().find(|st| !matches!(st, HStmt::Expr(HExpr::Var { name, .. }) if name == "pass"))`.
  Câu đầu **không** phải `Expr(Var("pass"))` ⇒ đẩy `VS0201` (`SYNTAX_CODES[0]`) tại span đã chuẩn
  hoá (`vis_syntax::lex::normalize_source` + `vi_tri`, ST-240/#178). Chẩn đoán đi vào `self.diags`
  nên chặn **cùng lúc** hai đường `check` và `run` (C/E, X4). Đây chính là vế "#70 nhận diện theo
  tên" — marker được định nghĩa HOÀN TOÀN bằng tên `pass`, không phải bằng một nhãn ngữ nghĩa
  riêng; nhưng hệ quả quan sát được là đúng thiết kế.
- `crates/vis-hir/src/hir/stmt.rs:14-84` — `HStmt` có `Let`, `Var`, `Assign`, `Expr`, `If`, `For`,
  `While`, `Loop`, `Scope`, `Return`, `Break`, `Continue`, `Match`, `Block`. `var pass: int = 1`
  hạ thành `HStmt::Var { name: "pass", .. }` (không phải `Expr(Var)`) ⇒ bị `find` bắt (E/X4);
  `pass()` hạ thành `HStmt::Expr(Call(..))` ⇒ cũng bị bắt (C). `type`/`const` là **item**, không
  phải câu lệnh, nên trong thân hàm parser báo `mong biểu thức, thật \`type\`/\`const\` (KW)` (X2/X3)
  — "khai báo kiểu trong thân" không tồn tại để cần một phép kiểm riêng.
- `docs/SPEC.md:411` và `docs/ViScript-thiet-ke.md:1649` — đặc tả: "trong `.vish`, `fn main` chỉ
  dùng để khai báo `cap`; thân có câu lệnh thì báo `VS0201` (ST-93b)". Bộ test hiện hữu
  `crates/vis-cli/tests/cli_it/vish_main.rs` khoá đúng hợp đồng này: (a) rỗng/chỉ `pass` + pipeline
  ⇒ hợp lệ, interp ≡ VM byte-equal; (b) `print`, (c) `let`, (e) `assert` ⇒ `VS0201` dòng 2 exit 2,
  không in gì. Repro A–E/X1–X4 mở rộng cùng hợp đồng tới `pass()` và `var pass` — không mở rộng
  ngôn ngữ, không thêm test mới.
- `crates/vis-types/src/tyck/expr/phu.rs:496-521` — `ten_duoc_mien` liệt kê `"pass"` trong tập tên
  được phép giải; chỉ ảnh hưởng resolve tên, **không** tham gia phép kiểm rỗng thân `main` ở trên
  (X1 cho thấy bind ngoài tệp không đổi hành vi marker — đúng "nhận diện theo tên").

Mọi thứ `#70` mô tả đã đúng tại nền này; không có lệch để vá, không có blast radius ⇒ **không cần
lane sửa mã**, không mở nợ mới.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st331c-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (toolchain 1.100.0, jobs=2) | `BUILD_EXIT=0` | `/home/ps/vislogs/st331c-build.log` |
| Repro A–E (stdout/stderr/exit + sha binary) | `1/2, 0/0, 1/2, 1/2, 1/2`; `VS0201` đúng vị trí | `248c1f0c96818dbbb528150913addcb9d1cf082868b6cf8d4fd19a196e7dd806` |
| Repro biên X1–X4 | X1 exit `0/0`; X2/X3 `mong biểu thức, thật type/const (KW)`; X4 `VS0201 3:5` | `84634af35ed78e730e0f5d438a8d9ad2524652d13c9264828a1e06abb682bf0d` |
| Repro với binary sau gate | y hệt A `1/2`, B `0/0`, C `1/2`, D `1/2`, E `1/2` | `fbfd907714cae9346ce8985585fac87751582bec4f96442597e881fc95d9d860` |
| `./vis-dev gate --fast` | **PASS exit 0**, nextest **3955/3955 (4 skipped)**, `--- clippy: OK`, `--- fmt: OK`, luật R1..R10 OK, DAG 5 tầng + self-test OK, toolchain/release/doc-examples OK | `8e63f0c1607dbd6ca805e2179ea234f39931a9efdb08b131bae85f3969efd3c4` |

Clippy đã nằm trong `gate --fast` (`--- clippy: OK`, dòng 86) — không chạy riêng. **Không** chạy
`vis-diff`: lát không đổi dòng mã nào ở compiler/runtime/VM (điều kiện `VIS_DIFF_N=100000` của lệnh
không phát sinh); repro quan sát trực tiếp `check` và `run`, không có lệch engine để đo.
`git status` sạch trước khi commit journal; R8 vẫn **39/40**, 0 tệp `.rs` cấp 1 mới, 0 dòng mã sản
phẩm đổi.

## 4. Đề xuất Agent 0

- Đóng nợ **`#70` dạng "đúng thiết kế / đã xử lý (hết hạn)"** trong `agent/SO-NO.md` (`SO-NO.md:157`):
  căn cứ §1 — `pass` trần là marker rỗng duy nhất được phép (B, exit `0/0`, stdout `hello`);
  `pass()`, `var pass: int = 1` bị chặn `VS0201` ở dòng khai báo ở **cả** `check` lẫn `run`
  (C/E/X4); `type`/`const` trong thân bị parser từ chối (X2/X3); `pass;` / `var pass: int` bị parser
  từ chối (A/D). SPEC §4 (`docs/SPEC.md:411`), thiết kế (`docs/ViScript-thiet-ke.md:1649`) và bộ test
  `cli_it/vish_main.rs` đã khoá hợp đồng này từ ST-93b; vế "nhận diện theo tên" là **cách cài đặt
  đã chốt**, không phải thiếu sót, và không có ca nào lọt qua để sửa.
- Không tuyên bố gì về các nợ R15 §5 khác (`#69` vẫn mở, `#71`/`#72` đã chuyển VS3, …): lát này chỉ
  phủ `#70`. Không merge/push, không tag phát hành; VD-289 tiếp diễn. Không nợ mới từ lát này.
