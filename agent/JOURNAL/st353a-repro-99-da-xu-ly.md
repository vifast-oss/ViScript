<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-353a — Repro-first `#99`: Bytecode `Span` không mang file — **đúng thiết kế / hết hạn**, đề xuất A0 đóng kèm caveat

- **Nhánh** `plan/st353a`, worktree `/home/ps/viswt/st353a`, HEAD
  `542323daa257932b2ed237bfc4dcd3b18f54cab2` (`[ST-00] VD-366: chot Song 41 … + VD-367 mo Song 42`).
  Nền giao `main` `3eaf8343f…` (`[ST-00] QUEUE: them 4 hang ST-353a..d`, **con trực tiếp** của HEAD);
  `main` hiện `cba5a09b…` (đã tiến thêm 2 commit docs của ST-353d). `git merge-base main HEAD` = HEAD ⇒
  HEAD là **tổ tiên** của nền; `git diff --stat main..HEAD` chỉ gồm **5 tệp `agent/` docs** — **0 dòng mã
  sản phẩm**. **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane** (R7 — driver/ca/log nằm **ngoài repo**): driver
  `/home/ps/vislogs/st353a-repro-99.sh` (sha256 `940ed51d09edef6eeccfc75b1e0483f049e4971e760c299d46d1b8f8ec859919`),
  4 ca `/home/ps/vislogs/st353a-repro99/{don,mot-module,hai-module,tinh}/`, log repro
  `/home/ps/vislogs/st353a-repro-99.log` (sha256
  `f6e410362799f0d496cd4f3a2e8a076eb8898b99f228b6e0dcd3b6e6757933bd`, kèm `.sha256`), log build
  `/home/ps/vislogs/st353a-build.log` (sha256
  `dc77e0be2e2a129ae65472c538b3e25f74935cff6b0677cf73b88e592a5acd98`), log gate
  `/home/ps/vislogs/st353a-gate-fast.log` (sha256
  `9b3b81840fb875452d01ffc4aa0f795dd73836b0364f3cfb86037f60e535652b`, kèm `.sha256` — chạy lại lần
  cuối sau khi thêm journal này, docs-only ⇒ cùng trạng thái mã).
  `TMPDIR` `/home/ps/vistmp/st353a-tmp`, `CARGO_TARGET_DIR` `/home/ps/vistmp/st353a-target` (đều là
  **đĩa**, ngoài repo). **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**,
  **không** đụng `agent/SO-NO.md` (`#99` giữ nguyên `mở` cho A0 — VD-279/VD-289), **không** cập nhật
  `DECISIONS`/`QUEUE`/SPEC, **không** chạy `vis-diff` (không đổi mã).
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ `/home/ps/.cargo/bin`
  (`RUSTUP_TOOLCHAIN=1.100.0`; `/usr/bin/cargo` 1.93.1 **không** dùng); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa **12 G → 9,3 G** sau build + repro + gate (**> ngưỡng dừng 5 G**).
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40** (38 + `landlock.rs`).

## 1. Repro (binary debug dựng trong worktree)

`cargo build -p vis-cli --bin vis` (profile dev, từ worktree) → `BUILD_EXIT=0` (**40,00 s**). Binary
`/home/ps/vistmp/st353a-target/debug/vis` sha256
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** — **trùng hệt** baseline
ST-347b/ST-348a/ST-349a/ST-350b/ST-351b ⇒ cùng nguồn, build tái lập được.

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
**exit 101**; `vis run` (interp) cùng stderr/exit; `vis check --json` sạch (`ok:true`, cả 2 tệp `[]`).

Bốn ca trong driver (stdout/stderr/exit thô + sha nguồn + sha binary đều trong log):

| ca | đường | chẩn đoán | exit | mã | kết luận |
|---|---|---|---:|---|---|
| `don` (1 tệp) | VM | `main.vis:3:11` | 101 | VS0502 | đúng (tệp chính) |
| `mot-module` | **VM** | **`util.vis:3:5`** | 101 | VS0502 | **đúng tệp** — heuristic ST-240 hoạt động |
| `mot-module` | interp | `util.vis:3:5` | 101 | VS0502 | VM ≡ interp |
| `mot-module` | `check --json` | 2 tệp `[]` | 0 | — | front-end sạch; trap chỉ xuất hiện lúc chạy |
| `hai-module` | **VM** | **`main.vis:4:5`** | 101 | VS0502 | **sai tệp** (xem caveat) |
| `hai-module` | interp | `util.vis:3:5` | 101 | VS0502 | interp đúng ⇒ VM ≠ interp |
| `hai-module` | `check --json` | 3 tệp `[]` | 0 | — | front-end sạch |
| `tinh` | `check --json` | `util.vis` `VS0414` `3:5` | 1 | VS0414 | span **tĩnh** đúng tệp (ST-351b/352a) |
| `tinh` | VM | `util.vis:3:5` | 2 | VS0414 | lỗi front-end chặn trước runtime |

### Cơ chế quan sát được (giải thích tại sao `#99` là nợ có chủ đích, không phải hồi quy)

1. **Bytecode `Span` vẫn không có `file`**: `crates/vis-bytecode/src/format.rs:134` định nghĩa
   `Span { start: u32, end: u32 }` — chỉ offset byte. Trong khi `crates/vis-syntax/src/lex/token.rs:6`
   `Span { start, end, file: u16 }` (ST-114a). `Gen::push` (`codegen/f.rs:69`) **bỏ `file`** khi dựng
   `crate::format::Span { start, end }`. `VBC1` magic, `VERSION = 2`, bảng thẻ và số **53 tag** đều
   **không đổi** — đúng mô tả `#99`.
2. **VM tự nó không biết tệp**: `Vm::new(m, text)` chỉ nhận **một** `text` (tệp chính,
   `run_cmd.rs:233`), `Trap::to_diag(self.text)` đổi byte offset → `dòng:cột` trên tệp chính.
3. **CLI bù bằng heuristic** `vi_tri_runtime` (`run_cmd/ho_tro.rs:10`, ST-240/VD-242 cho nợ `#177`):
   khi trap mang `file = 0`, nếu tệp chính **không chứa** được khoảng byte và **đúng một** module chứa
   ⇒ gán về module đó rồi tính lại `dòng:cột` trên văn bản module. Đây là lý do ca `mot-module` ra
   đúng `util.vis:3:5` **dù bytecode không mang file**.
4. **Đối chiếu ST-351b/ST-352a**: span **tĩnh** (parse/hạ/tyck) dùng `Span.file` nên đã đúng từ
   ST-122/VD-127 — ca `tinh` xác nhận `check --json` báo `util.vis` `VS0414` `3:5`, tệp chính rỗng.
   Repro này **không** làm sai lớp đó; nó chỉ chạm lớp **runtime/VM** mà `#99` mô tả.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã, KHÔNG bump format

`#99` (`agent/SO-NO.md:186`, nguồn `R21 §5`) là **nợ đã biết và có chủ đích**: *"Bytecode `Span` không
mang file — `VBC1` giữ 53; nếu cần debug đa tệp trong VM phải bump format."* Repro **khẳng định** mô tả
đó, không phát hiện gap mới:

- Semantics runtime **không đổi**: trap đúng mã (`VS0502`), đúng exit (`101`), không crash/hang/không
  đọc nhầm bytecode, cache tắt (`--no-cache`) nên không dính artifact cũ.
- Static span **vẫn đúng** (ca `tinh`, ST-351b/352a) — không có hồi quy front-end.
- `VBC1 = 53` tag, `VERSION = 2`, magic `VBC1` **cố ý giữ**; thêm `file` vào bytecode span là **đổi
  định dạng** (bump format + re-pin khoá cache + sửa encode/decode/verify + golden). Đây là quyết định
  kiến trúc **thuộc A0** (`VD-279`: Builder không tự bump format), nằm ngoài phạm vi repro-first này.
- **Blast radius**: giới hạn ở **chẩn đoán runtime đa tệp**; không đụng thực thi, không đụng front-end,
  không đụng cache hit. **Không** đủ tiêu chí DỪNG HOLD.

**Caveat (ghi để A0 cân nhắc, KHÔNG tự mở nợ/sửa mã)**:
- Ca `hai-module`: khi **≥ 2 module** đều đủ dài để chứa byte-span, điều kiện "duy nhất" của
  `vi_tri_runtime` bị loại ⇒ trap rơi về `main.vis:4:5` (**sai tệp**), trong khi interp vẫn đúng
  `util.vis:3:5`. Đây chính là giới hạn của workaround; **debug VM đa tệp đầy đủ (mọi ca) cần bump
  format** — A0 quyết riêng.
- Trap có span tổng hợp `Span::new(0,0)` (một số lệnh `PushUnit`/`Return`/`LoadCaptured` trong
  codegen) luôn nằm trong tệp chính ⇒ vẫn báo `main.vis:1:1`; không phải lỗi mới, cùng lớp `#99`.
- Workaround chỉ nằm ở `vis run` CLI; API thấp `vis_vm::run(m, text)` không có `file_rel`/`files` ⇒
  không tự sửa được file. Không gộp vào `#97`/`#103` (đó là span **tĩnh**, đã đóng).
- Giữ nguyên dòng `agent/SO-NO.md` `#99 = mở` cho A0 cập nhật theo VD-279.

## 3. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (`GATE_EXIT=0`, log
`/home/ps/vislogs/st353a-gate-fast.log` sha256
`9b3b81840fb875452d01ffc4aa0f795dd73836b0364f3cfb86037f60e535652b`): fmt / clippy / R1..R10 / DAG /
self-test case âm / toolchain / release / build / doc-examples / readme-examples / báo cáo R* đều OK;
nextest **3965 run / 3965 passed / 4 skipped** (81,790 s) + doc-test 0 fail;
`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

**Kiểm chứng 0 đổi mã**: `git status --short` rỗng và `git diff --stat` rỗng trước khi commit journal
này; chỉ có commit `[ST-353a]` mang đúng tệp journal này. **Không** chạy `vis-diff` vì không đổi mã.
Đĩa cuối **9,3 G** (> ngưỡng dừng 5 G).

## 4. Đề xuất A0

Đóng `#99` dạng **đúng thiết kế / hết hạn** (nợ bytecode span có chủ đích, `VBC1 = 53` cố ý; CLI đã có
workaround `vi_tri_runtime` ST-240 cho ca thường), kèm caveat mục 2 — đặc biệt:
(a) ca nhiều module trùng byte-span vẫn báo sai tệp và VM ≠ interp, (b) muốn debug VM đa tệp **đầy đủ**
phải **bump format** (quyết định A0 riêng: sửa `format::Span`, encode/decode/verify, re-pin khoá cache,
golden). Giữ nguyên `agent/SO-NO.md` cho A0 cập nhật theo VD-279. Không sửa bytecode/VM/CLI, không mở
hay đóng nợ khác, không diff, không merge/push.
