<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-031 — `fs.temp_dir`/`fs.temp_file`, `proc.spawn` streaming & module `std/term`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-901` (Agent 0, 2026-12-15); thi công `ST-877` |
| **Căn cứ** | `VD-892` §Pha 4B (`ST-877`); `VD-580` (`tao_thu_muc_tam_rieng` 0700); `vish-term` (`ST-308`/`ST-310b`) |
| **Phạm vi** | **Additive**: `API-STD` **449 → 456** (thêm 7 hàm), **module 28 → 29** (thêm `std/term`); **0** `API-CODES` mới (`59`); **0** package Cargo mới, **0** `unsafe`; giữ `VBC1 VERSION = 2`, `Value = 32 B` |

---

## 1. `fs.temp_dir(str) -> Result[str, Error]` & `fs.temp_file(str) -> Result[str, Error]`

- Tiền tố rỗng ⇒ `"vis"`; cấm `/`, `\`, NUL, `..` ⇒ `Err(Error)` dữ liệu (không thoát thư mục tạm).
- `temp_dir`: tạo **độc quyền** trong thư mục tạm OS bằng `DirBuilder::create` (`0700` trên Unix),
  thử tối đa 64 tên `<prefix>-<pid>-<counter>-<entropy16hex>` (entropy `/dev/urandom` khi có,
  fallback `RandomState`); trả đường dẫn tuyệt đối UTF-8.
- `temp_file`: tạo **độc quyền** tệp rỗng bằng `OpenOptions::create_new` (`0600` trên Unix) cùng
  sơ đồ tên; trả đường dẫn tuyệt đối UTF-8.
- Dùng chung helper ở `vis-core::host::temp` (plugin-host WASI chuyển sang dùng lại, bỏ bản sao).
- Không có đường dẫn người dùng nên `FsGuard` **không** kiểm `cap` cho chính lời gọi tạo temp; mọi
  thao tác sau trên đường dẫn trả về vẫn qua `FsGuard`/`openat2` như mọi đường dẫn (mặc định vẫn
  cần cap tương ứng nếu muốn đọc/ghi/xoá dưới strict-caps). `--fs-mock`/WASI: `Err` dữ liệu tất định.
- Không tự xoá; caller tự `fs.remove`/`fs.remove_all`.

## 2. `proc.spawn(str, list[str], str) -> Result[stream[str], Error]`

- Spawn tiến trình (argv-only, **không** shell) qua `Ngoai::chay_dong`; dùng chung đúng một helper
  kiểm `cap[Proc]`, `--grant` allowlist (canonicalize lẫn argv), `audit_proc`, trần stdin 8 MiB và
  log `EXEC` với `proc.run`; ghi stdin ở thread riêng rồi đóng; stderr kế thừa; stdout trả
  `stream[str]` lười từng dòng (bỏ `\r\n`/`\n`; dòng cuối không newline vẫn nhận).
- Thiếu host ⇒ `VS0604`; bị từ chối quyền (`VS0604`) ⇒ trap; lỗi spawn ⇒ `Err(Error)` dữ liệu;
  frame async ⇒ `Err(Error)` (không block scheduler). Không áp **hạn sống toàn phiên** của `run`;
  mỗi lần kéo chờ tối đa `timeout_ms` (env `VIS_CMD_TIMEOUT_MS`, cùng ngưỡng với `run`) mà không có
  dòng mới thì giết con và báo lỗi — hạn idle giữa hai dòng (VD-915, bổ sung cho ADR này). Sau EOF
  con được cho tối đa thêm `timeout_ms` để tự thoát rồi mới bị giết; stream vẫn kết thúc khi
  EOF/drop và `take(2)` không để lại tiến trình con. (Ngữ nghĩa chốt tại VD-915; thi công ở ST-950b.)
- `StreamSrc::Lines` mang nhãn nguồn (`fs.read_lines_stream`/`proc.spawn`) để trap lỗi giữa luồng
  nêu đúng tên gọi.

## 3. `std/term` — thêm module thứ 29 (tái dùng `vish-term`, 0 dep mới)

| Hàm | Ngữ nghĩa |
|---|---|
| `term.supports_color() -> bool` | `ColorMode::supports_color()` theo `Host::env`: `NO_COLOR` hiện diện (kể cả rỗng), `CLICOLOR=0`, `TERM=dumb` ⇒ tắt; `COLORTERM=truecolor/24bit` ⇒ TrueColor; `TERM` chứa `256color` ⇒ Ansi256; còn lại Ansi16. |
| `term.paint(text, spec) -> Result[str, Error]` | `spec` gồm token cách bởi khoảng trắng/phẩy: `bold|dim|italic|underline|reverse`, màu `black..white`/`bright_*`, nền `bg_<màu>`/`on_<màu>`; token lạ ⇒ `Err(Error)`. Render qua `AnsiPosix::with_writer(Vec).with_color(mode)`; tắt màu ⇒ trả nguyên `text`. |
| `term.table(headers, rows) -> str` | `list[str]` + `list[list[str]]` → `vish_term::Table` (rule dưới header, header `Style::BOLD`), độ rộng theo `display_width` NFC, kết thúc `\n`; tắt màu ⇒ không có ESC. |
| `term.width(text) -> int` | `vish_term::display_width` (NFC). |

- `vish_term::caps::color_mode_from(...)` public để backend mặc định và `std/term` quyết định cùng
  một nguồn; runtime đọc env qua `Host::env` (không đọc `std::env` trực tiếp) để test/mock được.

## 4. Kiểm chứng

- `crates/vis-cli/tests/stdlib_it/st877_cli_devops.rs`: 3 ca parity interp ≡ VM — temp dir/file
  (độc quyền, tệp rỗng, ghi/đọc, prefix nguy hiểm bị từ chối, prefix rỗng, cleanup), `proc.spawn`
  `take(2)`/`count=2000`/lệnh thiếu `Err` + strict-caps thiếu `cap[Proc]` trap `VS0604`, `term`
  bật màu ANSI/`NO_COLOR` tắt màu/width/table/spec sai `Err`.
- Unit test `vis-core::host::temp` kiểm mode `0700`/`0600`, tính duy nhất, prefix rỗng/nguy hiểm.
- `host_parity/fs.rs` gọi thật `fs.temp_dir`/`fs.temp_file` (`HOST_69` 111→113); `stdid_tests`/
  `stdlib_ty` khoá `456/29`; `[ST-00]` regen API-STD sau `VD-901`; cổng `gate --fast`,
  `vis-diff 100k` (`lech=0`), clippy workspace, `vis-targets --wasm`.

## Bổ sung ST-950b (VD-927)

- `proc.spawn_with(cmd, args, stdin, timeout_ms, idle_timeout_ms, stderr)` thêm hạn **tổng** (từ lúc spawn), hạn **idle** mỗi lần kéo dòng (`0` = không hạn), `stderr` = `inherit`/`discard`/`pipe` (pipe đưa stderr vào thông điệp trap), kill cả **process group** rồi reap trên Unix (`process_group(0)` + `kill -TERM/-KILL -pgid`), `taskkill /T /F` trên Windows; sai tham số là `Err` dữ liệu `[proc.spawn.bad-arg]`. `proc.spawn` cũ giữ nguyên chữ ký/idle mặc định (`VIS_CMD_TIMEOUT_MS`, stderr inherit); dùng chung đường spawn mới nên cũng chạy trong process group riêng và kill cả nhóm khi Drop/timeout để không rò cháu.
