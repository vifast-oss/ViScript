<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-390c — PHASE 2 · Pre-Freeze 3-OS lượt 1 + staging thật + bench trên `H_code 1.0.0` (Sóng 79 / VD-444)

- **Vai trò / phạm vi**: Builder Agent 2 · worktree `/home/ps/viswt/st390c`, nhánh `plan/st390c`.
  **Không** đụng repo chính, **không** merge/push/tag (đặc biệt **không tự tag `v1.0.0` GA**), không sửa
  `crates/`, `bin/`, `test/`, `Cargo.toml`, `QUEUE.md`, sổ nợ hay docs sản phẩm. Chỉ thêm journal này.
- **Luật vận hành**: `VD-444 §2` — Pha 1 (`ST-390a`/`ST-390b`) đã merge xong `main` mới chạy Pha 2
  trên đúng `H_code` cuối; `VD-289` — **1 chu kỳ** Pre-Freeze, không soak 24h, không fuzz 8h, không
  lặp 3× full gate; `VD-287` — chạy tuần tự, không vòng lặp polling đốt token.
- **Toolchain ghim**: `rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)` (`/home/ps/.cargo/bin/cargo`).

## 0. Nền đo (xác nhận trước khi chạy)

| Mục | Giá trị thật | Bằng chứng |
|---|---|---|
| `git rev-parse --short HEAD` | **`015bcd18`** | `st390c-baseline.log` sha `71ac69d8d3a82d9bb89d577fb164446c56ac21b1db2ddeccdea2bdf9bfff9ce9` |
| HEAD đầy đủ | `015bcd18768b3cea19e8780efc41efd77104d2ec` (= `origin/main`) |同上 |
| `./vis --version` | **`vis 1.0.0`** | stdout gồm cảnh báo chọn cargo 1.100.0, dòng cuối `vis 1.0.0` (xem log baseline) |
| `git status --porcelain` | **rỗng** (0 dòng) | 同上 |
| Đĩa | `8,4G` lúc bắt đầu → dọn 2 `target/` worktree đã merge (`st390a` 2,1G + `st390b` 3,2G) → `14G` → `11G` lúc kết thúc. **Không lúc nào < 5G** | `bin/vis-gc-targets --apply` (chỉ xoá `target/`, không đụng repo) |

**Quy ước exit**: mọi lệnh qua `bin/vis-remote` ghi `echo $? > <log>.exit` **trên máy đích**, rồi đọc
lại từ tệp (`vis-remote-exit=N`, chốt `[exit=N]` trong log); **không** dùng `$?` của ssh/PowerShell.
Với `psvn`/`mps`, nội dung tệp `.exit` được đọc lại riêng bằng một lần ssh (`*-exit-read.log`). Mọi
log local có sidecar `<log>.sha256` = `sha256sum` toàn tệp; log máy đích có sha ghi trong header
`vis-remote` (`# sha256(log_tren_may_dich)=…`). **Không re-run cổng để che kết quả** — mỗi OS một
lượt duy nhất.

## 1. Trạng thái máy từ xa trước / lúc đo / sau

| Máy | Repo | HEAD trước | HEAD lúc đo | DIRTY lúc đo | HEAD sau khôi phục | DIRTY sau | Log sync / restore (sha local · exit) |
|---|---|---|---|---|---|---|---|
| `mps` macOS arm64 (Darwin 27.0.0) | `/Users/mps/dvchd/ViScript` | `12cf227cd3956b9ab1591d9d3043940b28325ece` | `015bcd18…`, `vis 1.0.0` | **0** | `12cf227c…` | **0** | `st390c-mps-sync-final.log` `87dc759b5ad492db52bb87e57a6a08df4d28d5387f3d8938b52e2ae8689617e0` [0] · `st390c-mps-restore.log` `6c9c7d10fbc7083e40a753becbba7cbe9713c2ae37b3e7645b1e05bcf7851917` [0] |
| `psvn` Windows x86_64 (MINGW64_NT-10.0-26300) | `/c/Users/ps/viscript-moi` | `0dc9207aacdca9c84d7d728454897b838b2eecbf` | `015bcd18…`, `vis 1.0.0` | **0** | `0dc9207a…` | **0** | `st390c-psvn-sync.log` `414b952c2677a89576ebcf2d7831060882a3008a86b21a691447bbe7d41ea7be` [0] · `st390c-psvn-restore.log` `e36ed972e3b197602fffeae43f3824c9afe4a258821860dc6602a606f29060bf` [0] |

Cả hai: `fetch origin --prune`, `git cat-file -t 015bcd18 = commit`, `checkout --detach` + `reset --hard`
đúng HEAD, `clean -fd`; `--require-clean` ⇒ `ST-175: cây SACH` trong log gate. Sync → gate → restore
chạy **tuần tự**. Shutdown: `mps` probe `dc7193a6…`, `psvn` probe `da828730…`, cả hai exit 0.

Lưu ý minh bạch: lần sync `mps` đầu tiên có lỗi **in diagnostic** do nháy kép trong `printf`
(`st390c-mps-sync.log`, exit 2) — `fetch/checkout/reset/clean` đã thành công trước đó; đây là lỗi câu
lệnh ghi log, **không** phải lỗi cổng hay mã. Đã chạy lại đúng lệnh đồng bộ (idempotent) với log sạch
`st390c-mps-sync-final.log` exit 0 như bảng trên. Không có lần re-run nào cho cổng.

## 2. Bảng exit code THẬT + SHA256 — 3-OS gate lượt 1

| # | Máy / kiểm | Lệnh | Kết quả thật | Exit (từ `.exit`) | Log local | SHA256 log local | SHA256 log máy đích |
|---|---|---|---|---|---|---|---|
| 1 | `ps` · gate | `./vis-dev gate --fast` | **PASS** — `Summary [51.104s] 4002 tests run: 4002 passed, 4 skipped`; `--- release: OK`, `--- rustdoc: OK`, `--- luật R1..R10: OK`, `--- L0 test: OK` | **0** (tệp `st390c-ps-gate-fast-…Z-22453.log.exit` = `0`) | `st390c-ps-gate-fast.log` | `a27b6141671d0cc1f7c9c606567ef24be2eba3e262bf46f532821edfe0196de8` | — (tại chỗ) |
| 2 | `ps` · targets | `./bin/vis-targets` | **PASS** — core `PASS=47 EXPECTED_RED=0 FAIL=0`; sqlite `PASS=45 EXPECTED_RED=2 FAIL=0` (2 ô đỏ đúng nợ #156, VS3-4a) | **0** | `st390c-ps-targets.log` | `018aa6fbd5d469893457ad4a128dfbd3dc848bfde61cecde51880834780cef4d` | — |
| 3 | `ps` · WASI | `./bin/vis-targets --wasm` | **PASS** — sem `390/390` eligible (`total=525, excluded=135`, coverage `100,0%` eligible-only); suite `28/28` node; conformance **400 ca × 2 engine** (`373 .out + 27 .trap`), 0 hỏng | **0** | `st390c-ps-wasm.log` | `603fc312c32754fe03bcc1755234fefc8b62b29a54e8c074c347f8b16fc2fc54` | — |
| 4 | `ps` · differential | `VIS_DIFF_N=100000 ./bin/vis-diff` | **PASS** — `DIFF tong=100000 loi_tinh=4529 chay=95471 lech=0 giay=60.6`; `10 passed` | **0** | `st390c-ps-diff100k.log` | `b96514a52a8cc6e416d49e56abdcbc00cabe02dab3e8d0ab03229c5189f4249e` | — |
| 5 | `ps` · staging thật | `./bin/vis-release --out-dir /home/ps/vislogs/st390c-artifacts/vis-release --force` | **PASS** — `vis` (12.071.712 byte) + 2 license + `SHA256SUMS` (3 dòng); không `test-child` | **0** | `st390c-ps-release.log` | `2129fcf1d8810094a48f72448fbf81c6acdfd46f4d6b492eb62e7931e2feffd0` | — |
| 6 | `ps` · checksum | `sha256sum -c SHA256SUMS` + `--version` trong artifact | **PASS** — `LICENSE-APACHE: OK`, `LICENSE-MIT: OK`, `vis: OK`; `SHA256SUMS` self-sha `86acb7a2e279f54d9e79300f27fa8f096a5c17368dd1e5f17bf5bcaf25a50287`; `vis 1.0.0`; `test-child=0` | **0** | `st390c-ps-release-verify.log` | `4acf421dffcca946d6170dc118c77c1ea5f879d1e513e3da95afe585dbee0377` | — |
| 7 | `mps` · gate | `./vis-dev gate --fast` (qua `vis-remote mps --require-clean`) | **PASS** — `Summary [76.401s] 3973 tests run: 3973 passed (1 slow), 3 skipped`; `--- release: OK`; L0 OK | **0** — đọc riêng từ tệp `.exit` trên `mps`: nội dung `0`, sha `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa` | `st390c-mps-gate.log` | `6ce5a535e893a5983a5b704c392d3cf2e8f6758771ea7964a59326f8982f08cf` | `c09d876cbc9cbbfeaefac3db59e1d0c338b67c7972d6d7eb796788d705dc13e6` |
| 8 | `psvn` · gate **lượt 1** | `./vis-dev gate --fast` (qua `vis-remote psvn --require-clean`) | **PASS** — `--- release: OK`, **`0` mục sai**, `0` dòng `not ok`, **`0` lần `10053`**, `Summary [154.619s] 3916 tests run: 3916 passed, 3 skipped`, `--- L0 test: OK` | **0** — đọc riêng từ tệp `.exit` trên `psvn`: nội dung `0`, sha `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa` | `st390c-psvn-gate.log` | `4be1630b77128ce5d2b22d8d727a0fc4b50e0562b3bdcb063bdd19c3d2a65657` | `9a8c5861bce1e9d8e63c67448a84f4b02c3b235333366ec43cbef7a4f9afcf49` |

Đọc `.exit` riêng: `st390c-mps-exit-read.log` sha `7af1cd6cf75dbaf258c7985ca6c49352e96e1707b4f0ce51ddfb321c3ca99101`;
`st390c-psvn-exit-read.log` sha `b4899faedda1e72f1ccc2e312a410c9feccee7ad32f5ee3be4642e8e6de6d42d`.
Số test khác nhau giữa OS (4002 / 3973 / 3916) là phạm vi test theo nền tảng, **không** gộp thành
"cùng 4002 trên 3 OS" và không phải hồi quy.

## 3. Bench xác nhận — TUẦN TỰ SAU KHI 3-OS XONG

**Điều kiện**: chạy sau khi cả 3 OS xong và hai máy từ xa đã restore. Trước lượt đầu
`/proc/loadavg = 0.12 0.62 1.32`; script tự đọc loadavg trước/sau **từng** lượt và từ chối nếu
1-phút `>= 2,0`. Cửa sổ đo `0.12..0.48` (1p), `0.62..0.67` (5p), `1.32..1.31` (15p) — **mọi lượt
< 2,0**. Pin **`taskset -c 6`** (core 6 idle `98,97%` khi spot-check), `--runs 5`, thứ tự
**A1,B1,A2,B2,A3,B3,A4,B4,A5,B5** (5 vòng đan xen). 10/10 lượt `rc=0`, 10 tệp `.err` đều 0 byte.

| | binary | sha256 | `--version` | nguồn |
|---|---|---|---|---|
| **A** | `/home/ps/vislogs/st379b-vis-A` | `1d9e92887d2ea24775cd7da18bf0f53b560794ba3e64ffa4f159ec2699a92501` | `vis 0.6.0` | artifact có sẵn, build `main ea850c59` (**trước Sóng 68**) — cùng cặp A với `ST-379b/387c/389c` |
| **B** | `/home/ps/vislogs/st390c-artifacts/vis-release/vis` | `a5db14b3bd56405df37b4f6ddc6a3052f988848e56146664b6515ad75a6fda5b` | `vis 1.0.0` | **staging thật tại `H_code 015bcd18`** (mục 5), không phải bản `rc1` `476c1a7b…` của `ST-389c` |

`A_comb`/`B_comb` = median của 5 median vòng; `Δ = B − A`. Ngưỡng A0 Q4 `VD-444`:
**0 ca `> +2,0%` đồng thời `> +2ms`** (độ phân giải đồng hồ `vis run --time` = 1 ms).

| program | engine | A_comb | B_comb | Δ (ms) | Δ% | Q4 fail | A (5 vòng) | B (5 vòng) |
|---|---|---:|---:|---:|---:|:---:|---|---|
| opt-bench | interp | 70 | 70 | +0 | +0,0% | no | 69/70/69/71/70 | 70/70/71/70/70 |
| opt-bench | vm | 55 | 55 | +0 | +0,0% | no | 56/55/55/55/56 | 55/55/56/55/56 |
| trim-matches | interp | 42 | 43 | **+1** | **+2,4%** | **no** (≤2ms) | 42/43/42/42/43 | 42/43/43/42/43 |
| trim-matches | vm | 37 | 37 | +0 | +0,0% | no | 37×5 | 37/37/38/36/37 |
| mapbench | interp | 68 | 68 | +0 | +0,0% | no | 68/68/68/68/69 | 68×5 |
| mapbench | vm | 66 | 65 | −1 | −1,5% | no | 67/66/66/66/67 | 67/65/65/65/65 |
| listbench | interp | 46 | 46 | +0 | +0,0% | no | 46×5 | 46×5 |
| listbench | vm | 25 | 25 | +0 | +0,0% | no | 25/25/25/25/27 | 25×5 |
| writebench | interp | 4 | 4 | +0 | +0,0% | no | 4×5 | 4×5 |
| writebench | vm | 2 | 2 | +0 | +0,0% | no | 2×5 | 2×5 |

- **Q4 fail: 0/10 ca.** Có **1/10 ca `Δ% > +2,0%`** — `trim-matches/interp` `+1 ms = +2,4%`
  (42→43) — nhưng **đúng 1 tick** và **≤ +2 ms**, nên nằm trong ngưỡng chấp nhận của A0 Q4; ghi rõ
  để không giấu tín hiệu. **Không tuyên bố cải thiện**: `mapbench/vm −1 ms/−1,5%` cũng là 1 tick.
- `wall_median` (ms, cùng aggregation): `opt-bench 73,179→73,596 / 58,985→59,023`;
  `trim-matches 48,215→48,183 / 42,773→42,284`; `mapbench 71,652→71,720 / 70,239→69,047`;
  `listbench 49,990→50,117 / 29,380→29,165`; `writebench 7,192→7,065 / 5,982→5,973`.
- Log: `st390c-bench.log` sha `821e47bdb5ddf1db3a941b62bc50a4e01807111cbcf8f8f6a2aacf3c1737085f`
  (loadavg/rc/sha từng lượt); bảng tổng hợp `st390c-bench-aggregate.txt` sha
  `d2973a873d08d8143b3a0b42ea4103cff0aea0c18e0a492a2f230f0832698572`; JSON thô
  `st390c-bench-{A1..A5,B1..B5}.json` + `.err` (rỗng) trong `/home/ps/vislogs/`.
- Phạm vi A→B gộp Sóng 68+69+75+76+77+78+79; Δ (nếu có) **không** quy cho riêng `ST-390a/b/c`.

## 4. Cổng `ps` bổ sung

| Kiểm | Kết quả | Exit | Log | SHA256 |
|---|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (R1..R10) | 0 | `st390c-ps-rules.log` | `04f3375923990db2949bafcf34506615dade59c425b81740986638dac78253fa` |
| `python3 test/report/check_report.py --all` | `report-check: PASS (40 báo cáo, 660 hàng QUEUE phủ đủ)` | 0 | `st390c-ps-report-check.log` | `a2a3f0fb459e24e352e1e83a03710d110a3cc2676a8cb9ba11218b95f8942bcd` |
| `git diff --check` | sạch (sau khi thêm journal này) | 0 | — | — |

## 5. Caveat / trung thực

1. **Không giả xanh, không re-run để che**: 3 cổng OS mỗi bên **một lượt duy nhất**; `psvn` lượt 1
   nay **PASS thật** (`--- release: OK`, 0 mục sai, 0 `10053`) — khác `ST-389b` (exit 1, 6 mục sai)
   nhờ fix MINGW đã merge ở Pha 1. Chỉ có lần sync `mps` đầu (setup, lỗi printf) được chạy lại.
2. `vis-targets` là **CHECK biên dịch chéo**, không chạy thật trên Windows/wasm; WASI `400×2` đo thật
   trên `ps`; `coverage=100%` là **eligible-only** (390/390 trên 525 tổng).
3. Bench: 1 ms = 1 tick đồng hồ; ca `+2,4%` là +1 tick nên không kết luận hồi quy có nghĩa, cũng
   không tuyên bố tăng tốc. A ở trước Sóng 68 ⇒ phạm vi so sánh rộng.
4. **Không tự tag `v1.0.0` GA**, không merge/push, không mở Sóng 80. Việc ký quyết định và cắt tag
   thuộc A0 (`ST-390d`). HEAD worktree vẫn `015bcd18`, cây sạch trước khi thêm journal này.

Commit: `[ST-390c] journal: Pre-Freeze 3OS v1.0.0 luot 1`.
