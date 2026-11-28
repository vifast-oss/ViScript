<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-356b — repro-first `#57`: frontend chạy mỗi lần dù `--vm` trúng cache codegen — **TÁI LẬP, gap kiến trúc, GIỮ NỢ, DỪNG HOLD chờ A0**

- **Nhánh** `plan/st356b`, worktree `/home/ps/viswt/st356b`, HEAD
  `4c596d2557c2e9357401b4f5261ba9a559978f06` (`[ST-00] VD-372: chot Song 44 … + VD-373 mo Song 45`).
  Lệnh giao việc ghi nền `main` `362ea63a` (`[ST-00] QUEUE: them 4 hang ST-356a..d`): commit đó là
  con trực tiếp của HEAD (`git log HEAD..main` = đúng 1 commit QUEUE docs-only, `git log main..HEAD` rỗng,
  `merge-base = HEAD`, `git diff --stat main...HEAD` rỗng) ⇒ cùng mẫu với các lát trước, **0 dòng mã sản
  phẩm** trên nhánh. **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, **0 test mới**, **0 tệp `.rs` cấp 1 mới**
  (R8 giữ **39/40** — `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = **39**,
  `crates/vis-cli/tests` cấp 1 = **8**). **Không** sửa `agent/SO-NO.md`/`DECISIONS.md`/`QUEUE.md`/
  SPEC (VD-279); `#57` giữ nguyên `mở` cho A0.
- **Môi trường**: rustc **1.100.0 (0ef1bc386)** / cargo **1.100.0 (3acc79c0c)** từ `$HOME/.cargo/bin`
  với `RUSTUP_TOOLCHAIN=1.100.0` (`/usr/bin/cargo` là 1.93.1 ⇒ **không** dùng),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st356b-tmp` (đĩa,
  không tmpfs). Đĩa đầu **15 G** → cuối **8,9 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`), `BUILD_RC=0`, log
  `/home/ps/vislogs/st356b-build.log` (sha256
  `e8846b41e3316e39216cd7a8aa75189476af3be592bb1e47c1e20b971b4e0435`). Mọi lệnh repro chạy **một
  binary duy nhất** `target/debug/vis`, sha256
  `9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` — **trùng hệt** baseline
  ST-354a/ST-347b ⇒ cùng nguồn, build tái lập được.

## 1. Repro — `vis run --vm` 3 lần liên tiếp, cache codegen bật

Mọi driver/ca/log nằm **ngoài repo** `/home/ps/vislogs/` (R7):

| Artifact | sha256 |
|---|---|
| `/home/ps/vislogs/st356b-repro-input.vis` | `b6d6ce1ce926357c27c729f36339fa752e095acd4f52a9cfc996fce2d868e366` |
| `/home/ps/vislogs/st356b-repro-57.sh` (driver, stdout/stderr/exit/wall + sha) | `a5dc1e866668a190cb569a9626837abe2cce618d56e277a97c00d185e10ae71f` |
| `/home/ps/vislogs/st356b-repro-57.log` (log tổng hợp) | `a11bebfbf6bfd05789a5f57aa3d5db34d164a2b41af930be5b523e0e93dad489` |
| `/home/ps/vislogs/st356b-repro-57-strace.log` (syscall bổ trợ) | `46e22dd459b37da4caad029d1b5ceb0921d420717e7d0a3cfe315d60ec0aad5c` |

Ca nhỏ (giữ nguyên ca ST-334c để so trực tiếp), cache riêng `XDG_CACHE_HOME=/home/ps/vislogs/st356b-cache`,
dọn `vifast/` trước lần 1, giữ nguyên cho các lần sau:

```
fn main():
    let k = "a"
    let m = {[k]: 1}
    print(m)
```

**Đầu dò (observability)**: `{[k]: 1}` phát cảnh báo `VS0208` ngay trong **lower** — tức frontend
(`crates/vis-types/src/lower/expr.rs:143-150`) — và được `run_cmd.rs:305-315` in **vô điều kiện** từ
`loaded.diags`, **trước** khi tra cache codegen. Lần 2/3 vẫn thấy `VS0208` ⇒ parse/lower/check **đã
chạy lại**; nếu có cache frontend thì lần 2 không còn dòng này. Tín hiệu hành vi, không phụ thuộc tên
hàm.

| Lần | Lệnh | Exit | wall (ms, debug) | `VS0208` | `.vbc` (số / mtime) | stdout |
|---|---|---|---:|---:|---|---|
| 1 (cache lạnh) | `vis run --vm --tap <f>` | **0** | 7 | **1** | 1 / `2026-11-29T06:07:09.4872341210` | `{[a]: 1}\n` |
| 2 (cache ấm) | `vis run --vm --tap <f>` | **0** | 7 | **1** | 1 / `2026-11-29T06:07:09.4872341210` | `{[a]: 1}\n` |
| 3 (cache ấm) | `vis run --vm --tap <f>` | **0** | 7 | **1** | 1 / `2026-11-29T06:07:09.4872341210` | `{[a]: 1}\n` |

Ba lần stderr đều có đúng `TAP version 13` / `1..1` /
`st356b-repro-input.vis:3:14: warning VS0208: …` / `ok 1 - … (steps=12)`.

**Kết luận repro**: `VS0208` xuất hiện ở **cả 3 lần** trong khi tệp `.vbc` **cùng mtime** (không ghi
lại) ⇒ **cache codegen có hit thật, nhưng frontend vẫn chạy lại mỗi lần**. Nợ `#57` **tái lập** ở HEAD
hiện tại, không rơi vào nhánh “đã có cache frontend / hết hạn”. **Không** commit dạng `#57 da xu ly`,
**không** đề xuất A0 đóng hết hạn.

### Bổ trợ syscall (cache ấm, không `--tap`)

```
openat(AT_FDCWD, "/home/ps/vislogs/st356b-repro-input.vis", O_RDONLY|O_CLOEXEC) = 3   # đọc text cho cap
openat(AT_FDCWD, "/home/ps/vislogs/st356b-repro-input.vis", O_RDONLY|O_CLOEXEC) = 3   # loader đọc lại ⇒ frontend
openat(AT_FDCWD, "/home/ps/vislogs/st356b-cache/vifast/vis/81323aba….vbc", O_RDONLY|O_CLOEXEC) = 6  # cache HIT
```

2 lần mở tệp nguồn + 1 lần mở `.vbc` **read-only** + `VS0208` vẫn in ⇒ khớp đúng chuỗi
“frontend → rồi mới tra cache codegen” mà `#57` mô tả.

### Đối chiếu mã nguồn (giải thích gốc — **không sửa**)

- `crates/vis-cli/src/cli/run_cmd.rs:272-281` — comment ST-87b ghi rõ “**BỎ fast-path cache một
  tệp** … Đường duy nhất: nạp module → frontend → `khoa_multi` (cache hit bỏ codegen)”;
  `modules::load_with(&tep, …)` / `load_full_stdin` luôn được gọi **trước** mọi tra cache.
- `crates/vis-cli/src/cli/run_cmd.rs:437-444` — `cache::khoa_multi(&loaded.files, che_do)` +
  `cache::nap_co_phi(&khoa)`; nhánh `Some(x)` chỉ **bỏ codegen**, không bỏ `load_with` ở trên.
- `crates/vis-loader/src/modules/mod.rs:28-36` — `load_with → load_full → state::voi_trang_thai(...)`;
  `crates/vis-loader/src/modules/state.rs:26,76-84` có `cache_phu` nhưng **chỉ** nhớ text tệp phụ
  **trong cùng một lần load** (theo mtime/size), **không** sống qua các tiến trình `vis run` riêng ⇒
  **không có cache frontend liên lần gọi**.
- `crates/vis-types/src/lower/expr.rs:143-150` — nguồn phát `VS0208`, nằm trong lower.

## 2. Kết luận: **gap thật — GIỮ NỢ, DỪNG HOLD chờ A0**, KHÔNG sửa mã

1. **Tái lập được, đo được**: 3 lần chạy cùng một binary, cùng cache ấm, `VS0208 = 1/1/1`, `.vbc`
   cùng mtime, `strace` thấy loader mở lại tệp nguồn rồi mới mở cache. Đây là bằng chứng hành vi,
   không phải suy đoán từ source. wall 7 ms/lần (debug, tệp nhỏ) ⇒ đúng mức “~1 ms tệp nhỏ” của sổ.
2. **Không có lỗi correctness**: stdout `{[a]: 1}\n`, exit 0 ở cả 3 lần; chỉ là chi phí frontend lặp.
3. **Tiền lệ**: ST-334c đã tái lập cùng ca và **A0 tiếp tục giữ `#57` mở** qua VD-332…VD-372
   (`SO-NO.md:144` vẫn ghi `mở`). Lát này là tái lập độc lập ở HEAD mới, không đổi kết luận.
4. **Blast radius ⇒ DỪNG HOLD**: muốn bỏ frontend trên lần chạy ấm phải thêm lớp cache AST/HIR/type-table
   **liên tiến trình** trong loader, khoá theo `(rel, text/mtime, mode, deps, bảng thẻ, PHIEN_BAN)`,
   đồng bộ `cache::khoa_multi`, và xử lý lại các nhánh vẫn phụ thuộc frontend mỗi lần: chẩn đoán/
   `Severity::Warning` (`VS0208`, …), `--tap`, `--dump-deps`, `--sandbox-check`/`--dry`,
   `use pkg.*`/strict-caps, `--stdin` (VD-270 vốn đã tắt cache), LSP cache theo phiên (`#81`), vô hiệu
   hoá khi đổi compiler (`PHIEN_BAN`, VD-129/#187). Diện kiểm chứng là toàn bộ compiler/runtime/VM +
   3 OS + differential 100k ⇒ **thuộc diện VD-289 “không tự refactor lớn”**. Builder **dừng ở đây**:
   không sửa VM/codegen/loader, không thêm cache, không tạo test, không đụng sổ nợ, **không đóng `#57`**.

**Đề xuất A0 quyết (không tự áp)**:
1. Mở task riêng **cache frontend liên lần gọi** với định nghĩa khoá + vô hiệu hoá rõ, chỉ định path
   được bỏ frontend (tối thiểu: `--vm` cache ấm, không có warning/diag đổi), kèm ca đỏ-trước, gate
   3 OS + `vis-diff` `lech=0` + `PHIEN_BAN` bump; đóng `#57` khi repro chuyển sang “lần 2 không còn
   `VS0208` / loader không mở lại tệp nguồn”. **Khuyến nghị: GIỮ MỞ (#57 là nợ cố ý)**.
2. Hoặc nếu A0 chấp nhận kiến trúc “**luôn chạy frontend, chỉ cache codegen**” (~7 ms tệp nhỏ debug,
   không hồi quy từ ST-87b) ⇒ đóng `#57` dạng `không làm có lý do` bằng **VD mới**, ghi rõ caveat
   measured. Builder không tự đóng (VD-279).

## 3. Cổng xác nhận 0 đổi mã

- `./vis-dev gate --fast` → **PASS**, `GATE_EXIT=0`, log
  `/home/ps/vislogs/st356b-gate-fast.log` (sha256
  `30b5f97350d3bb297ab1a2dcc3a789843b3513f3e5d41a4bc96136b932f31bcd`, kèm `.sha256`):
  `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0)`, `--- fmt: OK`, `--- clippy: OK`,
  `--- luật R1..R10: OK`, `--- toolchain: OK`, `--- release: OK`, `--- self-test case âm: OK`,
  `report-check: PASS (37 báo cáo, 520 hàng QUEUE phủ đủ)`, `--- build: OK`,
  `--- readme-examples: OK`, `vis-dev check: PASS`, `--- L0 test: OK`,
  `Summary [99.360s] 3965 tests run: 3965 passed, 4 skipped`, dòng cuối
  `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- **Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: **0 dòng mã sản phẩm đổi**, không đụng
  compiler/runtime/VM (VD-289 chế độ Phát triển Kiến trúc); `lech` = N/A.
- **Kiểm chứng 0 đổi mã**: `git status --porcelain` trước gate rỗng; sau gate chỉ có đúng tệp journal
  này (chưa commit), `git diff --stat` rỗng, `git diff --stat main...HEAD` rỗng. Binary do gate build
  lại cùng nguồn có sha `eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4` (khác
  sha binary repro do đóng gói lại, **không** phải đổi mã nguồn). R8 **39/40**, 0 tệp `.rs` cấp 1 mới.
  Đĩa cuối **8,9 G** (> ngưỡng dừng 5 G).

## 4. Phạm vi lát & sổ nợ

Journal-only, **0 dòng mã sản phẩm**, **0 test mới**, **0 diff**, R8 **39/40**. `git status --short`
rỗng trước và sau gate; `git diff --stat` rỗng; **không** merge/push/không đụng repo chính. Sổ
`agent/SO-NO.md` giữ nguyên: `#57 = mở`; `#9`/`#23`/`#57`/`#66`/`#99` GIỮ MỞ (VD-372:
**215 = 15 mở / 180 đóng / 16 / 3 / 1**); gap `#205` giữ; `ST-309` vẫn `BLOCKED`; không tag, không
tuyên bố phát hành; VD-289 (Phát triển Kiến trúc) tiếp diễn.
