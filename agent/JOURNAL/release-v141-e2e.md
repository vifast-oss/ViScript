<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký xuất bản GitHub Release v1.4.1 (ST-408c / VD-475)

- **Ngày:** 2026-12-06
- **Tag:** `v1.4.1` (annotated) = `5c57c8b4e97a931e9259e4cd26af0bacf474fc64`
- **HEAD main khi xuất bản:** `c50314241ef0be72b26123c91724e3a5565fb33b` (ST-408a đã land)
- **Release URL:** https://github.com/vifast-oss/ViScript/releases/tag/v1.4.1

## Assets đã đăng tải (`/home/ps/vislogs/release-v141/assets/`)
- `vis-1.4.1-x86_64-unknown-linux-gnu.tar.gz` (sha256 `3e017c6e5c42e00f22ec771cf3e5ba2871a9cd0253022dd8a7e20879c26ee9eb`)
- `visup-1.4.1-x86_64-unknown-linux-gnu` (sha256 `642a14c394714ba95bc97ba4dbd7efc14aa58b70c0da0133cf8f1ecf04888490`)
- `vis-1.4.1-x86_64-pc-windows-msvc.zip` (sha256 `2f95959e0996fbe2d4f74062b2522fdc59229760e3d045493084723c63216cb4`)
- `visup-1.4.1-x86_64-pc-windows-msvc.exe` (sha256 `d38c570595b1c95cfeeddbf99d6a3d2c56b20a865fe157031448924f128df481`)
- `viscript-1.4.1.vsix` (sha256 `88de19602ae6c636a007ae824729ec80092bb2ac76bdd5d770b6806afb7fb42c`)
- `install.sh` (sha256 `a8bd8533e6ddb74e41ec6b7aecfd80ca005bc117e97893bb9e22aa1eca940d6f`)
- `install.ps1` (sha256 `bf5ac1a35fa22f90a694ce17df0a52eb119a369224ff7f2c730649f7cdd641f8`)
- `channel-stable.json` (sha256 `c3337792c1786b1d331c9027e4910b7f19d2f58626fd44ee71f98896091f8c3c`, `date=2026-12-06`, targets linux+windows)
- `SHA256SUMS` (tự kiểm `sha256sum -c SHA256SUMS` PASS cho mọi tệp)

## Đóng gói
- Linux (`ps`, x86_64-unknown-linux-gnu): build tại tag `v1.4.1` (worktree `/home/ps/vislogs/build-v141`) bằng `vis-release --channel stable --url-base .../v1.4.1` + `cargo build --release -p vis-up --features net-sig --bin visup`; `visup --version` = `visup 1.4.1`.
- Windows (`psvn`, x86_64-pc-windows-msvc): build tại tag `v1.4.1` bằng `vis-release` + `cargo build --release -p vis-up --features net-sig --bin visup`; kéo artifact về assets; psvn đã dọn `target` và restore sạch (`DIRTY=0`, `C:` 64G trống).
- macOS (`mps`): **chưa đóng gói** do máy bận (`load 3.90/8.56/7.64 > 3.0`, không polling theo VD-287/VD-475). Ghi chú Release đã nêu "macOS bổ sung sau".

## Smoke E2E tải thật (thư mục tạm, không đụng $HOME/%USERPROFILE%)

### Linux `ps` (PASS)
- `curl -fsSL .../v1.4.1/install.sh | sh -s -- --version 1.4.1 --home "$TMP_E2E" --no-modify-path` => cài `visup` vào temp.
- `$TMP_E2E/bin/visup --version` => `visup 1.4.1`
- `VISUP_HOME=$TMP_E2E visup update stable --dist-server .../download/v1.4.1` => `visup: đã cập nhật stable -> 1.4.1 (x86_64-unknown-linux-gnu)`
- `VISUP_HOME=$TMP_E2E visup default stable` => `visup: default toolchain = 1.4.1`
- `VISUP_HOME=$TMP_E2E vis --version` => `vis 1.4.1`
- Temp đã xoá sạch.

### Windows `psvn` (PASS)
- Tải `install.ps1` từ Release `v1.4.1`, chạy `-Version 1.4.1 -HomeDir <tmp> -NoModifyPath` => cài `visup.exe` vào temp.
- `visup.exe --version` => `visup 1.4.1`
- `VISUP_HOME=<tmp> visup.exe update stable --dist-server .../download/v1.4.1` => `visup: đã cập nhật stable -> 1.4.1 (x86_64-pc-windows-msvc)`
- `VISUP_HOME=<tmp> visup.exe default stable` => `visup: default toolchain = 1.4.1`
- `VISUP_HOME=<tmp> vis.exe --version` => `vis 1.4.1`
- Temp đã xoá sạch.

## Ghi chú
- Không rewrite/re-tag `v1.0.0`–`v1.4.1`. `origin/plan/st309-qa@623f3ba5` giữ nguyên.
- `gate --fast` psvn sau ST-408a: PASS ở lần rerun (`/home/ps/vislogs/st408a-psvn-gate-rerun.log`, exit 0); lần 1 fail do race khóa file tạm build plugin WASI (transient env), không phải http148.
