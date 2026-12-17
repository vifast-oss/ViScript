<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-011 — Trình quản lý đa phiên bản `visup` (multi-call proxy, `vis-toolchain.toml` và chuỗi cung ứng Ed25519)

## Tóm tắt

Văn bản này ghi nhận quyết định thiết kế và triển khai công cụ quản lý đa phiên bản **`visup`** cho hệ sinh thái ViScript. `visup` được xác định là một binary quản lý toolchain dạng *multi-call proxy* (cùng cơ chế thực thi với `vis`), có khả năng cài đặt song song nhiều phiên bản/kênh, phân giải toolchain theo ngữ cảnh dự án và xác thực tính toàn vẹn của gói phát hành. Quyết định có trạng thái **`ACCEPTED`** (theo `VD-465`, Người dùng và Agent 0 phê duyệt, 2026-12-01), áp dụng cho **Track `v1.4.0`** (Chân trời 3.5, Sóng 94–96, `ST-403a..405c`) trên nhánh cách ly **`track/v1.4`**. Phạm vi thay đổi là **100% `1.x` Additive-Only**: không bổ sung phụ thuộc Cargo bên thứ ba mới (chỉ sử dụng `std` và các crate đã có trong `[workspace.dependencies]`: `sha2`; ở Pha 2 tái sử dụng `vis-http`/`rustls`/`webpki-roots`/`ring`), tuân thủ `#![forbid(unsafe_code)]` (0 `unsafe`), không làm thay đổi `API-STD` (176), không làm thay đổi `API-CODES` (56), và không làm thay đổi hành vi chạy trực tiếp của binary `vis`.

## Bối cảnh

Sau khi hoàn tất **Track `v1.1.0`** (`main` đóng băng), **Track `v1.2.0`** (`track/v1.2` đóng băng) và **Track `v1.3.0`** (`track/v1.3` đóng băng), ViScript có nhu cầu về một công cụ quản lý nhiều phiên bản tương tự vai trò của `rustup` trong hệ sinh thái Rust. Công cụ này được định vị là cầu nối chiến lược trước khi mở nhánh phá vỡ `v2.0.0` (VS4).

Ba yêu cầu bối cảnh chi phối quyết định:

1. **Đồng tồn và chuyển đổi phiên bản**: cho phép lập trình viên và CI cài đặt song song nhiều phiên bản (`1.3.0`, `1.4.0`, `2.0.0-alpha`, kênh `stable`/`beta`/`nightly`) và chuyển đổi tức thì theo dự án (`vis-toolchain.toml` / `.vis-version`), theo thư mục (`visup override`), theo môi trường (`VIS_TOOLCHAIN`) hoặc theo từng lệnh (`vis +1.3.0 run main.vis`).
2. **Tận dụng đặc tính kiến trúc ViScript**: ViScript có một binary lõi duy nhất `vis` chứa đủ `run`/`vm`/`check`/`fmt`/`doc`/`lsp`/`repl`/`test`/`pkg`/`plugin`; do đó `visup` có thể được thiết kế siêu nhẹ, không phụ thuộc quyền quản trị (Admin) để tạo symlink trên Windows, và không kéo compiler/VM/LSP/SQLite vào proxy.
3. **Toàn vẹn chuỗi cung ứng**: nguồn phát hành mặc định qua **GitHub Releases** của `vifast-oss/ViScript` (có thể ghi đè bằng `VISUP_DIST_SERVER` cho mirror nội bộ hoặc môi trường air-gapped), xác thực bắt buộc **SHA-256 + chữ ký Ed25519 đa khoá** (`visup-sig1`) và cài đặt nguyên tử.

## Quyết định

### 1. Vị trí crate và ràng buộc phụ thuộc

Tạo crate ứng dụng mới **`crates/vis-up`** ở **Tầng 4** trong workspace DAG 5 tầng (ngang hàng `vis-cli`), xuất binary **`visup`** (`visup.exe`), và gắn `#![forbid(unsafe_code)]`.

Các cập nhật đồng bộ bắt buộc:

1. `Cargo.toml`: thêm `"crates/vis-up"` vào `[workspace].members`.
2. `bin/vis-dag-check`: thêm `"vis-up": 4` vào `TANG_CUA` và thêm luật cấm ngang `"vis-up": {"vis-cli", "vis-syntax", "vis-types", "vis-interp", "vis-vm", "vis-lsp", "vis-host-native"}` vào `CAM_NGANG`, nhằm bảo đảm `visup` không kéo compiler/VM/LSP/SQLite vào đồ thị phụ thuộc (giữ binary gọn và độ trễ proxy `< 1 ms`).
3. `test/gate/dag-check-self-test.sh`: cập nhật danh sách 24 crate và chuỗi `vis-dag-check: OK — 24 crate / 5 tầng`.
4. `bin/vis-targets`: thêm `vis-up` vào `CRATES=(...)`; mọi mã phụ thuộc hệ điều hành (`std::os::unix::process::CommandExt`, `MetadataExt`) phải được bọc `#[cfg(unix)]` và có nhánh `#[cfg(not(unix))]` biên dịch sạch cho cả `x86_64-pc-windows-msvc` và `wasm32-unknown-unknown`.
5. **Luật R8 (`≤ 40` binary test cấp 1)**: `crates/vis-up/tests/visup_it.rs` là đúng 1 tệp aggregator cấp 1 (`39 + 1 = 40/40`); mọi module kiểm thử của Pha 1, Pha 2, Pha 3 đặt trong `crates/vis-up/tests/visup_it/*.rs` và được khai báo bằng `#[path]`.

### 2. Bố cục `$VISUP_HOME` và cơ chế multi-call proxy

Thư mục gốc `$VISUP_HOME` (mặc định `~/.visup` trên Unix, `%USERPROFILE%\.visup` trên Windows) có bố cục:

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

Các quyết định vận hành của proxy:

- **Nhận diện chế độ proxy**: kiểm tra tên tệp (stem không phân biệt hoa thường, bỏ `.exe`) của `argv[0]` (`std::env::args_os().next()`, **không** dùng `current_exe()` vì `current_exe()` giải symlink). Nếu tên là `vis` thì chạy chế độ proxy; ngược lại chạy CLI `visup`.
- **Tạo shim trên Windows không cần quyền Admin**: tạo `~/.visup/bin/vis.exe` bằng `std::fs::hard_link` (hoạt động không cần quyền Admin trên NTFS), fallback sang `std::fs::copy` nếu khác thiết bị/hệ tệp.
- **Thứ tự phân giải toolchain 5 bậc (tất định)**:
  1. Tham số tường minh đầu dòng **`+<spec>`** (ví dụ `vis +1.3.0 run main.vis` — tước `+<spec>` trước khi truyền sang binary `vis` đích).
  2. Biến môi trường **`VIS_TOOLCHAIN`**.
  3. Ghi đè theo thư mục trong `settings.toml` (`visup override set <spec>`) — khớp đường dẫn dài nhất từ `cwd` đi ngược lên tổ tiên.
  4. Tệp ghim trong dự án (**`vis-toolchain.toml`** ưu tiên trên **`.vis-version`**) — parent-walk từ `cwd` lên tổ tiên có biên an toàn kiểu `#31` (dừng tại ranh giới thiết bị `dev_id` trên Unix, dừng tại `$HOME` hoặc gốc ổ đĩa, chống đi xuyên symlink ngoài biên).
  5. `default_toolchain` trong `settings.toml` (`visup default <spec>`).
- **Thực thi proxy và chống đệ quy**:
  - **Unix**: `std::os::unix::process::CommandExt::exec()` thay nguyên tiến trình (bảo toàn PID, TTY, signal `Ctrl-C`, stdin/stdout/stderr cho `vis repl` và `vis lsp --stdio`).
  - **Windows / non-Unix**: `Command::new(target_vis)` kế thừa stdio và thoát đúng mã thoát của tiến trình con.
  - **Chống vòng lặp vô tận**: đọc/tăng `VISUP_RECURSION_DEPTH` (trần `8`) và so sánh canonical path giữa `current_exe()` với `target_vis` — trùng nhau hoặc vượt trần thì báo lỗi rõ và thoát `2`, không fork-bomb.

### 3. Định dạng cấu hình và tập lệnh CLI

Định dạng `vis-toolchain.toml`:

```toml
[toolchain]
channel = "1.4.0"
# components = ["wasm-runtime"]  # mở rộng Pha 3
```

*(Đồng thời hỗ trợ `.vis-version` 1 dòng đơn giản như `1.4.0`.)*

Tập lệnh `visup` được chấp nhận trong phạm vi quyết định:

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

### 4. Lộ trình triển khai 3 pha

| Sóng / Pha | Mã ST | Phạm vi bàn giao |
|---|---|---|
| **Sóng 94 · Pha 1**<br>*Lõi ngoại tuyến + proxy + CLI* | `ST-403a..c` | `crates/vis-up` (Tầng 4 DAG, 0 `unsafe`, chỉ `std` + `sha2`), `$VISUP_HOME` + `settings.toml` + cài ngoại tuyến `--from-dir` (tương thích trực tiếp output `bin/vis-release`) + xác thực `SHA256SUMS` + rename nguyên tử; multi-call proxy 5 bậc + `vis-toolchain.toml`/`.vis-version` parent-walk có biên + chống đệ quy; trọn bộ lệnh CLI ngoại tuyến + `crates/vis-up/tests/visup_it.rs` (`R8 = 40/40`) xanh 3 OS. |
| **Sóng 95 · Pha 2**<br>*Archive phát hành + HTTPS + Ed25519* | `ST-404a..c` | Nâng `bin/vis-release` xuất `.tar.gz`/`.zip` + `channel-<name>.json` + chữ ký Ed25519 (`visup-sig1` đa khoá); bộ giải nén chống path-traversal/zip-slip + tải HTTPS từ GitHub Releases (`VISUP_DIST_SERVER` override) tái dùng `vis-http`/`rustls`/`ring`; `visup update`, `visup self update` (chiến lược `.old` Windows), `visup self uninstall`, `visup cache clean` + kiểm thử mock HTTPS cục bộ. |
| **Sóng 96 · Pha 3**<br>*Bootstrap 1 dòng + VS Code & CI* | `ST-405a..c` | Script `install.sh` (POSIX sh) & `install.ps1` (Windows) có `--dry-run`/`--no-modify-path` + kiểm SHA-256/Ed25519; cập nhật `editors/vscode/extension.js` ưu tiên mở `vis lsp` qua `visup`/`vis-toolchain.toml`; thành phần mở rộng (`components`: `wasm-runtime`, `vscode-ext`), `docs/VISUP.md` + mẫu CI + Pre-Freeze 3-OS → tag **`v1.4.0`**. |

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Tính gọn nhẹ và cô lập kiến trúc**: ViScript đã có một binary lõi duy nhất `vis` bao hàm `run`/`vm`/`check`/`fmt`/`doc`/`lsp`/`repl`/`test`/`pkg`/`plugin`. Do đó, `visup` chỉ cần đóng vai trò quản lý và proxy, không phải đóng gói lại compiler/VM/LSP/SQLite. Việc đặt `crates/vis-up` ở Tầng 4 (ngang hàng `vis-cli`) cùng luật cấm ngang trong `bin/vis-dag-check` tạo ràng buộc cấu trúc nhằm ngăn phụ thuộc ngược làm phình binary và tăng độ trễ proxy.
2. **Tính tất định của phân giải toolchain**: thứ tự 5 bậc (`+<spec>` → `VIS_TOOLCHAIN` → override theo thư mục → `vis-toolchain.toml`/`.vis-version` → `default_toolchain`) đáp ứng đồng thời nhu cầu ghi đè tức thời theo lệnh, theo môi trường, theo thư mục và theo dự án, đồng thời cho phép xác định kết quả phân giải một cách nhất quán.
3. **An toàn biên khi dò tìm cấu hình dự án**: cơ chế parent-walk cho `vis-toolchain.toml`/`.vis-version` có biên an toàn kiểu `#31` (dừng tại ranh giới thiết bị `dev_id` trên Unix, dừng tại `$HOME` hoặc gốc ổ đĩa) nhằm giảm rủi ro đi xuyên symlink ngoài biên.
4. **Tương thích vận hành đa nền tảng**: nhận diện proxy dựa trên tên tệp `argv[0]` (stem, không phân biệt hoa thường, bỏ `.exe`) thay vì `current_exe()` vì `current_exe()` giải symlink. Trên Windows, shim được tạo bằng `std::fs::hard_link` để tránh yêu cầu quyền Admin trên NTFS; khi khác thiết bị/hệ tệp thì fallback sang `std::fs::copy`. Trên Unix, proxy dùng `exec()` để thay nguyên tiến trình, bảo toàn PID, TTY, signal `Ctrl-C` và các luồng stdio cần thiết cho `vis repl` và `vis lsp --stdio`; trên Windows/non-Unix dùng `Command` kế thừa stdio và truyền đúng mã thoát.
5. **An toàn khi thực thi**: cơ chế chống đệ quy (`VISUP_RECURSION_DEPTH`, trần `8`) kết hợp so sánh canonical path giữa `current_exe()` và `target_vis` ngăn vòng lặp vô tận/fork-bomb và trả lỗi rõ ràng với mã thoát `2`.
6. **Toàn vẹn chuỗi cung ứng và khả năng triển khai ngoại tuyến**: nguồn phát hành mặc định là GitHub Releases của `vifast-oss/ViScript`, nhưng cho phép ghi đè bằng `VISUP_DIST_SERVER` để phục vụ mirror nội bộ hoặc môi trường air-gapped. Quyết định yêu cầu xác thực bắt buộc SHA-256 và chữ ký Ed25519 đa khoá (`visup-sig1`), đồng thời cài đặt nguyên tử (staging trong `tmp/` rồi rename). Pha 1 hỗ trợ cài ngoại tuyến `--from-dir` tương thích trực tiếp output của `bin/vis-release`.

### Phương án thay thế và đánh đổi được ghi nhận

- **Dùng `current_exe()` để nhận diện proxy**: không được chọn, vì cơ chế này giải symlink và làm mất khả năng phân biệt lời gọi `vis` so với `visup` trong mô hình multi-call.
- **Dùng symlink cho shim trên Windows**: không phù hợp làm phương án mặc định do ràng buộc quyền Admin; phương án được chọn là hardlink, với fallback copy khi điều kiện hệ tệp không cho phép hardlink.
- **Spawn tiến trình con trên Unix thay cho `exec()`**: không được chọn làm mặc định trên Unix vì làm mất tính thay thế tiến trình (PID/TTY/signal/stdio); `exec()` được chọn để bảo toàn ngữ nghĩa vận hành của `vis repl` và `vis lsp --stdio`. Trên Windows/non-Unix, spawn là phương án tương thích bắt buộc.
- **Một cơ chế phân giải toolchain duy nhất** (chỉ mặc định hoặc chỉ biến môi trường): không đáp ứng đủ các tình huống sử dụng đồng thời của người dùng, dự án và CI; do đó mô hình 5 bậc được chọn để cân bằng tính linh hoạt và tính tất định.
- **Tải và cài đặt không xác thực hoặc không nguyên tử**: bị loại trừ vì không đáp ứng yêu cầu toàn vẹn chuỗi cung ứng; quyết định chốt yêu cầu SHA-256 + Ed25519 (`visup-sig1`) và rename nguyên tử.

## Hệ quả

### Tác động tích cực

- Cung cấp cơ chế chuẩn để đồng tồn và chuyển đổi nhiều phiên bản ViScript trong phát triển cục bộ và CI.
- Giữ footprint triển khai nhỏ nhờ tận dụng kiến trúc một binary `vis` và cô lập `vis-up` khỏi compiler/VM/LSP/SQLite bằng ràng buộc DAG.
- Giảm rủi ro vận hành trên Windows nhờ shim hardlink không cần quyền Admin, đồng thời vẫn có đường lui khi khác thiết bị/hệ tệp.
- Nâng mức bảo đảm chuỗi cung ứng thông qua xác thực SHA-256, chữ ký Ed25519 đa khoá (`visup-sig1`) và cài đặt nguyên tử.
- Bảo toàn tương thích `1.x`: không thêm phụ thuộc Cargo bên thứ ba mới ngoài phạm vi đã nêu, không dùng `unsafe`, không đổi `API-STD` (176), không đổi `API-CODES` (56), không đổi hành vi chạy trực tiếp binary `vis`.

### Tác động và ràng buộc

- Phải duy trì đồng bộ nhiều điểm kiểm soát của workspace (`Cargo.toml`, `bin/vis-dag-check`, `test/gate/dag-check-self-test.sh`, `bin/vis-targets`) để bảo đảm tính đúng của DAG và khả năng biên dịch đa nền tảng.
- Mã phụ thuộc hệ điều hành phải được cách ly bằng `#[cfg(unix)]`/`#[cfg(not(unix))]` để giữ build sạch cho `x86_64-pc-windows-msvc` và `wasm32-unknown-unknown`.
- Ràng buộc R8 yêu cầu `crates/vis-up/tests/visup_it.rs` là aggregator cấp 1 duy nhất; các ca kiểm thử mới phải đi vào `crates/vis-up/tests/visup_it/*.rs` thông qua `#[path]`.
- Cơ chế proxy phải giữ các bất biến vận hành: không dùng `current_exe()` để nhận diện, giới hạn đệ quy ở `8`, và trả lỗi rõ ràng (mã thoát `2`) khi phát hiện vòng lặp.
- Các pha sau (Pha 2, Pha 3) mở rộng phạm vi phân phối/cập nhật (archive, HTTPS, Ed25519, bootstrap script, tích hợp VS Code/CI) nhưng vẫn bị ràng buộc bởi nguyên tắc additive-only của `1.x` và các quyết định kiến trúc đã chốt ở Pha 1.

## Trạng thái

**`ACCEPTED`** (`VD-465`, Người dùng và Agent 0 phê duyệt, 2026-12-01).

Quyết định có hiệu lực triển khai cho **Track `v1.4.0`** (Chân trời 3.5, Sóng 94–96, `ST-403a..405c`) trên nhánh cách ly **`track/v1.4`**. Mức độ ràng buộc áp dụng: **100% `1.x` Additive-Only**; 0 phụ thuộc Cargo bên thứ ba mới (chỉ `std` + crate đã có trong `[workspace.dependencies]`: `sha2`; Pha 2 tái dùng `vis-http`/`rustls`/`webpki-roots`/`ring`); `#![forbid(unsafe_code)]` (0 `unsafe`); 0 đổi `API-STD` (176); 0 đổi `API-CODES` (56); 0 đổi hành vi chạy trực tiếp binary `vis`.

## Tham chiếu

- `VD-465` (căn cứ quyết định phê duyệt ADR-011).
- `VD-449` (căn cứ liên quan trong chuỗi quyết định).
- [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1.
- [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §2 (Chân trời 3.5).
- Tài liệu gốc được viết lại: [`docs/adr/ADR-011-visup-toolchain-manager.md`](../../docs/adr/ADR-011-visup-toolchain-manager.md).
