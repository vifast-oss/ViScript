<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R128 — Báo cáo ViScript (Phát hành v0.3.0 · đủ web/REPL/game/macOS ba nền tảng)

- **Round:** R128
- **HEAD:** `a54e1e21` (tag `v0.3.0`)
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-510b` trên `main` (bump + tag + asset ba nền tảng + GitHub
  Release + E2E ba máy), đóng gói trên nền đợt web R127 đã merge.
- API-STD giữ **317**/26, `API-CODES` giữ 57; từ v0.2.0 tăng +59 hàm/+6 module.

## 1. Tóm tắt

- **Bump minor 0.2.0 → 0.3.0** đồng bộ toàn workspace: `Cargo.toml`,
  `vis-host-wasm/Cargo.toml`, VSIX `package.json`, hai khoá `Cargo.lock`, khoá
  cache `PHIEN_BAN` (`0.3.0+v030-2026-12-10`, ghim khoá mới `3108c834…`) và các
  test ghim version. Tag annotated `v0.3.0` tại commit bump `a54e1e21`.
- **Cài đặt một dòng thật**: `visup` mặc định trỏ GitHub Releases bản mới nhất
  (`DEFAULT_DIST` thêm `latest/download`), `install.sh`/`install.ps1` sau khi cài
  `visup` tự tải toolchain của kênh stable (hoặc đúng bản ghim qua dist của bản đó)
  và đặt mặc định; `--from-dir`/URL bỏ qua kèm cảnh báo, thử khoá ký được chuyển
  tiếp cho `visup update`. README, web và docs cài đặt viết lại theo luồng này.
- **Asset ba nền tảng từ tag** (13 asset): Linux `.tar.gz`, Windows `.zip`,
  macOS `.tar.gz` cho cả `aarch64` và `x86_64`, `visup` bốn target đều build
  `--features net-sig`, VSIX 0.3.0, installer hai nền, `channel-stable.json`
  bốn target (`date=2026-12-10`) và `SHA256SUMS` 12/12 tự kiểm sau tải về.
- **macOS**: sửa lỗi build `st_mode` (ST-510a) rồi nghiệm thu trên `mps`: build
  native arm64 + gate macOS PASS, cross-build x86_64 PASS, smoke qua Rosetta đạt.
  Binary chưa ký số Apple (máy không có identity); tải bằng curl không dính
  quarantine nên chạy thẳng, ghi chú phát hành nêu cách gỡ khi tải bằng trình duyệt.
- **Web cùng mốc**: site đang sống đã deploy từ đúng cây của tag, gồm sân chơi
  riêng, REPL tích luỹ, mini-game, tour 19 bài và playground nhúng.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| Cổng trước phát hành trên `ps` | gate `--fast`, clippy workspace `-D warnings`, workspace test, `vis-diff` 100k `lech=0`, targets wasm, bench self-test, vscode check/pack: **đều PASS** |
| Cổng trên `psvn` | `gate --fast` **PASS** 4369/4369 @ commit bump |
| Cổng trên `mps` (trước bump, cùng mã nguồn trừ version) | `gate --fast` **PASS** 4429 passed |
| E2E Linux (ps) | một dòng cài từ release latest: tự tải 0.3.0 + đặt mặc định, `vis --version` = 0.3.0, chạy mẫu mặc định/`--vm` đúng, cài lại nhất quán |
| E2E Windows (psvn) | `install.ps1` vào HOME tạm tự cập nhật stable 0.3.0 + mặc định; shim `vis 0.3.0` khi kèm `VISUP_HOME`; chạy mẫu 3 lần giống hệt |
| E2E macOS arm64 (mps) | một dòng cài tự tải `aarch64-apple-darwin` 0.3.0; chạy mẫu mặc định/`--vm` đúng; không dính quarantine |
| macOS x86_64 | cross-build + đóng gói đạt, cài đặt trọn chuỗi qua Rosetta (`vis`/`visup` 0.3.0), chưa có bằng chứng Intel native |
| `SHA256SUMS` | tải từ release tự kiểm **12/12 OK** trên cả ba máy |

## 3. Thay đổi

- Commit bump `a54e1e21` (20 tệp): version và khoá cache, `DEFAULT_DIST`,
  hai installer, README/docs/SPEC/COMPATIBILITY/VISUP/VSCode đồng bộ 0.3.0,
  CHANGELOG mục v0.3.0, `bin/vis-targets` thêm nhánh x86_64-apple-darwin,
  sổ VD-594. Tag/release/asset nằm ngoài git theo quy trình phát hành.

## 4. Cổng

- Đủ bộ theo khuôn phát hành v0.2.0: PASS trên `ps` và `psvn`, gate riêng trên `mps` PASS.
- `vis-diff` 100k `lech=0` giữ nguyên; conformance 577/577 không đổi.

## 5. Kiểm chứng subagent

Fleet phát hành: build arm64 + gate trên `mps`, cross-build x86_64 + smoke Rosetta,
build Windows trên `psvn`, kiểm tra biên dịch apple-darwin cho workspace, thiết kế
patch installer một dòng (đã kiểm chứng thực nghiệm trên HOME tạm với asset thật),
rà soát sổ tay phát hành và toàn bộ tài liệu người dùng. Mọi asset đều được build
từ đúng tag `v0.3.0` và đối chiếu sha256 sau tải về.

## 6. Việc tiếp theo

- Bin-hardening đợt 3 (B `-e`) theo bản đồ v3.
- Nợ: ký số/notarize macOS khi có tài khoản Apple; bằng chứng chạy Intel native
  cho asset x86_64 khi có máy Intel.
