<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-413b — Đóng gói & xuất bản GitHub Pre-Release v2.0.0-beta.1 (VD-487)

- Ngày: 2026-12-08
- Nhánh: `track/v2.0` (commit nền `061f37a9`)
- Tag nguồn (đã tồn tại, không rewrite): `v2.0.0-beta.1` -> `061f37a999e7286b5ad3829c88b56e2cded062b6` (`git rev-parse v2.0.0-beta.1^{commit}` khớp).
- Release: https://github.com/vifast-oss/ViScript/releases/tag/v2.0.0-beta.1

## 1) Kiểm chứng loại phát hành (không chiếm Latest)

`gh release list --repo vifast-oss/ViScript --limit 5`:

```text
ViScript v2.0.0-beta.1 (Pre-Release)	Pre-release	v2.0.0-beta.1	2026-12-08T05:35:33Z
ViScript v1.4.1	Latest	v1.4.1	2026-12-06T05:57:47Z
```

=> `v1.4.1` vẫn là `Latest`; `v2.0.0-beta.1` là `Pre-release` (`--prerelease`).

## 2) Asset đã tải lên (9) + SHA-256

`sha256sum -c SHA256SUMS` PASS 100% (8/8 mục).

```text
1387d5ef4aa193e90e367f9da74477f4ea7d808531db54a0f4239aeb9ba04d18  channel-beta.json
bf5ac1a35fa22f90a694ce17df0a52eb119a369224ff7f2c730649f7cdd641f8  install.ps1
a8bd8533e6ddb74e41ec6b7aecfd80ca005bc117e97893bb9e22aa1eca940d6f  install.sh
a494df4a032345b7370b534123acb8dcb6c2cf049a131064e86e3fac9bbead8d  vis-2.0.0-beta.1-x86_64-pc-windows-msvc.zip
5a9af5b913196ecad01688089e98bc7d10926ec25d5525aa9264023197aa4e30  vis-2.0.0-beta.1-x86_64-unknown-linux-gnu.tar.gz
e485a6037a5c6622dab45327a71c05a284b786d18ba1f8d4795a373698c91af4  viscript-2.0.0-beta.1.vsix
ca1cda8df4888d1f8ef9f1b6cc38f5aea42f44431f532e99a786da1be82a100c  visup-2.0.0-beta.1-x86_64-pc-windows-msvc.exe
6b59b622fb6a958949d2202e87854b92d452897c8260ecbf0716be6975f30fb5  visup-2.0.0-beta.1-x86_64-unknown-linux-gnu
```

Asset phát hành: 8 tệp trên + `SHA256SUMS` (tổng 9).

Ghi chú: `channel-beta.json` gộp 2 target (`x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`), `format=visup-channel1`, `channel=beta`, `version=2.0.0-beta.1`, `date=2026-12-08`.

## 3) Đóng gói

- **ps (Linux x86_64)**, build từ worktree tách rời tại tag `v2.0.0-beta.1@061f37a9` (`/home/ps/vislogs/build-v200-beta1`): `bin/vis-release` (channel beta, url-base GitHub release v2.0.0-beta.1) PASS; `visup` build `--release --features net-sig` (`visup 2.0.0-beta.1`); `bin/vis-vscode-pack --verify` PASS. Artifact/staging ngoài repo (`/home/ps/vislogs/release-v200-beta1/`).
- **psvn (Windows x86_64, `/c/Users/ps/viscript-moi`)**: checkout tag `v2.0.0-beta.1@061f37a9`, chạy `vis-release` + `cargo build --release -p vis-up --features net-sig --bin visup` PASS (`visup 2.0.0-beta.1`); kéo 2 asset Windows + mảnh `channel-beta.json` về `ps`. Sau đó dọn: `git checkout main && rm -rf target && git status --short && df -h /c` => `DIRTY=0` (trên `main`), `C:` còn `65G` (>=20G).
- **mps (macOS arm64, Darwin 27.0.0)**: kiểm khả dụng 1 lần (không polling), không đóng gói macOS trong lượt này; **macOS bổ sung sau**.

## 4) Smoke E2E tải thật từ GitHub Pre-Release

### ps (Linux)
- Tải `install.sh` từ `https://github.com/vifast-oss/ViScript/releases/download/v2.0.0-beta.1/install.sh` vào temp; cài `--version 2.0.0-beta.1 --home "$TMP_E2E/home" --no-modify-path` (không đụng `$HOME`) => PASS.
- `visup --version` => `visup 2.0.0-beta.1`.
- `VISUP_HOME=$TMP_E2E/home visup update beta --dist-server https://github.com/vifast-oss/ViScript/releases/download/v2.0.0-beta.1` => `đã cập nhật beta -> 2.0.0-beta.1 (x86_64-unknown-linux-gnu)`.
- `visup default beta` + `vis --version` => `vis 2.0.0-beta.1`.
- `vis migrate --help` => in usage (`vis migrate [--dry-run] [--write] [--json] <path>`).
- Script ngắn dùng `set{1,2,3}` + `stream().map().collect()` + `dyn Show` chạy `vis run` => in `3`, `3`, `42` (PASS).
- Đã xoá sạch temp (`/tmp/visup-e2e-beta1.*`).

### psvn (Windows)
- Tải `install.ps1` từ release vào temp (`%TEMP%`, không đụng `%USERPROFILE%`); cài `-Version 2.0.0-beta.1 -HomeDir <tmp>\home -NoModifyPath` => PASS.
- `visup.exe --version` => `visup 2.0.0-beta.1`.
- `VISUP_HOME=<tmp>\home visup.exe update beta --dist-server .../v2.0.0-beta.1` => `đã cập nhật beta -> 2.0.0-beta.1 (x86_64-pc-windows-msvc)`.
- `visup.exe default beta` + `visup.exe run beta -- --version` => `vis 2.0.0-beta.1`.
- Xoá sạch temp; `git status --short` trên `main` = rỗng (`DIRTY=0`), `C:` còn `65G` (>=20G).

## 5) Dọn dẹp

- Đã dọn worktree tạm `/home/ps/vislogs/build-v200-beta1` và staging `/home/ps/vislogs/release-v200-beta1/` (sau khi xuất bản).
- Không chạm `origin/main`, không rewrite tag, không sửa mã nguồn Rust.
