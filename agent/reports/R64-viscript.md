<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R64 — Báo cáo ViScript (Sóng 130 · phát hành `v0.2.0`)

- **Round:** R64
- **HEAD phát hành:** `215610b7` (tag `v0.2.0`)
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-444a..b` trên `plan/release-v020-tag` — không đổi mã nguồn sản phẩm;
  không đổi VBC1, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 130 phát hành **`v0.2.0`**: tag annotated trên `215610b7`, GitHub Release `Latest`
với **9 asset**, `SHA256SUMS` kiểm 8/8, `channel-stable.json` đủ 2 target Linux +
Windows. E2E cài thật từ Release trên `ps` (Linux) và `psvn` (Windows) PASS:
`visup update stable` → `0.2.0`, `vis --version` = `vis 0.2.0`, file/`-e`/shebang/
`--interp` parity.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0` trên commit phát hành; asset build từ tag.

## 3. Thay đổi

- **Tag/Release**: `v0.2.0` @ `215610b705b60a7287cebd662fcc225a1eb0879f`;
  Release `ViScript v0.2.0`, không draft/prerelease, 9 asset.
- **Asset**: `vis` Linux `.tar.gz` + Windows `.zip`; `visup` Linux + Windows `.exe`;
  `viscript-0.2.0.vsix`; `install.sh`; `install.ps1`; `channel-stable.json` 2 target;
  `SHA256SUMS`.
- **Quy tắc mới**: `visup` phát hành **bắt buộc** `--features net-sig` (nếu thiếu,
  `visup update` fail-closed).
- **Nợ**: `install.sh --from-dir` chọn `visup-*` đầu tiên theo glob; offline phải
  dùng thư mục đúng nền.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps` + `psvn` @ `215610b7`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `vis-vscode-check` / `vis-vscode-pack --verify`: **PASS**.
- `SHA256SUMS`: **8/8 PASS**; E2E tải thật `ps` + `psvn`: **PASS**.

## 5. Ghi chú

- Lượt upload `visup` đầu thiếu `net-sig`; đã rebuild cả 2 nền với feature, thay asset.
- GitHub CDN giữ byte cũ ~5 phút sau khi thay asset; phải verify bằng tải thật.
- Windows PowerShell 5.1 `Set-Content -Encoding utf8` thêm BOM ⇒ `VS0103`; dùng
  `UTF8Encoding($false)`.
- Temp E2E đã xoá; `~/.visup` thật giữ default `0.1.1` (không bị đổi).
- Lượt gate đầu trên `main` sau khi xoá worktree đỏ 38 ca `vis-syntax` do test binary
  debug nhúng `CARGO_MANIFEST_DIR` cũ (`/tmp/opencode/wt-v020`); đã xoá `target/debug`
  (13 GB), rebuild và `gate --fast` PASS. Quy tắc: không dùng chung target dir giữa
  worktree/main hoặc clean dev trước nghiệm thu cuối.

## 6. Việc tiếp theo

- **Sóng 131 (`plan/std-bytes-json`)**: `std.bytes` + helper `std.json` (Chặng 2,
  hướng `v0.3.0`).
- Nợ: `std.proc` kill process-group; `install.sh --from-dir` chọn theo target;
  regex cache mẫu; edge test URL/CSV/regex.
