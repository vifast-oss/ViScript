<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-331a — repro-first nợ `#10`: nhóm nhiều pipeline + kiểu tĩnh lấy stage đầu; lambda `where` không chú thích ⇒ `{error}` — **KHÔNG tái lập** (đã suy kiểu đúng; hết hạn)

- **Nhánh** `plan/st331a`, worktree `/home/ps/viswt/st331a`, HEAD `0361234fffab364dfc49871dc8f360e9e2f94bc9`
  (`[ST-00] VD-322…`; nền `main` `975ecdad` theo lệnh, `main` hiện `af1bdf23`, `merge-base(HEAD, main) = HEAD`
  ⇒ HEAD là ancestor của `main`). **Không** đụng repo chính, **không** merge/push, **không** sửa
  `agent/SO-NO.md` / `agent/DECISIONS.md` (VD-279).
- **Lane**: journal + repro. **Không đổi dòng mã sản phẩm nào**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận 2 self-test case âm “bị bắt”), `git status` sạch trước khi commit.
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH` + `RUSTUP_TOOLCHAIN=1.100.0`;
  `/usr/bin/cargo` là 1.93.1 nên **không** dùng), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/tmp-st331a` (đĩa, không tmpfs). Đĩa đầu **24 G** → cuối **18 G**
  (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build --jobs 2 -p vis-cli --bin vis`),
  `BUILD_EXIT=0`, `/home/ps/vislogs/st331a-build.log` (sha256
  `6069119468f081446e37d2cf39eb704537f8c6c6142cfc8a2cb9f768f5c2bd89`).
  Mọi lệnh §1 chạy **một binary duy nhất**: sha256 `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`.
  Sau `gate --fast` (vis-dev build lại cùng nguồn) sha256
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`.

## 1. Repro — đúng ca tối thiểu yêu cầu

Log đầy đủ stdout/stderr/exit + sha binary + sha từng nguồn:
`/home/ps/vislogs/st331a-repro-final.log` (sha256
`df273be7818427945165e2f01344c097ff97901b1f76d3a16ec80f71fce4fdda`; script
`/home/ps/vislogs/st331a-repro-final.sh`). Các ca nằm **ngoài repo** tại `/home/ps/vislogs/st331a-*.vish`.

**Ca đích** (`st331a-repro.vis.vish`, sha256
`72d8ae8fc009433733dfdb1c72c8273fc4e101657f6cb2342f3c433df203535a`):
**pipeline nhiều stage** (`where` → `take`), **lambda `where` không chú thích** (`x => x > 1`),
**biến kiểu tĩnh** (`let xs: list[int] = …`):

```
let xs: list[int] = [1, 2, 3]
xs | where x => x > 1 | take 1
```

| Ca | Lệnh | Exit | stdout / stderr |
|---|---|---|---|
| **đích** (`list[int]`, 2 stage) | `vis check` | **0** | `TAP version 13 / 1..1 / ok 1 …`, stderr rỗng |
| **đích** | `vis run` (interp) | **0** | `[2]`, stderr rỗng |
| **đích** | `vis run --vm --no-cache` | **0** | `[2]` — **byte-bằng** interp |
| không chú thích (`let xs = [1,2,3]`, sha `187ce5a3…`) | check / run / VM | **0 / 0 / 0** | `[2, 3]` cả hai engine |
| nhiều pipeline (`…; xs \| count`, sha `9d926568…`) | check / run / VM | **0 / 0 / 0** | `[2, 3]\n3` cả hai engine |
| bản ghi (`x.age >= 18`, sha `eff23702…`) | check / run / VM | **0 / 0 / 0** | bảng `age 20 / 30` cả hai engine |

**Kết luận repro**: mọi biến thể đều **suy kiểu đúng** — không `{error}` trong stdout/stderr, không chẩn
đoán, không trap; interp ≡ VM byte-bằng 4/4 ca. Triệu chứng `#10` **KHÔNG tái lập**. Không có lệch để vá
⇒ **không sửa mã**, không mở lane tyck, không tạo test, blast radius = 0 ⇒ **không HOLD**.

**Đường ngoài phạm vi (chỉ ghi nhận, không kết luận/không mở nợ)**: thử đặt cùng khai báo **bên trong
thân `cmd`** có kiểu trả tường minh (`cmd loc() -> list[int]: let xs: list[int] = …; xs | where …`)
cho `VS0412 … được ()` ở cả check/run/VM, và thân **hai pipeline** vẫn `VS0201` — đó là đường
`thân cmd` (ST-59 C), không phải ca tối thiểu của `#10` (không ra `{error}`); lát này không đụng,
không tuyên bố gì về đường đó.

## 2. Giải thích (đọc mã/lịch sử, không sửa)

- Nguồn gốc `#10` là **ST-59** (2026-11-14, `agent/archive/journal-pre-v040/2026-11-14.md` §ST-59):
  khi ấy (d) `where it > 1` với biến **không chú thích** cho `{error}` và (e) nhóm nhiều pipeline +
  kiểu tĩnh lấy stage đầu bị “cắt”. ST-59 đã đưa `let` suy kiểu + biến làm stage đầu về **một nguồn**.
- `crates/vis-types/src/lower/cmd/hop.rs:126-138` — `kieu_stage`: stage là **biến đã bind**
  (`bien_gia_tri`, `SymKind::Var/Param/PatBind/ElseBind`) ⇒ trả **kiểu tĩnh** từ `type_env`, không còn
  rơi về `{error}`; `hop.rs:119-123` chỉ fallback `kieu_stage` khi hook chưa đặt kiểu.
- `crates/vis-types/src/lower/cmd/stage.rs:280-345` — hook `where` có nhánh sugar đặt
  `last_stage_ty = list[T]`; nhánh lambda tường minh (`x => …`) hạ qua `ha_closure` với kiểu tham số
  lấy từ khe ống. Các khoá hành vi có sẵn: `crates/vis-cli/tests/async_it/closure_cmd.rs`
  (`where_loc_theo_closure`, `where_list_rong_van_rong`), `cli_it/where_tinh.rs`
  (`where_closure_khong_it_la_vs0412`, `where_so_sanh_bool_thi_sach`), `cli_it/nhom.rs`.
- Nợ `#10` ở `agent/SO-NO.md:97` vẫn ghi `mở` ⇒ **stale**: triệu chứng đã hết hạn, chưa được đóng bằng
  văn bản A0. Đây là nợ **hết hạn** (suy kiểu đã đúng), không phải feature gap và không phải “đúng thiết kế”.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st331a-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (`BUILD_EXIT=0`, 1.100.0, jobs=2, TMPDIR đĩa) | OK | `6069119468f081446e37d2cf39eb704537f8c6c6142cfc8a2cb9f768f5c2bd89` |
| Repro 4 ca × 3 lệnh (stdout/stderr/exit + sha binary) | check 0 / run 0 / VM 0; không `{error}`; byte-bằng 4/4 | `df273be7818427945165e2f01344c097ff97901b1f76d3a16ec80f71fce4fdda` |
| `./vis-dev gate --fast` | **PASS exit 0** — `--- clippy: OK`, `--- luật R1..R10: OK`, DAG self-test OK, self-test case âm OK, build OK, nextest **3955 passed / 4 skipped**, doc-tests OK; R8 39/40 | `ec343b3e673428b2783194ed12e4ec2d98106db57e8c19b531496f57f4f0438d` |

Clippy **nằm trong** `gate --fast` (`--- clippy: OK`) — không chạy riêng. **Không chạy `vis-diff`**: lát
này **không đổi dòng mã sản phẩm** (không chạm compiler/runtime/VM), theo điều kiện cổng VD-289/VD-290;
repro chỉ đọc/so sánh hành vi. `git status` sạch, `git diff --stat` rỗng trước khi commit journal.

## 4. Đề xuất Agent 0

- Đóng nợ **`#10` dạng "hết hạn / đã suy kiểu đúng"** trong `agent/SO-NO.md` (`SO-NO.md:97`): căn cứ §1 —
  ca đích `list[int]` + lambda `where` không chú thích + pipeline 2 stage cho `check 0 / run 0 / VM 0`
  và in `[2]`, không `{error}`, byte-bằng 4 ca; §2 — suy kiểu biến/stage có từ ST-59 và khoá bởi test
  có sẵn. Gợi ý dòng sổ: *“đóng ở ST-331a — hết hạn: `let xs: list[int] = …` + `xs | where x => … |
  take 1` suy kiểu đúng, check/run/VM 0/0/0 byte-bằng, không `{error}`”*.
- **Không** đụng đường `thân cmd` nêu ở cuối §1, **không** mở nợ mới từ lát này; Builder **không** tự sửa
  sổ nợ/DECISIONS (VD-279). Không merge/push, không tag phát hành; VD-289 tiếp diễn.
