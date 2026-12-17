<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R197: Sóng 0.10-8 — Pre-Freeze 3-OS & phát hành `v0.10.0`

- **Round:** R197 (nối R196)
- **Mốc mã `H_code`:** `2c910475` (`ST-1273` sửa test `examples-smoke`; mã sản phẩm không đổi từ `396cf73f`); `ST-1271` bump `0.10.0` (`778c9426`), `ST-1272` audit runtime/http (`fee7637d` + `775c18a3` + `60f74a4d`), `ST-1273` finding 3-OS (`d6b5658e`..`2c910475`); **sổ:** `5bca5df2` (`VD-939`, QUEUE 1671, `R197`)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1271`..`ST-1273` **DONE**; `0.10-8` DONE; `v0.10.0` phát hành (tag annotated local `v0.10.0`, đã push `main` + `v0.9.0` + `v0.10.0` theo uỷ quyền chủ dự án); `blocked: []`.

## 1. Bối cảnh & phạm vi

A0 phiên chính tự phê duyệt `VD-937` (uỷ quyền chủ dự án): mở đường `0.10.0`, giữ nguyên bề mặt công khai
(`API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`, `Value` 32B, 0 `unsafe`,
0 dep Cargo mới, không `vis migrate`). Audit runtime/http `ses_d7a23f3edffeubtRhddCVxkuQ6` trả **0 BLOCKER**,
5 IMPORTANT + 4 MEDIUM/hardening; sóng `0.10-8` chuẩn bị phát hành `0.10.0`, vá audit, chạy Pre-Freeze local +
3-OS và chốt sổ. Chủ dự án bổ sung cùng ngày: sau khi phát hành đủ cổng thì push ngay `main` + tag
(chuẩn hoá tại `AGENTS.md` §3, áp dụng cho mọi bản từ `v0.10.0` trở đi).

## 2. Kết quả

- **`ST-1271` (`778c9426`)** — bump workspace/wasm/VS Code/web `0.10.0`; `PHIEN_BAN =
  0.10.0+v010-2026-12-18-0.10-conformance-safety`; khoá cache mới `57fee938…`, giữ `assert_ne` khoá cũ
  `0.9.0` `c54a53a4…`; test phiên bản `st289_version`/`version_workspace`.
- **`ST-1272` (`fee7637d` + `775c18a3` + `60f74a4d`)** — vá audit runtime/http: client/server chỉ cắt OWS
  ASCII (`SP`/`HTAB`; NBSP/Unicode bị từ chối), server request-line đúng một SP + chặn target CTL/`#`/
  absolute thiếu authority (400), client trailer kiểm CTL; `doc_http_date` chặt IMF-fixdate; cap
  `MAX_STR_BYTES` cho `list.join`/`str.upper`/`str.lower` qua funnel `loi()` (raw trap Tier-1 = 0);
  `chia_dong`/`fs.read_lines` giữ CR đơn khớp `str::lines()`; `AsyncNet::accept(0)` chặn đúng;
`#[allow(clippy::permissions_set_readonly_false)]` tại `don_tmp` Windows. Ghi nợ tường minh `0.10.1`:
  MEDIUM TOCTOU symlink đọc fsio chưa vá (không tuyên bố đã đóng).
- **`ST-1273` (`d6b5658e` + `0065f31a` + `b3833181` + `fb1b7257` + `3047858b` + `6dcdc28a` + `b6eaa865` +
  `396cf73f` + `2c910475`)** — vá finding 3-OS Pre-Freeze: `ProcLines` phân loại idle/tổng theo deadline
  sớm hơn (macOS `st950b`), CLI chạy trong luồng stack 64 MiB (Windows `check`/`fmt`/`run` báo VS0201 thay
  vì tràn stack), cfg(unix) import test, `vis-state-check` `as_posix()`, fixture Windows (`ps`, `wasm-suite`),
  test Windows portable (TOML registry escape, gc marker, loopback write, canonicalize workspace root,
  LSP 16 MiB timeout, `examples-smoke` bỏ emoji khỏi grep MSYS, `web-lessons-check.py` thêm `.exe` Windows).
- **Tài liệu/sổ:** `[ST-00]` `5922f757` — `docs/nang-cap-0.9-len-0.10.md`, `CHANGELOG.md`,
  `docs/COMPATIBILITY.md` (§4.3, `VD-939`), `docs/SPEC.md` v0.10.0 (A0 `VD-937` Q1), README/docs/web 5 ngữ;
  `413bccd5`/`01e4b9e4` — `AGENTS.md` §3 quyền push; báo cáo này `R197`, `VD-939`, `QUEUE` 1671 hàng.

## 3. Bằng chứng cổng

- **Local (`H_code` `2c910475`, mã sản phẩm trùng `396cf73f`):**
  - `./vis-dev gate --fast`: **PASS** (`/home/ps/vislogs/gate-v010-final9.log`, sha256 `c0c393c0fc66f5f8e4a355020f66a67af0a7f1ede27b3e28033be634734bd082`,
    L0 test OK).
  - `VIS_DIFF_N=100000 ./bin/vis-diff`: **PASS** `lech=0` (100000 chương trình, chạy 94611, 81.2s;
    `/home/ps/vislogs/visdiff-v010-final.log`, sha256 `1ee64f52…`).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**
    (`/home/ps/vislogs/clippy-v010-final.log`, sha256 `a21aba56…`).
  - `bin/vis-targets`: **PASS** 47+47 ô (`/home/ps/vislogs/targets-v010-final.log`, sha256 `a78c20d5…`).
  - WASI: `bin/vis-wasm-suite --build --runtime node` **30/30** (`wasi-suite-v010-final.log`, sha256
    `d3dccfde…`); `bin/vis-wasm-sem --runtime node` **390/390, coverage 100%** (`wasi-sem-v010-final.log`,
    sha256 `b0336862…`).
  - `bin/vis-web-build --apply`: **PASS** (`web-build-apply-v010-final.log`, sha256 `8fa123ca…`; wasm
    `ad88c8e60393a5a1aa8572a4d2ea85102505ade549ca66695229e9a5e34439ed`, gzip-9 2.013.493 B ≤ 2 MiB).
  - `bin/vis-release-assets --self-test` **PASS** (`029ce742…`), `bash test/visup/install_test.sh` **PASS**
    (`5ca9cf3a…`), `bash test/fixtures/run_fixtures.sh` **71/71 PASS** (`4b7d019c…`); `vis-vscode-check` OK;
    `vis-vscode-pack --verify` **BLOCKED-ENV** (thiếu `editors/vscode/node_modules/vscode-languageclient`
    — waiver, không phải lỗi mã).
- **3-OS (bundle trực tiếp, không push):**
  - `mps` macOS arm64: `./vis-dev gate --fast` **PASS** tại `2c910475`
    (`/home/ps/vislogs/gate-v010-mps-pass6.log`, sha256 `3dbcc02926ebaa8e6fae5575856c0b9e0511881b4fffa401f3163427d373afe8`, `vis-remote-exit=0`, chạy trong worktree
    sạch `/Users/mps/vislogs/v010-wt`; repo chính giữ nguyên 2 tệp untracked vốn có).
  - `psvn` Windows x86_64 MINGW: `./vis-dev gate --fast` **PASS** tại `2c910475`
    (`/home/ps/vislogs/gate-v010-psvn-pass8.log`, sha256 `421647ca6e7ef3d750aa2264e06ebf4e0e32ff505a3eaea72865e0603daa99d5`, 5349/5349 test, 3 skipped,
    `vis-remote-exit=0`).
- **Soak/fuzz:** `bin/vis-soak --log /home/ps/vislogs/soak-v010-final2.log` **10/10 vòng OK**, exit 0,
  `846`s, sha256 `1209178d5717573e898d5b33c0610aac6a7f8dc62e17b8d85523892c655d7ef3`; `vis-parse-fuzz --seconds 300 --seed 20261218`: `38.821.751 ca / 877.055.668 token / 0 vi phạm`
  (`/home/ps/vislogs/fuzz-v010-parse.log`, sha256 `03156c5239c1d163c52a964c9b75c20bbb5f7c9969dfe8b1c79d24f712329afa`); `vis-lex-fuzz --seconds 60 --seed
  20261218`: `6.075.904 ca / 109.390.197 token, 25/25 kind, 0 hỏng` (`/home/ps/vislogs/fuzz-v010-lex.log`, sha256 `39d01e80a45dd813ed9a2d779b6fa5eba95d3043b15c2be9765f90ad3099272d`).

## 4. Phát hành, tag & push

- Tag annotated local `v0.10.0` tạo trên commit chốt phát hành; **không retag** `v0.1.0..v0.9.0`; giữ
  `v0.9.0` (`eadc5d42` → `f9eaeac1`) lịch sử. `vis --version` = `vis 0.10.0`; `visup --version` = `visup 0.10.0`.
- Gộp `--ff-only` nhánh `plan/st1271-0.10-8-release` vào `main`; push `main` + `v0.9.0` + `v0.10.0` lên
  `origin` theo uỷ quyền `AGENTS.md` §3 (`/home/ps/vislogs/push-v010.log`; push thường, không force; không
  tuyên bố tạo GitHub Release/asset mới nếu không thực hiện).
- **Web deploy:** `VIS_BIN=target/release/vis web/server/deploy/vis-web-deploy.sh --apply` áp build `build-20261218082414`, container `healthy`; live `/` 5 ngữ chứa `v0.10.0`, `/guide/reference` chứa `0.10.0`/461 hàm, `/healthz` `{"ok":true}`, wasm `/assets/vis-wasm-run-ad88c8e6.wasm` 200 6.781.909 B sha256 `ad88c8e6…` khớp `web/dist` (log `/home/ps/vislogs/web-deploy-v010.log` sha256 `5a7d56fa…`). Script trả exit 1 chỉ vì check cũ chờ `b64:` (server trả wasm nhị phân magic `0061736d`) — ghi nợ sửa check `0.10.1`.
- **Hạn chế/waiver trung thực:** VSIX pack/verify chưa chạy (thiếu `vscode-languageclient` node_modules);
  TOCTOU fsio MEDIUM ghi nợ `0.10.1`; không chạy soak 24h/fuzz 8h (chế độ phát hành một chu kỳ theo `VD-289`).

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`, `API-STD = 461/29`,
`API-CODES = 59`, R8 `37/40`, max `src/` 883 dòng (`crates/vis-up/src/self_cmd.rs`), `1671` hàng QUEUE (cuối
`ST-1273` DONE), `VD-01..VD-939` (928 mục), tag `v0.9.0`/`v0.10.0` local + đã push. Báo cáo
`R197-viscript.{md,json}` + license, journal `2026-12-18-v0.10.0-release.md`.

## 6. Còn lại & bước kế

- **`0.10.1`:** vá MEDIUM TOCTOU symlink đọc fsio; rà NIT top-level HIR LSP còn ghi nợ; bổ sung VSIX
  pack khi có mạng/node_modules nếu muốn phát hành extension.
- **Quy ước mới:** từ `v0.10.0` trở đi, mọi bản phát hành đủ cổng Pre-Freeze/điều kiện Q0-B đều push ngay
  `main` + tag (và tag chưa đẩy còn thiếu) theo `AGENTS.md` §3; không force/retag cũ.
- **Dọn nhánh/worktree:** xoá nhánh `plan/st1271-0.10-8-release` sau merge/push; khôi phục `psvn`/worktree
  `mps` về `568efd4b`, xoá bundle tạm `/tmp/v010*`.
- **Bước kế:** tiến tới `1.0.0` khi có kế hoạch/duyệt A0 tiếp theo; giữ nguyên hợp đồng công khai đã đóng băng.
