<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R130 — Báo cáo ViScript (Phát hành v0.4.0 · nhập bàn phím io.read_line)

- **Round:** R130
- **HEAD:** `e06e4546` (tag `v0.4.0`)
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-512a` (bump + tag + asset ba nền tảng + GitHub Release +
  E2E ba máy + deploy web từ tag), trên nền tính năng nhập bàn phím R129.
- API-STD **318**/26 (`io.read_line` mới), `API-CODES` giữ 57; từ v0.2.0 tăng +60 hàm/+6 module.

## 1. Tóm tắt

- **Bump minor 0.3.0 → 0.4.0** đồng bộ workspace, VSIX, hai khoá `Cargo.lock`,
  khoá cache (`0.4.0+v040-2026-12-10`, ghim `afd2855c…`) và các test ghim version.
  Tag annotated `v0.4.0` tại commit bump `e06e4546`.
- **Tính năng chính của mốc**: `io.read_line()` đọc một dòng từ stdin ở bản native,
  ô dữ liệu đầu vào trên sân chơi web đưa dữ liệu qua env `VIS_INPUT` cho host WASM,
  và bài tour Bài 4 nhập từ bàn phím (tour 20 bài).
- **Cài đặt một dòng hoạt động thật**: mọi mặc định tải bản phát hành đều trỏ về
  GitHub Releases của repo (`DEFAULT_DIST` bản mới nhất), `install.sh`/`install.ps1`
  sau khi cài `visup` tự tải toolchain của kênh stable (hoặc đúng bản ghim qua dist
  của bản đó) rồi đặt mặc định; `--from-dir`/URL bỏ qua kèm cảnh báo, khoá ký được
  chuyển tiếp cho `visup update`. README, web và docs cài đặt đã viết lại theo luồng này.
- **Asset ba nền tảng từ tag** (13 asset): `vis` Linux/Windows/macOS arm64+x86_64,
  `visup` bốn target đều `--features net-sig`, VSIX 0.4.0, hai installer,
  `channel-stable.json` bốn target (`date=2026-12-10`), `SHA256SUMS` 12/12 tự kiểm sau tải về.
- **macOS**: binary chưa ký số Apple (máy build không có identity); tải bằng curl
  không dính quarantine nên chạy thẳng, ghi chú gỡ quarantine bằng `xattr -d` khi tải
  bằng trình duyệt. Bản x86_64 đã smoke trọn chuỗi qua Rosetta, chưa có bằng chứng Intel native.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| Cổng trước phát hành trên `ps` | gate `--fast`, clippy workspace `-D warnings`, workspace test, `vis-diff` 100k `lech=0`, targets wasm, bench self-test, vscode check/pack: **đều PASS** |
| Cổng trên `psvn` | `gate --fast` **PASS** 4369/4369 |
| Cổng trên `mps` (trước bump) | `gate --fast` **PASS** 4429 passed |
| E2E Linux (ps) | một dòng cài từ release latest tự tải 0.4.0 + đặt mặc định; bài nhập bàn phím đúng cả mặc định/`--vm`; cài lại nhất quán |
| E2E Windows (psvn) | `install.ps1` vào HOME tạm tự cập nhật stable 0.4.0 + mặc định; chạy mẫu và bài nhập đều đúng; cài lại nhất quán |
| E2E macOS arm64 (mps) | một dòng cài tự tải `aarch64-apple-darwin` 0.4.0; chạy mẫu và bài nhập đúng; không dính quarantine |
| macOS x86_64 | cài đặt trọn chuỗi qua Rosetta đạt (`vis`/`visup` 0.4.0, bài nhập đúng hai engine); checksum khớp bản phát hành |
| `SHA256SUMS` | tải từ release tự kiểm **12/12 OK** |

## 3. Thay đổi

- Commit bump `e06e4546` (21 tệp): version và khoá cache, `DEFAULT_DIST`, hai
  installer, đồng bộ tài liệu/SPEC/COMPATIBILITY/VISUP/getting-started/VSCode,
  CHANGELOG mục v0.4.0, `bin/vis-targets` nhánh x86_64-apple-darwin, VD-596.
  Tag/release/asset nằm ngoài git theo quy trình phát hành.

## 4. Cổng

- Đủ bộ theo khuôn phát hành v0.2.0/v0.3.0: PASS trên `ps`, `psvn` và `mps` (arm64).
- `vis-diff` 100k `lech=0` giữ nguyên; conformance 577/577 không đổi.

## 5. Kiểm chứng subagent

Fleet phát hành: build arm64 + cổng trên `mps`, cross-build x86_64 + Rosetta
(gồm cả cài đặt lại từ release), build/E2E Windows trên `psvn`, thiết kế patch
installer một dòng đã kiểm chứng thực nghiệm trên HOME tạm, rà soát sổ tay phát
hành và toàn bộ tài liệu người dùng. Mọi asset đều build từ đúng tag `v0.4.0`
và đối chiếu sha256 sau tải về.

## 6. Việc tiếp theo

- Bin-hardening đợt 3 (B `-e`) theo bản đồ v3.
- Nợ: ký số/notarize macOS khi có tài khoản Apple; bằng chứng Intel native.
