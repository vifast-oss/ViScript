<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# VISUP — Trình quản lý đa phiên bản ViScript (v2, `ADR-026`)

`visup` quản lý nhiều phiên bản/kênh ViScript trong một máy, tương tự `rustup`. Toàn bộ dữ liệu
nằm trong **một gốc duy nhất** `$VIS_HOME` (mặc định `~/.vis` trên Unix, `%USERPROFILE%\.vis` trên
Windows) — không còn `VISUP_HOME`, `~/.visup`, `vis-toolchain.toml` hay `.vis-version`.

## Cài đặt nhanh

### Linux / macOS (`install.sh`)

```sh
# xem kế hoạch (không đụng đĩa)
sh install.sh --dry-run

# cài ngoại tuyến từ thư mục có visup + SHA256SUMS
sh install.sh --from-dir ./dist --home "$HOME/.vis" --no-modify-path

# cài trực tuyến (tải kênh stable, xác thực SHA-256 bắt buộc)
sh install.sh --version stable --dist-server https://github.com/vifast-oss/ViScript/releases/download

# cài trực tuyến từ URL trực tiếp (bắt buộc --sha256 hoặc .sha256/SHA256SUMS cùng URL)
sh install.sh --url https://example.invalid/visup --sha256 <64-hex>
```

Tuỳ chọn: `--version`, `--dist-server`, `--home`, `--key`, `--from-dir`, `--url`, `--sha256`,
`--dry-run`, `--no-modify-path`, `--no-toolchain`, `-h|--help`.

Installer tự chọn tệp profile theo `$SHELL` (`zsh` → `~/.zshrc`, `bash` → `~/.bashrc` nếu có,
còn lại `~/.profile`) và in rõ lệnh nạp `PATH`.

### Windows (`install.ps1`)

```powershell
.\install.ps1 -DryRun
.\install.ps1 -FromDir .\dist -HomeDir $env:USERPROFILE\.vis -NoModifyPath

# cài trực tuyến (TLS 1.2, xác thực SHA-256 bắt buộc)
.\install.ps1 -Version stable -DistServer https://github.com/vifast-oss/ViScript/releases/download

# cài trực tuyến từ URL trực tiếp
.\install.ps1 -Url https://example.invalid/visup.exe -Sha256 <64-hex>
```

Tuỳ chọn: `-Version`, `-DistServer`, `-HomeDir`, `-Key`, `-FromDir`, `-Url`, `-Sha256`, `-DryRun`,
`-NoModifyPath`, `-NoToolchain`, `-Help`. Khi thay `visup.exe` đã có, installer đổi tên bản cũ
sang `visup.exe.old` rồi mới ghi bản mới (an toàn cho tiến trình đang giữ tệp).

### Cài trực tuyến từ GitHub Release (curl / irm)

Installer cài `visup` rồi gọi `visup install stable` để tải toolchain mới nhất từ kênh
`visup-channel2` (đủ cả `vis` lẫn `visup`) và đặt làm mặc định:

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

Ghim đúng một bản: thêm `--version <x.y.z>` (sh) hoặc `-Version <x.y.z>` (PowerShell); khi chạy
qua pipe phải chuyển cờ sau `-s --`, ví dụ
`curl -fsSL …/install.sh | sh -s -- --version 0.8.0`. Muốn chỉ cài `visup` mà chưa tải toolchain:
thêm `--no-toolchain` / `-NoToolchain` rồi tự chạy `visup install stable`.

> Chế độ mạng bắt buộc xác thực SHA-256 trước khi cài (`SHA256SUMS` từ dist hoặc
> `--sha256`/`-Sha256`). Nếu không có hash tin cậy, trình cài sẽ từ chối.

## Bố cục `$VIS_HOME`

Mặc định: `~/.vis` (hoặc `%USERPROFILE%\.vis` trên Windows). Có thể ghi đè bằng `VIS_HOME`.

```text
$VIS_HOME/
  bin/
    visup
    vis        # shim/proxy (multi-call)
  toolchains/
    <spec>-<target>/
      bin/vis(.exe)
      LICENSE-*
      SHA256SUMS
      manifest.json   # metadata toolchain (không phải manifest.json gói cũ đã gỡ)
      components/
        <name>/...
  store/
    pkg/         # Global Store bất biến: <name>@<ver>/ + .vis-tree.sha256
    tmp/         # staging ghi nguyên tử -> rename vào store/pkg
  channels/
    stable
    beta
  cache/       # cache gói/registry/index (ST-880b)
  downloads/
  tmp/
  settings.toml
```

`settings.toml` nhận các khoá: `default_toolchain`, `dist_server`, `default_registry`,
`auto_install` và `[overrides]` theo thư mục.

## Phân giải toolchain (ưu tiên 5 bậc)

Khi chạy `vis ...` (proxy `visup`), toolchain được chọn theo thứ tự:

1. `+spec` ở đối số đầu tiên (ví dụ `vis +0.8.0 run app.vis`) — chỉ áp dụng một lần.
2. Biến môi trường `VIS_TOOLCHAIN`.
3. `override` theo thư mục (`visup override set ...`).
4. `vis.toml` của dự án — mục `[toolchain] vis = "…"` — tìm ngược từ CWD tối đa 8 bậc cha, dừng ở
   `.git`, `$HOME`, gốc hệ thống hoặc symlink (không leo qua biên).
5. `default_toolchain` trong `settings.toml` (`visup default ...`).

Nếu toolchain được chọn chưa cài và `auto_install = true` (trong `settings.toml`) hoặc biến
`VIS_AUTO_INSTALL=1`, proxy tự tải bản đó từ `dist_server`/channel2 rồi chạy. Khi không bật
`auto_install`, `visup` báo lỗi rõ và gợi ý `visup install <spec>`.

## Ghim phiên bản trong dự án

`vis.toml` (cùng tệp với manifest gói/đặc tả dự án):

```toml
[toolchain]
vis = "0.8.0"     # hoặc "stable" / "beta" / "nightly"
```

## Bảng lệnh CLI

| Lệnh | Mô tả |
|---|---|
| `visup install <ver\|channel> [--dist-server <url>] [--key <64-hex>]... [--allow-unsigned]` | Cài trực tuyến từ `visup-channel2`; alias cũ `visup toolchain install` |
| `visup toolchain install <spec> (--from-dir <dir> \| --from-archive <file>) [--force]` | Cài ngoại tuyến từ thư mục/archive `.tar.gz`/`.zip` |
| `visup check [<ver\|channel>] [--dist-server <url>] [--key <64-hex>]... [--allow-unsigned]` | So bản mới nhất trên kênh với bản đã cài (không ghi đĩa) |
| `visup update [<kênh>] [--dist-server <url>] [--key <64-hex>]... [--allow-unsigned] [--allow-downgrade]` | Cập nhật từ kênh; idempotent nếu đã cài đúng bản. Mặc định **chặn hạ cấp** so với bản đã chọn (dùng `--allow-downgrade` khi chủ đích hạ cấp). |
| `visup doctor [--json]` | Kiểm tra sức khoẻ: `VIS_HOME`, toolchain đang chọn, shim, đặc tả, số gói đã cài |
| `visup toolchain uninstall <spec> [--force]` | Gỡ toolchain (chặn gỡ default nếu thiếu `--force`) |
| `visup toolchain list [--json]` | Liệt kê toolchain đã cài |
| `visup default [<spec>]` | Xem/đặt toolchain mặc định |
| `visup override set <spec> [--path <dir>]` | Ghim override theo thư mục |
| `visup override unset [--path <dir>]` | Gỡ override |
| `visup override list` | Liệt kê override |
| `visup show [--json]` | Hiển thị trạng thái visup/toolchain đang hoạt động |
| `visup which vis` | In đường dẫn `vis` đang được chọn |
| `visup run <spec> [--] <args...>` | Chạy tạm với toolchain chỉ định |
| `visup verify [<spec>]` | Kiểm tra SHA256SUMS toolchain |
| `visup self update [--dist-server <url>] [--key <64-hex>]... [--allow-unsigned] [--allow-downgrade]` | Tự cập nhật 1 lệnh từ `channel-stable.json` (`visup` asset trong channel2); vẫn hỗ trợ `--from-file`/`--url`/`--sha256`/`--sig`. `--url` không có `--key`/`VISUP_DIST_KEY` bắt buộc `--sha256` (fail-closed). Mặc định **chặn hạ cấp** so với phiên bản `visup` đang chạy. |
| `visup self uninstall --yes` | Gỡ visup khỏi `$VIS_HOME` (cần xác nhận) |
| `visup cache clean` | Dọn `downloads/` và `tmp/` |
| `visup component list/add/remove` | Quản lý thành phần (`wasm-runtime`, `vscode-ext`) |
| `visup shim sync` | Đồng bộ shim `bin/vis` |
| `visup --version` | In phiên bản; build có HTTPS/Ed25519 hiển thị `(+net-sig)` |

## Định dạng kênh `visup-channel2`

`channel-<kênh>.json` (sinh bởi `bin/vis-release --with-visup --channel <kênh> --pack-dir …` và gộp
4 host bởi `bin/vis-release-assets`):

```json
{
  "format": "visup-channel2",
  "channel": "stable",
  "version": "0.8.0",
  "date": "2026-12-15",
  "targets": {
    "x86_64-unknown-linux-gnu": {
      "vis":   { "url": "…/vis-0.8.0-x86_64-unknown-linux-gnu.tar.gz", "archive": "…", "sha256": "<64-hex>", "size": 123 },
      "visup": { "url": "…/visup-0.8.0-x86_64-unknown-linux-gnu", "file": "…", "sha256": "<64-hex>", "size": 456 }
    }
  }
}
```

`"version"` luôn ở cấp 1 (để `install.sh` đọc nhanh bằng POSIX `sed`). Kênh v1
(`visup-channel1`) bị từ chối rõ ràng.

## Bảo mật & xác thực

- Archive/toolchain có `SHA256SUMS`; `visup verify` và luồng cài đặt kiểm tra hash. Kênh có
  `.sig` Ed25519 (`visup-sig1`, trần tải 64 KiB); từ `0.8` (ST-1221, VD-927) manifest **mặc định
  fail-closed**: không có khoá tin cậy (`--key <64-hex>` lặp lại để xoay khoá, `VISUP_DIST_KEY`,
  hoặc khoá nhúng lúc build `VISUP_EMBEDDED_PUBKEY`) thì
  `install`/`update`/`check`/`self update` (đường manifest) từ chối **trước khi tải**; cửa thoát
  duy nhất là `--allow-unsigned` tường minh kèm cảnh báo (có khoá thì cờ vô hiệu — vẫn xác minh).
  Bản phát hành `v0.8.0` đã nhúng khoá công khai (`+embedded-key 6b8cd006…` trong `visup --version`);
  build dev/cục bộ không nhúng khoá sẽ fail-closed trừ khi truyền `--key` hoặc `--allow-unsigned`.
  duy nhất là `--allow-unsigned` tường minh kèm cảnh báo (có khoá thì cờ vô hiệu — vẫn xác minh).
  Proxy tự động (`auto_install`) đọc `VISUP_ALLOW_UNSIGNED=1` thay cờ; lệnh gõ tay không nhận env
  này. `install.sh`/`install.ps1` truyền `--allow-unsigned` tường minh ở bước toolchain **chỉ khi**
  visup bootstrap chưa có khoá nhúng (dò marker `(+embedded-key …)` trong `visup --version`);
  khi đã nhúng khoá thì bỏ cờ để xác minh `.sig`. Cả hai đều từ chối `--key`/`VISUP_DIST_KEY`
  lúc bootstrap. `visup self update --url`/`--from-file` không có khoá bắt buộc `--sha256`
  (fail-closed exit 2; `--sig` đơn lẻ không tính là neo; `--allow-unsigned` không thay neo này).
  `bin/vis-release-assets` từ chối binary thật thiếu dấu `(+net-sig)` (mọi host) và kiểm marker
  này khi chạy `visup --version` của host hiện tại. Cơ chế ký đã sẵn sàng (ST-1242):
  `bin/vis-release-assets --sign` ký bytes cuối của `channel-<kênh>.json` đã gộp thành
  `channel-<kênh>.json.sig` (file thứ 14; dòng thứ 13 trong `SHA256SUMS`) bằng seed Ed25519 đọc từ
  `VISUP_SIGN_KEY_FILE` — file 64 hex, quyền `0600`, nằm **ngoài repo** (không có khoá thật
  nào trong cây); tuỳ chọn `VISUP_EXPECTED_PUBKEY` để khớp pubkey suy ra và
  `VISUP_SIGN_BACKEND=auto|pure|cryptography`. Dùng `--require-sign` để fail-closed nếu quên `--sign`
  (khuyến nghị cho ceremony phát hành chính thức).

  **Ceremony khoá phát hành (ST-1257, 2026-12-16)**: cặp khoá đã sinh trên máy chủ đạo —
  seed tại `~/.vis-signing/release.seed` (0600, **ngoài repo**; sao lưu vào password manager
  ngay, mất seed = không ký được bản mới nhưng bản đã ký vẫn verify bằng pubkey nhúng),
  pubkey `6b8cd0063c45338847c47c7ce817f2f8ede24d6216bef6386a484352c917c0b0`
  (fingerprint `6b8cd006…` hiện ở `visup --version` dạng `(+embedded-key 6b8cd006…)`).
  Quy trình mỗi bản phát hành:

  ```sh
  # 1. Build visup có nhúng pubkey (mọi host)
  VISUP_EMBEDDED_PUBKEY=6b8cd0063c45338847c47c7ce817f2f8ede24d6216bef6386a484352c917c0b0 \
    ./bin/vis-release --with-visup --channel stable --pack-dir <stage>
  # 2. Lắp asset + ký channel cuối
  VISUP_SIGN_KEY_FILE="$HOME/.vis-signing/release.seed" \
  VISUP_EXPECTED_PUBKEY=6b8cd0063c45338847c47c7ce817f2f8ede24d6216bef6386a484352c917c0b0 \
    ./bin/vis-release-assets --stage <stage> --vsix <vsix> --out <out> --sign
  ```

  Installer tự dò marker `(+embedded-key …)` trong `visup --version`: có marker →
  không truyền `--allow-unsigned` (manifest được xác minh bằng khoá nhúng); chưa có
  (bản cũ) → truyền cờ kèm cảnh báo như trước. Xoay khoá (2 đợt, vì `.sig` chỉ chứa một
  chữ ký): **đợt N** nhúng **cả hai** pubkey (cũ+mới, danh sách phẩy/khoảng trắng) nhưng
  **vẫn ký kênh bằng khoá cũ** để visup cũ (chỉ tin khoá cũ) tự cập nhật được; **đợt N+1**
  ký bằng khoá mới rồi mới bỏ khoá cũ khỏi danh sách nhúng.
- Build có feature `net-sig` bật HTTPS (`rustls` + `webpki-roots`) và xác minh Ed25519. Khi tắt
  `net-sig`, các luồng yêu cầu HTTPS/xác minh chữ ký **fail-closed** với thông báo rõ ràng.
- Biến môi trường `VISUP_CA_CERT` (chỉ khi có `net-sig`) nạp thêm CA PEM tin cậy cho mirror nội
  bộ/kiểm thử TLS; lỗi đọc hoặc PEM sai bị từ chối rõ ràng.
- Trình tải HTTP/HTTPS từ chối redirect hạ cấp `https -> http`, từ chối URL có CRLF/NUL/whitespace,
  giới hạn kích thước phản hồi; bộ giải nén chặn path traversal, symlink/hardlink/device, zip-bomb.

## Tích hợp VS Code

Extension ViScript ưu tiên `vis` theo thứ tự: `viscript.serverPath` (nếu đặt tường minh khác
`vis`) → shim `$VIS_HOME/bin/vis(.exe)` → `~/.vis/bin/vis(.exe)` → `vis` trên PATH. Khi khởi động
LSP, extension truyền `cwd` của workspace để `visup` chọn đúng toolchain theo `vis.toml`.

## Thành phần (components)

Thành phần hỗ trợ: `wasm-runtime`, `vscode-ext`. Tệp cài đặt ở
`<toolchain>/components/<name>/` cùng `SHA256SUMS` và `component.meta`.

```sh
visup component list --toolchain 0.8.0
visup component add vscode-ext --from-file ./viscript.vsix --sha256 <64-hex> --toolchain 0.8.0
visup component remove vscode-ext --toolchain 0.8.0
```

## CI / Air-gapped

### GitHub Actions (cài ngoại tuyến từ artifact)

```yaml
- name: Cài visup
  run: sh install.sh --from-dir ./dist --home $HOME/.vis --no-modify-path
- name: Cài toolchain
  run: $HOME/.vis/bin/visup toolchain install 0.8.0 --from-archive ./dist/vis-0.8.0-x86_64-unknown-linux-gnu.tar.gz
- name: Kiểm tra
  run: $HOME/.vis/bin/visup verify 0.8.0
```

### Mirror nội bộ / air-gapped

```sh
export VISUP_DIST_SERVER="https://mirror.noi-bo.example/viscript/releases"
visup install stable --dist-server "$VISUP_DIST_SERVER" --key <PUBKEY_HEX>
```

Trong môi trường không có mạng, ưu tiên `--from-dir`/`--from-archive` và kiểm tra `SHA256SUMS`
trước khi cài.
