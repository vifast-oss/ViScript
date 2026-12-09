<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký phát hành v0.2.0 — E2E (Sóng 130 / ST-444a / VD-527)

## Phạm vi
- Tag: `v0.2.0` (annotated) @ `215610b705b60a7287cebd662fcc225a1eb0879f` (`origin/main`).
- Release: https://github.com/vifast-oss/ViScript/releases/tag/v0.2.0 (`Latest`, không prerelease).
- Release `v0.1.0`, `v0.1.1` và tag tương ứng giữ nguyên (không rewrite, không xoá).

## Kiểm chứng GitHub Release
- `gh release view v0.2.0 --json tagName,isDraft,isPrerelease,assets`:
  - `tagName=v0.2.0`, `isDraft=false`, `isPrerelease=false`, **9 asset**.
  - `publishedAt=2026-12-09T14:20:58Z`.
- `gh api repos/vifast-oss/ViScript/releases/latest --jq .tag_name` ⇒ `v0.2.0`.

## Asset phát hành (9 asset; `SHA256SUMS` kiểm 8/8 PASS)

| Asset | SHA-256 |
|---|---|
| `vis-0.2.0-x86_64-unknown-linux-gnu.tar.gz` | `b39f9f92c2b14d235201ab59c46c451573b0e34e49ef74016716199ae96f2854` |
| `vis-0.2.0-x86_64-pc-windows-msvc.zip` | `9731f22ebcd45d7817d804bb008d7bb49845c4a2cdc72fff174ed9b4816d8538` |
| `visup-0.2.0-x86_64-unknown-linux-gnu` | `8eee543435c1947f3c9f58b0ce8c13c46a9dd706fd7069a7fbd36a70a6989b36` |
| `visup-0.2.0-x86_64-pc-windows-msvc.exe` | `b5a75553486ac28f10fdfc304198f44fe04bca1ad47ae46b6de44d3eb3fe87cc` |
| `viscript-0.2.0.vsix` | `d1da09146679a2fb4cee41dbbb9d2b72e07c7a3edb3350ae9d7f302571d4b0f5` |
| `install.sh` | `a8bd8533e6ddb74e41ec6b7aecfd80ca005bc117e97893bb9e22aa1eca940d6f` |
| `install.ps1` | `bf5ac1a35fa22f90a694ce17df0a52eb119a369224ff7f2c730649f7cdd641f8` |
| `channel-stable.json` | `b8d028bd0767ca583572f15dd843a02324c8130751d46e04589de4a42ca606dd` |
| `SHA256SUMS` | (manifest; tự kiểm 8/8 PASS) |

`channel-stable.json`: `format=visup-channel1`, `channel=stable`, `version=0.2.0`,
`date=2026-12-09`, hai target `x86_64-unknown-linux-gnu` + `x86_64-pc-windows-msvc`
(URL + archive + sha256 + size).

Archive `vis` chỉ chứa `bin/vis` + 2 giấy phép + `SHA256SUMS`; **không** có `test-child`.
VSIX chứa `extension/package.json` version `0.2.0` + grammar/extension.

## Smoke E2E tải thật

### ps (Linux x86_64)
- Tải `install.sh` từ Release `v0.2.0`, cài `--version 0.2.0 --no-modify-path` vào
  `VISUP_HOME` tạm: **PASS** (`INSTALL_EXIT=0`, `visup 0.2.0`).
- `visup update stable --dist-server .../v0.2.0`: **PASS** (`UPDATE_EXIT=0`,
  `đã cập nhật stable -> 0.2.0 (x86_64-unknown-linux-gnu)`).
- `visup default stable`: **PASS**; `vis --version` = `vis 0.2.0`.
- `vis e2e.vis` → `ok`; `vis run -e 'print(1 + 2)'` → `3`;
  `vis run --interp -e 'print(1 + 2)'` → `3` — parity PASS.
- Temp đã xoá sạch; `VISUP_HOME` thật `~/.visup` không đổi (đã trả default về `0.1.1`).

### psvn (Windows x86_64)
- Tải `install.ps1` từ Release `v0.2.0`, cài `-Version 0.2.0 -HomeDir <temp> -NoModifyPath`:
  **PASS** (`INSTALL_OK=True`, `visup 0.2.0`).
- `visup.exe update stable --dist-server .../v0.2.0`: **PASS**
  (`UPDATE_EXIT=0`, `đã cập nhật stable -> 0.2.0 (x86_64-pc-windows-msvc)`).
- `visup.exe default stable`: **PASS**; `vis.exe --version` = `vis 0.2.0`.
- `vis.exe e2e.vis` → `ok`; `vis.exe --interp e2e.vis` → `ok`;
  shebang `#!...` → `7`; `--interp` shebang → `7` — parity PASS.
- **Bẫy**: Windows PowerShell 5.1 `Set-Content -Encoding utf8` ghi BOM ⇒ `VS0103`.
  Ghi bằng `[IO.File]::WriteAllText(..., UTF8Encoding($false))` thì PASS. Đây là lỗi
  script test, không phải runtime.

## Cổng trước phát hành

| Cổng | Kết quả |
|---|---|
| `gate --fast` (`ps`) @ `215610b7` | **PASS** |
| `gate --fast` (`psvn`) @ `215610b7` | **PASS** (`REMOTE_EXIT=0`, cây sạch) |
| `clippy --workspace --all-targets -D warnings` | **PASS** |
| `cargo test --workspace` | **PASS** |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **lech=0** |
| `vis-targets --wasm` | **PASS** |
| `vis-bench-compare --self-test` | **PASS** 11 case × 5 engine |
| `vis-vscode-check` / `vis-vscode-pack --verify` | **PASS** (`viscript v0.2.0`) |
| `SHA256SUMS` | **8/8 PASS** |

## Sự cố & khắc phục

1. **`visup` thiếu feature `net-sig`**: lượt build đầu dùng
   `cargo build --release -p vis-up --bin visup` (không feature) ⇒ `visup update`
   fail-closed “tải HTTPS yêu cầu build với feature `net-sig`”. Đã build lại **cả hai**
   nền với `--features net-sig`, thay asset `visup-*` + `SHA256SUMS` trên Release.
   **Quy tắc từ nay**: binary phát hành `visup` **bắt buộc** `--features net-sig`.
2. **Cache CDN của URL `releases/download/...`**: sau khi thay asset, URL cũ vẫn trả
   byte cũ ~5 phút dù API đã báo digest mới. Đã chờ cache hết hạn rồi kiểm lại
   `curl` đúng hash mới trước khi chạy E2E. Khi thay asset: `gh release delete-asset`
   + upload lại, rồi **verify bằng tải thật**, không tin `gh release view`.
3. **`install.sh --from-dir` chọn `visup-*` đầu tiên**: nếu thư mục có cả Linux và
   Windows, glob lexical chọn `.exe` trước ⇒ `Exec format error` trên Linux. Với
   offline, dùng thư mục chỉ chứa `visup` đúng nền (hoặc tải asset cụ thể); đã ghi
   vào nợ cải thiện installer.

4. **`CARGO_TARGET_DIR` dùng chung giữa worktree và main**: test binary debug nhúng
   `CARGO_MANIFEST_DIR` của worktree cũ (`/tmp/opencode/wt-v020`); sau khi xoá worktree,
   `gate --fast` trên `main` đỏ 38 ca `vis-syntax` vì không đọc được fixture. Khắc phục:
   xoá `target/debug` (13 GB) và rebuild từ `main`; **quy tắc**: không dùng chung target
   giữa worktree/main, hoặc `cargo clean --profile dev` trước nghiệm thu cuối trên `main`.

## Việc tiếp theo
- Sóng 131: Chặng 2 — `std.bytes` + helper `std.json` (hướng `v0.3.0`).
- Nợ: `std.proc` kill process-group; `install.sh --from-dir` chọn theo target;
  regex chưa cache mẫu; thêm edge test URL/CSV/regex.
