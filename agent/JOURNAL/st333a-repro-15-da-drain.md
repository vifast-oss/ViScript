<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-333a — repro-first nợ `#15`: drain chỉ task `ready` (`spawn`), task `Moi` do gọi `async fn` ⇒ `recv` có thể `VS0505` — **KHÔNG tái lập** (task `Moi` đã drain; hết hạn)

- **Nhánh** `plan/st333a`, worktree `/home/ps/viswt/st333a`, HEAD
  `c5d9fa84862c98e302b209e92cada0466fa6563b` (`[ST-00] VD-326…`; nền `main` `e1b05e03` theo lệnh).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` (VD-279).
- **Lane**: journal + repro. **Không đổi dòng mã sản phẩm nào**, không tạo test, không `.rs` cấp 1
  mới (R8 giữ **39/40** — gate xác nhận 2 case âm R8 “bị bắt”), `git status` sạch trước khi commit.
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH` + `RUSTUP_TOOLCHAIN=1.100.0`;
  `/usr/bin/cargo` là 1.99.1 nên **không** dùng), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/tmp-st333a` (đĩa, không tmpfs). Đĩa đầu **23 G** → cuối **16 G**
  (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`, `BUILD_EXIT=0`),
  log `/home/ps/vislogs/st333a-build.log`; sha256 lúc đầu
  `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`. Sau `gate --fast` (vis-dev
  build lại cùng nguồn) sha256 `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`
  — **trùng** binary sau-gate của ST-332b ⇒ nguồn không đổi. Mọi số liệu §1 dùng binary sau-gate.

## 1. Repro — ca tối thiểu `spawn`/`async fn` rồi `recv` ngay qua kênh

Log đầy đủ stdout/stderr/exit + sha binary + sha từng nguồn:
`/home/ps/vislogs/st333a-repro-final.log` (sha256
`b51bbb1a1e824e1b3f12d711093006936ce8b48ebb38860eb27c427b28cd2b5d`). Các ca nằm **ngoài repo**
tại `/home/ps/vislogs/tmp-st333a/repro15/`, đuôi `.vis` (chế độ script).

**Ca A — theo đúng lệnh giao (`spawn` + `recv` ngay)** (`spawn_recv.vis`, sha256
`2cd1e1f452bf8d65cd492f6c4f60fa8846171a83e119e2b736aa0de7fd804d6d`): `spawn san(c)` đưa task vào
hàng đợi (`Moi`, chưa chạy), rồi `c.recv()` ngay:

```
async fn san(c: Chan[int]) -> int:
    let _ = c.send(1)
    0

fn main():
    let c = chan[int](1)
    let _ = spawn san(c)
    print(c.recv())
```

**Ca B — đúng văn phạm `#15` (gọi `async fn` thẳng, task `Moi` do `tao`, không `spawn`)**
(`tao_recv.vis`, sha256 `8b1a51ae4f7e43c05d6e58e35d97fc2e406c62b83c99781f7354d624eb8b0536`):
`san(c)` trả handle `Task` mà **không** chạy thân, rồi `c.recv()` — chính tình huống `#15` cảnh báo:

```
async fn san(c: Chan[int]) -> int:
    let _ = c.send(1)
    0

fn main():
    let c = chan[int](1)
    let t = san(c)
    print(c.recv())
```

| Ca | Lệnh | Exit | stdout / stderr |
|---|---|---|---|
| A `spawn`+`recv` | `vis check` | **0** | `TAP version 13 / 1..1 / ok 1 …`, stderr rỗng |
| A `spawn`+`recv` | `vis run` (interp) | **0** | `Some(1)`, stderr rỗng |
| A `spawn`+`recv` | `vis run --vm --no-cache` | **0** | `Some(1)` — **byte-bằng** interp |
| B `tao`+`recv` | `vis check` | **0** | `TAP version 13 / 1..1 / ok 1 …`, stderr rỗng |
| B `tao`+`recv` | `vis run` (interp) | **0** | `Some(1)`, stderr rỗng |
| B `tao`+`recv` | `vis run --vm --no-cache` | **0** | `Some(1)` — **byte-bằng** interp |

**Kết luận repro**: cả hai ca đều `check/run/VM 0/0/0`, stdout `Some(1)` byte-bằng 2 engine,
stderr rỗng, **không có `VS0505` oan**, không treo. Task `Moi` — dù `spawn` hay tạo bằng gọi thẳng
`async fn` (`tao`) — **đều đã được drain trước/sau `recv`**, nên `recv` lấy được giá trị `send`.
Triệu chứng `#15` **KHÔNG tái lập**. Không có lệch để vá ⇒ **không sửa mã**, không mở lane runtime,
không tạo test, blast radius = 0 ⇒ **không HOLD**.

## 2. Giải thích (đọc mã/lịch sử, không sửa)

- `crates/vis-cli/src/cli/run_cmd/ho_tro.rs:129-138` — **VS3-1d (VD-271)**: `hir_co_async()` chọn
  **frame runtime** ngay khi HIR có `async fn` (`HItem::Fn/Impl/Trait` có `is_async`). Chương trình
  sync không có `async fn` mới giữ `Interp::run`/`Vm::run` cũ. Cả hai ca repro đều có `async fn san`
  ⇒ chạy đường **frame** trên **cả hai engine** (kể cả `vis run` không `--vm`).
- `crates/vis-interp/src/frame/worker.rs:302-348` — khi không còn frame sẵn sàng (`need_join`), worker
  gom **mọi** task `rt::TrangThai::Moi` vào `frame.ready` rồi `frame_next()`. Comment nêu rõ “kể cả
  task tạo bằng `tao` (gọi `async fn` trực tiếp, không `spawn`)”; **VD-258** thu hẹp chỉ lấy `Moi`
  (không đẩy lại task `Pending`). Đây là cơ chế drain task `Moi` đã có ⇒ ca B không trap oan.
- `crates/vis-interp/src/interp/goi_ham.rs:84-89` — gọi thẳng `async fn` tạo task qua `tao` (trả
  `Value::Task`, thân chưa chạy) — đúng nguồn gốc nợ `#15`; task này nằm trong `s.tasks` với trạng
  thái `Moi`, được worker ở ý trên nhặt lên.
- `crates/vis-runtime/src/rt/ops.rs:71-95` — `chay_mot()` (đường cũ, không frame) **vẫn chỉ** lấy từ
  hàng đợi `ready` (`spawn`) và bỏ qua task `Moi` chưa `spawn`; `crates/vis-runtime/src/rt/chan.rs:758-780`
  `recv_buffered()` gọi `chay_mot()` khi kênh rỗng. Đây chính là mô tả của `#15`, **nhưng** đường này
  chỉ dùng cho chương trình **không có `async fn`** — mọi chương trình có `async fn` (như hai ca trên)
  đã đi frame runtime ⇒ nợ bị vô hiệu hoá trong thực tế.
- `crates/vis-cli/tests/async_it/kenh_cap0.rs:164-207` đã có sẵn ca `drain_task_in_khong_await` +
  `drain_100_task_thu_tu_tat_dinh`; `kenh.rs:122-131` có `spawn_producer_voi_dem_du_hai_duong`
  (`spawn` producer → `recv` ⇒ `Some(1)`) — chính hành vi ca A, xanh trong gate.
- `agent/SO-NO.md:102` vẫn ghi `#15 … mở` ⇒ **stale**: drain task `Moi` đã đầy (VD-258 + VD-271 cơ
  chế frame). Đây là nợ **hết hạn**, không phải feature gap và không phải “đúng thiết kế” (không ghi
  cụm đó). Lát này không đổi mã để tránh churn; chỉ đề xuất A0 đóng sổ.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st333a-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa, `BUILD_EXIT=0`) | OK | `95f1d9fbeb9c4adfd0d259d887f8ee3b5e7796ba04e8b4ff48e71fce109f585e` |
| Repro 2 ca × 3 lệnh (stdout/stderr/exit + sha binary + sha nguồn) | `0/0/0` byte-bằng `Some(1)` cả 2 engine; **0** `VS0505` | `b51bbb1a1e824e1b3f12d711093006936ce8b48ebb38860eb27c427b28cd2b5d` |
| `./vis-dev gate --fast` | **PASS exit 0** — `--- clippy: OK`, `--- luật R1..R10: OK`, DAG self-test OK, self-test case âm OK, build OK, nextest **3955 passed / 4 skipped**, doc-tests OK; R8 39/40 (2 case âm R8 bị bắt) | `77363b611263df9a921e3751bb83eb1059b4e1a006b3cfb6f1a9f0395863c9f1` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **exit 0**, `DIFF … tong=100000 loi_tinh=5575 chay=94425 lech=0` (7 passed) | `4fdbbce1809d1de89080151348f414fd9448e1daa870bfed97bef2cc2e350345` |

Clippy **nằm trong** `gate --fast` (`--- clippy: OK`) — không chạy riêng. `vis-diff` **được chạy thêm**
dù không đổi mã sản phẩm (VD-289/VD-290 cho phép bỏ qua): làm phép kiểm sức khoẻ bổ sung vì repro
đụng hành vi runtime/VM; kết quả `lech=0`. `git status` sạch, `git diff --stat` rỗng trước khi commit
journal.

## 4. Đề xuất Agent 0

- Đóng nợ **`#15` dạng “hết hạn / task `Moi` đã drain qua frame runtime”** trong `agent/SO-NO.md`
  (`SO-NO.md:102`): căn cứ §1 — `spawn san(c)` lẫn gọi thẳng `san(c)` rồi `c.recv()` đều cho
  `check/run/VM 0/0/0` stdout `Some(1)` byte-bằng 2 engine, stderr rỗng, **0 `VS0505` oan**; §2 —
  `hir_co_async` (VD-271) chọn frame runtime cho mọi chương trình có `async fn`, và frame worker
  (VD-258) đưa **mọi** task `Moi` (kể cả `tao`) vào `frame.ready`. Gợi ý dòng sổ:
  *“đóng ở ST-333a — hết hạn: `async fn` luôn chạy frame runtime (VD-271), frame worker drain mọi task `Moi` kể cả `tao` (VD-258); `spawn`/gọi thẳng rồi `recv` ⇒ check/run/VM 0/0/0 `Some(1)` byte-bằng, không `VS0505` oan”*.
- **Không** sửa `chay_mot()` / `rt/ops.rs` hay comment “chỉ lấy task `Moi` chưa `spawn`” từ lát này
  (đường cũ không còn dùng cho chương trình async; tránh churn code), **không** mở nợ mới. Builder
  **không** tự sửa sổ nợ/DECISIONS (VD-279). Không merge/push, không tag phát hành; VD-289 tiếp diễn.
