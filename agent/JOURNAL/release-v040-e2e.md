<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký phát hành v0.4.0 — E2E (VD-596 / ST-512a)

## Phạm vi
- Tag: `v0.4.0` (annotated) @ `e06e4546` (commit bump trên `main`).
- Release: https://github.com/vifast-oss/ViScript/releases/tag/v0.4.0 (`Latest`, không prerelease).
- Release `v0.1.0`, `v0.1.1`, `v0.2.0`, `v0.3.0` và tag tương ứng giữ nguyên.

## Kiểm chứng GitHub Release
- `gh release view v0.4.0`: `tagName=v0.4.0`, `isDraft=false`, `isPrerelease=false`, **13 asset**.
- `SHA256SUMS` tải từ release tự kiểm trên thư mục asset đã tải lên: 12/12 OK.

## Asset phát hành (13 asset)

| Asset | SHA-256 |
|---|---|
| `vis-0.4.0-x86_64-unknown-linux-gnu.tar.gz` | `fe43e5ed7b7e935be17fefcab7e812c5b4f6a71bb0f0c282a9261deeb54b6fb7` |
| `vis-0.4.0-x86_64-pc-windows-msvc.zip` | `ba11e451772d98d7d1b64b5c6f3d29db3eff36a2bbee363c18eeffe0949050d9` |
| `vis-0.4.0-aarch64-apple-darwin.tar.gz` | `772c1e1ce36aa6eb4ce6ca406aa551affc0a588ea7a9a79e5aaba61ab51cf19c` |
| `vis-0.4.0-x86_64-apple-darwin.tar.gz` | `c4550351eb6be98074c7ab00360eff26197c04d9f8d21ca31e0180441d28432f` |
| `visup-0.4.0-x86_64-unknown-linux-gnu` | `afdcec2cf612c0475efc287651a750a8d03f615be737bca3b035362cecdd15a6` |
| `visup-0.4.0-x86_64-pc-windows-msvc.exe` | `7995d4af4284f6564b0fa51a11408960a9ca85bb41647f830ab5a27768a9c2ff` |
| `visup-0.4.0-aarch64-apple-darwin` | `60b9cdd5f6bb699880de753becb8862deaebc27ad9b9d9d65160455f6256c70c` |
| `visup-0.4.0-x86_64-apple-darwin` | `898be4e1640c3894e877783616e21d80e4a7ec56a33043d60af17afb387de1b0` |
| `viscript-0.4.0.vsix` | `e062d416d5417b7f5bbb8af76cb9287d2d29a3a65b47f0b5a8a027c5776c1a73` |
| `install.sh` | `33738db3efd4284b6617820c928298a4d2745d500856b9aeccb412d65d316494` |
| `install.ps1` | `5d397929972782897ca28bbc6a4ccc36882fd8cf178a9b0fbf2658a959065fe8` |
| `channel-stable.json` | `17628b5a6e0a44a6d37b8ac7d262145eed465888286b19e49cbec30d57355912` |
| `SHA256SUMS` | `8ac578342e895aeee50385f3389a4370bdbae2511ecbd0b467ff2423c8a42844` |

`channel-stable.json`: `format=visup-channel1`, `channel=stable`, `version=0.4.0`,
`date=2026-12-10`, bốn target `aarch64-apple-darwin`, `x86_64-apple-darwin`,
`x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu` (URL + archive + sha256 + size).

Archive `vis` chỉ chứa `bin/vis` + 2 giấy phép + `SHA256SUMS` nội bộ (đóng gói tái lập bằng `bin/vis-release`).

## Smoke E2E tải thật

### ps (Linux x86_64)
- HOME tạm mới: một dòng `curl …/latest/download/install.sh | sh` tự tải toolchain 0.4.0 và đặt mặc định: **PASS**.
- `vis --version` = `vis 0.4.0`; bài `nhap-ban-phim.vis` với dữ liệu piping Minh/18 ra đúng hai dòng chào ở cả mặc định và `--vm`; chạy lại installer lần hai nhất quán.

### psvn (Windows x86_64)
- HOME tạm mới: tải `install.ps1` từ release latest, chạy `-HomeDir <tạm> -NoModifyPath`: tự cập nhật stable -> 0.4.0 và đặt mặc định, stderr rỗng: **PASS**.
- `visup.exe --version` = `visup 0.4.0`; shim `vis --version` = `vis 0.4.0` khi kèm `VISUP_HOME` của home tạm; bài nhập bàn phím và xin-chao đều đúng; cài lại lần hai vẫn 0.4.0.

### mps (macOS)
- **arm64 native**: một dòng cài đặt tự tải `aarch64-apple-darwin` 0.4.0 và đặt mặc định: **PASS**; chạy bài nhập bàn phím mặc định và `--vm` đúng; cài lại lần hai nhất quán; binary tải bằng curl không dính quarantine (`com.apple.provenance` là thuộc tính duy nhất), chạy thẳng không cần `xattr -d`.
- **x86_64 qua Rosetta**: installer chạy dưới `arch -x86_64` tự tải toolchain `x86_64-apple-darwin` 0.4.0; `vis`/`visup` báo 0.4.0, bài nhập bàn phím đúng ở cả mặc định và `--vm` (`proc_translated=1`). Chưa chạy trên Intel native; ghi chú phát hành giữ mức bằng chứng này.

## Cổng trước phát hành

| Cổng | Kết quả |
|---|---|
| `gate --fast` (`ps`) | **PASS** (smoke 94/94) |
| `gate --fast` (`psvn`) | **PASS** 4369/4369 |
| `gate --fast` trên `mps` (arm64, trước bump) | **PASS** 4429 passed |
| `cargo clippy --workspace --all-targets -D warnings` | **PASS** |
| `cargo test --workspace` | **PASS** |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **lech=0** |
| `vis-targets --wasm`, `vis-bench-compare --self-test`, `vis-vscode-check`, `vis-vscode-pack --verify` | **PASS** |
| `SHA256SUMS` tải từ release | **12/12 OK** |

## Sự cố & khắc phục trong đợt

1. **Installer nhánh ghim gọi sai `update`**: bản tự tải toolchain đầu tiên gọi `visup update <số-bản>` sẽ 404 vì `update` chỉ nhận tên kênh; đã sửa thành `update stable --dist-server <thư mục bản ghim>` rồi `default <bản>` trước khi phát hành, kiểm chứng thực nghiệm cả hai đường kênh và ghim trên HOME tạm.
2. **Bench tự kiểm báo giả do binary release cũ**: `target/release/vis` cũ từ trước đợt đổi chính sách lỗi làm ca `json_roundtrip/vis-interp` báo VS0412; build lại release thì PASS. Bài học: bench mặc định dùng binary release nên phải build mới trước khi chạy.
3. **macOS x86_64 chưa có máy Intel native**: bằng chứng hiện có là build tái lập đúng sha256 và smoke trọn chuỗi qua Rosetta; không tuyên bố PASS gộp Intel native.

## Việc tiếp theo
- Bin-hardening đợt 3 (B `-e`) theo bản đồ v3.
- Nợ: ký số và notarize macOS khi có tài khoản Apple; bằng chứng chạy Intel native cho asset x86_64.
