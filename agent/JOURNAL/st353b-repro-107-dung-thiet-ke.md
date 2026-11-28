<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-353b — Repro-first `#107`: `test/sem` không chứa ca đa tệp — **ranh giới thiết kế**, đề xuất A0 đóng kèm caveat

- **Nhánh** `plan/st353b`, worktree `/home/ps/viswt/st353b`, HEAD
  `542323daa257932b2ed237bfc4dcd3b18f54cab2` (`[ST-00] VD-366: chot Song 41 … + VD-367 mo Song 42`).
  Nền giao `main` `3eaf8343bb67b3b2c605039e024804b8438e1b3e`
  (`[ST-00] QUEUE: them 4 hang ST-353a..d (VD-367)`); `git merge-base HEAD main` = HEAD,
  `git diff --name-only HEAD..main` chỉ `agent/QUEUE.md` ⇒ worktree đứng ở **cha trực tiếp** của
  nền (cùng mẫu ST-352a/352b). **Không** đụng repo chính, **không** merge/push/tag.
- **Lane** (R7 — driver/nguồn/log nằm **ngoài repo**): driver A `/home/ps/vislogs/st353b-repro-107.sh`
  + log `/home/ps/vislogs/st353b-repro-107.log`; driver B `/home/ps/vislogs/st353b-repro-107b.sh`
  + log `/home/ps/vislogs/st353b-repro-107b.log`; ca mẫu `/home/ps/vislogs/st353b-repro107/sem-gia{,-vish}/`;
  build `/home/ps/vislogs/st353b-build.log`; gate `/home/ps/vislogs/st353b-gate-fast.log`.
  `TMPDIR` `/home/ps/vistmp/st353b-tmp`, `CARGO_TARGET_DIR` `/home/ps/vistmp/st353b-target`
  (đều **đĩa ext4**, không tmpfs) — `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`.
  **0 dòng mã sản phẩm**, **0 fixture trong repo**, **không** đụng `agent/SO-NO.md` (`#107` giữ
  nguyên `mở` cho A0 — VD-279/VD-289), **không** cập nhật `DECISIONS`/`QUEUE`/SPEC, **không** diff.
- **Môi trường**: `PATH=$HOME/.cargo/bin:$PATH` ⇒ `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0
  (3acc79c0c)` (`/usr/bin/cargo` là **1.93.1** ⇒ không dùng). Đĩa **15 G → 12 G** (sau build) →
  **10 G** (sau gate), **> ngưỡng dừng 5 G**.
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40**; gate xác nhận 2 ca âm R8 “bị bắt”.

## 1. Cấu trúc: 5 harness một tầng + `vistest::gom` đệ quy

| Thành phần | Vị trí | Hành vi / khoá đếm |
|---|---|---|
| `vis test` (CLI) | `crates/vis-cli/src/vistest.rs:117-139` (`gom`), `vistest/run.rs:307-347`, `vistest/ca.rs:45-186` | `gom` **đệ quy**, flatten mọi `.vis`/`.vish` thành **mỗi tệp một ca**; `chay(p)` gọi `vis run --tap <p>`, kỳ vọng `p.with_extension("out"/"err")` — **không có** cú pháp “1 ca = N tệp” |
| harness 1 `sem.rs` | `crates/vis-cli/tests/lang_it/sem.rs:67-116,132-141` | `read_dir(test/sem)` → `read_dir(<nhóm>)` = **1 tầng**; khoá `SO_CA = 525/487`, `SO_NHOM = 23/22` |
| harness 2 `diag_cmp.rs` | `crates/vis-cli/tests/cli_it/diag_cmp.rs:151-166,66-70` | 1 tầng; `const TONG = 525/487` |
| harness 3 `roundtrip.rs` | `crates/vis-bytecode/tests/bytecode_it/roundtrip.rs:57-65,148-156` | 1 tầng; `assert_eq!(tat_ca.len(), 525)` |
| harness 4 `fuzz_mutate.rs` | `crates/vis-vm/tests/fuzz_mutate.rs:83-90,199-203` | 1 tầng; `assert_eq!(…, 437)` module nguồn (525 − 88 `.err`) |
| harness 5 `vs_interp.rs` | `crates/vis-vm/tests/vm_it/vs_interp.rs:48-63,170` | 1 tầng; `assert_eq!(tat_ca.len(), 525)` |

Đây đúng mô tả gốc của `#107` (`agent/archive/journal-pre-v040/st122-span-tep.md:186-188`,
`R23 §6:113`); “2 khoá đếm” thời ST-122 nay là 5 hằng ở 5 harness. `test/sem` hiện **23 nhóm /
525 ca**, **0 thư mục ca lồng nhau** — mọi fixture là tệp trực tiếp dưới `<nhóm>/`.

## 2. Repro (binary debug dựng trong worktree)

`cargo build -p vis-cli --bin vis` → `BUILD_EXIT=0` (**38,7 s**, log sha
`c5538989d3c867c9eca73fff8413c2d39696106208ad1aacd9d795659949e324`). Binary
`/home/ps/vistmp/st353b-target/debug/vis` sha256
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** — **trùng hệt** baseline
ST-347b/…/ST-352b ⇒ cùng nguồn, build tái lập được. Log A sha
**`61a835facc402503704c54d2f5b50d067944d5c173d544a4d1f7461f765405ca`** (driver A sha
`083fc2fcc8221e2b7295383c61e86aeb2cfebb34003626d8dbfa6afc0899af9f`); log B sha
**`d8d19e54c4dcbdf1f7d008953aef64a11e6a161aaceafc6b69ae1460385ec61d`** (driver B sha
`b3bac2e66428fad2a97f0c9dd0463b32e44650891977d994b7ec55cba67cfbe5`). Mọi log chứa
stdout/stderr/exit thô + sha binary + sha nguồn ca + `GIT_STATUS=[]`.

Không sửa fixture repo được ⇒ “chạy thử 1 ca đa tệp trong `test/sem`” thực hiện bằng **corpus tương
đương nằm ngoài repo**, dẫn qua **chính harness `vis test`** (`sem-gia/`: `main.vis` `use ./mod` +
`mod.vis` thư viện; `sem-gia-vish/`: `main.vis` + `mod.vish` y hệt `test/modules/span/cmd-than`).

| Ca | Lệnh | Exit | Kết quả |
|---|---|---:|---|
| 1a | `vis test --list test/sem \| wc -l` | 0 | **525** (đúng `SO_CA`) |
| 1b | `find test/sem -mindepth 3 -type d \| wc -l` | 0 | **0** — không có thư mục ca |
| 1c | fixture trực tiếp dưới `<nhóm>/` | 0 | **525** |
| 1d | `vis test --list --filter=co-ban test/sem` | 0 | 4 dòng, **mỗi dòng 1 tệp** (`async/await-co-ban.vis`, …) |
| 2a | `vis test --list <sem-gia>` | 0 | `main.vis`, `mod.vis` — **2 ca riêng**, không gom thành 1 ca đa tệp |
| 2b | `vis test <sem-gia>` | 0 | `1..2`, `ok 1 - main.vis`, `ok 2 - mod.vis` — module `.vis` trở thành **ca độc lập xanh giả** (stdout rỗng) |
| 2c | `vis run <sem-gia>/main.vis` | 0 | stdout `42` — **ngữ nghĩa đa tệp chạy tốt ở cấp chương trình** |
| B1 | `vis test --list <sem-gia-vish>` | 0 | `main.vis`, `mod.vish` — 2 ca riêng |
| B2 | `vis test <sem-gia-vish>` | **1** | `1..2`, **cả 2 `not ok`**: `main.vis:5:1 VS0414` (sai tệp!) + `mod.vish:5:1 VS0414` — đúng điều ST-122 §5 tiên đoán (“module trong `test/sem/**` bị chạy như ca độc lập ⇒ đỏ”) |
| B3 | `vis run <sem-gia-vish>/main.vis` | 2 | `mod.vish:3:5: error VS0414` — **đúng tệp/dòng** khi chạy thẳng chương trình |
| 3b | `vis check --json test/modules/span/cmd-than/main.vis` | 1 | `{"file":"mod.vish","diagnostics":[{"code":"VS0414","line":3,"col":5,…}]}`, tệp chính `diagnostics:[]` |
| 3c | `vis run test/modules/span/get-select/main.vis` | 0 | stdout `0` |
| 3d | `vis run test/modules/hai-tang/main.vis` | 0 | stdout `2` — chuỗi module 2 tầng sạch |

## 3. Kết luận: **ranh giới thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#107` (`SO-NO.md:194`, `R23 §6 · ST-122`) **không phải lỗi hành vi có thể tái lập bằng use-case bị hỏng**;
nó là **đề xuất đổi định dạng kho ca** đã được A0 xử lý theo hướng khác tại ST-122/VD-127:

1. **Ca đa tệp đã có coverage riêng, chạy xanh**: `test/modules/span/<ca>/` (5 ca `cmd-than`,
   `where-closure`, `where-it`, `nhom`, `item-khai`) + `ngoai`/`get-select` + `test/modules/hai-tang`,
   `vong-3`, `cache`, `co-ban`, … được khoá bởi `cli_it/span_tep.rs` **5 test** (mỗi ca qua
   `check --json` → TAP → `run` → `run --vm --no-cache` → chép tệp đơn đối chiếu) và unit test
   `vis-loader/src/audit_span.rs`. Repro 3b/3c/2c ở trên xác nhận ba đường đó vẫn đúng. Comment ngay
   đầu `span_tep.rs:10-13` ghi rõ: *“Vì sao **không** đặt fixture trong `test/sem/…`: ba harness
   `sem.rs`/`diag_cmp.rs`/`vs_interp.rs` chỉ quét **một tầng** … còn `vistest.rs::gom` thì **đệ quy**
   ⇒ tệp module trong `test/sem/**` sẽ bị `vis test` chạy như một ca độc lập (đỏ). Fixture đa tệp ở
   `test/modules/` là chỗ duy nhất không làm lệch `sem`/`vis test`/parity.”*
2. **`test/sem` một tầng là ranh giới có chủ đích**: 1 ca = 1 tệp tự chứa + `.out`/`.err` kề;
   5 harness chia sẻ đúng 525 ca và 2 harness CLI (`vis test`, `--vm`) chia sẻ cùng bộ flatten. Repro
   1a–1d đo được **525 tệp / 0 thư mục ca**, khớp mọi hằng — không có ca nào bị bỏ sót. Ca B2 chứng
   minh nếu ép module vào `test/sem` thì **chính harness làm sai nghĩa** (báo `main.vis:5:1` thay vì
   `mod.vish:3:5`, rồi chạy module như chương trình riêng) — tức đây là hệ quả của thiết kế, không phải
   lỗi sản phẩm.
3. **Văn bản gốc của `#107` là câu hỏi A0, không phải chỉ thị sửa lỗi**: *“Muốn ca đa tệp vào bộ sem
   phải thống nhất một định dạng thư mục con (`<nhóm>/<ca>/main.vis`) và sửa **đồng thời** 5 harness +
   2 khoá đếm; đề nghị Agent 0 quyết ở đợt 24.”* A0 đã chọn phương án `test/modules/` (ST-122 §5/§7/§8)
   và **không** cấp lệnh đổi định dạng `test/sem`. Vì vậy nợ này là **đúng thiết kế/hết hạn**, không phải
   feature gap cần Builder vá.

**Caveat (ghi để A0 cân nhắc, KHÔNG tự mở nợ/sửa mã)**:

- Nếu A0 vẫn muốn đưa ca đa tệp **vào** `test/sem`, đó là **thiết kế mới** (đổi `<nhóm>/<ca>/main.vis`
  + 5 harness trên 4 crate + 5 hằng đếm + `vistest.rs::gom` + WASM harness `bin/vis-wasm-sem`) ⇒ blast
  radius toàn hệ, **DỪNG HOLD**; Builder không tự đổi harness/khoá đếm. Phải mở task riêng.
- Repro chỉ chạm các đường `vis test --list/run`, `vis run`, `check --json` trên binary debug; không
  chạy lại toàn bộ 5 harness Rust (gate đã làm, 3965/3965). Không kết luận gì thêm về LSP hay WASM.
- `#107` giữ nguyên `mở` trong `agent/SO-NO.md`; chỉ A0 cập nhật theo VD-279. Không gộp vào `#105/#106`
  (đã đóng ở ST-352b) hay `#97` (đóng ở ST-351b), không mở/đóng nợ khác.

## 4. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` (log `/home/ps/vislogs/st353b-gate-fast.log` sha256
**`8912a18f7ab28325f3afc3608990a890841a57aeb43300f9b75cc5ad92d8c9e5`**) → **PASS** `[exit=0]`,
**15/15** bước `--- …: OK` (fmt / clippy / luật R1..R10 / DAG 5 tầng + self-test / toolchain /
release / self-test case âm / explain / báo cáo + fixtures / build / doc-examples / readme-examples /
L0); nextest **3965 run / 3965 passed / 4 skipped** (76,7 s) + doc-test **0 fail**; R8 **39/40**;
dòng cuối `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

**Kiểm chứng 0 đổi mã**: `git status --short` rỗng và `git diff --stat` rỗng trước khi commit journal
này (chỉ có commit `[ST-353b]` mang đúng tệp journal). **Không** chạy `vis-diff` vì không đổi mã.
Đĩa cuối **10 G** (> ngưỡng dừng 5 G).

## 5. Đề xuất A0

Đóng `#107` dạng **đúng thiết kế / ranh giới thiết kế** kèm 3 caveat mục 3: ca đa tệp đã được coverage
đầy đủ tại `test/modules/**` + `cli_it/span_tep.rs` 5 test + `audit_span.rs`; `test/sem` một tầng là
ranh giới cố ý của 5 harness + `vistest::gom`; việc đưa ca đa tệp vào `test/sem` là đề xuất định dạng
mới cần A0 quyết riêng (blast radius 5 harness + 5 khoá đếm + WASM), không phải lỗi cần vá. Giữ nguyên
`agent/SO-NO.md` cho A0 cập nhật theo VD-279. Không sửa harness/fixture/SPEC, không mở/đóng nợ khác,
không diff, không merge/push.
