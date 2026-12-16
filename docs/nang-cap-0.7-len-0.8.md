# Nâng cấp từ `0.7` lên `0.8.0`

`v0.8.0` là bản **sạch nợ và chín công thái học** trước `1.0` theo `VD-927`: phá vỡ tương thích
`0.7` được phép khi nó bỏ mã tương thích cũ; **không giữ shim hay lệnh `vis migrate`** (A0 chốt
2026-12-16: chưa có người dùng cũ nên sửa tay `vis.toml`/dự án trực tiếp). Trang này gom các
thay đổi hành vi đã land trên `main` sau `v0.7.0`; mục nào chưa land ghi rõ *(kế hoạch)*.

## 1. `vis.toml` — bỏ trường legacy

| Trước `0.8` | Từ `0.8` |
|---|---|
| `[dependencies] x = { version = "…", source = "https://…" }` | dùng `url = "https://…"` hoặc `registry = "…"` (khoá `source` bị từ chối) |
| `[package] edition = "2026"` | bỏ (bị từ chối) |
| `[package] vis = "0.7.0"` | dùng `[toolchain] vis = "0.7.0"` |
| `VisToml.dep_sources` (API Rust) | bỏ; đọc `dep_specs` |

Lý do: `vis.lock` v4 dùng `source = "registry+|path+|url+…"`; trường `source` trong manifest gây
mơ hồ và đã có `registry`/`url` thay thế.

## 2. HTTP/1.1 server (`std.http serve`/`serve_once`) — ST-972

- **Keep-alive** nhiều yêu cầu tuần tự trên một kết nối (HTTP/1.1 mặc định giữ; HTTP/1.0 chỉ giữ
  khi có `Connection: keep-alive`), tối đa **1000** yêu cầu/kết nối, idle **20 s**.
- **`Transfer-Encoding: chunked`** request hợp lệ được giải mã (không còn `501`); chỉ nhận đúng
  token `chunked` đứng một mình — TE rỗng/gộp/lạ/lặp/tham số vẫn `501` + đóng.
- **Pipelining** có trần: giữ byte dư sau thân/chunk 0 cho request kế tiếp.
- **101/103/1xx** buộc `Connection: close`; **204/304/HEAD** giữ keep-alive khi client cho phép.
- **`serve_once`** luôn ép `Connection: close` sau một đáp.
- Non-goal: TLS native (đặt sau reverse proxy).

## 3. `proc.spawn_with` — ST-950b

- Hàm mới `proc.spawn_with(cmd, args, stdin, timeout_ms, idle_timeout_ms, stderr)` trả
  `Result[stream[str], Error]` (append cuối bảng `std.*`; `API-STD = 461/29`).
  - `timeout_ms`: hạn tổng từ lúc spawn (`0` = không hạn); `idle_timeout_ms`: hạn chờ dòng mỗi
    lần kéo (`0` = không hạn).
  - `stderr`: `"inherit"` | `"discard"` | `"pipe"` (pipe đưa stderr vào thông điệp trap).
  - Tham số sai ⇒ `Err` dữ liệu `[proc.spawn.bad-arg]` (không trap).
  - Quá hạn/kill: giết cả **process group** rồi reap; lỗi nêu rõ `quá thời gian tổng` hoặc
    `quá thời gian chờ dòng stdout`.
- `proc.spawn` cũ giữ chữ ký/ngữ nghĩa mặc định (`VIS_CMD_TIMEOUT_MS`, stderr inherit), dùng
  chung đường spawn mới nên cũng kill cả nhóm khi Drop/timeout.

## 4. Store & GC — ST-1178

- Một khoá store toàn cục `$VIS_HOME/store/.lock` (`std::fs::File::try_lock`, 0 dep) bao
  `install`/`gc`/`publish`; chờ tối đa 30 s rồi báo `VS0706`.
- Thư mục gói trong `store/pkg` bất biến, ghi tmp độc quyền + `sync_all` + kiểm đích trước
  `rename`; `vis pkg gc` chờ khoá thay vì đua xoá gói vừa cài.
- Khoá là tệp thường (từ chối symlink/FIFO/thư mục; `O_NONBLOCK`/`O_NOFOLLOW` trên Unix).

## 5. Gỡ entry-point trùng

- `vis install` và `vis pkg add|remove|install|sync|update` đã **gỡ** ở 0.8 (báo lỗi rõ, exit 2):
  dùng lệnh cấp 1 `vis add|remove|sync|update`. Các lệnh `vis pkg lock|list|tree|verify|outdated|gc|pack|publish|vendor|keygen` giữ nguyên.
- `vis check --json` schema v2; `vis fix` là alias `vis check --fix`; `vis completion <bash|zsh|fish>`;
  `vis bench --compare <baseline.json>`; `vis test --reporter tap|json`.

## 6. Thay đổi nhỏ khác

- TOML/loader: chuỗi ba nháy chỉ nhận LF/CRLF (CR đơn bị từ chối); escape line-continuation từ
  chối CR đơn.
- Đọc tệp có trần dùng helper chung `vis_core::host::fsio` (O_NONBLOCK + kiểm handle).
- URL loopback registry (`vis-pkg sparse`) không phân biệt hoa/thường + toàn `127.0.0.0/8`.
- Bảng trần tài nguyên tập trung `vis_core::limits` (chuỗi/bytes/list, JSON/TOML depth, VM frames/iter,
  task nest, proc/fs/IO, bundle, REPL, regex/rand/sleep); các crate giữ alias tên cũ — không đổi giá trị.

## 7. `visup` / phát hành — ký Ed25519 và fail-closed (ST-1213..1229, F3/F4/F5)

- Kênh `visup-channel2` phát hành có `channel-stable.json.sig` (Ed25519). `install`/`update`/`check`/`self update` (đường manifest) xác minh chữ ký và từ chối khi thiếu/không hợp lệ; chỉ dùng `--allow-unsigned` tường minh cho kênh cục bộ/dev.
- `visup self update --from-file/--url`: khi có khoá tường minh (`--key`/`VISUP_DIST_KEY`) bắt buộc `.sig` + xác minh Ed25519; khi chỉ có khoá nhúng, cần `--sha256` tường minh (neo thủ công, có cảnh báo) — không làm yếu xác minh manifest kênh.
- `visup update`/`self update` mặc định **chặn hạ cấp**; dùng `--allow-downgrade` khi chủ đích hạ cấp.
- Lắp gói phát hành: `bin/vis-release-assets --require-sign --sign` (fail-closed nếu thiếu chữ ký khi có khoá nhúng).
- **Không làm `vis migrate`** (A0 chốt 2026-12-16: chưa có người dùng 0.7 cần shim; hướng dẫn sửa tay ở §1).

## 8. Còn tiếp tục sau 0.8.0 (theo `VD-927`)

- Mở rộng phủ MsgId/i18n cho toàn bộ mã chẩn đoán và 5 ngôn ngữ.
- Tiếp tục cứng hoá cache/đường tải (kiểm biên/hash/quyền, chính sách key xoay vòng).
