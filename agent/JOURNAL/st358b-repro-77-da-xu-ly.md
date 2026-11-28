<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-358b — Repro-first `#77`: soak 818 s / PATH / chưa soak Linux-Windows — **nợ lịch sử R16, VD-289 đã rút yêu cầu; đề xuất A0 đóng kèm caveat**

- **Nhánh** `plan/st358b`, worktree `/home/ps/viswt/st358b`, HEAD
  `f1411e3adac7b0df4f004375af01e0e5fa875dd5` (`[ST-00] VD-376: chot Song 46 … + VD-377 mo Song 47`).
  Nền giao `main` `0027b0a110128706a53255a1f789262659cfaa36`: đúng **1** commit QUEUE docs-only
  (`[ST-00] QUEUE: them 4 hang ST-358a..d (VD-377)`) trên HEAD; `git log main..HEAD` rỗng,
  `git merge-base main HEAD` = HEAD, `git diff --stat main...HEAD` rỗng ⇒ **0 dòng mã sản phẩm**.
  **Không** đụng repo chính, **không** merge/push/tag, **không** ssh, **không** chạy soak mới.
- **Lane**: journal này nằm trong repo; mọi driver/log **ngoài repo** (R7):
  `/home/ps/vislogs/st358b-repro-77.log` (sha256
  `ad707d50ee167d22edcb8ea8f12ef285f6ca25c64b10d0a3b446a2494e961adf`),
  `/home/ps/vislogs/st358b-gate-20261128T213756Z.log` (sha256
  `188a21ce1aba6c7943e9847a2c24e5c308cd6006147abedaa2768bad0e23579b`).
  `TMPDIR` đĩa riêng (không tmpfs) `/home/ps/vistmp/st358b/gate-tmp`; `CARGO_BUILD_JOBS=2`;
  `RUSTUP_TOOLCHAIN=1.100.0`, `PATH="$HOME/.cargo/bin:$PATH"` (`/usr/bin/cargo` 1.93.1 ⇒ không dùng).
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **0 test mới**, **không** chạy
  `vis-diff` (0 đổi mã — theo lệnh), **không** đụng `agent/SO-NO.md` (`#77` giữ nguyên `mở` để A0
  đóng — VD-279/VD-289), **không** cập nhật `agent/DECISIONS.md`/`QUEUE.md`/`SPEC*`.
  Đĩa **14 G → 10 G** sau gate (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro: đối chiếu 4 vế của `#77` với hiện trạng (chỉ audit tĩnh script/log có sẵn)

Nguồn nợ: `agent/SO-NO.md:164` (R16 §5, `mở`); nguyên văn gốc `agent/reports/R16-viscript.md:92-95`
(báo cáo **2026-11-14**, HEAD nền `a9892676`, mã đo `3840d463` — thời ST-98). Đây là nợ của một
mốc đã qua hơn 2 tuần phát triển và **thay đổi chế độ** (VD-286/288 → VD-289).

| Vế nợ R16 | Hiện trạng đo được | Kết luận |
|---|---|---|
| "8 vòng chỉ 818 s, chưa đủ 30 phút" | `bin/vis-soak` nay **10 vòng** (`ST-113/VD-116`: thêm `gate-3`+`diff-3`); `bin/vis-soak --dry-run` in đúng `gate-1 gate-2 gate-3 diff-1 diff-2 diff-3 host-1 host-2 cache-1 cache-2` (**10**). Log 10 vòng có sẵn: `518 s` (`c4337ce`), `530 s` (`5d7791c`), `759 s` (`84e8eb6`) — vẫn < 30 phút. | Con số 818 s/8 vòng là **lịch sử**. Yêu cầu "đủ 30 phút" thuộc kế hoạch phát hành cũ đã bị **VD-289 rút vô thời hạn**; chạy lại script 10 vòng hiện tại còn **vi phạm VD-289** (trong 10 vòng có `gate-1/2/3` = 3× full gate + 3× diff — VD-289 cấm lặp 3×). ⇒ **không chạy**, không tuyên bố đã đạt 30 phút. |
| "script giả định `cargo` ở `~/.cargo/bin`" | `bin/vis-soak:21-23` vẫn `PATH="${HOME}/.cargo/bin:/opt/homebrew/bin:…:${PATH:-}"` kèm comment *"cargo không nằm trong PATH của shell không đăng nhập (background job) — bổ sung tường minh"*. Helper `#185` `bin/_vis-toolchain.sh` (quy tắc: **KHÔNG hardcode ưu tiên ~/.cargo/bin**) được `bin/vis`, `bin/vis-dev`, `bin/vis-release` source; **`vis-soak` không source** (`grep -c = 0`). Bare `cargo` chỉ ở 2 vòng `cache-1/cache-2` (`:164-165`); các vòng `gate-*` đi qua `./vis-dev` (đã dùng helper). Trên cả 3 máy log soak, `~/.cargo/bin/cargo` = **1.100.0** (đúng rust-version); **không có failure nào đo được**. | Phát biểu "vẫn giả định vị trí" **đúng về mặt chữ**, nhưng là **di sản có chủ đích**, không có triệu chứng hỏng. Xem caveat C1 — A0 có thể tách mục riêng nếu muốn chuẩn hoá hợp đồng toolchain khi mở lại pha phát hành. |
| "test chỉ kiểm tĩnh script, **không** đo thời gian" | `crates/vis-cli/tests/cli_it/soak_script.rs:2-4,29,61-66` vẫn chỉ kiểm tồn tại/SPDX/`set -u`/không `\|\| true`/`--dry-run` in đúng 10 tên vòng; **không** assert thời gian. | Đúng thiết kế: test tĩnh để tránh chạy soak trong cổng; VD-289 cấm soak dài ⇒ không có gì để đo thời gian. |
| "chưa soak Linux/Windows" | **Windows**: soak 4 h **985 vòng / 0 fail** @ `v0.4.5` (`ST-298`, `agent/DECISIONS.md:3962`, Tier 1 kèm caveat `FsGuard`). **macOS**: soak 4 h **1878 vòng / 14405 s / exit=0**, log `/home/ps/vislogs/st300m3-final6-soak-4h-remote.log` + `SOAK_RC=0` (`ST-300m3 final6`). **Linux**: 3 log soak 10 vòng ở trên + watchdog 2 h của `#195` (74.811.821 ca / 0 vi phạm, `SO-NO.md:285`). **Không có** log soak Linux 24 h trong `/home/ps/vislogs/` — VD-289 ghi rõ "**Dừng ngay** soak 24h Linux, soak 4h Windows/macOS … cho phép dừng có kiểm soát các tiến trình soak/fuzz nền của `H4`". 3-OS full-gate đã chốt tại VD-307 (Linux `ps`, Windows `psvn`, macOS `mps`), nhưng đó **không phải** 30-min soak. | Vế "chưa soak" đã được bù ở pha phát hành cũ; phần còn lại bị **VD-289 hoãn vô thời hạn**. **Không** tuyên bố có soak Linux 24 h hay 30 phút. |

Bằng chứng stdout đầy đủ (mọi lệnh trên chỉ đọc tệp/log có sẵn + `--dry-run`, không soak/ssh):
`/home/ps/vislogs/st358b-repro-77.log`.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã, KHÔNG mở soak mới

1. `#77` được đăng ký 2026-11-14 ở R16/ST-98, khi soak mới có 8 vòng 818 s và kế hoạch phát hành
   `v0.4.5` còn yêu cầu 30 phút + ma trận 3-OS. Cả hai tiền đề đó đã thay đổi: script lên 10 vòng
   (ST-113) rồi được hiện đại hoá log-không-ghi-đè (ST-141/VD-147(5)), TMPDIR ngoài repo
   (ST-296/VD-281(2), ST-315c); soak Windows/macOS 4 h có log thật.
2. **VD-289** (A0, 2026-11-24) chuyển sang Chế độ Phát triển Kiến trúc: *"Dừng ngay soak 24h Linux,
   soak 4h Windows/macOS, fuzz parser 8h, 3× full gate lặp lại …"* và *"Không chạy soak dài/fuzz 8h/
   3× lặp cho tới khi mở lại pha phát hành"* (`DECISIONS.md:4051-4052,4062`). Vì vậy "soak chưa đủ
   30 phút" và "chưa soak Linux/Windows" **không còn là tiêu chí nghiệm thu hiện hành**. Chạy lại
   soak 10 vòng để "bù 30 phút" trái luật (3 gate + 3 diff trong cùng một lần chạy).
3. **Blast radius = KHÔNG áp dụng**: không đề xuất sửa `bin/vis-soak`, không thêm test đo thời gian,
   không cập nhật sổ nợ. Theo lệnh, nhánh này chỉ repro + gate + journal. `agent/SO-NO.md` giữ `#77`
   `mở` cho A0 đóng theo VD-279/VD-289.

## 3. Cổng (bắt buộc, không đổi mã ⇒ không diff)

`./vis-dev gate --fast` với `TMPDIR` đĩa riêng, `CARGO_BUILD_JOBS=2`, toolchain 1.100.0, log ngoài repo:

| Bước | Kết quả |
|---|---|
| `fmt` / `clippy` / luật `R1..R10` / `toolchain` / `release` / `self-test case âm` / `build` / `doc-examples` / `readme-examples` / `báo cáo` | **OK** (từng dòng `--- …: OK` trong log) |
| `report-check` | **PASS** — 37 báo cáo, **528 hàng QUEUE** phủ đủ |
| `L0 test` (cargo-nextest song song + doc-test) | **3965 tests run: 3965 passed, 4 skipped**, `Summary [59.562s]` |
| `vis-dev gate --fast` | **PASS** — `GATE_EXIT=0` (`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`) |
| R8 | `crates/vis-cli/tests` cấp 1 = **8** (≤15); tổng `crates/*/tests/` + `vis-host-linux/tests/` cấp 1 = **39/40** (≤40) — self-test R8 OK |
| `git status --short` / `git diff --stat main...HEAD` sau gate | **sạch / rỗng** (gate không sinh diff) |

Log: `/home/ps/vislogs/st358b-gate-20261128T213756Z.log`. **Không** chạy `VIS_DIFF_N=100000
./bin/vis-diff` (0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM); **không** fuzz/soak/ssh.

## 4. Đề xuất A0 (VD-279/VD-289 — Builder chỉ đề xuất, không tự đóng)

- **Đóng `#77`** trong `agent/SO-NO.md` với nhãn **"hết hạn / đúng thiết kế sau VD-289 — kèm caveat"**,
  không đổi §8 (vẫn **215 = 11 mở / 184 đóng / 16 / 3 / 1** theo VD-376). Không mở VD/số mới,
  không bump `SPEC`.
- **Caveat bắt buộc khi ghi nhãn**:
  - **C1 (PATH — duy nhất còn "đúng về mặt chữ")**: `bin/vis-soak:22` vẫn hardcode `~/.cargo/bin`
    trước `PATH` và **không** source `_vis-toolchain.sh` như `vis`/`vis-dev`/`vis-release`; helper có
    quy tắc ngược lại ("KHÔNG hardcode ưu tiên ~/.cargo/bin"). Script đang **dormant** theo VD-289,
    mọi log soak có sẵn dùng cargo 1.100.0 ⇒ **0 failure đo được**. Nếu A0 muốn hợp đồng toolchain
    nhất quán, đề xuất **mở mục riêng** (fix khi mở lại Pha Phát hành), **không** gộp vào việc đóng
    `#77` và không tự sửa trong lát này.
  - **C2**: không tuyên bố "đã soak đủ 30 phút" hay "đã soak Linux 24 h" — chỉ có 10 vòng
    518/530/759 s, soak Windows/macOS 4 h ở bản cũ, và watchdog 2 h. Yêu cầu 30 phút bị VD-289 rút.
  - **C3**: test `soak_script.rs` vẫn là test tĩnh (không đo thời gian) — đúng thiết kế, không đổi.
  - **C4**: 0 dòng mã đổi trong ST-358b ⇒ không có ca test mới hay diff hành vi để đối chứng;
    repro là audit tĩnh script + log có sẵn + `--dry-run`.
  - **C5**: `ST-309` vẫn `BLOCKED`, không tag `v0.6.0`/`v1.0.0-rc1`, không tuyên bố phát hành;
    chế độ VD-289 tiếp diễn.

## 5. Bàn giao

- Commit: `[ST-358b] journal: #77 da xu ly` (chỉ tệp journal này).
- Repro: `/home/ps/vislogs/st358b-repro-77.log` — 4 vế nợ đối chiếu xong; `10` vòng dry-run;
  Windows/macOS soak 4 h có log; VD-289 rút yêu cầu; 0 soak mới, 0 ssh.
- Gate: `/home/ps/vislogs/st358b-gate-20261128T213756Z.log` — PASS 3965/3965, 4 skip, exit 0, R8 39/40.
- Disk cuối **10 G** (> 5 G) ⇒ không HOLD. Không merge/push, repo chính nguyên vẹn.
