<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R161 — Báo cáo đóng băng `v0.5.0` (ST-827..828, tái kiểm 3-OS trên `H_code`)

- **Round:** R161 (nối R160; A0 đã chốt `VD-850..862` tại `d2d34c9a`)
- **H_code:** `0f5bd4f2` (mã 3-OS đo tại mốc này; các commit sau chỉ đổi tài liệu/script đóng gói)
- **H_release:** commit `[ST-00]` nhãn + R161 này (con của `bf60bcff` — mốc QUEUE `1363`)
- **Ngày:** 2026-12-14
- **Trạng thái:** `v0.5.0` **đã đóng băng, chờ tag** (`VD-862` Conditional GO); chưa tạo tag/Release

## 1. Tổng quan chặng đóng băng

| Task | Commit | Nội dung | Kiểm chứng |
|---|---|---|---|
| **ST-827** | `b9ffbd37`, `d62c6988`, `f845c17e`, `e1b9c961` | Tắt quick-fix `VS0402` dò chuỗi thuần (`VD-859`); sửa bug `date=1970-01-01` trong `bin/vis-release` (điền ngày UTC thật) | `lsp_code_action` 17/17 (gồm test 5 ca khoá VS0402); `test/release/run.sh` PASS với assert `date != 1970-01-01` |
| **ST-828** | `0f5bd4f2` | Áp đúng 5 dòng WASI oracle (`VD-860`): TSV `:29,37,317,472,473`, `ORACLE_SHA=7f3960be…a738`; tái kiểm 3-OS trên `H_code` | `vis-targets --wasm` sem 390/390 `rc=0`; Linux/macOS/Windows PASS (mục 3) |
| **[ST-00]** | `bf60bcff` + commit này | QUEUE `1363` hàng (ST-827/828 DONE); đổi nhãn đóng băng; báo cáo này | `report-check`/`state-check`/`docs-check` PASS |

## 2. Bất biến & phạm vi

Giữ nguyên toàn bộ bất biến phát hành: `VBC1 VERSION = 2`, `Value` 32B, `API-STD = 419/27`,
`API-CODES = 57`, 0 `unsafe`, 1 dep ngoài duy nhất `regex-lite` (`VD-521`), `R8 ≤ 40`.
Chặng này không đổi compiler/runtime/VM; thay đổi mã duy nhất là gỡ đường sinh
quick-fix của LSP, logic `date` trong script phát hành và hằng `ORACLE_SHA` trong
`bin/vis-wasm-sem`.

## 3. Cổng và kiểm chứng (tại `H_code = 0f5bd4f2`)

- **Linux `ps`**: `./vis-dev gate --fast` **PASS** (`hcode-gate-fast2.log`);
  `VIS_DIFF_N=100000 ./bin/vis-diff` **lech=0** (`hcode-vis-diff.log`);
  `./bin/vis-parity-sem --with-conformance` **1088/0** (`hcode-parity.log`);
  `./bin/vis-targets --wasm` sem **390/390**, suite 30/30, conformance 404×2, `rc=0`
  (`vis-targets-wasm-st828.log`, kiểm độc lập hai lượt khớp);
  `./bin/vis-vscode-check` **PASS**; `cargo test -p vis-lsp` **PASS**;
  `cargo test -p vis-host-linux` **PASS** (Landlock 21/21).
- **macOS `mps`**: `bin/vis-gate-macos --full` **PASS `rc=0`** (`hcode-gate-macos-full.log`,
  nextest 4875/4875, WASI suite node đạt).
- **Windows `psvn`**: `bin/vis-gate-windows --full` **PASS `rc=0`**
  (`hcode-gate-windows-run.log`; core 49/0, sqlite 48 pass + 1 EXPECTED_RED đã biết).

Lưu ý vận hành: đợt cổng đầu tiên đỏ vì hết quota ghi `/tmp` trên `ps` (EDQUOT),
không phải hồi quy mã; đã dọn vùng tạm và chạy lại xanh toàn bộ.

## 4. Đóng gói 13 asset

- `bin/vis-release-assets` lắp 13 asset từ stage 4 host + `.vsix` có sẵn, fail-closed:
  kiểm sha/size khớp channel, ruột archive, Identity + closure của `.vsix`, `date`
  channel thống nhất và ≠ `1970-01-01`, tự kiểm `SHA256SUMS` 12/12 trước khi chốt.
  Kiểm giả lập với stage giả đạt PASS và mọi ca âm (thiếu/sai lệch) đều dừng đúng.
- `.vsix` đóng bằng `bin/vis-vscode-pack --verify` (bắt buộc `npm install` trước:
  gói chứa dependency closure của `vscode-languageclient`).
- Runbook ngày tag: [`docs/phat-hanh-v0.5.0.md`](../../docs/phat-hanh-v0.5.0.md).
- **Đã lắp và kiểm sống** (cập nhật sau khi báo cáo phát hành lần đầu):
  13 asset tại `/home/ps/vislogs/release-v0.5.0/assets/` (`sha256sum -c` 12/12 OK,
  channel `date=2026-12-13`, đủ 4 target). Kiểm sống cục bộ: `visup update stable`
  qua HTTP localhost tải toolchain `0.5.0` và `install.sh` cài từ dist cục bộ đều
  cho `vis 0.5.0` chạy thật. Tag/Release chờ xác nhận cuối của chủ dự án.

## 5. Nợ còn sau `v0.5.0` (không chặn đợt này)

- Quick-fix `VS0402` viết lại trên CST (`ST-829`, `v0.5.1`); guard thân thiện cho
  `visup update` (`ST-829`).
- REPL state bền (`ST-830`) và preflight `BLOCKED-ENV` (`ST-830`, `VD-860` đã duyệt thiết kế).
- Khép soundness biên HOF + `ADR-019` (`ST-831`).
- Phủ `MsgId` toàn bộ + mã Warning mới dời `v0.6.0` (`VD-858`/`VD-860` giữ nguyên cho `v0.5.0`).
- CSPRNG host Windows giữ known-limitation `VS0604` cho `v0.5.0` (`VD-860`).

## 6. Việc chủ dự án chốt bước cuối

1. Xác nhận kết quả Bước 4 (13 asset thật + `sha256sum -c` 12/12 + smoke sống
   `install.sh`/`visup update stable`) rồi bấm nút cuối:
   `git tag -a v0.5.0` + `gh release create v0.5.0` đủ 13 asset (không draft/prerelease).
2. Sau khi Release thành Latest: đổi nốt nhãn pha T (link `tag/v0.5.0`, tên
   `viscript-0.5.0.vsix`, output mẫu `vis 0.4.0`) bằng một commit `[ST-00]` riêng.
