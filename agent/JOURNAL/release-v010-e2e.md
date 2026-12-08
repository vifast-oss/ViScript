<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký phát hành v0.1.0 — E2E (Sóng 107 / ST-416d / VD-494)

## Phạm vi
- Tag: `v0.1.0` (annotated) @ `0c1d87821fb34a268dc809b7a03f6713910f7526` (`origin/main`).
- Release: https://github.com/vifast-oss/ViScript/releases/tag/v0.1.0 (`Latest`, không prerelease).
- Xác nhận: `gh release list --repo vifast-oss/ViScript --limit 5` => chỉ 1 release `ViScript v0.1.0` — `Latest` — `v0.1.0` (2026-12-08T21:07:08Z).

## Đồng bộ tag (bắt buộc trước build)
- `ps` và `psvn`: `git tag -l | xargs -r git tag -d && git fetch origin --prune --prune-tags --tags --force && git checkout main && git pull --ff-only origin main`.
- Xác minh: `git rev-parse v0.1.0^{commit}` = `0c1d87821fb34a268dc809b7a03f6713910f7526` (OK trên cả ps/psvn).

## Asset phát hành (9 asset; SHA256SUMS kiểm 8/8 PASS)

| Asset | SHA-256 |
|---|---|
| `vis-0.1.0-x86_64-unknown-linux-gnu.tar.gz` | `7e421836fd01ab3dcaf1d1485feccb4bc93364dfeeb468ab0ff2d7e15ee4c8ca` |
| `vis-0.1.0-x86_64-pc-windows-msvc.zip` | `b63733e04ed5c57c3bdd148d56fab159e991159e3123c13c888f211ad47bc618` |
| `visup-0.1.0-x86_64-unknown-linux-gnu` | `71b3b7bf9a5fe2849f8203c16e1b860a064d442e1fa487ef257bfdacb2f444ba` |
| `visup-0.1.0-x86_64-pc-windows-msvc.exe` | `0da594a8ae561bb31590a3feeea3fba375050a66855be23d4655c77ceccc0bd4` |
| `viscript-0.1.0.vsix` | `30bc853605f06ebc144118ab3cac9804d39755b1a1b5c880f19aac26d3143352` |
| `install.sh` | `a8bd8533e6ddb74e41ec6b7aecfd80ca005bc117e97893bb9e22aa1eca940d6f` |
| `install.ps1` | `bf5ac1a35fa22f90a694ce17df0a52eb119a369224ff7f2c730649f7cdd641f8` |
| `channel-stable.json` | `92819bce40eb739ff7a9d8b3d9326af36fbd35620b2269de9d4ccf0506ee1c0d` |
| `SHA256SUMS` | (file manifest; tự kiểm `sha256sum -c SHA256SUMS` PASS 8/8) |

## Smoke E2E tải thật

### ps (Linux x86_64)
- Tải `install.sh` từ release `v0.1.0`, cài `--version 0.1.0 --no-modify-path` vào `VISUP_HOME` tạm: PASS.
- `visup --version` = `visup 0.1.0`.
- `visup update stable --dist-server https://github.com/vifast-oss/ViScript/releases/download/v0.1.0` PASS (ghi chú: `visup update stable` mặc định không `--dist-server` trả 404 manifest trong thử nghiệm; cập nhật bằng `--dist-server` tới release v0.1.0 PASS).
- `visup default stable` PASS; `vis --version` = `vis 0.1.0`.
- Kịch bản v0.1.0 (set/stream/dyn Show + spawn/chan(0) rendezvous, `VIS_WORKERS=4`) chạy interp và `--vm`: stdout `2 / 6 / ok / 7` khớp nhau — PASS.
- Temp đã xoá sạch.

### psvn (Windows x86_64)
- Tải `install.ps1` từ release `v0.1.0`, cài `-Version 0.1.0 -NoModifyPath` vào `VISUP_HOME` tạm: PASS.
- `visup.exe --version` = `visup 0.1.0`; `visup.exe update stable --dist-server .../v0.1.0` PASS; `visup.exe default stable` PASS.
- `vis.exe --version` = `vis 0.1.0`; script mẫu `print("ok")` PASS.
- Temp đã xoá sạch. Repo `/c/Users/ps/viscript-moi` trả về `main`, `git status --short` = rỗng (`DIRTY=0`), `df -h /c` còn `65G` (>=20G).

### mps (macOS)
- Không đóng gói trong đợt này (không chờ/polling); **macOS bổ sung sau**.
