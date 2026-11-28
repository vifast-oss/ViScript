<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-365b — repro-first `#57` góc MỚI: "cache codegen hit có tránh parse/lower khi chạy `--vm` lần 2?" — **CÓ TÂU, ĐÚNG THIẾT KẾ, GÓC ĐÃ XỬ LÝ; `#57` GIỮ MỞ chờ A0**

- **Nhánh** `plan/st365b`, worktree `/home/ps/viswt/st365b`, HEAD
  `572bacd274615af6d16997490e4e8a104fcb901c` (`[ST-00] VD-390: chot Song 53 (dong #66 FIX THẬT,
  so 7/188, baseline 3969) + VD-391 mo Song 54`). Nền giao `main`
  `873a78e7ab5c0aef5bd3f74d2768dd7e9d3f90e0` (`[ST-00] QUEUE: them 4 hang ST-365a..d (VD-391)`)
  là **con trực tiếp** của HEAD (`git log HEAD..main` = đúng 1 commit docs-only; `git log
  main..HEAD` rỗng) ⇒ cùng mẫu với các lát trước, **0 dòng mã sản phẩm** trên nhánh. **Không** đụng
  repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal + repro **nhẹ** (không build nặng). **0 dòng mã sản phẩm đổi**, **0 test mới**,
  **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40** — `find crates/*/tests vis-host-linux/tests -maxdepth
  1 -name '*.rs'` = **39**, `crates/vis-cli/tests` cấp 1 = **8/15**). **Không** diff. **Không** sửa
  `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279).
- **Môi trường**: binary repro dùng **có sẵn** `/home/ps/ViScript/target/debug/vis`, sha256
  `eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4` — **trùng hệt** sha binary
  do gate build lại ghi ở journal ST-356b ⇒ cùng nguồn, **0 mã sản phẩm đổi** giữa HEAD này và
  `main` (chỉ khác 1 commit QUEUE docs-only). **Không build lại cho repro** (đúng yêu cầu "KHÔNG
  build nặng nếu không cần"). Gate tự build riêng ở `CARGO_TARGET_DIR=/home/ps/vistmp/st365b-target`,
  `TMPDIR=/home/ps/vistmp/st365b-tmp` (**đĩa**, không tmpfs; không đụng target của repo chính hay
  của worktree `st365a` đang chạy song song), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `RUSTUP_TOOLCHAIN=1.100.0` (`cargo 1.100.0 (3acc79c0c)`). Đĩa đầu repro **12 G** → cuối gate **9,5 G**
  (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk).

## 1. Câu trả lời cho góc MỚI (bằng chứng mã nguồn — tiêu chí chính)

**Câu hỏi**: khi `.vbc` cache **hit**, có đường nào **bỏ hoàn toàn** parse/lower/check ở lần
`vis run --vm` thứ 2 không? (Góc này **khác** góc `VS0208` đã đo ở ST-334c/356b/360b: góc cũ dùng
warning làm đầu dò hành vi; góc mới tra **sự tồn tại của đường mã** bỏ frontend.)

**Kết luận: KHÔNG — và đó là thiết kế có chủ ý, đã được ghi vào `#57`.** Không có path nào tránh
frontend khi codegen hit; cache chỉ bỏ **codegen**, không bỏ frontend.

| # | Địa điểm mã | Đọc được gì |
|---|---|---|
| 1 | `crates/vis-cli/src/cli/run_cmd.rs:233-246` | Nguồn được `std::fs::read_to_string(&tep)` **vô điều kiện** trước mọi tra cache. |
| 2 | `run_cmd.rs:272-281` (comment **ST-87b / VD-109**) | "*BỎ fast-path cache một tệp* — nó đọc khoá **v1** (`cache::khoa`, không `rel`/deps) trong khi mọi chỗ ghi dùng khoá **v2** (`cache::khoa_multi`) ⇒ **hit = 0 lần**, chỉ là nhánh chết. **Đường duy nhất: nạp module → frontend → `khoa_multi` (cache hit bỏ codegen)**." ⇒ đường từng có thể bỏ frontend đã bị **xoá**, không còn để tìm lại. |
| 3 | `run_cmd.rs:281` | `modules::load_with(&tep, !co_no_extern)` (lex→parse→lower→tyck) luôn được gọi **trước** nhánh cache ở dòng 437. |
| 4 | `crates/vis-loader/src/cache.rs:68-134` | `khoa_multi(files, mode)` xây khoá từ **`loaded.files`** — tức **kết quả frontend**. Muốn tra cache phải có `loaded.files` ⇒ **bắt buộc chạy frontend trước**. Khoá còn phủ `PHIEN_BAN`, `VERSION`, bảng thẻ, 4 trục phiên bản (VD-129/244/257…) ⇒ invalidate đúng, nhưng không làm frontend biến mất. |
| 5 | `run_cmd.rs:434-470` | Nhánh VM: `cache::nap_co_phi(&khoa)` trả `Some` ⇒ **chỉ thay thế `compile_kiem_voi_bang_co_phi`** (codegen). Các sản phẩm frontend vẫn dùng ở dòng 298-325 (`loaded.diags` in warning/error), 383 (`hir_co_async`), 568-773 (đường interp), 798-813 (chẩn đoán runtime). |
| 6 | `crates/vis-loader/src/modules/state.rs:21-35,58-91` | `LoadState::cache_phu` là `thread_local!` **theo tiến trình**, chỉ nhớ **text tệp phụ trong cùng một lần load** (theo mtime/size). LSP giữ `LoadState` riêng trong `AnalysisHost` (ST-317c/#81). **Không có cache AST/HIR/type-table liên tiến trình** ⇒ hai lời gọi `vis run` riêng không chia sẻ frontend. |
| 7 | `agent/SO-NO.md:144` | Đã ghi nguyên văn: "*mọi lần `--vm` vẫn parse/lower/check (~1 ms tệp nhỏ) rồi mới tra cache codegen; **không còn đường bỏ frontend***" — tức **góc này đã được ghi nhận trong `#57`**. |

Vì khoá cache **phụ thuộc vào output của frontend**, một đường "hit cache ⇒ skip parse/lower" là
**không thể có** mà không định nghĩa lại khoá (AST/HIR-closure liên tiến trình) — chi tiết nằm ở
đề xuất A0 mục 3.

## 2. Repro hành vi bổ trợ (xác nhận, không thay thế kết luận mã nguồn)

Mọi artifact nằm **ngoài repo** (R7), một binary duy nhất, cache riêng
`XDG_CACHE_HOME=/home/ps/vislogs/st365b-cache`:

| Artifact | sha256 |
|---|---|
| `/home/ps/vislogs/st365b-repro-input.vis` | `b6d6ce1ce926357c27c729f36339fa752e095acd4f52a9cfc996fce2d868e366` |
| `/home/ps/vislogs/st365b-repro-cachehit.sh` (driver) | ghi trong log |
| `/home/ps/vislogs/st365b-repro-cachehit.log` (stdout/exit/mtime/summary) | `7d2ace0f398b249a0785818473f0c11a49687f07e65b4f936879f019246c7dae` (cuối tệp; dòng tự ghi "LOG sha256" trong driver là giá trị **trước** khi append dòng đó, nên lệch — cùng mẫu ST-356b) |
| `/home/ps/vislogs/st365b-repro-cachehit-strace.log` | syscall bổ trợ |

Ca giữ nguyên ST-334c/356b (`{[k]: 1}` làm đầu dò lower). Lần 1 dọn `vifast/`, lần 2/3 giữ nguyên:

| Lần | Lệnh | Exit | wall (ms, debug) | `VS0208` | `.vbc` (số / mtime) | stdout |
|---|---|---:|---:|---:|---|---|
| 1 (cache lạnh) | `vis run --vm --tap <f>` | **0** | 7 | **1** | 1 / `2026-11-29T08:44:57.7341737720` | `{[a]: 1}` |
| 2 (cache ấm) | `vis run --vm --tap <f>` | **0** | 7 | **1** | 1 / `2026-11-29T08:44:57.7341737720` | `{[a]: 1}` |
| 3 (cache ấm) | `vis run --vm --tap <f>` | **0** | 7 | **1** | 1 / `2026-11-29T08:44:57.7341737720` | `{[a]: 1}` |

Cả 3 lần stderr: `TAP version 13` / `1..1` / `warning VS0208 …` / `ok 1 … (steps=12)`. `.vbc`
**cùng mtime** ở cả 3 lần ⇒ cache codegen **hit thật**, không ghi lại; nhưng frontend vẫn chạy lại.
**Strace (cache ấm, không `--tap`)**: `2× openat` tệp nguồn `st365b-repro-input.vis` rồi mới
`1× openat` tệp `.vbc` read-only, exit 0. Thứ tự "mở nguồn → rồi mới mở cache" khớp đúng chuỗi
"frontend → tra cache" mà mã nguồn mục 1 mô tả. Không có lỗi correctness (stdout/exit như nhau).

## 3. Kết luận: **góc cache-hit ĐÃ XỬ LÝ (đúng thiết kế) — KHÔNG sửa mã; `#57` GIỮ MỞ**

1. Trả lời góc mới: **cache codegen hit KHÔNG tránh parse/lower**, và **không có đường mã** để làm
   vậy — cache khoá trên output frontend, fast-path cũ đã bị ST-87b xoá vì là nhánh chết, cache
   frontend chỉ tồn tại trong một tiến trình. Đây là **thiết kế hiện hành**, không phải gap mới.
2. Góc này **đã được ghi trong `#57`** (`SO-NO.md:144`); ST-356b/360b đã tái lập hành vi và A0 đã
   chốt **giữ mở** qua VD-374/VD-382. Lát này không tạo nợ mới, không đảo kết luận.
3. **KHÔNG** commit dạng `gap`, **KHÔNG** tự đổi VM/codegen/loader, **KHÔNG** đóng `#57` (VD-279).
   Commit dạng **`da xu ly`** cho riêng góc này (xem mục 5).

**Đề xuất A0 (không tự áp): đóng GÓC CACHE-HIT này dạng "đã xử lý / đúng thiết kế" bằng VD mới,
kèm caveat `#57` VẪN GIỮ MỞ.** Caveat bắt buộc: nợ chi phí frontend lặp (~7 ms tệp nhỏ debug,
lần 2/3 vẫn VS0208 + 2× mở nguồn) **vẫn còn**; A0 chưa chấp nhận đóng hẳn `#57`. Nếu sau này muốn
xoá nợ thật, mới mở task riêng "cache frontend liên tiến trình" với: (a) khoá
`(rel, text/mtime, mode, deps, bảng thẻ, PHIEN_BAN)` + invalidate khi đổi compiler; (b) chỉ định
path được bỏ frontend (tối thiểu `--vm` cache ấm, không đổi warning/diag) đồng bộ `cache::khoa_multi`;
(c) xử lý nhánh vẫn cần frontend mỗi lần (chẩn đoán/`Severity::Warning` VS0208, `--tap`,
`--dump-deps`, `--sandbox-check`/`--dry`, `use pkg.*`/strict-caps, `--stdin` VD-270 vốn tắt cache,
LSP cache phiên `#81`); (d) ca đỏ-trước + gate 3 OS + `vis-diff` `lech=0` + bump `PHIEN_BAN`.
Blast radius toàn bộ compiler/runtime/VM + 3 OS ⇒ **VD-289: Builder không tự refactor**.

## 4. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` với env như trên ⇒ **PASS, `GATE_EXIT=0`**, log
`/home/ps/vislogs/st365b-gate-fast.log` (sha256
`ae69127bf00ee070552df0507fc1a4615c14ca8c9e8834ae7237d996329ab77c`):

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: OK` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, 556 hàng QUEUE phủ đủ) |
| L0 test | `Summary [61.866s] 3969 tests run: 3969 passed, 4 skipped`; `--- L0 test: OK` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

Đúng baseline **3969/3969** (4 skip) ⇒ không hồi quy. **Không chạy
`VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM (VD-289
chế độ Phát triển Kiến trúc) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi mã**: `git status --porcelain`
và `git diff --stat` rỗng trước gate; sau gate chỉ có đúng tệp journal này (chưa commit); `git
diff --stat main...HEAD` rỗng. Binary do gate build lại cùng nguồn ở `CARGO_TARGET_DIR` riêng có sha
`fbdd2da464ad82ff834edfe8b9a949fbf414e28801e3441547b345500c8678af` (khác sha binary repro
`eec80e2e…` do đường dẫn target/đóng gói lại — **không** phải đổi mã nguồn; cùng mẫu ghi chú ở
ST-356b). R8 **39/40**, 0 tệp `.rs` cấp 1 mới.
Đĩa cuối **9,5 G** (> 5 G) ⇒ không HOLD.

## 5. Phạm vi lát & sổ nợ

Journal-only, **0 dòng mã sản phẩm**, **0 test mới**, **0 diff**, R8 **39/40**. `git status --short`
sạch trước khi ghi journal; **không** merge/push, repo chính nguyên vẹn. Sổ `agent/SO-NO.md` giữ
nguyên `#57 = mở`; `#9`/`#23`/`#57`/`#66`/`#99` GIỮ MỞ; gap `#205` giữ; `ST-309` vẫn `BLOCKED`;
không tag, không tuyên bố phát hành; VD-289 (Phát triển Kiến trúc) tiếp diễn.

- Commit: `[ST-365b] journal: #57 goc-cache-hit da xu ly` (chỉ tệp journal này).
- Repro: `/home/ps/vislogs/st365b-repro-cachehit.log` (sha `7d2ace0f…`) + `-strace.log`.
- Gate: `/home/ps/vislogs/st365b-gate-fast.log` — PASS **3969/3969**, 4 skip, exit 0.
