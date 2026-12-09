<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-010 — Bộ Tư vấn Di trú `vis check --v2-compat`, Đóng gói `.vsix` Tái lập `bin/vis-vscode-pack` & Khép Trọn Track `v1.3.0`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-464`, Agent 0, 2026-12-01)** — hiệu lực triển khai cho **Hành lang Tự trị `ST-401d` + Sóng 92 (`ST-402a..d`)** trên nhánh cách ly **`track/v1.3`**. |
| **Căn cứ** | `VD-464`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1–§3, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3–§4 |
| **Phạm vi SemVer** | **100% `1.x` Additive-Only** — **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **0 đổi `API-STD` (176)**, **0 đổi `API-CODES` (56)**, **0 đổi hành vi mặc định** của `vis check` (khi không truyền `--v2-compat`). |

---

## 1. Bối cảnh & Mục tiêu

Với **Sóng 89 (`ADR-007` LSP v2)**, **Sóng 90 (`ADR-008` `std.time` UTC + `std.crypto`, `176` hàm)** và **Sóng 91 (`ADR-009` `vis fmt --normalize-space` & `vis doc` thư mục/`--public-only`)** đã đi vào mã trên `origin/track/v1.3`, còn 3 mảnh ghép cuối để **hoàn tất 100% tính năng + công cụ của Track `v1.3.0`** trước khi chờ ghép sau tag `v1.1.0`/`v1.2.0`:

1. **Tư vấn di trú `v2.0.0` opt-in (`vis check --v2-compat`)**: giúp người dùng dòng `1.x` phát hiện sớm các điểm chịu ảnh hưởng khi lên `v2.0.0` / VS4 (theo `ROADMAP-LONG-TERM.md` Chân trời 4) mà **không** phá vỡ `vis check` hiện hành và **không** thêm mã lỗi vào `API-CODES.txt` (56).
2. **Đóng gói `.vsix` ngoại tuyến tái lập 100% (`bin/vis-vscode-pack`)**: thay thế nhu cầu `npm`/`vsce` mạng bằng script Python stdlib tạo tệp `.vsix` chuẩn OPC (Open Packaging Conventions) với timestamp cố định (`1980-01-01 00:00:00`) và thứ tự entry sắp xếp ⇒ 2 lần đóng gói cho **SHA-256 giống hệt từng byte**.
3. **Dogfooding dự án đa module E2E (`cli_it/v13_e2e.rs`) & tài liệu nâng cấp (`docs/MIGRATION-v1-to-v13.md`)**: chứng minh toàn bộ chuỗi tính năng `v1.1 + v1.2 + v1.3` phối hợp trơn tru trên dự án nhiều module ở cả Linux `ps`, WASI `400×2`, và Windows `psvn` (`gate --fast` exit **0** trọn vẹn sau khi sửa `bin/vis-release`).

---

## 2. Thiết kế Phê duyệt (`ST-402a..d` · 0 crate mới · 0 `unsafe`)

### 2.1 `vis check --v2-compat` (`ST-402a`)
- **Điểm nối**: `crates/vis-cli/src/cli/check.rs` (`run_check`, `run_check_stdin`, `run_check_json`) + module con mới `crates/vis-cli/src/cli/v2_compat.rs` (giữ `check.rs < 600` dòng).
- **Hợp đồng tương thích**:
  - Khi **không** truyền `--v2-compat`: đầu ra TAP, `--json`, stderr và mã thoát giữ **byte-identical 100%** với hiện hành.
  - Khi truyền `--v2-compat`: **KHÔNG đổi mã thoát** (tệp hợp lệ `1.x` vẫn thoát `0`; tệp lỗi biên dịch vẫn thoát `1`; dùng sai thoát `2`).
  - Trong chế độ TAP (mặc định & `--stdin`): in mỗi cảnh báo ra `stderr` theo dạng `[v2-compat] <file>:<line>:<col> <rule>: <message>` (không chạm TAP stdout).
  - Trong chế độ `--json`: nối trường `"v2_compat":[{"file":"...","line":n,"col":n,"rule":"V2-...","message":"..."}]` vào object JSON đầu ra (giữ `stderr` rỗng).
- **4 quy tắc quét tất định trên CST/token `vis_syntax::lex` (bỏ qua chuỗi & chú thích)**:
  1. **`V2-CAPS`** *(báo 1 lần/tệp tại dòng `use std.{fs|net|http|sqlite}` hoặc `extern cmd` đầu tiên)*: tệp có `use std.fs`/`net`/`http`/`sqlite` hoặc `extern cmd` nhưng **không** khai `cap[` nào trong tệp ⇒ gợi ý chuẩn bị cho `#33` (`v2.0.0` bật `--strict-caps` mặc định; chạy thử `vis run --audit-caps`).
  2. **`V2-CHAN0`**: phát hiện chuỗi token `Ident("chan")` + `Punct("(")` + `Int("0")` + `Punct(")")` ⇒ nhắc `#71` (`v2.0.0` đổi `chan(0)` sang kênh rendezvous đồng bộ thay vì `VS0505`).
  3. **`V2-ERRSPAN`**: phát hiện `Punct(".")` + `Ident("span")` ⇒ nhắc `VD-231` (`Error.span` dự kiến đổi từ `str?` sang kiểu `Span` có cấu trúc ở `v2.0.0`).
  4. **`V2-SET`**: phát hiện `Ident("set") | Kw("set")` + `Punct("{")` ⇒ nhắc định hướng tách kiểu `set[T]` khỏi `list[T]` ở `v2.0.0`.

### 2.2 Đóng gói `.vsix` Ngoại tuyến Tái lập (`bin/vis-vscode-pack`, `ST-402c`)
- **Giao diện**:
  ```text
  bin/vis-vscode-pack [--out <path.vsix>] [--verify]
  ```
- **Cách hoạt động**:
  1. Gọi `./bin/vis-vscode-check` trước (lỗi ⇒ thoát `2`, không sinh `.vsix` hỏng).
  2. Đọc `editors/vscode/package.json` (`name`, `version`, `publisher`, `displayName`, `description`). Mặc định `--out` là `/tmp/viscript-<version>.vsix` (ngoài repo — tuân luật R7!).
  3. Tạo tệp ZIP chuẩn OPC bằng Python stdlib `zipfile` (`ZIP_DEFLATED`, timestamp cố định `(1980, 1, 1, 0, 0, 0)`, quyền Unix cố định `0o644`, sắp xếp entry theo đường dẫn ASCII):
     - `[Content_Types].xml`
     - `extension.vsixmanifest` (khai đúng `Identity Id`, `Version`, `Publisher`, `InstallationTarget Id="Microsoft.VisualStudio.Code"`)
     - `extension/<file>` cho mọi tệp trong `editors/vscode/` (gồm `package.json`, `extension.js`, `language-configuration.json`, `syntaxes/viscript.tmLanguage.json`, `README.md`, 3 tệp `.license`, sắp tất định).
  4. Khi truyền `--verify`: mở lại tệp `.vsix`, xác nhận đủ `[Content_Types].xml`, `extension.vsixmanifest`, `extension/package.json`, `extension/extension.js`, `extension/syntaxes/viscript.tmLanguage.json` và in SHA-256 (`vis-vscode-pack: OK <path> sha256=<64-hex>`).

### 2.3 Dogfooding Dự án Đa Module & Tài liệu Nâng cấp (`ST-402b`, `ST-402d`)
- **`crates/vis-cli/tests/cli_it/v13_e2e.rs`** (`#[path]` trong `cli_it.rs`, giữ **R8 = 39/40**): ≥ 6 ca E2E bao trùm `--v2-compat` (TAP + `--json` + `--stdin`, 0 đổi mặc định), dự án đa module nối liền `std.crypto` + `std.time` + `use ./lib/*` + `cmd` + `vis fmt --normalize-space` + `vis doc <dir> --public-only` + `vis run`/`--vm`/`--audit-caps` + `vis lsp`, và tính tái lập 2 lần chạy `bin/vis-vscode-pack` cho SHA-256 giống hệt nhau.
- **`docs/MIGRATION-v1-to-v13.md`**: tổng hợp trọn vẹn nâng cấp `v1.0 → v1.1 → v1.2 → v1.3` (không dùng khối ` ```vis ` để bảo toàn `BLOCK_COUNT = 31`; dùng ` ```text `). **KHÔNG** sửa `docs/SPEC.md` (do A0 tự đồng bộ sau nghiệm thu theo `AGENTS.md` §1).
