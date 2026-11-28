<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-341b — Repro-first `#35`: tyck **bắt hết** ca `cap/` sai kiểu ⇒ **không tái lập**, đúng thiết kế

- **Nhánh** `plan/st341b`, worktree `/home/ps/viswt/st341b`, HEAD
  `867639c1015f8d0b0e9b350638caf00283c38b78` (ancestor trực tiếp của nền `main`
  `7cda2d9f` — commit mới của `main` chỉ thêm 4 dòng QUEUE `ST-341a..d`, **docs-only**).
  Cây sạch trước và sau repro/gate (`git status --porcelain` rỗng). **Không** đụng repo
  chính, **không** merge/push/tag, **không** fetch.
- **Lane**: journal này + `/home/ps/vislogs/st341b-repro-35.log`,
  `/home/ps/vislogs/st341b-build.log`, `/home/ps/vislogs/st341b-gate-20261128T172153Z.log`,
  nguồn ca/driver tại `/home/ps/vislogs/st341b-work/` và
  `/home/ps/vislogs/st341b-repro-driver.sh` (**ngoài repo**, R7).
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **0 test mới**;
  **không** đụng `agent/SO-NO.md` (giữ `#35` nguyên trạng `mở` cho A0 đóng),
  **không** cập nhật QUEUE/DECISIONS/SPEC (VD-279/VD-289), **không** diff `vis-diff`
  (0 đổi mã ⇒ `lech` = N/A), **không** soak/fuzz/gate lặp.

## 1. Repro (binary debug dựng trong worktree)

Build `cargo build -p vis-cli --bin vis -j2 --offline` → `BUILD_EXIT=0`
(2026-11-28T17:19:36Z→17:20:08Z, 32,09 s; `/home/ps/vislogs/st341b-build.log`).
Binary `/home/ps/viswt/st341b/target/debug/vis`, sha256
**`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`** — trùng binary
ST-339a/ST-340a/ST-340b ⇒ nguồn không đổi từ đó đến nay (chỉ docs commits). Build lại cùng
lệnh sau cổng cho cùng sha (`/home/ps/vislogs/st341b-rebuild-check.log`). Lưu ý:
`vis-dev gate --fast` build lại `target/debug/vis` với unify feature của workspace nên sha
tại **sau cổng** là `02d1feec…`; repro chạy **trước cổng** với binary `decdc567…` như đã ghi
trong log — không ảnh hưởng kết luận (0 đổi mã nguồn).

Môi trường: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`,
`cargo 1.100.0 (3acc79c0c)`); `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
`TMPDIR=/home/ps/vislogs/st341b-tmp` (build/repro) và `st341b-tmp-gate` (cổng) — **đĩa**,
không tmpfs. Đĩa đầu **15 G → cuối 8,9 G** (> ngưỡng dừng 5 G; không dừng).

Mỗi chạy ghi stdout + stderr + exit + sha binary/nguồn:
`/home/ps/vislogs/st341b-repro-35.log` (sha256
**`5c54b070702a075d2c00d63e2283f49a0364790a5a6985a4bbf3eb017537ce96`**,
245 dòng, 24 ca = 8 nguồn × 3 lệnh).

| Ca (nguồn trong `st341b-work/`) | `check` | `run` | `run --vm --no-cache` | Kết quả |
|---|---|---|---|---|
| `c0-control.vis` — `cap[Dir] @ p"./x" (write)` trên hàm **không** `main`, đúng cú pháp (y hệt fixture `test/sem/cap/cap-dir-write.vis`) | **0** `ok 1` | **0** `0` | **0** `0` | Đối chứng xanh: khai đúng được chấp nhận |
| `c1-at-capdir-str.vis` — `cap[Dir] @ "x"` (literal `str` thay vì `path`) | **1** `VS0412 2:6` | **2** `VS0412 2:6` | **2** `VS0412 2:6` | **tyck bắt** — “`@` với `cap[Dir]`/`cap[File]` cần literal đường dẫn `p"…"`” |
| `c2-at-capnet-path.vis` — `cap[Net] @ p"./x"` (literal `path` thay vì `str`) | **1** `VS0412 2:6` | **2** `VS0412 2:6` | **2** `VS0412 2:6` | **tyck bắt** — “`@` với `cap[Net]` cần literal host `"…"`” |
| `c3-at-capproc-str.vis` — `cap[Proc] @ "ls"` (`@` trên `Proc`) | **1** `VS0412 2:6` | **2** `VS0412 2:6` | **2** `VS0412 2:6` | **tyck bắt** — “`@` chỉ hợp lệ trên `cap[Dir]`/`cap[File]` (đường dẫn) hoặc `cap[Net]` (host)” |
| `c4-at-bien-local.vis` — `cap[Dir] @ x`, `x` là biến-local (không phải tham số `main`) | **1** `VS0201 2:20` | **2** `VS0201 2:20` | **2** `VS0201 2:20` | **parser bắt** — “`@` phải theo sau là literal đường dẫn” ⇒ không có đường dùng biến-local làm cap |
| `c5-int-local-vao-capdir.vis` — `let x: int = 1` rồi `doi(x)` với `doi(c: cap[Dir])` | **1** `VS0412 7:15` | **2** `VS0412 7:15` | **2** `VS0412 7:15` | **tyck bắt** — “đối số: cần `cap[Dir]`, được `int`” |
| `c6-default-path-vao-capdir.vis` — `c: cap[Dir] = p"./x"` (default thay vì tham số `main`) | **1** `VS0412 2:22` | **2** `VS0412 2:22` | **2** `VS0412 2:22` | **tyck bắt** — “giá trị mặc định: cần `cap[Dir]`, được `path`” |
| `c7-main-param-flow.vis` — `main(d: cap[Dir] @ p".")` truyền `d` cho `doi(c: cap[Dir])` | **0** `ok 1` | **0** `1` | **0** `1` | Đối chứng dòng chảy: cap **có thật chỉ từ tham số `main`**, rồi truyền xuống hàm khác; interp ≡ VM byte-bằng |

- 6/6 ca sai kiểu bị chặn **trước runtime**; `check` (exit 1) và hai engine run (exit 2) cùng
  **mã + thông điệp + vị trí**; không ca nào tạo ra `Value::Cap` giả hay chạy tiếp.
- 2/2 ca đúng thiết kế xanh cả ba đường; `c7` chứng minh giá trị cap runtime đi từ `main`.

## 2. Giải thích (đọc mã, **không sửa**)

1. **Parser chỉ nhận literal sau `@`** — `crates/vis-syntax/src/parse/khai_bao.rs:489-497`:
   `eat_punct("@")` rồi chỉ `bump()` khi token là `Kind::Path | Kind::Str`, ngược lại
   `Err("`@` phải theo sau là literal đường dẫn")` (`VS0201`, ca `c4`). Không có cú pháp
   nào gán biến-local/đối số vào `@`.
2. **Tyck khoá loại literal theo loại cap** — `crates/vis-types/src/lower/quyen.rs:17-81`
   (`kiem_cap_param`, gọi từ `lower/khai_bao.rs:352-353`): `Dir|File` ⇔ `Kind::Path`,
   `Net` ⇔ `Kind::Str`, mọi tổ hợp khác (kể cả `cap[Proc] @ …`) `VS0412`; `(...)` grants
   chỉ `write` và chỉ `Dir|File`. Đây là nguồn của các ca `c1`/`c2`/`c3`.
3. **Không giả cap được từ giá trị thường** — đối số và default đi qua tyck thông thường:
   `c5` (`int` → `cap[Dir]`) và `c6` (`path` → `cap[Dir]`) đều `VS0412` trước khi chạy.
   Không có biểu thức ngôn ngữ nào tạo `Value::Cap`; `cap` là kiểu dựng sẵn
   (`vis-types/src/tyck/hop.rs:503-525`), và `Ty` của tham số được `declare` + `type_env`
   (`lower/khai_bao.rs:360-373`).
4. **Runtime chỉ gán cap ở entry `main`** — `vis-host-native/src/quyen/mod.rs:118-149`:
   `ds_cap()` duyệt CST, `continue` nếu tên hàm không phải `main`, rồi lấy chỉ số tham số;
   CLI gọi hàm này ở `vis-cli/src/cli/run_cmd.rs:253`; interp đặt `Value::Cap` đúng chỉ số
   tại `vis-interp/src/interp.rs:277-296`, VM tại `vis-vm/src/vm.rs:310-327`; chữ ký
   `main` được kiểm tĩnh một nguồn ở `vis-types/src/tyck/main_sig.rs:10-15` (tham số
   `cap[...]` do loader/host cấp, **không** phải `argv`). Ca `c7` là bằng chứng chạy thật.

**Kết luận**: `#35` (`SO-NO.md:122`, nguồn `R11 §5` + `R12 §5`, còn `mở`) mô tả đúng thực tế
hiện hành: các ca sem `test/sem/cap/*` là ca **kiểm kiểu tĩnh** (chương trình chỉ
`print(0|1|2)`, không dùng cap lúc chạy), còn giá trị cap lúc chạy chỉ đến từ tham số
`main`. Điều kiện repro của lệnh giao — *“khai `cap[Proc]`/`cap[Dir]` với giá trị từ
biến-local thay vì tham số `main`, kiểu sai — xem tyck có bắt không”* — cho kết quả
**tyck/parser bắt 6/6, không lọt ca nào sang runtime**. ⇒ **không tái lập lỗi**,
**đúng thiết kế**; không chuyển sang nhánh “gap cần A0”, không HOLD
(blast radius = 0: không sửa tyck/SPEC/runtime/fixture).

## 3. Đề xuất Agent 0 (không tự áp)

Đóng `#35` dạng **“hết hạn / đúng thiết kế”** bằng VD mới hoặc ghi chú sổ. Gợi ý dòng
thay thế:

> **đóng ở ST-341b** (`VD-...`, hết hạn/đúng thiết kế — `cap[Dir|File] @ p"…"`, `cap[Net] @ "host"` được kiểm tĩnh tại `lower/quyen.rs`/`parse/khai_bao.rs`; `@` từ biến-local bị `VS0201`, sai loại literal/`Proc` và truyền/default giá trị thường vào `cap` bị `VS0412`; runtime cap chỉ do loader/host gán qua tham số `main` (`ds_cap`, ST-72b/ST-157), ca `c7` xanh interp≡VM. Repro ST-341b 6/6 ca sai bị chặn, 2/2 đối chứng xanh, 0 dòng mã đổi. Các fixture `test/sem/cap/*` là ca tĩnh có chủ đích — nếu muốn thêm ca **runtime** cho `@`/`(write)` dưới `--strict-caps`, mở nợ riêng, không gộp vào `#35`).

Builder giữ nguyên trạng `#35 = mở` trong sổ; chỉ A0 mới đóng.

## 4. Cổng xác nhận — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, sha `decdc567…c341c9e` | `/home/ps/vislogs/st341b-build.log` |
| Repro 8 nguồn × 3 lệnh + sha binary/nguồn | 6/6 ca sai bị `VS0412`/`VS0201`; 2/2 đối chứng xanh; interp ≡ VM | `/home/ps/vislogs/st341b-repro-35.log` (sha `5c54b070…537ce96`) |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (17:21:53Z→17:25:20Z) | `/home/ps/vislogs/st341b-gate-20261128T172153Z.log`, sha `ab77c1dab459e8b0c6b70a83b3e8284f414846a48b80c19cb5173eea4fe16483`; `fmt/clippy/R1..R10/DAG 5 tầng/self-test/toolchain/release/case âm/explain/báo cáo 37 báo cáo · 460 hàng QUEUE/build/doc-examples 31 khối/readme-examples` đều OK |
| L0 nextest | **3956/3956 passed, 4 skipped** (62,091 s, 0 failed) | dòng `Summary` của log gate |
| R8 | **39/40** (`crates/*/tests` + `vis-host-linux/tests` cấp 1 = 39; `vis-cli/tests` cấp 1 = 8 ≤ 15; 0 tệp mới) | `find … -maxdepth 1 -name '*.rs' \| wc -l` |
| `vis-diff` | **không chạy** — 0 đổi mã | `VD-289` chế độ phát triển kiến trúc |

Môi trường cổng: `PATH=/home/ps/.cargo/bin`, `CARGO_BUILD_JOBS=2`,
`CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st341b-tmp-gate` (đĩa).
`git status --porcelain` rỗng trước và sau gate (0 đổi mã). Đĩa đầu/cuối **15 G → 8,9 G**
(> ngưỡng dừng 5 G).

---

### Phụ lục — sha256 nguồn ca repro

| Tệp | sha256 |
|---|---|
| `c0-control.vis` | `2222a75f324628d5930f16b844412870af74f21c24efbb664238bac6d39a7fff` |
| `c1-at-capdir-str.vis` | `98296bfefc77a1abdd65549fe9855cb9792d1e92f936368ea6675b45d240a4b5` |
| `c2-at-capnet-path.vis` | `fe299cb78a31f358408b5286eff4fb2596bee4d68558e8b87d8eba9321e14dd5` |
| `c3-at-capproc-str.vis` | `f1ee873ccccce3cf3b13305e2ad7f4a69c5512957366505ea7579354967b3961` |
| `c4-at-bien-local.vis` | `1bb0a32642a4bbbf141e878d15ba5c33bc780317f19eb2e692b8a89f4f922486` |
| `c5-int-local-vao-capdir.vis` | `0e973ac49c1e133338c749be710fb33320cef59d3205b21799c0cdf297d573ad` |
| `c6-default-path-vao-capdir.vis` | `0287ef76db1619af82ab1dc65ea5accf8b4bd39ccbd535a074875b2ad1fa59fd` |
| `c7-main-param-flow.vis` | `c208ad33b3d3e42fccc2b7deb2e3f20c5482ca3504907e0bae69fe65df8e263c` |
