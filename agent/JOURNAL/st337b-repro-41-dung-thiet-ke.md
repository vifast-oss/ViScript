<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-337b — repro-first `#41`: runner `test` biến đổi văn bản — **đúng thiết kế / hết hạn, không tái lập lỗi**

- **Nhánh** `plan/st337b`, worktree `/home/ps/viswt/st337b`, HEAD
  `e5411058ebd1cae939dfd0b1ba0f03b368768fe3` (`[ST-00] VD-334: chot Song 25 (dong #32, so 49/146) + VD-335 mo Song 26`).
  Nền theo lệnh: `main` `bdcb97df830ecbc12c17a6c11b66e6d9d6d7ad78`
  (`[ST-00] QUEUE: them 4 hang ST-337a..d (VD-335)`); `merge-base(HEAD, main) = HEAD`
  ⇒ worktree đứng ở **cha** của mốc nền đó (cùng mẫu với các lát repro-first trước).
  **Không** đụng repo chính, **không** merge/push/tag, **không** sửa `agent/SO-NO.md` /
  `agent/DECISIONS.md` / `agent/QUEUE.md` / SPEC (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận 2 case âm “bị bắt”), `git status --porcelain` và
  `git diff --stat` rỗng trước khi commit.
- **Môi trường**: `PATH=$HOME/.cargo/bin:$PATH` + `RUSTUP_TOOLCHAIN=1.100.0` ⇒ `rustc 1.100.0
  (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` (`/usr/bin/cargo` là 1.93.1 nên **không** dùng);
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st337b`
  (đĩa, riêng — `/tmp` là tmpfs chỉ 5,1 G). Đĩa đầu **19 G** → cuối **13 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`),
  `BUILD_EXIT=0` (`/home/ps/vislogs/st337b-build.log`), sha256 binary lúc repro
  `decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`. Sau `gate --fast`
  (vis-dev build lại cùng nguồn) binary có sha256
  `02d1feec165b85c4ab49c98bae9469b00fdcecfdf0b6efd90576d81e169f14d7`; chạy lại **toàn bộ 4 ca**
  trên binary đó cho **kết quả y hệt** (§3).

## 1. Ca tối thiểu (nằm **ngoài repo** tại `/home/ps/vislogs/tmp-st337b/repro41/`)

Script nguồn: `/home/ps/vislogs/st337b-repro-41.sh` (bản chạy lại sau gate:
`st337b-repro-postgate.sh`). Mọi ca chạy bằng `$PWD` = thư mục chứa fixture, lệnh `vis test <tệp>`.

| Ca | Nguồn `.vis` | Exit | stdout / stderr |
|---|---|---|---|
| A `a_transform.vis` | `print("CAP-TEP")` + `test fn t1()` + `test fn t2()` (mỗi thân `assert`) | **0** | `TAP version 13` / `1..2` / `ok 1 - t1` / `ok 2 - t2`; stderr rỗng |
| B `b_captep.vis` | `assert(false)` **cấp tệp** + 2 `test fn` (`assert(true)`) | **0** | `1..2` / `ok 1 - t_captep_a` / `ok 2 - t_captep_b` — **lệnh cấp tệp không chạy lại** (xem probe dưới) |
| C `c_async_body.vis` | `test fn t_async_body():` có `async fn f()` **trong thân** + `assert(await f() == 1)` | **1** | `1..1` / `not ok 1 - ` / `# :5:1: VS0201 mong biểu thức, thật \`async\` (KW)` |
| D `d_all.vis` | `print` cấp tệp + `test fn t_ok` + `test fn t_async` (async trong thân) | **1** | `1..1` / `not ok 1 - ` / cùng `VS0201` ở dòng 5 (parse hỏng ⇒ `ds_test` trả rỗng ⇒ cả tệp là 1 ca fixture) |

**Probe giải thích ca B** (chạy `vis run` trực tiếp; ghi trong cùng log repro):

| Probe | Nguồn | Kết quả |
|---|---|---|
| q1 | `assert(false)` + `fn main(): assert(true)` | exit **0**, stderr rỗng — lệnh cấp tệp bị **bỏ qua** khi có `fn main` |
| q2 | `print("TOP")` + `fn main(): print("MAIN")` | stdout chỉ `MAIN` — `TOP` bị bỏ |
| q3 | `print("TOP")` + `test fn t(): print("BODY")` (không `fn main`) | stdout `TOP` — lệnh cấp tệp chạy khi **không** có `fn main` |
| đối chứng | `assert(false)` đơn lẻ / `print("X"); assert(false)` | `VS0501: assert thất bại`, exit **101** — lệnh cấp tệp vẫn chạy bình thường ở chế độ script |

Log đầy đủ stdout/stderr/exit + sha binary:
- `/home/ps/vislogs/st337b-repro-41.log` — sha256
  `a11c021f9cc0425a7fbea6239fdd2dc368f1fe7f246773feaf138c5b6670dc36` (binary `decd…341c9e`).
- `/home/ps/vislogs/st337b-repro-postgate.log` — sha256
  `289b1be9f53c1bb682d92d743bbfab8673baa62fafcb549c9db7a9e0742571bb` (binary sau gate `02d1…f14d7`).

**Kết luận repro — không tái lập lỗi** (không có lệch để vá):
1. `test fn` → bản sao tạm đổi `fn main` **đúng thiết kế** (A: 1 tệp ⇒ 2 dòng TAP):
   `crates/vis-cli/src/vistest.rs:163-171` (`thanh_main` thay span `test fn <tên>` bằng `fn main`,
   normalize CRLF→LF) và `crates/vis-cli/src/vistest/run.rs:313-345` (mỗi `test fn` một ca, gọi
   `thanh_main`); `ca.rs:54-89` ghi bản sao vào `vis-test-{pid}-{đơn_vị}/t.vis` rồi chạy `vis run`,
   stdout bị bỏ, exit/stderr quyết `ok`/`not ok`. Đây là cơ chế ST-79 (VD-108) có từ đầu, không phải gap.
2. “Câu lệnh cấp tệp chạy lại cho mỗi test” **đã hết hạn / stale** (B + probe q1/q2/q3): bản sao sau
   `thanh_main` có `fn main` ⇒ phần khai báo/câu lệnh cấp tệp bị bỏ, chỉ thân `fn main` chạy. Khi
   **không** có `fn main` (q3) lệnh cấp tệp vẫn chạy — nên đây là hệ quả của việc chuyển sang
   `fn main`, không phải runner chạy lặp văn bản cấp tệp như dòng nợ mô tả. Không ai bị chạy lại;
   không có tác dụng phụ lặp để sửa.
3. `async fn` **trong thân** `test` **không hỗ trợ — đúng thiết kế/tài liệu** (C/D: `VS0201`):
   `crates/vis-cli/tests/cli_it/vistest_async.rs:6-7` ghi rõ “`async fn` **trong** thân `test` là
   **không** hỗ trợ (thân test là chuỗi câu lệnh, không phải vùng item) — dùng `async fn` **cấp tệp**,
   đúng nợ đã ghi ở R11 §5”. Các ca async hợp lệ trong cùng tệp (`AWAIT`/`TASK`/`HON`, dòng 54-63)
  đều dùng `async fn` cấp tệp và xanh; `vistest_async.rs:66-154` khoá hành vi đó. Tên TAP rỗng ở C/D là
   hệ quả parse hỏng trước khi `ds_test` (`vistest.rs:141-160`) trích được tên ⇒ cả tệp là 1 ca fixture,
   không phải lỗi riêng.

⇒ Theo lệnh: **không sửa mã**, không mở lane runner, không tạo test, không cấp số nợ mới,
không HOLD (blast radius = 0). VD-289 tiếp diễn; **không** tự đổi runner.

## 2. Giải thích ngắn (đọc mã, **không sửa**)

- `vistest.rs:141-160` `ds_test` — parse `Mode::Script`, lấy CST `TestDecl`, trích tên + 2 span.
  Parse hỏng ⇒ `Vec` rỗng ⇒ `run.rs:326-337` coi cả tệp là fixture 1 ca (giải thích `not ok 1 - `).
- `vistest.rs:163-172` `thanh_main` — cắt `norm[..test_span.start]` + `"fn main"` + `norm[name_span.end..]`.
- `run.rs:322-345` — vòng lọc ca (`--filter`, VD-267) rồi `ca.push((p, Some((ten, src))))` cho mỗi test;
  `run.rs:348-362` xáo/shard; `run.rs:407-411` `chay_tuan_tu`/`chay_song_song`.
- `ca.rs:45-90` `chay_mot_lan` — ghi tệp tạm, `vis run [--vm --no-cache] [--strict-caps]`; `code==0`
  ⇒ ok; ngược lại `chan_doan(&stderr)` ⇒ `not ok` + dòng `# <ten>:<dòng>:<cột>: <mã> <msg>`.
- `agent/SO-NO.md:128` vẫn ghi `#41 … | R12 §5 | mở` ⇒ **stale** ở mệnh đề (2); (1) và (3) là thiết
  kế có chủ đích từ ST-79/VD-108 và R11 §5. Không có VD nào trong `agent/DECISIONS.md` thay đổi
  thiết kế này (`grep 'ST-79\|VD-108'` chỉ trả VD-108 mô tả vòng 12: `vis test` chạy khối `test`
  có `async`/`await`/`chan` — tức `async fn` **cấp tệp**).

## 3. Cổng xác nhận (log `/home/ps/vislogs/st337b-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0` | `/home/ps/vislogs/st337b-build.log` |
| Repro 4 ca × stdout/stderr/exit + sha binary | A `1..2` ok/ok; B `1..2` ok/ok; C/D `VS0201` exit 1; probe q1/q2/q3 | `a11c021f9cc0425a7fbea6239fdd2dc368f1fe7f246773feaf138c5b6670dc36` |
| `./vis-dev gate --fast` — **lần 1** | `GATE_EXIT=1`: flake `repl_term::format_la_la_loi_dung_exit_2` panic `ghi stdin: BrokenPipe` (`crates/vis-cli/tests/cli_it/repl_term.rs:22`); dừng ở 423/3956 | `699dc7915288b11a87549397debcc8e5bee0a497afab6cccb40a83c9925bc90e` (`st337b-gate-fast-attempt1.log`) |
| `./vis-dev gate --fast` — **lần 2** (cùng env) | **PASS exit 0** — `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG 5 tầng: OK`, `DAG self-test: OK`, `toolchain: OK`, `self-test case âm: OK` (2 case R8 “bị bắt”), `build: OK`, `doc-examples: OK`, `readme-examples: OK`, nextest **3956 passed / 4 skipped**, doc-tests OK | `44a2518f1223137c5bc41327619937ca84f489da5a3a171f5e06f90a28ec0305` |
| Repro lặp trên binary sau gate | **y hệt 4/4** (diff các dòng `EXIT=`/`--- CMD`/`  \|` rỗng) | `289b1be9f53c1bb682d92d743bbfab8673baa62fafcb549c9db7a9e0742571bb` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **KHÔNG chạy** — 0 đổi mã; `lech` = N/A (VD-289) | — |

Clippy **nằm trong** `gate --fast` (`--- clippy: OK`) — không chạy riêng. Không soak/fuzz/clippy riêng
(VD-289 chế độ Phát triển Kiến trúc). `git status --porcelain` / `git diff --stat` rỗng trước khi
commit journal. Flake `BrokenPipe` ở lần 1 là transient (test ghi stdin vào child rồi `wait`; child
đóng ống sớm); không đổi mã, không mở nợ từ flake này — lần 2 xanh Same-Env, ghi lại để minh bạch.

## 4. Đề xuất Agent 0 (không tự áp)

Đóng nợ **`#41` dạng “đúng thiết kế / hết hạn”** trong `agent/SO-NO.md:128`
(`| 41 | Runner \`test\` biến đổi văn bản (ST-79) … | R12 §5 | mở |`). Căn cứ:
- (1) `test fn` → bản sao `fn main` là thiết kế ST-79/VD-108 (`vistest.rs:163`, `run.rs:313`,
  `ca.rs:54`) — A cho `1..2` từ 1 tệp.
- (2) lệnh cấp tệp **không** chạy lại cho mỗi test: bản sao có `fn main` nên lệnh cấp tệp bị bỏ
  (B ok 2/2 dù có `assert(false)` cấp tệp; q1 exit 0, q2 chỉ in `MAIN`; q3 không `fn main` ⇒ `TOP`
  vẫn in) — mệnh đề đã hết hạn, không còn triệu chứng để sửa.
- (3) `async fn` trong thân `test` vẫn `VS0201` đúng tài liệu `vistest_async.rs:6-7`/R11 §5; dùng
  `async fn` cấp tệp (các ca `vistest_async.rs:66-154` xanh).

Gợi ý dòng sổ: *“đóng ở ST-337b (`VD-…`): đúng thiết kế/hết hạn — `test fn`→`fn main` (bản sao tạm,
mỗi test 1 ca TAP) là cơ chế ST-79/VD-108; lệnh cấp tệp bị bỏ khi có `fn main` nên không còn chạy
lại cho mỗi test (đã hết hạn); `async fn` trong thân `test` vẫn `VS0201`, đúng R11 §5 (dùng
`async fn` cấp tệp); journal + gate 3956/3956, 4 skip, 0 đổi mã, R8 39/40”*.

**Lưu ý trung thực cho A0**: không tuyên bố runner đã được “sửa” hay async trong thân test đã được
hỗ trợ; lát này chỉ chứng minh trạng thái hiện tại khớp thiết kế/đã hết hạn. Builder **không** sửa
`SO-NO.md`/`DECISIONS.md`/`QUEUE.md` (VD-279), không mở nợ mới, không merge/push, không tag phát
hành; `ST-309` vẫn `BLOCKED`.
