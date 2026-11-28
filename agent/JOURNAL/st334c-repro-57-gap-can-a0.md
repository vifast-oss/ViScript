<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-334c — repro-first nợ `#57`: frontend chạy mỗi lần dù `--vm` có cache codegen — **TÁI LẬP, gap kiến trúc, HOLD chờ A0**

- **Nhánh** `plan/st334c`, worktree `/home/ps/viswt/st334c`, HEAD `6ae0be67ecfc3fd7666cb17f2fe49dd5b364b465`
  (`[ST-00] VD-328…`). Lệnh ghi nền `main` `6fb2c239604995bdffee58122c621d3a5a8dc908`; kiểm tra
  `git log 6fb2c239..HEAD` **rỗng** và `git log HEAD..6fb2c239` chỉ có đúng 1 commit docs-only
  `[ST-00] QUEUE: them 4 hang ST-334a..d (VD-329)` ⇒ worktree đứng ở **cha** của mốc đó (cùng
  mẫu với `ST-333a/b/c/d` Sóng 22). **Không** đụng repo chính, **không** merge/push, **không** sửa
  `agent/SO-NO.md`/`agent/DECISIONS.md`/`agent/QUEUE.md` (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận 2 self-test case âm “bị bắt”). `git status` sạch trước/sau gate.
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH`; `/usr/bin/rustc` là
  1.93.1 nên **không** dùng), `RUSTUP_TOOLCHAIN=1.100.0`, `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st334c-tmp` (đĩa, không tmpfs).
  Đĩa đầu **20 G** → cuối **14 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`), `BUILD_RC=0`,
  log `/home/ps/vislogs/st334c-build.log` (sha256
  `d41e71320fbc43638c1128a4ff046eaa367cad0528073086e4620c0a1afb968c`). Mọi lệnh repro chạy
  **một binary duy nhất** `target/debug/vis`, sha256
  `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`. Sau `gate --fast`
  (vis-dev build lại cùng nguồn) sha256 `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`.

## 1. Repro — đúng ca tối thiểu yêu cầu

Log đầy đủ stdout/stderr/exit + sha binary + sha nguồn + timing + trạng thái cache:
`/home/ps/vislogs/st334c-repro-57.log` (sha256
`4d3746ea9d694356c741a8e1f2cec38545e588c4667bf5a40c9b547ae1e0adf4`).
Log syscall bổ trợ: `/home/ps/vislogs/st334c-repro-57-strace.log` (sha256
`1174ba1dcc0c6deaf3f21fb660cb97fa9339f41904ba453e2b66b6d7599fa7bd`).
Nguồn nằm **ngoài repo** tại `/home/ps/vislogs/st334c-repro-input.vis` (sha256
`b6d6ce1ce926357c27c729f36339fa752e095acd4f52a9cfc996fce2d868e366`), cache riêng
`XDG_CACHE_HOME=/home/ps/vislogs/st334c-cache` (dọn sạch trước lần 1, giữ nguyên cho các lần sau):

```
fn main():
    let k = "a"
    let m = {[k]: 1}
    print(m)
```

**Đầu dò (observability)**: `{[k]: 1}` sinh cảnh báo `VS0208` ở **lower — tức frontend**
(`crates/vis-types/src/lower/expr.rs:143-150`), được `run_cmd.rs:305-315` **in vô điều kiện** từ
`loaded.diags` (vốn chỉ có sau `modules::load_with`), **trước** tra cache codegen. Một lần 2/3 vẫn
thấy `VS0208` ⇒ parse/lower/check **đã chạy lại**; nếu có đường cache frontend thì lần 2 không còn
dòng cảnh báo này. Đây là tín hiệu hành vi, không phụ thuộc tên hàm (khác với cái đã đóng ở `#58`).

| Lần | Lệnh | Exit | wall (ms, debug) | `VS0208` trong stderr | `.vbc` (số / mtime) | stdout |
|---|---|---|---|---|---|---|
| 1 (cache lạnh) | `vis run --vm --tap <f>` | **0** | 7 | **1** | 1 / `00:32:02.4248191070` | `{[a]: 1}\n` |
| 2 (cache ấm) | `vis run --vm --tap <f>` | **0** | 10 | **1** | 1 / `00:32:02.4248191070` | `{[a]: 1}\n` |
| 3 (cache ấm) | `vis run --vm --tap <f>` | **0** | 11 | **1** | 1 / `00:32:02.4248191070` | `{[a]: 1}\n` |

Ba lần stderr đều có đúng:
`TAP version 13` / `1..1` / `st334c-repro-input.vis:3:14: warning VS0208: …` /
`ok 1 - /home/ps/vislogs/st334c-repro-input.vis (steps=12)`.

**Kết luận repro**: `VS0208` xuất hiện ở **cả 3 lần** trong khi tệp `.vbc` **cùng mtime** (không ghi
lại) ⇒ **cache codegen có hit thật, nhưng frontend vẫn chạy lại mỗi lần**. Nợ `#57` **tái lập**,
không rơi vào nhánh “đã có đường cache frontend ⇒ không tái lập”; **không** commit dạng
`#57 da co cache`, **không** đề xuất A0 đóng hết hạn.

### Bổ trợ syscall (cache đã ấm, không `--tap`)

```
openat(AT_FDCWD, "/home/ps/vislogs/st334c-repro-input.vis", O_RDONLY|O_CLOEXEC) = 3   # lần 1: run_cmd.rs:242 (đọc text cho cap)
openat(AT_FDCWD, "/home/ps/vislogs/st334c-repro-input.vis", O_RDONLY|O_CLOEXEC) = 3   # lần 2: nap.rs:64 (loader đọc lại ⇒ frontend)
openat(AT_FDCWD, "/home/ps/vislogs/st334c-cache/vifast/vis/77d5ac32….vbc", O_RDONLY|O_CLOEXEC) = 6  # codegen cache HIT
```

2 lần mở tệp nguồn + 1 lần mở `.vbc` **read-only** + `VS0208` vẫn in ⇒ khớp đúng chuỗi
“frontend → rồi mới tra cache codegen” mà nợ `#57` mô tả.

### Đối chiếu mã nguồn (giải thích gốc, không sửa)

- `crates/vis-cli/src/cli/run_cmd.rs:272-282` — comment ST-87b ghi rõ “**Đường duy nhất: nạp module
  → frontend → `khoa_multi` (cache hit bỏ codegen)**”; `modules::load_with(&tep, …)` / `load_full_stdin`
  luôn được gọi **trước** mọi tra cache.
- `crates/vis-cli/src/cli/run_cmd.rs:437-444` — `cache::khoa_multi(&loaded.files, che_do)` +
  `cache::nap_co_phi(&khoa)`; nhánh `Some(x)` chỉ **bỏ codegen**, không bỏ `load_with` ở trên.
- `crates/vis-loader/src/modules/mod.rs:28-36` — `load_with → load_full → state::voi_trang_thai(...)`;
  `crates/vis-loader/src/modules/nap.rs:64` đọc lại tệp chính; `state.rs:76-84` có `cache_phu` nhưng
  **chỉ** nhớ text tệp phụ **trong cùng một lần load** (theo mtime/size), **không** tồn tại qua các
  tiến trình `vis run` riêng lẻ ⇒ **không có cache frontend liên lần gọi**.
- `crates/vis-types/src/lower/expr.rs:143-150` — nguồn phát `VS0208`, nằm trong lower.

## 2. Blast radius — DỪNG HOLD, báo A0

Đây là **gap kiến trúc**, không phải ca test hay docs: muốn bỏ frontend trên lần chạy ấm phải thêm
một lớp cache AST/HIR/type-table **liên tiến trình** trong loader, khoá theo `(rel, text/mtime, mode,
deps, bảng thẻ, PHIEN_BAN)`, đồng bộ với `cache::khoa_multi` hiện có, và xử lý lại các nhánh đang
phụ thuộc frontend mỗi lần: `/** --tap */` chẩn đoán, `Severity::Warning` (`VS0208`, …), `dump_deps`,
`--sandbox-check`/`--dry`, `use pkg.*`/strict-caps, `--stdin` (VD-270 vốn đã tắt cache), LSP cache
theo phiên (`#81`), và vô hiệu hoá khi đổi compiler (`PHIEN_BAN`, memory VD-129/#187). Diện kiểm
chứng là toàn bộ compiler/runtime/VM + 3 OS + differential 100k — **blast radius lớn**, thuộc diện
VD-289 “không tự refactor lớn”. Builder **dừng ở đây**: không sửa mã, không thêm cache, không tạo
test, không đụng sổ nợ, không đóng `#57`.

**Đề xuất A0 quyết** (không tự áp):
1. Mở task riêng **cache frontend liên lần gọi** (loader) với định nghĩa khoá + vô hiệu hoá rõ,
   chỉ định nghĩa chạy path nào được bỏ frontend (tối thiểu: chạy `--vm` cache ấm, không có warning/
   diags thay đổi), kèm ca đỏ-trước, gate 3 OS + `vis-diff` (`lech=0`) + PHIEN_BAN bump; đóng `#57`
   sau khi repro chuyển sang “lần 2 không còn `VS0208` / không mở lại tệp nguồn bởi loader”.
2. Hoặc nếu chấp nhận kiến trúc “**luôn chạy frontend, chỉ cache codegen**” (~1 ms tệp nhỏ, đã đo
   không hồi quy từ ST-87b) ⇒ đóng `#57` dạng `không làm có lý do` bằng **VD mới**. Builder không tự
   đóng nợ (VD-279).

## 3. Cổng

- `./vis-dev gate --fast` — **PASS**, log `/home/ps/vislogs/st334c-gate.log` (sha256
  `d31977e1628d980a93bf9af99c1f039775aca1e978dda0fddd4a35a43cb35122`):
  `vis-dev check: PASS`, `report-check: PASS (37 báo cáo, 432 hàng QUEUE phủ đủ)`,
  `readme-examples: 20/20`, `--- L0 test: OK`,
  `Summary [114.881s] 3955 tests run: 3955 passed (1 slow), 4 skipped`,
  `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- **Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: **0 dòng mã sản phẩm đổi**, không đụng
  compiler/runtime/VM (VD-289 chế độ Phát triển Kiến trúc); `lech` = N/A.
- **0 diff**: `git status --short` rỗng trước và sau gate; R8 **39/40**, 0 tệp `.rs` cấp 1 mới.

**Trạng thái**: **HOLD** — `#57` đã tái lập (gap kiến trúc, frontend vẫn chạy mỗi dù cache codegen
hit), 0 dòng mã đổi, chờ A0 chọn (1) task cache frontend hoặc (2) đóng nợ có lý do bằng VD mới.
