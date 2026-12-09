<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký phát hành v0.1.1 — E2E (Sóng 113 / ST-427 / VD-507)

## Phạm vi
- Tag: `v0.1.1` (annotated) @ `5b1e15b8e59795324945575f2647308aaa74aae3` (`origin/main`).
- Release: https://github.com/vifast-oss/ViScript/releases/tag/v0.1.1 (`Latest`, không prerelease).
- Release `v0.1.0` và tag `v0.1.0` giữ nguyên (không rewrite, không xoá).

## Kiểm chứng GitHub Release
- `gh release list --repo vifast-oss/ViScript --limit 5`:
  - `ViScript v0.1.1` — `Latest` — `v0.1.1` — `2026-12-09T07:08:08Z`
  - `ViScript v0.1.0` — (không Latest) — `v0.1.0` — `2026-12-08T21:07:08Z`
- `gh api repos/vifast-oss/ViScript/releases/latest` ⇒ `v0.1.1`.
- `gh release view v0.1.1` xác nhận **9 asset**, `isPrerelease=false`.

## Asset phát hành (9 asset; SHA256SUMS kiểm 8/8 PASS)

| Asset | SHA-256 |
|---|---|
| `vis-0.1.1-x86_64-unknown-linux-gnu.tar.gz` | `441279b601ed74a6877b6aae201747bb345c0ae24935ab43af8885e7301035bc` |
| `vis-0.1.1-x86_64-pc-windows-msvc.zip` | `552f87a94440a39612bbadb9512b6ca3c04ead5f11c3228e8618a12189deaf82` |
| `visup-0.1.1-x86_64-unknown-linux-gnu` | `2387794ff5eaf4d2cf820cfdb73b7f39c0fdb64119e1c7688008c1562158faac` |
| `visup-0.1.1-x86_64-pc-windows-msvc.exe` | `934414ba90a04ef7a4071a970ec974956f1fb88ec611340426ec20e7aaffbaa5` |
| `viscript-0.1.1.vsix` | `30cb6e1878d112b1caacf2e92c8f973e8ead9e3329dceb000ff98277f47ffb15` |
| `install.sh` | `a8bd8533e6ddb74e41ec6b7aecfd80ca005bc117e97893bb9e22aa1eca940d6f` |
| `install.ps1` | `bf5ac1a35fa22f90a694ce17df0a52eb119a369224ff7f2c730649f7cdd641f8` |
| `channel-stable.json` | `a1b9b214809c378c1a65193e5cccd2ad90a3845641fa5e01f2551238ce166462` |
| `SHA256SUMS` | (file manifest; tự kiểm `sha256sum -c SHA256SUMS` PASS 8/8) |

`channel-stable.json`: `format=visup-channel1`, `channel=stable`, `version=0.1.1`,
`date=2026-12-09`, hai target `x86_64-unknown-linux-gnu` + `x86_64-pc-windows-msvc`.

## Smoke E2E tải thật

### ps (Linux x86_64)
- Tải `install.sh` từ Release `v0.1.1`, cài `--version 0.1.1 --no-modify-path` vào `VISUP_HOME` tạm: PASS.
- `visup --version` = `visup 0.1.1`; `visup update stable --dist-server .../v0.1.1` PASS; `visup default stable` PASS.
- `vis --version` = `vis 0.1.1`.
- `vis /tmp/e2e.vis` (mặc định VM) → `ok`; `vis run -e 'print(1 + 2)'` → `3`; shebang `#!...` → `7`.
- `--interp` cho cùng stdout `ok` / `3` / `7` — parity PASS.
- Temp đã xoá sạch.

### psvn (Windows x86_64)
- Tải `install.ps1` từ Release `v0.1.1`, cài `-Version 0.1.1 -HomeDir <temp> -NoModifyPath`: PASS (`INSTALL_EXIT=0`).
- `visup.exe --version` = `visup 0.1.1`; `visup.exe update stable --dist-server .../v0.1.1` PASS (`UPDATE_EXIT=0`); `visup.exe default stable` PASS.
- `vis.exe --version` = `vis 0.1.1`.
- `vis.exe <e2e.vis>` (mặc định VM) → `ok`; `vis.exe run -e "print(1 + 2)"` → `3`; shebang → `7`; `--interp` cùng stdout — parity PASS.
- Temp đã xoá sạch. Repo `/c/Users/ps/viscript-moi` trả về `main`, `DIRTY=0`, `df -h /c` còn `46G` (≥ 20G).

### mps (macOS)
- Không đóng gói trong đợt này; macOS bổ sung sau (giữ nguyên ghi chú R46).

## Cổng trước phát hành

| Cổng | Kết quả |
|---|---|
| `gate --fast` (`ps`) | PASS |
| `gate --fast` (`psvn`) | PASS (`GATE_EXIT=0`, cây sạch, `C:` 46G) |
| `clippy --workspace --all-targets -D warnings` | PASS |
| `vis-dag-check` / `vis-vscode-check` / `vis-dev rules` | PASS (24 crate / 5 tầng; 0 `unsafe`) |
| WASI `vis-wasm-sem` / `--suite` / `--conformance` | `390/390` · `28/28` · `400×2` — 0 hỏng |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | `lech=0` (95.471 chương trình chạy, 65,9 s) |
| `fuzz_mutate` / `worker_leak_it` | PASS (0 vi phạm; 0 rò) |
| `test/release/run.sh` / `test/visup/install_test.sh` | PASS |
| Staging `vis-release --channel stable` / `vis-vscode-pack --verify` | PASS |
