<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-366b — Repro-first `#99` góc MỚI: VM trap span `(0,0)` trong module phụ — **đúng thiết kế / hết hạn**, đề xuất A0 đóng góc này kèm caveat

- **Nhánh** `plan/st366b`, worktree `/home/ps/viswt/st366b`, HEAD
  `24c28ece76b0a8c227c840c62b46a5679ec75de1` (`[ST-00] VD-392 … + VD-393 mở Sóng 55`).
  Nền giao `main` `10a7f651`; **không** đụng repo chính, **không** merge/push/tag/rebase.
  `git status --short` rỗng trước và sau khi thêm journal này — **0 dòng mã sản phẩm**,
  **0 tệp `crates/`**.
- **Lane** (R7 — driver/ca/log nằm **ngoài repo**): driver
  `/home/ps/vislogs/st366b-repro-99.sh` (sha256
  `b83d9543e278f0190ddc89f341786d70767d511c8a952e38bcfb20bacf9a0ac1`), 4 ca
  `/home/ps/vislogs/st366b-repro99/{mot-module,covered,noarm-module,closure-module}/`, log repro
  `/home/ps/vislogs/st366b-repro-99.log` (sha256
  `bc29990c07fee9ba2b4aa77e78edb8e9028ce6652da657f89768872dca6b3bcb`, kèm `.sha256`), log gate
  `/home/ps/vislogs/st366b-gate-fast.log` (xem §3). Bằng chứng đối chiếu ST-362a:
  `/home/ps/vislogs/st362a-repro-99.log` (sha256 `1598132e…`, journal `st362a-repro-99-goc-trap.md`).
  `TMPDIR` `/home/ps/vistmp/st366b-tmp`, `CARGO_TARGET_DIR`
  `/home/ps/vistmp/final-main-st365a-fix9-target` (đĩa, ngoài repo; tận dụng artifact có sẵn —
  probe `cargo check -p vis-bytecode` 0,88 s, không tăng đĩa). **Không** build lại (VD-289),
  **không** ssh, **không** đụng `agent/SO-NO.md` (`#99` giữ nguyên `mở`), **không** cập nhật
  `DECISIONS`/`QUEUE`/SPEC, **không** chạy `vis-diff` (không đổi mã).
- **Môi trường**: `rustc/cargo 1.100.0`, `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`.
  Binary repro `/home/ps/vistmp/final-main-st365a-fix9-target/debug/vis` sha256
  `cd83c6c4edce899a765bfc0149be71aace385fabfabc6674bc0ccfcc387de2d1` — dựng từ `main`
  `555ec528`; delta `555ec528..10a7f651` **chỉ** `agent/*.md` (docs-only) ⇒ cùng nguồn crate với
  worktree, không cần build lại. Đĩa **8,0 G → 5,4 G** sau repro (vẫn **> ngưỡng dừng 5 G**) →
  **6,5 G** sau gate. R8: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40**.

## 1. Repro (4 ca / 11 lệnh, binary có sẵn — không build)

### 1.1 Audit tĩnh — tại sao "ở module phụ" **không** làm đổi cơ chế `(0,0)`

- `crates/vis-bytecode/src/format.rs:134-137` (sha256 `9b8c3307…`): `Span { start: u32, end: u32 }`
  — **không có `file`** (trong khi `vis_syntax::Span` có `file: u16`); `Gen::push` bỏ `file`.
  Với bytecode, mọi trap — dù sinh ra ở tệp chính hay module phụ — đều chỉ mang một khoảng byte,
  **không mang danh tính tệp**.
- **7 site codegen phát lệnh với `Span::new(0,0)`** (đã kiểm chứng tại worktree hiện hành):
  `codegen.rs:420` (`LoadCaptured`), `:421` (`Assign`), `:425` (`lift_params_opt`), `:426`
  (`than` fallback), `:427` (`Return`), `codegen/gia_tri.rs:16` (`PushUnit`), `codegen/cau.rs:395`
  (`slot`). Đây là **instruction hỗ trợ** (closure capture copy, default param, return/slot), **không
  phải trap số học**; chạy bình thường không trap. Ca `closure-module` dưới đây thi hành đúng các
  lệnh này trong module phụ và chỉ trap biểu thức `x % 0` mang span thật.
- `vi_tri_runtime` (`vis-cli/src/cli/run_cmd/ho_tro.rs:10`, ST-240/VD-242 cho `#177`): nhánh
  `d.span.file == 0` (dòng 25) tính `chinh_cover` (dòng 32); với `end = 0` điều kiện
  `end <= len && is_char_boundary(start/end)` **luôn đúng** với tệp chính ⇒ `chinh_cover = true`
  ⇒ **không** vào nhánh map sang module (dòng 37–44) ⇒ in tên đối số (`main.vis`) tại `1:1`.
  Hành vi này **độc lập** với việc trap phát sinh ở module nào.
- Các đường trap `(0,0)` **thật** khác cũng được kiểm: `vis-vm/src/vm.rs:222` (verify-failure),
  `:349` (`BadIdx`), `vm_frame.rs:495/568/785/912` (frame-test: bytecode hỏng / quá vòng lặp /
  selector error / task cần capture), `rt/sched/frame_ket_thuc.rs:59` (deadlock frame-test).
  Verify-failure cần bytecode hỏng; cache loader `load_verified` **biên dịch lại** khi bytes hỏng
  nên không đẩy diagnostic ra CLI với nguồn hợp lệ. Fallback `vm/exec.rs:54` cần
  `spans.len() < code.len()`, mà verifier cấm. ⇒ **không có trap `(0,0)` phát sinh từ nguồn hợp lệ
  qua `vis run` CLI**, kể cả khi đặt ở module phụ.

### 1.2 Kết quả động

| ca | đường | chẩn đoán | exit | mã | kết luận |
|---|---|---|---:|---|---|
| `mot-module` | VM / interp | `util.vis:3:5` | 101 | VS0502 | trap trong **module phụ**, main ngắn ⇒ heuristic ST-240 map **đúng**; VM ≡ interp |
| `mot-module` | `check --json` | 2 tệp `[]` | 0 | — | front-end sạch |
| **`covered` (ST-362a)** | **VM** | **`main.vis:1:23`** | 101 | VS0502 | main đủ dài **che byte-span** trap ⇒ `chinh_cover=true` ⇒ **sai tệp**, cơ chế tương đương `(0,0)` |
| `covered` | interp | `util.vis:1:23` | 101 | VS0502 | interp đúng ⇒ VM ≠ interp (cùng gốc `#99`) |
| `covered` | `check --json` | 2 tệp `[]` | 0 | — | front-end sạch |
| `noarm-module` | VM / interp | `util.vis:3:5: VS0402` | 2 | VS0402 | tyck **từ chối** `match int` không có nhánh `_` ⇒ không tới trap runtime `$vis_match_no_arm` |
| **`closure-module` (góc mới)** | VM / interp | `util.vis:4:26` | 101 | VS0502 | 7 site `Span::new(0,0)` (LoadCaptured/Assign/Return) chạy **trong module phụ** mà không trap; trap closure `%0` vẫn mang **span thật** ⇒ map đúng, VM ≡ interp |

Không crash/hang; static span sạch (`check --json` ok ở cả ca trap runtime); `VBC1 = 53` tag,
`VERSION = 2`, magic `VBC1` giữ nguyên.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã, KHÔNG bump format

- `#99` (`agent/SO-NO.md:186`, nguồn `R21 §5`) là nợ đã biết và có chủ đích: *"Bytecode `Span`
  không mang file — `VBC1` giữ 53; nếu cần debug đa tệp trong VM phải bump format."* Repro này
  xác nhận thêm một chiều: **đặt trap ở module phụ không tạo ra cơ chế mới** — vì bytecode span
  không có `file`, `vi_tri_runtime` chỉ xét độ dài byte; với `(0,0)` (hoặc byte-span bị tệp chính
  che) nó luôn chọn tệp chính. ST-362a/VD-386 đã chốt góc "trap span tổng hợp" là đã xử lý;
  VD-368 đã chốt gốc `#99` (module trùng byte-span) là gap có chủ đích.
- **Không có gap mới**: mọi trap từ nguồn hợp lệ trong module phụ đều mang byte-span thật và map
  đúng khi tệp chính không che (`mot-module`, `closure-module`); ca sai tệp (`covered`,
  `hai-module`) là **cùng một nguồn** `#99`, đã ghi nhận, không đụng thực thi/front-end/cache hit.
- Thêm `file` vào bytecode span là **đổi định dạng** (bump VBC1 + re-pin khoá cache + sửa
  encode/decode/verify + golden) — quyết định kiến trúc **thuộc A0** (`VD-279`, `VD-289`: Builder
  không tự bump). Blast radius giới hạn ở **chẩn đoán runtime đa tệp**; không đủ tiêu chí DỪNG HOLD.
- **Caveat cho A0**: góc `(0,0)`/`covered`/`module phụ` chỉ là các biểu hiện của cùng gốc `#99`.
  `#99` **vẫn GIỮ MỞ** do góc **module trùng byte-span** đã đo ST-353a (VM `main.vis:4:5` sai,
  interp đúng) và ca `covered`; muốn sửa mọi ca phải bump format. Giữ nguyên dòng
  `agent/SO-NO.md` `#99 = mở`.

## 3. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (`GATE_EXIT=0`; log
`/home/ps/vislogs/st366b-gate-fast.log` sha256
`341c5a7802a5d14c682c467919eab71eae8dd7f5b6b16db14ad990843ce1ee19`; `TMPDIR`/`CARGO_TARGET_DIR`
đĩa riêng, `CARGO_BUILD_JOBS=2`): fmt / clippy / luật R1..R10 / DAG self-test / self-test case âm /
toolchain / release / build / doc-examples / readme-examples / báo cáo R* đều OK; nextest **3971
bắt đầu / 3971 passed / 4 skipped** (66 binaries) + doc-test 0 fail (baseline VD-392 = **3971**);
`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`. Gate chạy **trước** khi thêm
journal này; thay đổi là **docs-only** ⇒ cùng trạng thái mã, không cần chạy lại. **Không** chạy
`vis-diff` vì không đổi mã. `git status --short` rỗng trước khi commit; chỉ commit `[ST-366b]` mang
đúng tệp journal này. Đĩa cuối **6,5 G** (> ngưỡng dừng 5 G).

## 4. Đề xuất A0

Đóng **góc "VM trap span `(0,0)` trong module phụ"** dạng **đúng thiết kế / hết hạn** — cùng gốc
`#99` đã ghi nhận VD-368/VD-386, `VBC1 = 53` cố ý, CLI có workaround `vi_tri_runtime` (ST-240)
cho ca thường — kèm caveat: (a) trap span tổng hợp `(0,0)` hoặc byte-span bị tệp chính che luôn bị
CLI báo về `main.vis` (ca `covered`: VM `main.vis:1:23` vs interp `util.vis:1:23`); (b) debug VM đa
tệp **đầy đủ** cần **bump format** (quyết định A0 riêng: sửa `format::Span`, encode/decode/verify,
re-pin khoá cache, golden). **`#99` GIỮ MỞ** do góc module trùng byte-span ST-353a. Không sửa
bytecode/VM/CLI, không mở hay đóng nợ khác, không diff, không merge/push.
