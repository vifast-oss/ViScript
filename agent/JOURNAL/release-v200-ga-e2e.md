<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký phát hành v2.0.0 GA — E2E (Sóng 106 / ST-415b / VD-491)

## Phạm vi
- Tag: `v2.0.0` (annotated) @ `f7b89b39e5236447f915f95bd94a4cb37ca73dcc` (`origin/main`).
- Release: https://github.com/vifast-oss/ViScript/releases/tag/v2.0.0 (`Latest`, không prerelease).
- Bản pre-release giữ nguyên: https://github.com/vifast-oss/ViScript/releases/tag/v2.0.0-beta.1.
- Bản bảo trì 1.x giữ nguyên: https://github.com/vifast-oss/ViScript/releases/tag/v1.4.1 (nhánh `origin/release/v1.4` @ `03d3725f`).

## Kiểm chứng GitHub Release
- `gh release list --repo vifast-oss/ViScript --limit 5`:
  - `ViScript v2.0.0` — `Latest` — `v2.0.0` — `2026-12-08T08:41:19Z`
  - `ViScript v2.0.0-beta.1 (Pre-Release)` — `Pre-release` — `v2.0.0-beta.1` — `2026-12-08T05:35:33Z`
  - `ViScript v1.4.1` — (không Latest) — `v1.4.1` — `2026-12-06T05:57:47Z`

## Asset phát hành (9 asset; SHA256SUMS kiểm 8/8 PASS)

| Asset | SHA-256 |
|---|---|
| `vis-2.0.0-x86_64-unknown-linux-gnu.tar.gz` | `92bfad5769ea0a627b6d51819a4c0994a496d17ab73b4c5a1ed6788d0708d5df` |
| `vis-2.0.0-x86_64-pc-windows-msvc.zip` | `c3c55e4b3ba17356df2384fcf7f4a9ffef4e7a95554aca37e102e56a9cc166d5` |
| `visup-2.0.0-x86_64-unknown-linux-gnu` | `272f7a01ffecf51e5cbd3a5a5dd797982e4238f99909e0cd739a3b2be3d43f3e` |
| `visup-2.0.0-x86_64-pc-windows-msvc.exe` | `52a18936ce6f881e85f8c35cc2a764c865567ad818c4a98779ceca8191d718bb` |
| `viscript-2.0.0.vsix` | `e60967492061f931153acdcd2bed1e6834d645ec32fe3184c7186ab749eb76dd` |
| `install.sh` | `a8bd8533e6ddb74e41ec6b7aecfd80ca005bc117e97893bb9e22aa1eca940d6f` |
| `install.ps1` | `bf5ac1a35fa22f90a694ce17df0a52eb119a369224ff7f2c730649f7cdd641f8` |
| `channel-stable.json` | `9ef09f2c7f319a95eef38d2597c602f4ac5ee411bbf3531eb44c3502bdc1d19f` |
| `SHA256SUMS` | (file manifest; tự kiểm `sha256sum -c SHA256SUMS` PASS 8/8) |

## Smoke E2E tải thật

### ps (Linux x86_64)
- Tải `install.sh` từ release `v2.0.0`, cài `--version 2.0.0 --no-modify-path` vào `VISUP_HOME` tạm: PASS.
- `visup --version` = `visup 2.0.0`; `visup update stable --dist-server https://github.com/vifast-oss/ViScript/releases/download/v2.0.0` PASS; `visup default stable` PASS.
- `vis --version` = `vis 2.0.0`; `vis migrate --help` PASS.
- Kịch bản v2.0 (set/stream/dyn Show + spawn/chan(0) rendezvous, `VIS_WORKERS=4`) chạy interp và `--vm`: stdout `2 / 6 / ok / 7` khớp nhau — PASS.
- Temp đã xoá sạch.

### psvn (Windows x86_64)
- Tải `install.ps1` từ release `v2.0.0`, cài `-Version 2.0.0 -NoModifyPath` vào `VISUP_HOME` tạm: PASS.
- `visup.exe --version` = `visup 2.0.0`; `visup.exe update stable --dist-server .../v2.0.0` PASS; `visup.exe default stable` PASS.
- `vis.exe --version` = `vis 2.0.0`.
- Temp đã xoá sạch. `git status --short` = rỗng (`DIRTY=0`), `df -h /c` còn `65G` (>=20G).

### mps (macOS)
- Chỉ kiểm 1 lần, không polling: macOS chưa đóng gói trong đợt này; **macOS bổ sung sau**.
