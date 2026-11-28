<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-329d — repro-first `#51`: `--indent-report` fallback ước lượng — **đúng thiết kế, không tái lập lỗi**

- **Nhánh** `plan/st329d`, worktree `/home/ps/viswt/st329d`, HEAD `7effc58a`
  (`[ST-00] VD-318: chot Song 17 ... + VD-319 mo Song 18`; nền `main` `5ce5738b` = `[ST-00] QUEUE: them 4 hang ST-329a..d (VD-319)`).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` (VD-279),
  **không** đổi dòng mã sản phẩm nào, **không** tạo test/không `.rs` cấp 1 mới (R8 giữ **39/40**).
- **Lane**: journal + repro. `crates/vis-cli/src/cli/fmt*` (đã tách `fmt/ho_tro.rs` ở ST-324c) **không**
  bị đụng; `crates/vis-cli/tests/cli_it/fmt_indent.rs` giữ nguyên.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`, khớp
  `rust-toolchain.toml` — `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)`.
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st329d-tmp` (đĩa,
  không tmpfs). Đĩa đầu **25 G**, cuối **18 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** bằng `cargo build --jobs 2 -p vis-cli --bin vis`,
  `BUILD_EXIT=0` (`st329d-build.log`, sha256
  `4ef3260adcc9f0c7e4a8fbaccbfffb15c84cc48d621b2254d1131081b6dd3f6b`). Binary lúc repro:
  `target/debug/vis` sha256 `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`.
  Sau `gate --fast` binary build lại (cùng nguồn) thành
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`; repro lặp lại với binary
  cuối cho **kết quả y hệt** (§3).

## 1. Repro (ca tối thiểu, nằm ngoài repo tại `/home/ps/vislogs/st329d-repro/`)

Mọi ca chạy `vis fmt --indent-report <tệp>`; stdout + stderr + exit + sha binary ghi tại
`/home/ps/vislogs/st329d-repro-final-20261128T1415Z.log` (sha256
`5ec0aa9b49c91b02ce36e2f7d281e81edba74f814c79a7a5e86370ec92b528af`).

| Ca | Nguồn (thân `cmd`) | `fmt --indent-report` | Exit | Tệp sau |
|---|---|---|---|---|
| A `a_cmd_lenhs_2.vish` | `cmd f() -> list[int]:` + **1 lệnh** `ls ./photos`, thụt **2** | `…: 1 dòng lệch` / `indent-report: 1 tệp, 1 dòng lệch` | **0** | byte y hệt |
| B `b_cmd_lenhs_4.vish` | cùng lệnh, thụt **4** | `indent-report: 0 tệp, 0 dòng lệch` | **0** | byte y hệt |
| C `c_cst_2.vish` | thân script `let a`/`let b`/`b`, thụt **2** (CST đầy đủ) | `…: 3 dòng lệch` / `1 tệp, 3 dòng lệch` | **0** | byte y hệt |
| D `d_cst_4.vish` | cùng thân script, thụt **4** | `0 tệp, 0 dòng lệch` | **0** | byte y hệt |
| E `e_cmd_honhop.vish` | lệnh `ls` thụt 2 + `echo` thụt 4 | `…: 1 dòng lệch` / `1 tệp, 1 dòng lệch` | **0** | byte y hệt |
| F `f_cst_nested_48.vish` | `fn f():` → `if true:` → `1`, thụt **4/8** (CST) | `0 tệp, 0 dòng lệch` | **0** | byte y hệt |
| G `g_cmd_flat_48.vish` | `cmd f():` → 2 lệnh thụt **4/8** (fallback) | `…: 1 dòng lệch` / `1 tệp, 1 dòng lệch` | **0** | byte y hệt |

**Phân biệt hai đường** (log `st329d-repro-paths-20261128T1410Z.log`, sha
`2ab1efa5518389809b0db0e5d321421e1a9066debcfd9f16afb6c058ac98ce37`): F và G cùng kiểu thụt 4/8
nhưng F (script parse được ⇒ CST) cho **0** lệch vì CST thấy độ sâu 2 (`4×2=8`), còn G (thân chỉ là
lệnh ⇒ fallback) cho **1** lệch vì fallback coi thân `cmd` là khối phẳng một cấp (chuẩn **4**). Đây
**đúng mô tả `#51`**: fallback đếm theo dòng với `cmd`/`impl`/`type` mở khối, không dùng CST đầy đủ.

**Ổn định**: chạy 2 lần liên tiếp trên cùng 7 ca (`st329d-repro-stable-20261128T1411Z.log`, sha
`fec505b618e38bd65bf1e5aa433e829aff66c49b804d1668674a70d5cab5fff7`) — stdout/exit **byte-bằng
7/7**; lặp với binary sau gate (`st329d-repro-postgate-20261128T1418Z.log`, sha
`9cc4590c5d74bf3a09832fe100c79a257517a0fa789ed3b65db994bb8b6723fc`) — **y hệt 7/7**.
Không treo, không panic, không sửa tệp. `fmt --check` trên ca A chỉ **cảnh báo**, exit **0**, stdout
rỗng; `fmt` mặc định giữ nguyên văn (khớp `cli_it/fmt_indent.rs`).

**Kết luận repro**: hành vi đúng thiết kế và ổn định ⇒ **không tái lập lỗi**, **không sửa mã**.
Đây là CLI `fmt` (`vis-cli`), **không liên quan** interp/VM; không có ca nào so sánh hai engine.

## 2. Giải thích ngắn (đọc mã, không sửa)

- `crates/vis-cli/src/cli/fmt.rs:10-77` — `dem_lech_thut_le`: nếu `vis_syntax::parse(text, Mode::Script)`
  hết diagnostics, đi đường CST (walk `Suite`/`CmdBlock`, độ sâu `depth+1`, chuẩn `4 × depth`, dòng
  14–47). Khi thân `cmd` chỉ là lệnh chế độ lệnh, script parse có diagnostics ⇒ đi fallback (dòng
  49–76): dòng cột 1 kết thúc `:` và bắt đầu `cmd `/`impl `/`type ` bật `trong`; dòng thụt trong
  khối chuẩn **4**. Comment dòng 49–51 ghi rõ: *"Đây là **đếm** cho báo cáo, không dùng để sửa."*
- `crates/vis-cli/src/cli/fmt.rs:770` — in `indent-report: <N> tệp, <M> dòng lệch (chuẩn 4 × độ sâu khối)`;
  ST-324c đã tách helper sang `cli/fmt/ho_tro.rs`, `dem_lech_thut_le` vẫn là một nguồn trong `fmt.rs`.
- `docs/ViScript-thiet-ke.md:678` (`§9.3`) — `shell_item := use | let | fn | cmd | shell_let | pipeline`:
  thân `cmd` là **chuỗi pipeline phẳng**, không có khối lồng ở cấp shell-item, nên quy tắc "mọi dòng
  thụt trong `cmd` = 1 cấp, chuẩn 4" của fallback là đúng ngữ nghĩa; CST chỉ cần thiết cho khối
  script lồng nhau (`fn`/`if`/…), và các tệp đó parse được ⇒ vẫn đi đường CST (ca F).
- `crates/vis-cli/tests/cli_it/fmt_indent.rs:36-78` — golden đường CST đã khoá: 2-space → **3** lệch,
  4-space → **0**, hỗn hợp → **2**; repro C/D khớp. ST-85/VD-109: thụt lề `.vish` có ngữ nghĩa,
  `fmt` không chuẩn hoá, `--check` chỉ cảnh báo, `--indent-report` đếm — tất cả đã repro ở §1.

Mọi thứ `#51` mô tả đã đúng tại nền này; không có lệch để vá, không có blast radius ⇒ **HOLD không
cần thiết**, không mở nợ mới.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st329d-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2 | `4ef3260adcc9f0c7e4a8fbaccbfffb15c84cc48d621b2254d1131081b6dd3f6b` |
| Repro 7 ca + check/default fmt | A 1 / B 0 / C 3 / D 0 / E 1 / F 0 / G 1, exit 0, tệp y hệt | `5ec0aa9b49c91b02ce36e2f7d281e81edba74f814c79a7a5e86370ec92b528af` |
| Phân biệt đường CST/fallback | F 0 (depth 2) vs G 1 (phẳng 4) | `2ab1efa5518389809b0db0e5d321421e1a9066debcfd9f16afb6c058ac98ce37` |
| Repro lặp ×2 / với binary sau gate | byte-bằng 7/7 | `fec505b618e38bd65bf1e5aa433e829aff66c49b804d1668674a70d5cab5fff7` · `9cc4590c5d74bf3a09832fe100c79a257517a0fa789ed3b65db994bb8b6723fc` |
| `./vis-dev gate --fast` | **PASS exit 0**, nextest **3955/3955 (4 skipped)**, clippy OK, R1..R10 + DAG self-test + doc-test OK | `37205f5c9ede5b7c6e884ec725245550d678939cd8dd7bcdb3f0f65308a60804` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **exit 0, `lech=0`** (`tong=100000`, `chay=94425`, `loi_tinh=5575`, seed `3523158054`) | `3da3461c47bc7b4cfb1ba4f309dc501326656e03de247fee01ea208c3c3f538b` |

`vis-diff` chạy dù lát **không đổi mã sản phẩm** (để đối chiếu với các lát repro-first khác cùng Sóng);
`lech=0`. Clippy đã nằm trong `gate --fast` (`--- clippy: OK`) — không chạy riêng. `git status` sạch
trước khi commit journal; R8 vẫn **39/40**, 0 tệp `.rs` cấp 1 mới, 0 dòng mã sản phẩm đổi.

## 4. Đề xuất Agent 0

- Đóng nợ **`#51` dạng "đúng thiết kế"** trong `agent/SO-NO.md` (`SO-NO.md:138`): căn cứ §1 —
  thân `cmd` chỉ là lệnh ⇒ script parse có diagnostics ⇒ fallback đếm theo dòng (`cmd`/`impl`/`type`
  mở khối, chuẩn 4); kết quả ổn định 7/7 ×3 lượt, hai engine không liên quan (CLI `fmt`); tệp không
  bị sửa; `--check` cảnh báo exit 0; golden CST (`cli_it/fmt_indent.rs`) khớp. Fallback là có chủ đích
  (comment `fmt.rs:49-51`), phù hợp `§9.3` (thân `cmd` là pipeline phẳng), **không phải lỗi cần vá**.
- Không tuyên bố gì về `#52`/`#53`/`#54` (cùng nguồn ST-85b) hay các nợ `.vish` khác: lát này chỉ phủ
  `#51`.
- Không merge/push, không tag phát hành; VD-289 tiếp diễn. Không nợ mới từ lát này.
