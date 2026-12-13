<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# VISUP — Trình quản lý đa phiên bản ViScript (ADR-011)

`visup` quản lý nhiều phiên bản/kênh ViScript trong một máy, tương tự `rustup`. Mỗi phiên bản được cài vào `$VISUP_HOME/toolchains/` và được chọn tự động theo ngữ cảnh dự án.

## Cài đặt nhanh

### Linux / macOS (`install.sh`)

```bash
# xem kế hoạch (không đụng đĩa)
sh install.sh --dry-run

# cài ngoại tuyến từ thư mục có visup + SHA256SUMS
sh install.sh --from-dir ./dist --home "$HOME/.visup" --no-modify-path

# cài trực tuyến (tải kênh stable, xác thực SHA-256 bắt buộc)
sh install.sh --version stable --dist-server https://github.com/vifast-oss/ViScript/releases/download

# cài trực tuyến từ URL trực tiếp (bắt buộc --sha256 hoặc .sha256/SHA256SUMS cùng URL)
sh install.sh --url https://example.invalid/visup --sha256 <64-hex>
```

Tuỳ chọn: `--version`, `--dist-server`, `--home`, `--key`, `--from-dir`, `--url`, `--sha256`, `--dry-run`, `--no-modify-path`, `--no-toolchain`, `-h|--help`.

### Windows (`install.ps1`)

```powershell
.\install.ps1 -DryRun
.\install.ps1 -FromDir .\dist -HomeDir $env:USERPROFILE\.visup -NoModifyPath

# cài trực tuyến (TLS 1.2, xác thực SHA-256 bắt buộc)
.\install.ps1 -Version stable -DistServer https://github.com/vifast-oss/ViScript/releases/download

# cài từ URL trực tiếp
.\install.ps1 -Url https://example.invalid/visup.exe -Sha256 <64-hex>
```

Tuỳ chọn: `-Version`, `-DistServer`, `-HomeDir`, `-Key`, `-FromDir`, `-Url`, `-Sha256`, `-DryRun`, `-NoModifyPath`, `-NoToolchain`, `-Help`.

### Cài trực tuyến từ GitHub Release (curl / irm)

Installer cài `visup` rồi tự tải toolchain mới nhất của kênh stable và đặt làm mặc định,
nên một dòng là đủ cho cả máy mới lẫn máy đã có bản cũ (chạy lại installer để cập nhật):

```bash
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

Muốn ghim đúng một bản: thêm `--version <x.y.z>` (sh) hoặc `-Version <x.y.z>` (PowerShell);
khi chạy qua pipe phải chuyển cờ sau `-s --`, ví dụ
`curl -fsSL …/install.sh | sh -s -- --version 0.4.0`;
muốn chỉ cài `visup` mà chưa tải toolchain: thêm `--no-toolchain` / `-NoToolchain` rồi tự
chạy `visup update stable` và `visup default stable` (hai lệnh này không gộp làm một:
`update` tải toolchain; `default` đặt bản đang dùng — ngoại lệ: nhà chưa có default nào
thì `update` tự đặt version vừa cài làm default).

> Chế độ mạng bắt buộc xác thực SHA-256 trước khi cài (`SHA256SUMS` từ dist hoặc `--sha256`/`-Sha256`). Nếu không có hash tin cậy, trình cài sẽ từ chối.

## Bố cục `$VISUP_HOME`

Mặc định: `~/.visup` (hoặc `%USERPROFILE%\.visup` trên Windows). Có thể ghi đè bằng `VISUP_HOME`.

```text
$VISUP_HOME/
  bin/
    visup
    vis        # shim/proxy (multi-call)
  toolchains/
    <spec>-<target>/
      bin/vis(.exe)
      LICENSE-*
      SHA256SUMS
      manifest.json
      components/
        <name>/...
  channels/
    stable
    beta
  downloads/
  tmp/
  settings.toml
```

## Phân giải toolchain (ưu tiên 5 bậc)

Khi chạy `vis ...` (proxy `visup`), toolchain được chọn theo thứ tự:

1. `+spec` ở đối số đầu tiên (ví dụ `vis +0.4.0 run app.vis`) — chỉ áp dụng một lần.
2. Biến môi trường `VIS_TOOLCHAIN`.
3. `override` theo thư mục (`visup override set ...`).
4. Tệp ghim `vis-toolchain.toml` hoặc `.vis-version` (tìm từ CWD đi lên).
5. `default_toolchain` trong `settings.toml` (`visup default ...`).

Nếu không xác định được, `visup` báo lỗi rõ và gợi ý lệnh cài/đặt.

## Ghim phiên bản

`vis-toolchain.toml`:

```toml
[toolchain]
channel = "stable"
# hoặc
# channel = "0.4.0"
```

`.vis-version`:

```text
0.4.0
```

## Bảng lệnh CLI

| Lệnh | Mô tả |
|---|---|
| `visup toolchain install <spec> (--from-dir <dir> \| --from-archive <file>) [--force]` | Cài toolchain từ thư mục hoặc archive `.tar.gz`/`.zip` |
| `visup toolchain uninstall <spec> [--force]` | Gỡ toolchain (chặn gỡ default nếu thiếu `--force`) |
| `visup toolchain list [--json]` | Liệt kê toolchain đã cài (JSON khi có `--json`) |
| `visup default [<spec>]` | Xem/đặt toolchain mặc định |
| `visup override set <spec> [--path <dir>]` | Ghim override theo thư mục |
| `visup override unset [--path <dir>]` | Gỡ override |
| `visup override list` | Liệt kê override |
| `visup show [--json]` | Hiển thị trạng thái visup/toolchain đang hoạt động (JSON khi có `--json`) |
| `visup which vis` | In đường dẫn `vis` đang được chọn |
| `visup run <spec> [--] <args...>` | Chạy tạm với toolchain chỉ định |
| `visup verify [<spec>]` | Kiểm tra SHA256SUMS toolchain |
| `visup update [<kênh>] [--dist-server <url>] [--key <64-hex>]...` | Cập nhật từ kênh phân phối; `<kênh>` là **tên kênh** (`stable`/`beta`/`nightly`), không phải số phiên bản — xem lưu ý bên dưới |
| `visup self update [--from-file <path> \| --url <url>] [--sha256 <64-hex>] [--sig <path>] [--key <64-hex>]...` | Tự cập nhật binary visup |
| `visup self uninstall --yes` | Gỡ visup khỏi `$VISUP_HOME` (cần xác nhận) |
| `visup cache clean` | Dọn `downloads/` và `tmp/` |
| `visup component list [--toolchain <spec>]` | Liệt kê thành phần (wasm-runtime, vscode-ext) |
| `visup component add <name> --from-file <path> [--sha256 <64-hex>] [--toolchain <spec>] [--force]` | Cài thành phần vào toolchain |
| `visup component remove <name> [--toolchain <spec>]` | Gỡ thành phần |
| `visup shim sync` | Đồng bộ shim `bin/vis` |

> **Lưu ý `update`**: hiện chỉ kênh `stable` có `channel-stable.json`;
> `beta`/`nightly` chưa có asset. Luôn gọi `visup update stable` rồi `visup default stable`;
> gọi trần khi nhà **chưa có** default thì lấy `stable` (chạy được), khi default đã là
> **số phiên bản** thì tìm `channel-0.4.0.json`-dạng-số và 404. Code
> chưa whitelist tên kênh — chỉ chặn đường dẫn, nên tên kênh sai cũng lỗi tải.

## Bảo mật & xác thực

- Archive/toolchain có `SHA256SUMS`; `visup verify` và luồng cài đặt kiểm tra hash.
- Xác thực chữ ký Ed25519 (`visup-sig1`) dùng cờ `--key <64-hex>` (lặp lại để xoay khoá) hoặc biến môi trường `VISUP_DIST_KEY`.
- Build có feature `net-sig` bật HTTPS (`rustls` + `webpki-roots`) và xác minh Ed25519. Khi tắt `net-sig`, các luồng yêu cầu HTTPS/xác minh chữ ký sẽ **fail-closed** với thông báo rõ ràng.
- Biến môi trường `VISUP_CA_CERT` (chỉ khi build có `net-sig`) nạp thêm chứng chỉ CA PEM tin cậy cho mirror nội bộ/kiểm thử TLS; lỗi đọc hoặc PEM sai bị từ chối rõ ràng (không im lặng).
- Trình tải HTTP/HTTPS từ chối redirect hạ cấp `https -> http`, từ chối URL có CRLF/NUL/whitespace, và giới hạn kích thước phản hồi.
- Bộ giải nén archive chặn path traversal, symlink/hardlink/device, zip-bomb, và giới hạn kích thước/tệp.

## Tích hợp VS Code

Extension ViScript ưu tiên `vis` theo thứ tự: `viscript.serverPath` (nếu người dùng đặt tường minh khác `vis`) → shim `$VISUP_HOME/bin/vis(.exe)` (hoặc `~/.visup/bin/vis(.exe)`) → `vis` trên PATH. Khi khởi động LSP, extension truyền `cwd` của workspace để `visup` chọn đúng toolchain theo `vis-toolchain.toml`/`.vis-version`.

## Thành phần (components)

Thành phần hỗ trợ: `wasm-runtime`, `vscode-ext`. Tệp cài đặt được lưu tại `<toolchain>/components/<name>/` cùng `SHA256SUMS` và `component.meta`.

```bash
visup component list --toolchain 0.4.0
visup component add vscode-ext --from-file ./viscript.vsix --sha256 <64-hex> --toolchain 0.4.0
visup component remove vscode-ext --toolchain 0.4.0
```

## CI / Air-gapped

### GitHub Actions (cài ngoại tuyến từ artifact)

```yaml
- name: Cài visup
  run: sh install.sh --from-dir ./dist --home $HOME/.visup --no-modify-path
- name: Cài toolchain
  run: $HOME/.visup/bin/visup toolchain install 0.4.0 --from-archive ./dist/vis-0.4.0-x86_64-unknown-linux-gnu.tar.gz
- name: Kiểm tra
  run: $HOME/.visup/bin/visup verify 0.4.0
```

### Mirror nội bộ / air-gapped

```bash
export VISUP_DIST_SERVER="https://mirror.noi-bo.example/viscript/releases"
visup update stable --dist-server "$VISUP_DIST_SERVER" --key <PUBKEY_HEX>
```

Trong môi trường không có mạng, ưu tiên `--from-dir`/`--from-archive` và kiểm tra `SHA256SUMS` trước khi cài.
