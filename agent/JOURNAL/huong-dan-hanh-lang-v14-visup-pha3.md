<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hành lang Tự trị Sóng 96 — `Track v1.4.0` Vá Kiểm toán Bảo mật Pha 2 & Khép Trọn Pha 3 `visup` (`ST-404d` + `ST-405a..c`, `ADR-011` / `VD-467`)

> **Ủy quyền tự trị (`VD-467`)**: Agent 0 đã kiểm toán từng dòng **Sóng 95 (`a5f62c4a..15f873b8`)**:
> - **`ST-403d` = `DONE`** (đủ 6 điểm `A1..A6`, `26/26` test xanh cả default lẫn `--features net-sig` trên Linux `ps` & Windows `psvn`, `vis-targets --wasm` PASS `24 crate × 2 target`).
> - Kiểm toán bảo mật từng dòng của Pha 2 phát hiện **7 lỗi thực tế (`S1..S7`)**, trong đó có **2 lỗi bảo mật nghiêm trọng** (zip-bomb OOM trong `archive.rs` & path traversal qua `t.archive` trong `self_cmd.rs`) và **1 lỗi liên thông thật** (`bin/vis-release` đóng `bin/vis` vào archive nhưng giữ `SHA256SUMS` trỏ `vis` ở gốc nên `visup --from-archive` không cài được output thật của `bin/vis-release`!).
> - Agent 2 được giao chạy tự chủ liên hoàn **4 commit (`ST-404d` → `ST-405a` → `ST-405b` → `ST-405c`)** trên **`origin/track/v1.4`** để **vá sạch `S1..S7` và khép trọn 100% Track `v1.4.0` (`visup`)**!

---

## 0. Luật Cứng & Bất biến

1. **NHÁNH DUY NHẤT: `track/v1.4`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.4 origin/track/v1.4
   git rev-parse --short HEAD
   ```
   - **CẤM TUYỆT ĐỐI** commit/push/merge lên `main` (`176926ba`), `track/v1.2` (`0f920703`), hoặc `track/v1.3` (`2602cfb5`). Chỉ push `git push -u origin track/v1.4`.
2. **Bất biến tuyệt đối**:
   - **0 phụ thuộc Cargo bên thứ ba mới** · **`#![forbid(unsafe_code)]`** (0 `unsafe`, R2).
   - **R8 giữ ĐÚNG `40/40`**: **CẤM** tạo tệp `.rs` cấp 1 mới trong `tests/`! Mọi test Rust mới đặt vào `crates/vis-up/tests/visup_it/net_update.rs` (hoặc submodule `#[path]` trong `crates/vis-up/tests/visup_it.rs`).
   - **SPDX header bắt buộc** ở dòng 1/2 cho mọi tệp mới (`install.sh`, `install.ps1`, `test/visup/install_test.sh`, `crates/vis-up/src/components.rs`, `docs/VISUP.md`).
   - **Bảo toàn `BLOCK_COUNT = 31`**: trong `docs/VISUP.md` chỉ dùng ` ```text ` / ` ```toml ` / ` ```bash ` / ` ```yaml `, **TUYỆT ĐỐI KHÔNG** dùng khối ` ```vis `!
   - **KHÔNG sửa** `docs/SPEC.md` (A0 sẽ tự đồng bộ sau nghiệm thu), `agent/QUEUE.md`, `agent/SO-NO.md`, `agent/API-STD.txt`, `agent/API-CODES.txt`, `CHANGELOG.md`.
   - **4 commit tiếng Việt có dấu UTF-8 đầy đủ** (`[ST-404d]`, `[ST-405a]`, `[ST-405b]`, `[ST-405c]`). Giữ đĩa `ps` ≥ 12 GB.
   - Sau từng commit, tự kiểm ngay `cargo test -p vis-up` + `cargo test -p vis-up --features net-sig` + `cargo clippy --workspace --all-targets -- -D warnings`.

---

## 1. Commit 1 — `ST-404d`: Vá 7 Lỗi Bảo mật & Liên thông Pha 2 (`S1..S7`)

1. **`S1` (CRITICAL — Chặn Zip-Bomb OOM trong `crates/vis-up/src/archive.rs`)**:
   - Trước khi gọi `fs::read(archive)` trong `giai_nen_zip`: kiểm `fs::metadata(archive)?.len() <= GIOI_HAN_TONG` (vượt ⇒ lỗi ngay, không đọc tệp quá lớn vào RAM).
   - Ở nhánh `method == 8` (Deflate): **KHÔNG** gọi `dec.read_to_end(&mut out)` không giới hạn! Bọc `dec` bằng `Read::take(&mut dec, (GIOI_HAN_TONG - tong).saturating_add(1))` (hoặc `GioiHanR` tới trần `uncomp_size.min(GIOI_HAN_TONG - tong) + 1`) ⇒ nếu giải nén vượt `GIOI_HAN_TONG - tong` hoặc vượt `uncomp_size`, dừng đọc NGAY LẬP TỨC và trả lỗi zip-bomb!
2. **`S2` (CRITICAL — Chặn Path Traversal qua `t.archive` trong `net.rs` & `self_cmd.rs`)**:
   - Trong `net::parse_channel_manifest` VÀ kiểm phòng thủ lại trong `self_cmd::cmd_update`: kiểm `t.archive` **BẮT BUỘC là basename phẳng an toàn** (không rỗng, không chứa `/`, `\`, `:`, `..`, không bắt đầu bằng `.`, và kết thúc bằng `.tar.gz`/`.tgz`/`.zip`). Mọi tên như `../../evil.tar.gz` ⇒ từ chối ngay!
3. **`S3` (HIGH — `--from-file` + `--key` fail-closed & `self uninstall --yes` an toàn trong `self_cmd.rs`)**:
   - Trong `cmd_self_update`: khi truyền `--from-file <p>` VÀ `!keys.is_empty()`, thêm hỗ trợ cờ tuỳ chọn `--sig <path>` (mặc định `<p>.sig` cùng thư mục) và **bắt buộc xác minh Ed25519** qua `sig::xac_minh_ed25519` (thiếu `.sig` hoặc tắt `net-sig` ⇒ fail-closed thoát `1`!).
   - Trong `cmd_self_uninstall --yes`:
     - Xoá sạch `toolchains/`, `channels/`, `downloads/`, `tmp/`, `settings.toml`, `bin/vis(.exe)` bên trong `home` (có guard từ chối nếu `home` là `/` hoặc bằng `$HOME`/`%USERPROFILE%`).
     - **CHỈ** xoá/đổi tên `.old` cho `current_exe()` khi canonical path của `current_exe()` thực sự nằm bên trong `home.join("bin")` (tránh xoá nhầm `target/debug/visup` khi chạy test!).
4. **`S4` (HIGH — Sửa lệch `SHA256SUMS` trong `bin/vis-release --pack-dir` + probe Python + `$HOME` guard)**:
   - Trong `bin/vis-release`:
     - Thêm `$HOME` / tổ tiên `$HOME` guard cho `--pack-dir` (tương tự `--out-dir`).
     - Dò Python theo thứ tự `python3` / `python` / `py -3` trong `vis_release_pack`, `vis_release_host_target` và `test/release/run.sh` (không hardcode `python3`).
     - **QUAN TRỌNG**: trong `vis_release_pack`, tạo nội dung `SHA256SUMS` **riêng cho archive** ghi đúng đường dẫn bên trong archive (`<hash>  bin/vis(.exe)`, `<hash>  LICENSE-APACHE`, `<hash>  LICENSE-MIT`) thay vì chép nguyên `<out>/SHA256SUMS` (vốn ghi `vis` ở gốc khiến `visup --from-archive` báo thiếu tệp `vis`!).
5. **`S5` (MEDIUM — Chặn PAX DoS trong `archive.rs`)**:
   - Giới hạn kích thước mỗi PAX header (`b'x' | b'g'`) ≤ `1 MiB` (`1024 * 1024`) và tăng bộ đếm `dem` (so với `GIOI_HAN_TEP`) cho mỗi PAX header để tránh vòng lặp/đọc vô hạn.
6. **`S6` (MEDIUM — Gia cố `net.rs`)**:
   - Trong `get_gioi_han`: **cấm hạ cấp giao thức `https://` → `http://`** khi theo redirect (báo lỗi rõ!).
   - Trong `parse_url`: từ chối mọi URL chứa `\r`, `\n`, `\0` hoặc khoảng trắng (chống CRLF header injection), và hỗ trợ IPv6 bracketed `[::1]:port`.
   - Trong `parse_json` (`Jp`): thêm bộ đếm độ sâu đệ quy `depth <= 64` (vượt ⇒ trả `Err`, chống stack overflow trên JSON lồng sâu độc hại).
7. **`S7` (LOW — Tái sử dụng cache hợp lệ trong `self_cmd.rs::cmd_update`)**:
   - Trước khi gọi `net::get(&t.url)`, nếu `archive_path` đã tồn tại trên đĩa VÀ `sha::sha256_file(&archive_path)` khớp `t.sha256` (và kích thước khớp nếu `t.size > 0`) ⇒ dùng thẳng tệp cache mà không tải lại!
8. **Test hồi quy `S1..S7`** trong `crates/vis-up/tests/visup_it/net_update.rs` + `test/release/run.sh`:
   - Test zip-bomb (tệp ZIP deflate khai `uncomp_size = 10` nhưng giải nén > 64 MiB hoặc > `uncomp_size`) bị chặn tức thì.
   - Test manifest có `"archive": "../evil.tar.gz"` bị từ chối.
   - Test URL có `\r\n` và JSON lồng 100 cấp bị từ chối; test hàm kiểm chống downgrade `https://` → `http://`.
   - Test `self update --from-file` kèm `--key` (fail-closed khi tắt `net-sig` và verify thật khi bật `net-sig`) & `self uninstall --yes` dọn sạch `toolchains/`/`settings.toml` mà không xoá `target/debug/visup`.
   - Test liên thông thật: đóng gói archive bằng `bin/vis-release --pack-dir` (trong `test/release/run.sh` hoặc `visup_it`) và cài thành công bằng `visup toolchain install ... --from-archive <archive>` + `visup verify`!

**Commit 1**: `[ST-404d] vá 7 lỗi bảo mật và liên thông Pha 2 visup (zip-bomb, path traversal t.archive, SHA256SUMS bin/vis trong vis-release, redirect downgrade, CRLF/JSON depth, self update/uninstall)`

---

## 2. Commit 2 — `ST-405a`: Trình Cài đặt 1 dòng `install.sh` & `install.ps1` + Kiểm thử Ngoại tuyến

### Tệp tạo
1. `install.sh` (`#!/usr/bin/env sh`, `# SPDX-License-Identifier: MIT OR Apache-2.0`, `chmod +x`, thuần POSIX `sh` chạy được trên Linux & macOS):
   - Hỗ trợ cờ: `--version <ver>`, `--dist-server <url>`, `--home <dir>` (mặc định `${VISUP_HOME:-$HOME/.visup}`), `--key <64-hex>`, `--from-dir <dir>` (chế độ ngoại tuyến/CI không tải mạng), `--dry-run`, `--no-modify-path`, `-h|--help`.
   - Tự nhận diện `OS/arch` → target triple (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-apple-darwin`).
   - Khi `--dry-run`: in kế hoạch (`target`, `home`, `source`, `modify_path`) rồi thoát `0` không đụng đĩa.
   - Khi cài thật: xác thực `SHA256SUMS` (nếu có trong `--from-dir` hoặc tải kèm) bằng `sha256sum`/`shasum -a 256`, cài `visup` vào `<home>/bin/visup` (`chmod 755`), chạy `"<home>/bin/visup" shim sync`; chỉ thêm `export PATH="<home>/bin:$PATH"` vào profile shell (có kiểm tránh chèn trùng) khi KHÔNG truyền `--no-modify-path`.
2. `install.ps1` (`# SPDX-License-Identifier: MIT OR Apache-2.0`, PowerShell Windows):
   - Tham số tương ứng: `-Version`, `-DistServer`, `-HomeDir`, `-Key`, `-FromDir`, `-DryRun`, `-NoModifyPath`, `-Help`.
   - Nhận diện `x86_64-pc-windows-msvc` / `aarch64-pc-windows-msvc`, kiểm SHA-256 bằng `Get-FileHash -Algorithm SHA256`, cài `<HomeDir>\bin\visup.exe`, chạy `visup.exe shim sync`, chỉ cập nhật User `PATH` khi không bật `-NoModifyPath`.
3. `test/visup/install_test.sh` (`#!/usr/bin/env bash`, `# SPDX-License-Identifier: MIT OR Apache-2.0`, `chmod +x`):
   - Kiểm `sh -n install.sh` (cú pháp POSIX sạch).
   - Chạy `sh install.sh --dry-run --home /tmp/...` (exit `0`, không tạo thư mục).
   - Chạy cài ngoại tuyến thật `sh install.sh --from-dir <tmp-src> --home <tmp-home> --no-modify-path` với binary `visup` vừa build + `SHA256SUMS` thật ⇒ xác minh `<tmp-home>/bin/visup` & `<tmp-home>/bin/vis` tồn tại và `<tmp-home>/bin/visup --version` PASS, kiểm thêm từ chối khi `SHA256SUMS` bị sửa 1 byte, và không đụng `$HOME` thật!
   - Kiểm `install.ps1` có đủ tham số `-DryRun`/`-NoModifyPath`/`-FromDir`/`Get-FileHash`.

**Commit 2**: `[ST-405a] thêm trình cài đặt 1 dòng install.sh và install.ps1 kèm kiểm thử ngoại tuyến test/visup/install_test.sh (ADR-011 Pha 3)`

---

## 3. Commit 3 — `ST-405b`: Tích hợp `editors/vscode/extension.js` với `visup`

### Tệp sửa
1. `editors/vscode/extension.js`:
   - Tách hàm thuần `resolveVisCommand(configuredPath, env, homeDir, existsSyncFn)` (export qua `module.exports = { activate, deactivate, resolveVisCommand }`):
     1. Nếu `configuredPath` (từ `viscript.serverPath`) được người dùng đặt tường minh khác rỗng và khác `'vis'` ⇒ dùng nguyên `configuredPath`.
     2. Ngược lại: tính `visupHome = env.VISUP_HOME || path.join(homeDir, '.visup')`, `shim = path.join(visupHome, 'bin', process.platform === 'win32' ? 'vis.exe' : 'vis')`; nếu `existsSyncFn(shim)` ⇒ trả về `shim` (chạy qua proxy `visup` tại thư mục workspace để tự chọn đúng toolchain trong `vis-toolchain.toml`/`.vis-version`!).
     3. Fallback ⇒ `'vis'` (giữ nguyên 100% tương thích khi máy chưa cài `visup`).
   - Trong `activate(context)`: truyền `options: workspaceFolder ? { cwd: workspaceFolder.uri.fsPath } : undefined` vào `serverOptions` để proxy `visup` nhận đúng thư mục dự án!
2. Cập nhật `bin/vis-vscode-check`: giữ nguyên toàn bộ kiểm định cũ + nếu có `node`, chạy thêm 1 smoke `node -e` kiểm `resolveVisCommand` (nhánh `configuredPath`, nhánh `VISUP_HOME/bin/vis` tồn tại, và nhánh fallback `'vis'`).
3. Xác minh cả `./bin/vis-vscode-check` và `./bin/vis-vscode-pack --verify` PASS!

**Commit 3**: `[ST-405b] tích hợp editors/vscode/extension.js ưu tiên khởi động vis lsp qua shim visup theo workspace (ADR-011 Pha 3)`

---

## 4. Commit 4 — `ST-405c`: Thành phần `components`, Tài liệu `docs/VISUP.md` & E2E Trọn chuỗi `Track v1.4.0`

### Tệp tạo/sửa
1. `crates/vis-up/src/components.rs` (< 220 dòng, `#![forbid(unsafe_code)]`) + nối `cli.rs`:
   - Hỗ trợ thành phần mở rộng chuẩn: `wasm-runtime`, `vscode-ext`.
   - Lưu trữ tại `<toolchain_dir>/components/<name>/` (gồm tệp đã cài + `SHA256SUMS` + metadata).
   - 3 lệnh con `visup component`:
     - `visup component list [--toolchain <spec>]` (liệt kê thành phần khả dụng & trạng thái `installed` / `available`).
     - `visup component add <name> --from-file <path> [--sha256 <64-hex>] [--toolchain <spec>] [--force]` (kiểm tên thành phần hợp lệ, kiểm `--sha256` nếu truyền, ghi nguyên tử + sinh `SHA256SUMS`).
     - `visup component remove <name> [--toolchain <spec>]`.
2. Tạo `docs/VISUP.md` (`<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->`, **TUYỆT ĐỐI KHÔNG dùng khối ` ```vis `** — chỉ dùng ` ```text ` / ` ```toml ` / ` ```bash ` / ` ```yaml ` để giữ `BLOCK_COUNT = 31`!):
   - Hướng dẫn cài đặt (`install.sh` / `install.ps1` + cài ngoại tuyến `--from-dir` / `--from-archive`), bố cục `$VISUP_HOME`, bảng ưu tiên 5 bậc, `vis-toolchain.toml` & `.vis-version`, bảng toàn bộ lệnh `visup`, xác thực Ed25519 (`--key` / `VISUP_DIST_KEY`, `net-sig`), tích hợp VS Code, thành phần `components`, và mẫu pipeline CI (GitHub Actions / air-gapped mirror `VISUP_DIST_SERVER`).
   - Thêm 1 dòng vào `docs/README.md` trỏ tới `VISUP.md`.
3. Mở rộng `crates/vis-up/tests/visup_it/net_update.rs` (cùng 1 aggregator `visup_it.rs`, **R8 giữ ĐÚNG `40/40`**!) thêm ≥ 3 ca E2E Pha 3 (`component add/list/remove` + kiểm `--sha256` sai bị chặn + kịch bản liên chuỗi cài `1.3.0` & `1.4.0` → ghim `vis-toolchain.toml` → chuyển qua `vis +1.3.0` → cài component `vscode-ext` → `visup verify` toàn bộ PASS).

**Commit 4**: `[ST-405c] bổ sung quản lý components, tài liệu docs/VISUP.md và E2E trọn chuỗi Track v1.4.0 (ADR-011 Pha 3, R8 40/40)`

---

## 5. Cổng Nghiệm thu Cuối Track `v1.4.0` (Bắt buộc xanh 100% trên `ps` + `net-sig` + `vis-targets --wasm` + `psvn` Windows)

Chạy tuần tự sau khi hoàn tất đủ 4 commit trên **`track/v1.4`**:
1. `df -h /` (≥ 12 GB trống)
2. `cargo test -p vis-up -- --nocapture` (default)
3. **`cargo test -p vis-up --features net-sig -- --nocapture`** (bật HTTPS + Ed25519 thật)
4. `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-up --features net-sig --no-deps`
5. `cargo clippy --workspace --all-targets -- -D warnings && cargo clippy -p vis-up --features net-sig --all-targets -- -D warnings`
6. `./test/release/run.sh` (PASS gồm `--pack-dir` + `--channel` + liên thông `visup --from-archive`)
7. `bash test/visup/install_test.sh` (PASS)
8. `./bin/vis-vscode-check` và `./bin/vis-vscode-pack --out /tmp/vis-v14-check.vsix --verify && rm -f /tmp/vis-v14-check.vsix` (PASS)
9. `./bin/vis-dag-check && bash test/gate/dag-check-self-test.sh && ./vis-dev rules` (**24 crate / 5 tầng**, **R8 = 40/40**, **0 `unsafe`**)
10. **`./vis-dev gate --fast`** (PASS trọn vẹn gồm `doc-examples` `BLOCK_COUNT = 31` + L0!)
11. **`./bin/vis-targets --wasm`** (PASS ma trận `24 crate × 2 target` + WASI `390/390`, `28/28`, `400×2`)
12. Push **CHỈ `origin/track/v1.4`** và xác nhận `origin/main = 176926ba`, `origin/track/v1.2 = 0f920703`, `origin/track/v1.3 = 2602cfb5` nguyên vẹn.
13. **Kiểm chứng chéo Windows trên `psvn`**:
    - Sync `psvn` sang HEAD mới của `origin/track/v1.4`.
    - Chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st405-psvn-gate.log -- ./vis-dev gate --fast` (exit **0** trọn vẹn!).
    - Chạy riêng `cargo test -p vis-up --features net-sig -- --nocapture` trên `psvn` (PASS 100%!).
    - **Restore `psvn` về đúng `0dc9207a` (`DIRTY=0`)**.

Hoàn tất thì gửi **1 báo cáo tổng hợp** cho A0 (4 SHA commit + bảng bằng chứng `ps`/`net-sig`/`vis-targets --wasm`/`psvn` + `df -h /` + xác nhận 4 nhánh) rồi **DỪNG** để A0 kiểm toán & đồng bộ `docs/SPEC.md` khép trọn **100% Track `v1.4.0` (`visup`)**!
