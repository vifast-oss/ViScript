<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-011 — Trình Quản lý Đa Phiên bản `visup` (Multi-Call Proxy, `vis-toolchain.toml` & Chuỗi cung ứng Ed25519)

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-465`, Người dùng & Agent 0 phê duyệt, 2026-12-01)** — hiệu lực triển khai cho **Track `v1.4.0` (Chân trời 3.5 · Sóng 94–96 · `ST-403a..405c`)** trên nhánh cách ly **`track/v1.4`**. |
| **Căn cứ** | `VD-465`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §2 (Chân trời 3.5) |
| **Phạm vi SemVer** | **100% `1.x` Additive-Only** — **0 phụ thuộc Cargo bên thứ ba mới** (chỉ dùng `std` + crate đã có trong `[workspace.dependencies]`: `sha2`, và ở Pha 2 tái dùng `vis-http`/`rustls`/`webpki-roots`/`ring`), **`#![forbid(unsafe_code)]` (0 `unsafe`)**, **0 đổi `API-STD` (176)**, **0 đổi `API-CODES` (56)**, **0 đổi hành vi chạy trực tiếp binary `vis`**. |

---

## 1. Bối cảnh & Mục tiêu

Sau khi hoàn tất **Track `v1.1.0`** (`main` đóng băng), **Track `v1.2.0`** (`track/v1.2` đóng băng) và **Track `v1.3.0`** (`track/v1.3` đóng băng), ViScript cần công cụ quản lý nhiều phiên bản **`visup`** (tương đương `rustup` của Rust) làm **cầu nối chiến lược trước khi mở nhánh phá vỡ `v2.0.0` (VS4)**:

1. Cho phép lập trình viên và CI cài đặt song song nhiều phiên bản (`1.3.0`, `1.4.0`, `2.0.0-alpha`, kênh `stable`/`beta`/`nightly`) và chuyển đổi tức thì theo dự án (`vis-toolchain.toml` / `.vis-version`), theo thư mục (`visup override`), theo môi trường (`VIS_TOOLCHAIN`) hoặc từng lệnh (`vis +1.3.0 run main.vis`).
2. Khai thác lợi thế kiến trúc của ViScript (**1 binary lõi duy nhất `vis`** chứa đủ `run`/`vm`/`check`/`fmt`/`doc`/`lsp`/`repl`/`test`/`pkg`/`plugin`) để xây **`visup`** siêu nhẹ, không phụ thuộc quyền Admin symlink trên Windows, không kéo compiler/VM/LSP/SQLite vào proxy.
3. Bảo đảm toàn vẹn chuỗi cung ứng: nguồn phát hành mặc định qua **GitHub Releases** của `vifast-oss/ViScript` (ghi đè được bằng `VISUP_DIST_SERVER` cho mirror nội bộ/air-gapped), xác thực bắt buộc **SHA-256 + chữ ký Ed25519 đa khoá** (`visup-sig1`) và cài đặt nguyên tử.

---

## 2. Kiến trúc Phê duyệt

### 2.1 Crate & Vị trí trong Workspace DAG 5 tầng
- Tạo crate ứng dụng mới **`crates/vis-up`** ở **Tầng 4** (ngang hàng `vis-cli`), xuất binary **`visup`** (`visup.exe`), gắn `#![forbid(unsafe_code)]`.
- Cập nhật đồng bộ:
  1. `Cargo.toml`: thêm `"crates/vis-up"` vào `[workspace].members`.
  2. `bin/vis-dag-check`: thêm `"vis-up": 4` vào `TANG_CUA` và thêm luật cấm ngang `"vis-up": {"vis-cli", "vis-syntax", "vis-types", "vis-interp", "vis-vm", "vis-lsp", "vis-host-native"}` vào `CAM_NGANG` ⇒ bảo vệ vĩnh viễn rằng `visup` không bao giờ kéo compiler/VM/LSP/SQLite (giữ binary gọn & độ trễ proxy `< 1 ms`).
  3. `test/gate/dag-check-self-test.sh`: cập nhật danh sách 24 crate và chuỗi `vis-dag-check: OK — 24 crate / 5 tầng`.
  4. `bin/vis-targets`: thêm `vis-up` vào `CRATES=(...)`; mọi mã phụ thuộc OS (`std::os::unix::process::CommandExt`, `MetadataExt`) bắt buộc bọc `#[cfg(unix)]` (có nhánh `#[cfg(not(unix))]` biên dịch sạch cho cả `x86_64-pc-windows-msvc` và `wasm32-unknown-unknown`).
  5. **Luật R8 (`≤ 40` binary test cấp 1)**: `crates/vis-up/tests/visup_it.rs` là **đúng 1 tệp aggregator cấp 1** (`39 + 1 = 40/40`); mọi module kiểm thử của Pha 1, Pha 2, Pha 3 đặt trong `crates/vis-up/tests/visup_it/*.rs` và khai bằng `#[path]`.

### 2.2 Bố cục `$VISUP_HOME` & Multi-Call Proxy
Thư mục gốc `$VISUP_HOME` (mặc định `~/.visup` trên Unix, `%USERPROFILE%\.visup` trên Windows):

```text
~/.visup/
├── settings.toml                          # default_toolchain, dist_server, overrides{}
├── bin/
│   ├── visup(.exe)                        # trình quản lý
│   └── vis(.exe)                          # shim/proxy (hardlink tới visup; fallback copy)
├── toolchains/
│   └── <spec>-<target>/                   # ví dụ 1.4.0-x86_64-unknown-linux-gnu
│       ├── bin/vis(.exe)
│       ├── LICENSE-APACHE
│       ├── LICENSE-MIT
│       ├── SHA256SUMS
│       └── manifest.json
├── channels/                              # ánh xạ tên kênh: stable -> 1.4.0, ...
├── tmp/                                   # staging xác thực trước rename nguyên tử
└── downloads/                             # cache archive tải về
```

- **Nhận diện chế độ proxy**: kiểm tra tên tệp (stem không phân biệt hoa thường, bỏ `.exe`) của `argv[0]` (`std::env::args_os().next()`, **KHÔNG** dùng `current_exe()` vốn giải symlink). Nếu tên là `vis` ⇒ chạy chế độ proxy; ngược lại ⇒ chạy CLI `visup`.
- **Không cần quyền Admin trên Windows**: tạo shim `~/.visup/bin/vis.exe` bằng `std::fs::hard_link` (hoạt động không cần quyền Admin trên NTFS), fallback sang `std::fs::copy` nếu khác thiết bị/hệ tệp.
- **Thứ tự phân giải toolchain 5 bậc (tất định 100%)**:
  1. Tham số tường minh đầu dòng **`+<spec>`** (ví dụ `vis +1.3.0 run main.vis` — tước `+<spec>` trước khi truyền sang binary `vis` đích).
  2. Biến môi trường **`VIS_TOOLCHAIN`**.
  3. Ghi đè theo thư mục trong `settings.toml` (`visup override set <spec>`) — khớp đường dẫn dài nhất từ `cwd` đi ngược lên tổ tiên.
  4. Tệp ghim trong dự án (**`vis-toolchain.toml`** ưu tiên trên **`.vis-version`**) — parent-walk từ `cwd` lên tổ tiên có **biên an toàn kiểu `#31`** (dừng tại ranh giới thiết bị `dev_id` trên Unix, dừng tại `$HOME` hoặc gốc ổ đĩa, chống đi xuyên symlink ngoài biên).
  5. `default_toolchain` trong `settings.toml` (`visup default <spec>`).
- **Thực thi proxy & chống đệ quy**:
  - **Unix**: `std::os::unix::process::CommandExt::exec()` thay nguyên tiến trình (bảo toàn PID, TTY, signal `Ctrl-C`, stdin/stdout/stderr cho `vis repl` & `vis lsp --stdio`).
  - **Windows / non-Unix**: `Command::new(target_vis)` kế thừa stdio và thoát đúng mã thoát của tiến trình con.
  - **Chống vòng lặp vô tận**: đọc/tăng `VISUP_RECURSION_DEPTH` (trần `8`) và so sánh canonical path giữa `current_exe()` với `target_vis` — trùng nhau hoặc vượt trần ⇒ báo lỗi rõ và thoát `2`, không bao giờ fork-bomb.

### 2.3 Định dạng `vis-toolchain.toml` & Tập lệnh CLI
```toml
[toolchain]
channel = "1.4.0"
# components = ["wasm-runtime"]  # mở rộng Pha 3
```
*(Đồng thời hỗ trợ `.vis-version` 1 dòng đơn giản như `1.4.0`.)*

Tập lệnh `visup`:
- `visup toolchain install <spec> [--from-dir <dir>] [--from-archive <file>] [--force]` *(alias `visup install`)*
- `visup toolchain uninstall <spec> [--force]` *(alias `visup uninstall`)*
- `visup toolchain list` *(alias `visup list`)*
- `visup default [<spec>]`
- `visup override set <spec> [--path <dir>]` · `visup override unset [--path <dir>]` · `visup override list`
- `visup show`
- `visup which vis`
- `visup run <spec> [--] <args...>`
- `visup verify [<spec>]`
- `visup update [<spec>]` *(Pha 2)*
- `visup self update` · `visup self uninstall` *(Pha 2)*
- `visup cache clean` *(Pha 2)*

---

## 3. Lộ trình Triển khai 3 Pha (`Track v1.4.0` · Sóng 94–96)

| Sóng / Pha | Mã ST | Phạm vi bàn giao |
|---|---|---|
| **Sóng 94 · Pha 1**<br>*Lõi Ngoại tuyến + Proxy + CLI* | `ST-403a..c` | `crates/vis-up` (Tầng 4 DAG, 0 `unsafe`, chỉ `std` + `sha2`), `$VISUP_HOME` + `settings.toml` + cài ngoại tuyến `--from-dir` (tương thích trực tiếp output `bin/vis-release`) + xác thực `SHA256SUMS` + rename nguyên tử; multi-call proxy 5 bậc + `vis-toolchain.toml`/`.vis-version` parent-walk có biên + chống đệ quy; trọn bộ lệnh CLI ngoại tuyến + `crates/vis-up/tests/visup_it.rs` (`R8 = 40/40`) xanh 3 OS. |
| **Sóng 95 · Pha 2**<br>*Archive Phát hành + HTTPS + Ed25519* | `ST-404a..c` | Nâng `bin/vis-release` xuất `.tar.gz`/`.zip` + `channel-<name>.json` + chữ ký Ed25519 (`visup-sig1` đa khoá); bộ giải nén chống path-traversal/zip-slip + tải HTTPS từ GitHub Releases (`VISUP_DIST_SERVER` override) tái dùng `vis-http`/`rustls`/`ring`; `visup update`, `visup self update` (chiến lược `.old` Windows), `visup self uninstall`, `visup cache clean` + kiểm thử mock HTTPS cục bộ. |
| **Sóng 96 · Pha 3**<br>*Bootstrap 1 dòng + VS Code & CI* | `ST-405a..c` | Script `install.sh` (POSIX sh) & `install.ps1` (Windows) có `--dry-run`/`--no-modify-path` + kiểm SHA-256/Ed25519; cập nhật `editors/vscode/extension.js` ưu tiên mở `vis lsp` qua `visup`/`vis-toolchain.toml`; thành phần mở rộng (`components`: `wasm-runtime`, `vscode-ext`), `docs/VISUP.md` + mẫu CI + Pre-Freeze 3-OS → tag **`v1.4.0`**. |
