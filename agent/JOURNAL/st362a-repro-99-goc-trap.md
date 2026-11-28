<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-362a — Repro-first `#99` góc MỚI: trap span tổng hợp `(0,0)` về tệp chính — **đúng thiết kế / hết hạn**, đề xuất A0 đóng góc này kèm caveat

- **Nhánh** `plan/st362a`, worktree `/home/ps/viswt/st362a`, HEAD
  `9ddced922f419729b99255a644b370fc729acb55` (`[ST-00] VD-384: chot Song 50 … + VD-385 mo Song 51`).
  Nền giao `main` `ac0918ac`; **không** đụng repo chính, **không** merge/push/tag/rebase.
  `git diff --stat` rỗng trước khi commit journal này — **0 dòng mã sản phẩm**, **0 tệp `crates/`**.
- **Lane** (R7 — driver/ca/log nằm **ngoài repo**): driver
  `/home/ps/vislogs/st362a-repro-99.sh` (sha256 `9d793079e49add4d18fbb09b1ee1faff873568e41c93398edeb1345f3df0a4db`),
  3 ca `/home/ps/vislogs/st362a-repro99/{mot-module,covered,hai-module}/`, log repro
  `/home/ps/vislogs/st362a-repro-99.log` (sha256
  `1598132e6ea6d5eaa372ca2011f346774d51c8f3d91ef5a6db05645a61906f4b`, kèm `.sha256`), log build
  `/home/ps/vislogs/st362a-build.log` (`BUILD_EXIT=0`), log gate
  `/home/ps/vislogs/st362a-gate-fast.log` (xem §3). `TMPDIR` `/home/ps/vistmp/st362a-tmp`,
  `CARGO_TARGET_DIR` `/home/ps/vistmp/st362a-target` (**đĩa**, ngoài repo). **Không** đụng
  `agent/SO-NO.md` (`#99` giữ nguyên `mở` — VD-279/VD-289), **không** cập nhật
  `DECISIONS`/`QUEUE`/SPEC, **không** chạy `vis-diff` (không đổi mã).
- **Môi trường**: `rustc/cargo 1.100.0` từ `/home/ps/.cargo/bin` (`RUSTUP_TOOLCHAIN=1.100.0`),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa **13 G → 8,7 G** sau build + repro + gate
  (**> ngưỡng dừng 5 G**). R8: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1
  trong `crates/*/tests/` + `vis-host-linux/tests/` = **39/40**.

## 1. Repro (binary debug dựng trong worktree)

`cargo build -p vis-cli --bin vis` (profile dev) → `BUILD_EXIT=0` (29,02 s). Binary
`/home/ps/vistmp/st362a-target/debug/vis` sha256
`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` — **trùng hệt** baseline
ST-347b/…/ST-353a ⇒ cùng nguồn, build tái lập được.

Ca tối thiểu (yêu cầu) — `main.vis` + `use ./util`, trap runtime **trong VM**:

```vis
# main.vis
use ./util
print(snap())
```
```vis
# util.vis (module, file_id = 1)
pub fn snap() -> int:
    5 % 0
```

`vis run --vm --no-cache main.vis` → stderr `util.vis:3:5: error VS0502: lấy dư cho 0 (`%0`)`,
**exit 101** — **đúng tệp**, **không phải `(0,0)`/`main.vis` sai**; `vis run` (interp) cùng
stderr/exit; `check --json` sạch (`ok:true`, 2 tệp `[]`). Đối chiếu ST-353a: ca thường đúng
`util.vis:3:5` — khớp chính xác.

| ca | đường | chẩn đoán | exit | mã | kết luận |
|---|---|---|---:|---|---|
| `mot-module` | VM | `util.vis:3:5` | 101 | VS0502 | **đúng tệp** (span thật, heuristic ST-240 map) |
| `mot-module` | interp | `util.vis:3:5` | 101 | VS0502 | VM ≡ interp |
| `mot-module` | `check --json` | 2 tệp `[]` | 0 | — | front-end sạch; trap chỉ xuất hiện lúc chạy |
| **`covered` (góc MỚI)** | **VM** | **`main.vis:1:23`** | 101 | VS0502 | **sai tệp** — tệp chính đủ dài che byte-span trap ⇒ `vi_tri_runtime` bỏ map (cơ chế của `(0,0)`) |
| `covered` | interp | `util.vis:1:23` | 101 | VS0502 | interp đúng ⇒ VM ≠ interp |
| `covered` | `check --json` | 2 tệp `[]` | 0 | — | front-end sạch |
| `hai-module` (đối chiếu ST-353a) | VM | `main.vis:4:5` | 101 | VS0502 | sai tệp — **góc đã đo ST-353a** (2 module trùng byte-span) |
| `hai-module` | interp | `util.vis:3:5` | 101 | VS0502 | interp đúng |

### Cơ chế "trap span tổng hợp `(0,0)`" — giải thích tại sao KHÔNG phải gap mới

1. **Ca tối thiểu không sinh trap `(0,0)`**: `5 % 0` là biểu thức nguồn ⇒ instruction `Rem` mang
   byte-span thật (~`22..27` trong `util.vis` 28 byte). `vis_core::Trap::to_diag` (`trap.rs:31`)
   đổi span → `dòng:cột`; CLI `vi_tri_runtime` (`run_cmd/ho_tro.rs:10`, ST-240/VD-242 cho nợ `#177`)
   thấy tệp chính **không che** được span (70 B < `end`) và **đúng một** module che ⇒ map về
   `util.vis`. Đây là lý do ca `mot-module` đúng dù bytecode không có `file`.
2. **`(0,0)` là span do codegen/VM tự sinh, không phải span của `5 % 0`**:
   - `crates/vis-bytecode/src/format.rs:134` `Span { start: u32, end: u32 }` — **không có `file`**
     (trong khi `vis-syntax/src/lex/token.rs:6` `Span { start, end, file: u16 }`); `Gen::push`
     (`codegen/f.rs:70`) bỏ `file`.
   - 7 site phát lệnh với `Span::new(0,0)`: `cau.rs:395` (`slot`), `gia_tri.rs:16` (`PushUnit`),
     `codegen.rs:420-421` (`LoadCaptured`/`Assign`), `codegen.rs:425` (`lift_params_opt`),
     `codegen.rs:426` (`than` fallback), `codegen.rs:427` (`Return`). Đều **không phải** trap số học;
     chúng không trap trong thực thi thường.
   - `Vm::run` trả diagnostic `Span::new(0,0), line=1, col=1` khi `verify` hỏng (`vm.rs:222`) —
     cùng lớp, nhưng cần bytecode hỏng (không xảy ra với `--no-cache` + nguồn hợp lệ).
3. **Hành vi `(0,0)` suy ra trực tiếp từ `vi_tri_runtime`**: với `end = 0`, điều kiện `cover(key)` luôn
   đúng với mọi tệp (`0 <= len`, `0` là biên ký tự) ⇒ `chinh_cover = true` ⇒ **không map sang
   module** ⇒ in tên đối số (`main.vis`) với `dòng:cột` tính trên văn bản tệp chính (`1:1`). Ca
   `covered` là hiện thực hoá cùng nhánh đó bằng một span thật nằm trong tệp chính: VM báo
   `main.vis:1:23` thay vì `util.vis:1:23`.
4. **Đối chiếu ST-353a/VD-368**: ST-353a đã ghi rõ caveat *"Trap có span tổng hợp `Span::new(0,0)`
   … luôn nằm trong tệp chính ⇒ vẫn báo `main.vis:1:1`; không phải lỗi mới, cùng lớp `#99`"*.
   Repro này **xác nhận** caveat đó bằng ca `covered`; không phát hiện cơ chế hay mã lỗi mới.
   Static span (parse/hạ/tyck) vẫn đúng (`check --json` sạch ở cả 3 ca) — không hồi quy front-end.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã, KHÔNG bump format

- `#99` (`agent/SO-NO.md:186`, nguồn `R21 §5`) là **nợ đã biết và có chủ đích**: *"Bytecode `Span`
  không mang file — `VBC1` giữ 53; nếu cần debug đa tệp trong VM phải bump format."* Repro khẳng
  định mô tả đó; **không có gap mới**.
- Semantics runtime **không đổi**: trap đúng mã (`VS0502`), đúng exit (`101`), không crash/hang,
  không đọc nhầm bytecode; cache tắt (`--no-cache`) nên không dính artifact cũ.
- `VBC1 = 53` tag, `VERSION = 2`, magic `VBC1` **cố ý giữ**. Thêm `file` vào bytecode span là **đổi
  định dạng** (bump format + re-pin khoá cache + sửa encode/decode/verify + golden) — quyết định
  kiến trúc **thuộc A0** (`VD-279`: Builder không tự bump). **Không** đủ tiêu chí DỪNG HOLD:
  blast radius giới hạn ở **chẩn đoán runtime đa tệp**, không đụng thực thi/front-end/cache hit.
- **Caveat cho A0**: góc `(0,0)`/`covered` chỉ là một biểu hiện của cùng gốc `#99`. `#99` **vẫn giữ
  mở** vì góc **module trùng byte-span** đã đo ST-353a (VM `main.vis:4:5` sai, interp đúng) — muốn
  sửa mọi ca phải bump format. Giữ nguyên dòng `agent/SO-NO.md` `#99 = mở`.

## 3. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (`GATE_EXIT=0`; log
`/home/ps/vislogs/st362a-gate-fast.log` sha256
`85276a9a289d0756f0bcdbac88e85cb6472080861db1181ab2ea9c6d54eb5c4b`, TMPDIR/CARGO_TARGET_DIR đĩa
riêng, `CARGO_BUILD_JOBS=2`): fmt / clippy / luật R1..R10 / DAG self-test / self-test case âm /
toolchain / release / build / doc-examples / readme-examples / báo cáo R* đều OK; nextest **3965
chạy / 3965 passed / 4 skipped** (61,890 s) + doc-test 0 fail;
`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`. Gate chạy **trước** khi thêm
journal này; thay đổi là **docs-only** ⇒ cùng trạng thái mã, không cần chạy lại. **Không** chạy
`vis-diff` vì không đổi mã. `git status --short` rỗng và `git diff --stat` rỗng trước khi commit
journal này; chỉ có commit `[ST-362a]` mang đúng tệp journal. Đĩa cuối **8,7 G** (> ngưỡng dừng
5 G).

## 4. Đề xuất A0

Đóng **góc trap span tổng hợp `(0,0)`** dạng **đúng thiết kế / hết hạn** (nợ bytecode span có chủ
đích, `VBC1 = 53` cố ý; CLI đã có workaround `vi_tri_runtime` ST-240 cho ca thường), kèm caveat:
(a) khi tệp chính che byte-span trap (hoặc span tổng hợp `(0,0)`), VM báo tệp chính sai — ca
`covered` `main.vis:1:23` vs interp `util.vis:1:23`; (b) debug VM đa tệp **đầy đủ** cần **bump
format** (quyết định A0 riêng: sửa `format::Span`, encode/decode/verify, re-pin khoá cache, golden).
**`#99` GIỮ MỞ** do góc module trùng byte-span ST-353a. Không sửa bytecode/VM/CLI, không mở hay
đóng nợ khác, không diff, không merge/push.
