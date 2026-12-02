<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hành lang Tự trị Sóng 94 — `Track v1.4.0` Pha 1: Lõi Ngoại tuyến & Multi-Call Proxy `visup` (`ST-403a..c`, `ADR-011` / `VD-465`)

> **Ủy quyền tự trị (`VD-465`)**: Người dùng đã phê duyệt **`ADR-011` (`ACCEPTED`)**. Track `v1.3.0` đã hoàn tất 100% và **đóng băng trên `origin/track/v1.3`**. Agent 0 đã mở nhánh cách ly mới **`origin/track/v1.4`** để Agent 2 chạy tự chủ trọn vẹn **3 commit Pha 1 (`ST-403a` → `ST-403b` → `ST-403c`)** mà không cần dừng giữa các bước.
> - Sau khi xong đủ 3 commit + cổng xanh 100% trên **`ps` (Linux) + `bin/vis-targets --wasm` + `psvn` (Windows `gate --fast` exit 0)**, DỪNG báo cáo tổng hợp cho A0 kiểm toán trước khi mở tiếp Pha 2 (`Sóng 95: ST-404a..c`).

---

## 0. Luật Cứng & 6 Hàng rào Bắt buộc cho Crate Mới `crates/vis-up`

1. **NHÁNH DUY NHẤT: `track/v1.4`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.4 origin/track/v1.4
   git rev-parse --short HEAD
   ```
   - **CẤM TUYỆT ĐỐI** commit/push/merge lên `main` (`176926ba`), `track/v1.2` (`0f920703`), hoặc `track/v1.3` (đã đóng băng!). Mọi lần đẩy chỉ dùng `git push -u origin track/v1.4`.
2. **0 phụ thuộc Cargo bên thứ ba mới · 0 `unsafe`**:
   - `crates/vis-up/Cargo.toml` chỉ dùng `std` + `sha2 = { workspace = true }` (đã có trong `[workspace.dependencies]`, `Cargo.lock` không kéo thêm bất kỳ crate ngoài nào!).
   - Đặt **`#![forbid(unsafe_code)]`** ở đầu `crates/vis-up/src/lib.rs` và `crates/vis-up/src/main.rs` (luật R2).
3. **Đồng bộ 3 cổng khi nâng workspace từ 23 → 24 crate (tại Commit 1 `ST-403a`)**:
   - `Cargo.toml`: thêm `"crates/vis-up"` vào `[workspace].members`.
   - `bin/vis-dag-check`: thêm `"vis-up": 4` vào `TANG_CUA` và thêm `"vis-up": {"vis-cli", "vis-syntax", "vis-types", "vis-interp", "vis-vm", "vis-lsp", "vis-host-native"}` vào `CAM_NGANG`.
   - `test/gate/dag-check-self-test.sh`: thêm `"vis-up"` vào danh sách crate mẫu và cập nhật kỳ vọng `vis-dag-check: OK — 24 crate / 5 tầng`.
   - `bin/vis-targets`: thêm `vis-up` vào mảng `CRATES=(...)`.
4. **Biên dịch chéo 100% xanh (`bin/vis-targets` gồm `x86_64-pc-windows-msvc` & `wasm32-unknown-unknown`)**:
   - Mọi API đặc thù Unix (`std::os::unix::process::CommandExt`, `std::os::unix::fs::MetadataExt`, `PermissionsExt`) **bắt buộc bọc `#[cfg(unix)]`** với nhánh `#[cfg(not(unix))]` biên dịch sạch trên Windows & `wasm32-unknown-unknown`!
5. **Luật R8 (`40/40`) & Rustdoc (`-D warnings`)**:
   - Tạo **ĐÚNG 1** tệp aggregator cấp 1: `crates/vis-up/tests/visup_it.rs` (`39 + 1 = 40/40` — chạm trần đúng 40, **CẤM** tạo tệp `.rs` cấp 1 thứ hai!). Mọi file test chi tiết đặt trong `crates/vis-up/tests/visup_it/*.rs` và khai bằng `#[path = "visup_it/..."]`.
   - Toàn bộ item `pub` trong `crates/vis-up` phải có rustdoc sạch (không cảnh báo `cargo doc --workspace --no-deps`).
6. **Không sửa tài liệu khoá & quản trị**:
   - **KHÔNG sửa** `docs/SPEC.md`, `agent/QUEUE.md`, `agent/SO-NO.md`, `agent/API-STD.txt`, `agent/API-CODES.txt`, `CHANGELOG.md`.
   - **3 commit tiếng Việt có dấu UTF-8 đầy đủ** (`[ST-403a]`, `[ST-403b]`, `[ST-403c]`). Giữ đĩa `ps` ≥ 12 GB.
   - Sau từng commit, tự kiểm ngay `cargo test -p vis-up` + `cargo clippy --workspace --all-targets -- -D warnings`.

---

## 1. Commit 1 — `ST-403a`: Khởi tạo `crates/vis-up`, Bố cục `$VISUP_HOME`, `settings.toml` & Cài Ngoại tuyến `--from-dir`

### Kiến trúc module gọn (< 400 dòng/tệp, R1 ≤ 1.500)
- `crates/vis-up/Cargo.toml`:
  - `name = "vis-up"`, `version.workspace = true`, `edition.workspace = true`, `license.workspace = true`, `rust-version.workspace = true`.
  - `[lib] path = "src/lib.rs"`, `[[bin]] name = "visup" path = "src/main.rs"`.
  - `[dependencies]`: `sha2 = { workspace = true }` (0 crate ngoài mới!).
- `crates/vis-up/src/lib.rs` (`#![forbid(unsafe_code)]`): xuất `pub mod home; pub mod settings; pub mod store; pub mod sha; pub mod resolve; pub mod proxy; pub mod cli;`.
- `crates/vis-up/src/home.rs`:
  - `visup_home() -> Result<PathBuf, String>`: ưu tiên `VISUP_HOME`, fallback `$HOME/.visup` (Unix) hoặc `%USERPROFILE%\.visup` (Windows).
  - `host_target() -> &'static str`: ánh xạ tất định `(OS, ARCH)` sang triple chuẩn (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`, fallback `<arch>-<os>`).
  - `bin_ext() -> &'static str`: `".exe"` trên Windows, `""` trên nền khác.
  - Chuẩn hoá tên toolchain (`ten_thu_muc(spec, target)`): kiểm chặt ký tự hợp lệ (`[A-Za-z0-9._+-]`, cấm `/`, `\`, `..`, rỗng) để chống path traversal!
- `crates/vis-up/src/settings.rs`:
  - Parser/serializer TOML tối giản, sạch, không cần crate `toml`/`serde`: đọc/ghi `~/.visup/settings.toml` hỗ trợ:
    - `default_toolchain = "1.4.0"`
    - `dist_server = "https://..."` (tùy chọn)
    - `[overrides]` bảng `"<đường-dẫn-chuẩn>" = "<spec>"` (thoát chuỗi `\` và `"` an toàn cho đường dẫn Windows `C:\...`!).
  - Ghi file nguyên tử: ghi ra `settings.toml.tmp.<pid>` cùng thư mục rồi `rename` (Windows: xoá đích trước nếu `rename` báo tồn tại).
- `crates/vis-up/src/sha.rs`:
  - `sha256_file(path) -> Result<String, String>` dùng `sha2::Sha256` (streaming 64 KiB buffer).
  - `parse_sha256sums(content) -> Result<Vec<(String, String)>, String>`: chấp nhận cả định dạng Linux `<64-hex>  <name>` và MINGW `<64-hex> *<name>`, chặn tên tệp có `/`, `\`, `..`, kiểm đúng 64 ký tự hex.
  - `verify_dir_sums(dir) -> Result<Vec<String>, String>`: đọc `SHA256SUMS`, kiểm từng tệp khớp 100% SHA-256 (thiếu tệp hoặc lệch hash ⇒ lỗi rõ tên tệp).
- `crates/vis-up/src/store.rs`:
  - `install_from_dir(home, spec, src_dir, force) -> Result<InstalledInfo, String>`:
    - Tương thích trực tiếp với thư mục output của `bin/vis-release` (`vis`/`vis.exe` ở gốc `src_dir` HOẶC `src_dir/bin/vis(.exe)`, kèm `LICENSE-APACHE`, `LICENSE-MIT`, `SHA256SUMS` nếu có).
    - Nếu `src_dir` có `SHA256SUMS`: **bắt buộc verify khớp 100%** trước khi cài! Nếu không có `SHA256SUMS`, tự tính SHA-256 của binary `vis(.exe)` và sinh `SHA256SUMS` trong thư mục đích.
    - Stage toàn bộ vào `<home>/tmp/install-<pid>-<spec>/` (`bin/vis(.exe)` + `LICENSE-*` + `SHA256SUMS` + `manifest.json` JSON tự format sạch gồm `spec`, `target`, `vis_sha256`, `source`).
    - Cấp quyền `0o755` cho `bin/vis` (`#[cfg(unix)]`).
    - Swap nguyên tử vào `<home>/toolchains/<spec>-<target>/` (nếu đã tồn tại và `!force` ⇒ báo lỗi rõ; nếu `force` ⇒ dọn cũ an toàn rồi `rename`).
    - Tự động tạo shim `<home>/bin/vis(.exe)` (hardlink tới `current_exe()`, fallback `copy`) khi chưa có.
    - Nếu chưa có `default_toolchain` ⇒ tự đặt `spec` vừa cài làm mặc định (giống `rustup`).
  - `uninstall(home, spec, force)`, `list(home)`, `verify_installed(home, spec)` (đối chiếu lại `SHA256SUMS` trên đĩa!).
- Cập nhật `Cargo.toml`, `bin/vis-dag-check`, `test/gate/dag-check-self-test.sh`, `bin/vis-targets`.
- Tự kiểm ngay: `./bin/vis-dag-check`, `bash test/gate/dag-check-self-test.sh`, `cargo test -p vis-up`.

**Commit 1**: `[ST-403a] khởi tạo crate crates/vis-up (Tầng 4 DAG), lưu trữ VISUP_HOME và cài đặt ngoại tuyến --from-dir có xác thực SHA-256 (ADR-011)`

---

## 2. Commit 2 — `ST-403b`: Phân giải 5 bậc, `vis-toolchain.toml`/`.vis-version` Parent-Walk & Multi-Call Proxy `vis`

### Tệp tạo/sửa
- `crates/vis-up/src/resolve.rs`:
  - `pub enum NguonChon { PlusArg, Env, Override(PathBuf), ToolchainFile(PathBuf), VersionFile(PathBuf), Default }`.
  - `pub struct KetQuaChon { pub spec: String, pub nguon: NguonChon, pub thu_muc: PathBuf, pub vis_bin: PathBuf }`.
  - Cài đặt **đúng thứ tự ưu tiên 5 bậc** của `ADR-011` §2.2:
    1. `+<spec>` ở `argv[1]` (kiểm hợp lệ, tước `+<spec>`).
    2. `VIS_TOOLCHAIN` (bỏ qua nếu rỗng).
    3. `settings.overrides`: tìm đường dẫn cha dài nhất khớp `cwd` (canonical hoá cả hai vế; dừng tại ranh giới thiết bị / gốc).
    4. `tim_tep_ghim(cwd)`: parent-walk từ `cwd` lên tổ tiên có **biên an toàn kiểu `#31`**:
       - Trên `#[cfg(unix)]`: lưu `dev_id` ban đầu qua `MetadataExt::dev()`, dừng ngay khi bước sang phân vùng (`dev_id`) khác!
       - Dừng sau khi kiểm tra tới `$HOME` (không vượt lên trên `$HOME` khi `cwd` nằm trong `$HOME`) hoặc gốc hệ tệp; giới hạn tối đa 64 cấp.
       - Tại mỗi thư mục: nếu thấy `vis-toolchain.toml` (parse phần `[toolchain]` → `channel = "..."`) thì ưu tiên dùng ngay; nếu không có thì kiểm `.vis-version` (dòng đầu không rỗng, bỏ comment `#`).
    5. `settings.default_toolchain`.
  - Ánh xạ `spec` qua `<home>/channels/<spec>` (nếu là tên kênh như `stable`) trước khi tra `<home>/toolchains/<resolved>-<target>/bin/vis(.exe)`.
- `crates/vis-up/src/proxy.rs`:
  - `la_che_do_proxy(arg0: Option<&OsStr>) -> bool`: lấy `file_stem`, so sánh không phân biệt hoa thường == `"vis"`.
  - `chay_proxy(home, cwd, raw_args) -> ExitCode`:
    - Kiểm chống đệ quy: đọc `VISUP_RECURSION_DEPTH` (nếu `>= 8` ⇒ báo lỗi rõ ra stderr & thoát `2`), đặt `VISUP_RECURSION_DEPTH = depth + 1` cho tiến trình đích.
    - Kiểm canonical path `current_exe()` != `target_vis` (trùng ⇒ báo lỗi vòng lặp proxy & thoát `2`).
    - `#[cfg(unix)]`: dùng `std::os::unix::process::CommandExt::exec()` thay nguyên tiến trình (nếu `exec()` trả lỗi ⇒ in lỗi stderr & thoát `127`/`2`).
    - `#[cfg(not(unix))]`: `Command::new(&target_vis).args(&forwarded).status()` kế thừa stdio và trả đúng exit code (0..255).

**Commit 2**: `[ST-403b] cài đặt bộ phân giải toolchain 5 bậc (vis-toolchain.toml/.vis-version có biên) và multi-call proxy vis (ADR-011)`

---

## 3. Commit 3 — `ST-403c`: Trọn bộ CLI `visup` & Kiểm thử E2E Đa Nền (`crates/vis-up/tests/visup_it.rs`, R8 = 40/40)

### Tệp tạo/sửa
- `crates/vis-up/src/cli.rs` & `crates/vis-up/src/main.rs`:
  - Điều phối: kiểm `proxy::la_che_do_proxy(env::args_os().next().as_deref())` trước tiên!
  - Cài đủ bộ lệnh Pha 1:
    - `visup --version` / `-V`, `visup --help` / `-h`
    - `visup toolchain install <spec> --from-dir <dir> [--force]` (và alias `visup install ...`)
    - `visup toolchain uninstall <spec> [--force]` (và alias `visup uninstall ...`)
    - `visup toolchain list` (và alias `visup list`) — đánh dấu `(default)` / `(active, <nguồn>)`
    - `visup default [<spec>]`
    - `visup override set <spec> [--path <dir>]` · `unset [--path <dir>]` · `list`
    - `visup show` — in `VISUP_HOME`, danh sách toolchain đã cài, toolchain đang kích hoạt + nguồn chọn + kết quả `<vis> --version`
    - `visup which vis` — in đường dẫn tuyệt đối của binary đích
    - `visup run <spec> [--] <args...>` — thực thi trực tiếp phiên bản `<spec>`
    - `visup verify [<spec>]` — kiểm lại `SHA256SUMS` toàn bộ toolchain (hoặc `<spec>` chỉ định)
    - `visup shim sync` (tạo/đồng bộ lại `<home>/bin/vis(.exe)` bằng hardlink/copy — cực tiện cho test và cài đặt)
  - Mã thoát nhất quán ViScript: `0` thành công, `1` lỗi thực thi/verify, `2` sai cú pháp/thiếu toolchain.
- Tạo **đúng 1** tệp aggregator cấp 1 `crates/vis-up/tests/visup_it.rs` (`R8 = 40/40`!) khai 2 module con trong `crates/vis-up/tests/visup_it/`:
  1. `crates/vis-up/tests/visup_it/store_cli.rs` (≥ 6 ca):
     - Cài ngoại tuyến 2 phiên bản giả lập (`1.3.0`, `1.4.0`) có `SHA256SUMS` thật → `list`, `default`, `show`, `which vis`, `verify` PASS.
     - Tráo 1 byte trong binary đã cài ⇒ `visup verify` BẮT LỖI (exit ≠ 0); tráo trong nguồn `--from-dir` có `SHA256SUMS` ⇒ `install` từ chối & KHÔNG để lại thư mục rác trong `toolchains/`.
     - `uninstall` chặn gỡ bản `default` khi không có `--force`, gỡ sạch khi có `--force`.
     - Chặn tên spec độc hại (`../evil`, `a/b`, rỗng) ⇒ exit 2.
  2. `crates/vis-up/tests/visup_it/proxy_resolve.rs` (≥ 6 ca):
     - Tạo bản copy/hardlink `vis(.exe)` từ `CARGO_BIN_EXE_visup`, cài 2 bản binary thật (dùng `env!("CARGO_BIN_EXE_vis")` hoặc script/stub đa nền — **lưu ý Windows**: trên Windows không chạy shell script `#!/bin/sh`, hãy dùng binary `test-child.exe` hoặc chính 2 bản copy của `vis`/`visup` hoặc mini-stub thực sự chạy được trên cả Linux & Windows! Gợi ý sạch nhất: bản cài `1.3.0` dùng binary `vis` thật (hoặc `visup` không phải proxy? Không — dùng `vis` thật kết hợp `visup which vis` để kiểm chính xác đường dẫn đích, VÀ chạy `vis +1.3.0 --version` / `vis run <file>` thật!), nhờ vậy 100% đa nền Linux/macOS/Windows!).
     - Kiểm **đủ cả 5 bậc ưu tiên** (`+1.3.0` thắng `VIS_TOOLCHAIN` thắng `override` thắng `vis-toolchain.toml` thắng `.vis-version` thắng `default`)!
     - Kiểm parent-walk tìm `vis-toolchain.toml` từ thư mục con `a/b/c` và dừng sạch tại biên `$HOME`.
     - Kiểm `vis +1.3.0` tước đúng `+1.3.0` và truyền nguyên vẹn mọi đối số còn lại sang binary đích.
     - Kiểm chống đệ quy vô tận (`VISUP_RECURSION_DEPTH=8` ⇒ thoát 2 kèm thông báo rõ).

**Commit 3**: `[ST-403c] hoàn thiện lệnh CLI visup và bộ kiểm thử E2E đa nền visup_it (ADR-011, R8 40/40)`

---

## 4. Cổng Nghiệm thu Cuối Sóng 94 (Bắt buộc xanh 100% trên `ps` + WASI + `psvn` Windows)

Chạy tuần tự sau khi hoàn tất đủ 3 commit trên **`track/v1.4`**:
1. `df -h /` (≥ 12 GB trống)
2. `cargo build -p vis-cli --bins && cargo build -p vis-up --bins`
3. `cargo test -p vis-up -- --nocapture` (toàn bộ unit + `visup_it` PASS)
4. `./bin/vis-dag-check` (`24 crate / 5 tầng, 0 cạnh cấm`) & `bash test/gate/dag-check-self-test.sh` (PASS)
5. `./vis-dev rules` (R1..R10 PASS — xác nhận **R8 = 40/40**, **0 `unsafe`**)
6. **`./vis-dev gate --fast`** (PASS trọn vẹn, gồm `rustdoc -D warnings` 24/24 crate + L0!)
7. **`./bin/vis-targets --wasm`** (PASS cả ma trận `24 crate × 2 target` `x86_64-pc-windows-msvc` + `wasm32-unknown-unknown` lẫn WASI runtime `390/390`, `28/28`, `400×2`!)
8. `cargo clippy --workspace --all-targets -- -D warnings`
9. Push **CHỈ `origin/track/v1.4`** và xác nhận 4 nhánh cách ly:
   ```bash
   git push -u origin track/v1.4
   git rev-parse --short origin/main origin/track/v1.2 origin/track/v1.3 origin/track/v1.4
   ```
10. **Kiểm chứng chéo Windows trên `psvn`**:
    - Sync `psvn` sang HEAD mới của `origin/track/v1.4`.
    - Chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st403-psvn-gate.log -- ./vis-dev gate --fast` (exit **0** trọn vẹn!).
    - Chạy riêng `cargo test -p vis-up -- --nocapture` trên `psvn` (xác nhận hardlink shim + proxy spawn + 5 bậc ưu tiên xanh 100% trên Windows!).
    - **Restore `psvn` về đúng `0dc9207a` (`DIRTY=0`)**.

Hoàn tất thì gửi **1 báo cáo tổng hợp** cho A0 (3 SHA commit + bảng bằng chứng `ps`/targets-wasm/`psvn` + `df -h /`), rồi **DỪNG** để A0 kiểm toán Pha 1 trước khi mở tiếp Pha 2 (`Sóng 95: ST-404a..c`)!
