<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-328c — repro-first `#20`: dung lượng âm ⇒ `VS0501` lúc chạy; `Chan` in `<kênh>` — **đúng thiết kế, không tái lập lỗi**

- **Nhánh** `plan/st328c`, worktree `/home/ps/viswt/st328c`, HEAD `e834dd88`
  (`[ST-00] VD-316`, nền `main` `9ee4e781` = `[ST-00] QUEUE: them 4 hang ST-328a..d (VD-317)`).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` (VD-279),
  **không** đổi dòng mã sản phẩm nào.
- **Lane**: journal + repro. Không tạo test aggregation mới, không `.rs` cấp 1 mới (R8 giữ **39/40**).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`, khớp
  `rust-toolchain.toml` — `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)`.
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st328c-tmp` (đĩa,
  không tmpfs). Đĩa đầu **25 G**, cuối **17 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** bằng `cargo build --jobs 2 -p vis-cli --bin vis`,
  `BUILD_EXIT=0` (`st328c-build.log`, sha256
  `d00b21345bc855c20a1fa1688dc17154435c35bcc20683c7f76d219a80b27c37`). Binary lúc repro:
  `/home/ps/viswt/st328c/target/debug/vis`, sha256
  `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`. Sau `gate --fast` binary
  được build lại (cùng nguồn) thành `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`;
  repro lặp lại với binary cuối cho kết quả y hệt (xem §1).

## 1. Repro (ca tối thiểu, nằm ngoài repo tại `/home/ps/vislogs/st328c-repro/`)

| Ca | Nguồn | `vis check` | `vis run` (interp) | `vis run --vm --no-cache` |
|---|---|---|---|---|
| A `neg.vis` | `let c = chan[int](-1)` + `print(c)` | exit **0**, TAP `ok 1 - neg.vis`, stderr rỗng | exit **101**, stderr `neg.vis:3:13: error VS0501: \`chan[T](n)\`: dung lượng **âm** (-1) — cần \`n ≥ 0\``, stdout rỗng | **byte y hệt** interp (exit 101, cùng thông điệp) |
| B `neg_bare.vis` | `let c = chan[int](-1)` (đối chứng, bỏ `print`) | exit **0**, TAP ok | exit **101**, cùng `VS0501` tại `3:13` | **byte y hệt** interp |
| C `show.vis` | `let c = chan[int](1)` + `print(c)` | exit **0**, TAP ok | exit **0**, stdout `<kênh>\n`, stderr rỗng | **byte y hệt** interp (exit 0, `<kênh>\n`) |

Log đầy đủ stdout/stderr/exit + sha binary:
`/home/ps/vislogs/st328c-repro-final-20261128T135045Z.log` (sha256
`73f9f123229616d7214d9ba05e568ae7e8755b7e7100003e2f162b294e813e94`). Log lặp lại với binary sau gate:
`/home/ps/vislogs/st328c-repro-postgate-20261128T135821Z.log` (sha256
`a10bd5e400da5d0c7a8f55b0ce805e9632d6a4c34cd682e46ee38f84614e1ae3`).

**So byte chủ động**: chạy lại cả 3 ca, `cmp` stdout lẫn stderr giữa interp và VM ⇒ `SAME` **6/6**
(exit `101/101` cho A,B; `0/0` cho C). Không có hiện tượng interp≠VM, không treo, không panic.

**Kết luận repro**: đúng cả hai vế của `#20` — (1) dung lượng âm là **lỗi lúc chạy** `VS0501`,
exit **101** theo R9/C1, không phải lỗi tĩnh exit 2; (2) `Chan` in `<kênh>`. `check` xanh ở ca A/B
là **đúng thiết kế**: tyck chỉ kiểu `n` là `int`, không kiểm dấu. Theo lệnh: **không tái lập lỗi** ⇒
**không sửa mã**.

## 2. Giải thích ngắn (đọc mã, không sửa)

- `crates/vis-runtime/src/rt/ops.rs:34-41`: `tao_kenh(host, cap, span)` — `cap < 0` ⇒ trap `RT`
  (`VS0501`, `crates/vis-runtime/src/codes.rs:8`) với đúng thông điệp đã repro; `cap == 0` là nhánh
  `VS0505` riêng (`#145`/ST-325c), không nhầm với ca âm.
- `crates/vis-runtime/src/builtin/goi.rs:80-86`: `$kenh(n)` gọi chung `rt::tao_kenh` ⇒ **một nguồn**
  cho cả interp lẫn VM (giải thích byte-equal ở §1).
- `crates/vis-types/src/tyck/expr/kenh.rs:12-31`: `kiem_chan_new` chỉ đòi `n : int` và ghi rõ
  “âm là lỗi **lúc chạy** `VS0501`” ⇒ `vis check` exit 0 là có chủ đích.
- `crates/vis-core/src/value/show_eq.rs:84`: `Value::Chan(_) => "<kênh>".to_string()` ⇒ đúng chuỗi
  in ở ca C, dùng chung hai engine.

Mọi thứ `#20` mô tả đã đúng tại nền này; không có lệch để vá, không có blast radius ⇒ **HOLD không
cần thiết**, không mở nợ mới.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st328c-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2 | `d00b2134…7c37` |
| Repro 3 ca × 3 chế độ + so byte | check 0 / run 101 `VS0501` / VM byte-equal; `print(chan)` → `<kênh>` | `73f9f123…3e94` |
| Repro lặp với binary sau gate | y hệt | `a10bd5e4…14e1ae3` |
| `./vis-dev gate --fast` | **PASS exit 0**, nextest **3955/3955 (4 skipped)**, L1 chưa có, L0 OK, R1..R10 + self-test + doc-test OK | `b6dc6911…5272b` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **exit 0, `lech=0`** (`tong=100000`, `chay=94425`, `loi_tinh=5575`, seed `3523158054`) | `ee87a162…99759c1` |

Sha đầy đủ:
- `st328c-build.log` — `d00b21345bc855c20a1fa1688dc17154435c35bcc20683c7f76d219a80b27c37`
- `st328c-repro-final-20261128T135045Z.log` — `73f9f123229616d7214d9ba05e568ae7e8755b7e7100003e2f162b294e813e94`
- `st328c-repro-postgate-20261128T135821Z.log` — `a10bd5e400da5d0c7a8f55b0ce805e9632d6a4c34cd682e46ee38f84614e1ae3`
- `st328c-gate-fast.log` — `b6dc6911f38db2449b1baab84be61d1f3508b61edc9e41511a8aa3867955272b`
- `st328c-vis-diff-100k.log` — `ee87a162a26c1dffe589caf2e9b3c9bad57ff68e794708f67f6cf7f9499759c1`

`vis-diff` đã chạy dù không đổi mã sản phẩm (lát repro chạm đường runtime/VM); `lech=0`. Clippy
đã nằm trong `gate --fast` (`check`) và PASS — không chạy riêng. `git status` sạch trước khi commit
journal; R8 vẫn **39/40**, 0 tệp `.rs` cấp 1 mới.

## 4. Đề xuất Agent 0

- Đóng nợ **`#20` dạng "đúng thiết kế / đã hết hạn"** trong `agent/SO-NO.md` (`SO-NO.md:107`):
  căn cứ §1 — `chan[int](-1)` trap `VS0501` exit 101 ở **cả hai engine, byte-bằng**, `vis check` xanh
  đúng thiết kế (tyck không kiểm dấu `cap`); `print(chan)` in `<kênh>`, exit 0, byte-bằng hai engine.
  Builder **không** tự sửa sổ (VD-279).
- Không tuyên bố thêm gì về `#145` (`chan(0)` → `VS0505`) hay các nợ kênh khác: lát này chỉ phủ `#20`.
- Không merge/push, không tag phát hành; VD-289 tiếp diễn. Không nợ mới từ lát này.
