<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký phát hành v0.3.0 — E2E (VD-594 / ST-510b)

## Phạm vi
- Tag: `v0.3.0` (annotated) @ `a54e1e21` (commit bump trên `main`).
- Release: https://github.com/vifast-oss/ViScript/releases/tag/v0.3.0 (`Latest`, không prerelease).
- Release `v0.1.0`, `v0.1.1`, `v0.2.0` giữ nguyên.

## Kiểm chứng GitHub Release
- `gh release view v0.3.0`: `tagName=v0.3.0`, `isDraft=false`, `isPrerelease=false`, **13 asset**.
- `SHA256SUMS` tải từ release tự kiểm trên thư mục asset đã tải lên: 12/12 OK.

## Asset phát hành (13 asset)

| Asset | SHA-256 |
|---|---|
| `vis-0.3.0-x86_64-unknown-linux-gnu.tar.gz` | `8dc8efdb9de8920aa507ee707f72794cb30820aea8f751afe43c5028b07f0371` |
| `vis-0.3.0-x86_64-pc-windows-msvc.zip` | `9eacb5a9d96b49da06798dfdd4947767aa6a512e82c60a86dd55df2e064dcd96` |
| `vis-0.3.0-aarch64-apple-darwin.tar.gz` | `a6019450d9a720f16733bbf5967860fd0f9aae65e6cd1664805eda04ac4dc81c` |
| `vis-0.3.0-x86_64-apple-darwin.tar.gz` | `f59bde21d03c7fe068f2ddfcf19460fa24906e856a79d9fe965184b866b23dc9` |
| `visup-0.3.0-x86_64-unknown-linux-gnu` | `a7c137aba14eb9ba4ee3bb0bfbd242b869b03c0e0f9472ab2ce531f0fe0b91a3` |
| `visup-0.3.0-x86_64-pc-windows-msvc.exe` | `472b3557202477edf6654f9669bf88da3035d5d457606c476cfb140047a89561` |
| `visup-0.3.0-aarch64-apple-darwin` | `33d2b1f7cf58ee8fb855f45e6bed43dc78a1f5c44615abd8b4db140b15b15b38` |
| `visup-0.3.0-x86_64-apple-darwin` | `daaf559593b4150c5c17cb354f4f4cf9f884af18e957f94699aac09a32a4e969` |
| `viscript-0.3.0.vsix` | `7aa46d19437d9b36ad3c347d1fd563871ed29e499ddb68f5e156c45e526ed85e` |
| `install.sh` | `33738db3efd4284b6617820c928298a4d2745d500856b9aeccb412d65d316494` |
| `install.ps1` | `5d397929972782897ca28bbc6a4ccc36882fd8cf178a9b0fbf2658a959065fe8` |
| `channel-stable.json` | (xem mục kênh bên dưới) |
| `SHA256SUMS` | `89a97c45434891851aa378ec1f4edb5ff0f578d401f2674478141163c91e2f60` |

`channel-stable.json`: `format=visup-channel1`, `channel=stable`, `version=0.3.0`,
`date=2026-12-10`, bốn target `aarch64-apple-darwin`, `x86_64-apple-darwin`,
`x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu` (URL + archive + sha256 + size).

Archive `vis` chỉ chứa `bin/vis` + 2 giấy phép + `SHA256SUMS` nội bộ (đóng gói tái lập bằng `bin/vis-release`).

## Smoke E2E tải thật

### ps (Linux x86_64)
- HOME tạm mới: một dòng `curl …/latest/download/install.sh | sh` tự tải toolchain 0.3.0 và đặt mặc định: **PASS** (`đã cập nhật stable -> 0.3.0`, `default toolchain = 0.3.0`).
- `vis --version` = `vis 0.3.0`; `vis run vi-du/xin-chao.vis` mặc định và `--vm` đều ra `Xin chào, ViScript!`.
- `visup update stable` + `visup default stable` chạy lại không lỗi.

### psvn (Windows x86_64)
- HOME tạm mới: tải `install.ps1` từ release latest, chạy `-HomeDir <tạm> -NoModifyPath`: tự cập nhật stable -> 0.3.0 và đặt mặc định, stderr rỗng: **PASS**.
- `visup.exe --version` = `visup 0.3.0`; shim `vis --version` = `vis 0.3.0` khi kèm `VISUP_HOME` của home tạm; chạy mẫu 3 lần (mặc định/`--vm`/mặc định) stdout giống hệt.
- Chạy installer lần hai trên cùng home tạm: vẫn 0.3.0.

### mps (macOS)
- **arm64 native**: một dòng cài đặt vào HOME tạm tự tải `aarch64-apple-darwin` 0.3.0 và đặt mặc định: **PASS**; `vis --version`/`visup --version` đều 0.3.0; chạy mẫu mặc định và `--vm` đúng; cài lại lần hai nhất quán. Binary tải bằng curl chỉ có `com.apple.provenance`, không dính quarantine, chạy thẳng không cần `xattr -d`.
- **x86_64 qua Rosetta**: installer chạy dưới `arch -x86_64` tự tải toolchain `x86_64-apple-darwin` 0.3.0; `vis`/`visup` báo 0.3.0, chạy mẫu mặc định và `--vm` đúng qua Rosetta (`proc_translated=1`). Chưa chạy trên Intel native; ghi chú phát hành giữ nguyên mức bằng chứng này.

## Cổng trước phát hành

| Cổng | Kết quả |
|---|---|
| `gate --fast` (`ps`) | **PASS** (smoke 92/92) |
| `gate --fast` (`psvn`) | **PASS** 4369/4369 |
| `gate --fast` trên `mps` (arm64, ở commit trước bump) | **PASS** 4429 passed |
| `cargo clippy --workspace --all-targets -D warnings` | **PASS** |
| `cargo test --workspace` | **PASS** |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **lech=0** |
| `vis-targets --wasm`, `vis-bench-compare --self-test`, `vis-vscode-check`, `vis-vscode-pack --verify` | **PASS** |
| `SHA256SUMS` tải từ release | **12/12 OK** |

## Sự cố & khắc phục trong đợt

1. **Build macOS fail `st_mode`**: bản hiện hành không biên dịch được trên macOS vì `st.st_mode` là `u16` ở đó; đã sửa ép kiểu `as u32` trước đợt phát hành (ST-510a) và nghiệm thu build + gate trên `mps`.
2. **`visup update` không tự đặt mặc định và mặc định dist thiếu `latest/download`**: đã sửa `DEFAULT_DIST` và cho installer tự tải toolchain + đặt mặc định (VD-594 mục 5); E2E một dòng cả máy mới lẫn cài lại đều đạt trên ba máy.
3. **`SHA256SUMS` tự tham chiếu**: lần sinh đầu liệt kê cả chính file đích nên tự kiểm lệch một dòng; sinh lại bằng danh sách tệp lập trước khi ghi.

## Việc tiếp theo
- Bin-hardening đợt 3 (B `-e`) theo bản đồ v3.
- Nợ: ký số và notarize macOS khi có tài khoản Apple; bằng chứng chạy Intel native cho asset x86_64.
