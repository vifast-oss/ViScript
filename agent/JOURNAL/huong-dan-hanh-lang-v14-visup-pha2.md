<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hành lang Tự trị Sóng 95 — `Track v1.4.0` Gia cố Pha 1 & Triển khai Pha 2 `visup` (`ST-403d` + `ST-404a..c`, `ADR-011` / `VD-466`)

> **Ủy quyền tự trị (`VD-466`)**: Agent 0 đã kiểm toán từng dòng **Sóng 94 Pha 1 (`3cdc244e..dfee4eb3`)**: cấu trúc `crates/vis-up` sạch, xanh `13/13` trên cả Linux `ps` & Windows `psvn`, `vis-dag-check 24/5` + `vis-targets --wasm` PASS (`ST-403a..c` = `DONE`), đồng thời phát hiện **6 điểm gia cố kỹ thuật (`A1..A6`)**.
> Agent 2 được giao chạy tự chủ liên hoàn **4 commit (`ST-403d` → `ST-404a` → `ST-404b` → `ST-404c`)** trên **`origin/track/v1.4`** mà không cần dừng giữa các bước!

---

## 0. Luật Cứng & Hàng rào Kiến trúc Pha 2 (Đọc kỹ trước khi viết mã!)

1. **NHÁNH DUY NHẤT: `track/v1.4`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.4 origin/track/v1.4
   git rev-parse --short HEAD
   ```
   - **CẤM TUYỆT ĐỐI** commit/push/merge lên `main` (`176926ba`), `track/v1.2` (`0f920703`), hoặc `track/v1.3` (`2602cfb5`). Chỉ push bằng `git push -u origin track/v1.4`.
2. **Hàng rào `bin/vis-targets` cho `ring` / `rustls` (CỰC QUAN TRỌNG — cùng mẫu `vis-pkg/pkg-sig`)**:
   - `bin/vis-targets` chạy `cargo check -p vis-up --target x86_64-pc-windows-msvc` và `--target wasm32-unknown-unknown` với feature mặc định của crate (trên Linux `ps` không có `lib.exe` để biên dịch C/asm của `ring`!).
   - Do đó trong `crates/vis-up/Cargo.toml`:
     ```toml
     [features]
     default = []
     net-sig = ["dep:ring", "dep:rustls", "dep:webpki-roots"]

     [dependencies]
     sha2 = { workspace = true }
     flate2 = { version = "1", default-features = false, features = ["rust_backend"] }
     ring = { workspace = true, optional = true }
     rustls = { workspace = true, optional = true }
     webpki-roots = { workspace = true, optional = true }
     ```
   - **0 crate bên thứ ba mới**: `flate2` (`rust_backend` thuần Rust, biên dịch xanh cả `windows-msvc` lẫn `wasm32-unknown-unknown`!) cùng `sha2`, `ring`, `rustls`, `webpki-roots` ĐỀU ĐÃ CÓ trong `Cargo.lock`!
   - **Fail-closed tuyệt đối**: khi tắt `net-sig` mà người dùng truyền URL `https://` hoặc khoá xác thực Ed25519 (`--key` / `VISUP_DIST_KEY` / chữ ký bắt buộc), **BẮT BUỘC trả lỗi rõ** ("bản build `visup` này chưa bật feature `net-sig`"), **KHÔNG BAO GIỜ** im lặng bỏ qua xác thực chữ ký!
   - **BẢO TOÀN `CAM_NGANG["vis-up"]`**: **KHÔNG** phụ thuộc `vis-http` (vì `vis-http` kéo `vis-syntax` bị cấm trong DAG); cài client HTTP/1.1 + TLS gọn nhẹ ngay trong `crates/vis-up/src/net.rs`.
3. **Bất biến tuyệt đối**:
   - **`#![forbid(unsafe_code)]`** (0 `unsafe`, R2).
   - **R8 giữ ĐÚNG `40/40`**: **CẤM** tạo tệp `.rs` cấp 1 mới trong `tests/`! Đặt module test mới vào `crates/vis-up/tests/visup_it/net_update.rs` và thêm `#[path = "visup_it/net_update.rs"] mod net_update;` trong `crates/vis-up/tests/visup_it.rs`.
   - **Rustdoc sạch `-D warnings`** cho cả cấu hình mặc định lẫn `--features net-sig`.
   - **KHÔNG sửa** `docs/SPEC.md`, `agent/QUEUE.md`, `agent/SO-NO.md`, `agent/API-STD.txt`, `agent/API-CODES.txt`, `CHANGELOG.md`.
   - **4 commit tiếng Việt có dấu UTF-8 đầy đủ** (`[ST-403d]`, `[ST-404a]`, `[ST-404b]`, `[ST-404c]`). Giữ đĩa `ps` ≥ 12 GB.
   - Sau từng commit: chạy `cargo test -p vis-up` + `cargo test -p vis-up --features net-sig` (từ `ST-404b`) + `cargo clippy --workspace --all-targets -- -D warnings`.

---

## 1. Commit 1 — `ST-403d`: Vá 6 Điểm Kiểm toán A0 Sóng 94 (`A1..A6`)

1. **`A1` (`store.rs` — Swap `--force` nguyên tử có rollback)**:
   - Không xoá `dst_dir` trước khi tạo `stage`! Nếu `dst_dir.exists() && !force` thì từ chối sớm như cũ; nếu `force`, vẫn giữ nguyên `dst_dir` trong khi copy & ghi toàn bộ vào `stage`.
   - Trong `atomic_dir_swap(stage, dst_dir)`: nếu `dst_dir.exists()`, đổi tên `dst_dir` → `backup` (`<dst>.old.<pid>`) trước; đổi tên `stage` → `dst_dir`; thành công mới xoá `backup`; nếu thất bại thì khôi phục `backup` → `dst_dir` và trả lỗi rõ!
2. **`A2` (`settings.rs` — `atomic_rename` Unix-first)**:
   - Thử `std::fs::rename(tmp, dst)` **trước** (trên Unix là nguyên tử & tự ghi đè, không tạo cửa sổ mất `settings.toml` khi proxy `vis` chạy đồng thời!). Chỉ khi `rename` lỗi (Windows đích tồn tại) mới `remove_file(dst)` + retry `rename` + fallback `copy`.
3. **`A3` (`sha.rs` + `store.rs` — Bắt buộc `SHA256SUMS` phủ binary `vis` & chặn `:` drive-relative)**:
   - Trong `sha::parse_sha256sums`: từ chối tên chứa `:` (chặn `C:foo` trên Windows).
   - Trong `store::install_from_dir`: khi `src_sums.is_file()`, đối chiếu `ok_names` từ `verify_dir_sums(src_dir)` bắt buộc phải chứa tên tương đối của `src_vis` (`vis(.exe)` nếu `layout_bin == false`, hoặc `bin/vis(.exe)` nếu `layout_bin == true`); thiếu ⇒ từ chối cài!
4. **`A4` (`resolve.rs` — Cắt inline comment `#` trong `vis-toolchain.toml` & `.vis-version`)**:
   - Xử lý dòng `channel = "1.4.0" # ghi chú` (cắt phần `#...` ngoài dấu ngoặc kép/đơn) và `.vis-version` `1.4.0 # ghi chú`.
5. **`A5` (`proxy.rs` — Dùng chung hàng rào chống đệ quy & vòng lặp cho `chay_vis`)**:
   - Tách helper `kiem_chong_de_quy(target_vis, depth)` kiểm cả `depth >= 8` lẫn `canonical(current_exe) == canonical(target_vis)`, gọi ở cả `chay_proxy` VÀ `chay_vis` (`visup run`).
6. **`A6` (`resolve.rs` + `cli.rs` — Xuất `pub fn giai_kenh(home, spec) -> Result<String, String>`)**:
   - Đọc `<home>/channels/<spec>` (nếu có) và chạy `home::kiem_spec(&resolved)?` bảo đảm kênh không thể trỏ path-traversal; dùng thống nhất trong `resolve`, `cli::cmd_default`, `cli::cmd_run`, `cli::cmd_verify`!
7. Thêm test hồi quy cho `A1..A6` trong `crates/vis-up/tests/visup_it/{store_cli,proxy_resolve}.rs` (ví dụ: `SHA256SUMS` thiếu `vis` bị từ chối; `vis-toolchain.toml` có `# inline comment` đọc đúng; kênh `channels/stable -> 1.4.0` chạy được qua `visup run stable` & `vis +stable`; `visup run` chặn `VISUP_RECURSION_DEPTH=8`).

**Commit 1**: `[ST-403d] vá 6 điểm kiểm toán Sóng 94 (swap --force có rollback, atomic rename Unix-first, SHA256SUMS phủ vis, inline comment, chống đệ quy chay_vis và giai_kenh thống nhất)`

---

## 2. Commit 2 — `ST-404a`: Nâng cấp `bin/vis-release` Xuất Archive Tái lập (`.tar.gz`/`.zip`) & Chỉ mục `channel-<name>.json`

### Yêu cầu tương thích ngược tuyệt đối
- Mọi lệnh gọi `bin/vis-release` hiện hành (`test/release/run.sh`) **PHẢI giữ hành vi 100% như cũ** khi không truyền cờ mới!
- Bổ sung 3 cờ opt-in mới vào `bin/vis-release`:
  1. `--pack-dir <dir>`: sau khi stage & verify `SHA256SUMS` xong ở `--out-dir`, đóng gói thêm archive tái lập 100% vào `<dir>` bằng Python stdlib (`python3`/`python`/`py -3`):
     - Nếu `EXE_EXT=""` (Unix): `vis-<version>-<target>.tar.gz` (dùng `tarfile`, sắp thứ tự tên tăng dần, `mtime = 0`, `uid = 0`, `gid = 0`, `uname = ""`, `gname = ""`, chứa `bin/vis` mode `0o755` + `LICENSE-APACHE` + `LICENSE-MIT` + `SHA256SUMS` — lưu ý `SHA256SUMS` bên trong archive hash đúng đường dẫn `bin/vis`, `LICENSE-*` hoặc gốc tương thích với `vis-up`!).
     - Nếu `EXE_EXT=".exe"` (Windows): `vis-<version>-<target>.zip` (dùng `zipfile`, `ZIP_DEFLATED`, `date_time = (1980, 1, 1, 0, 0, 0)`, sắp thứ tự tăng dần, chứa `bin/vis.exe`, `LICENSE-APACHE`, `LICENSE-MIT`, `SHA256SUMS`).
     - In đường dẫn archive + SHA-256 + kích thước byte.
  2. `--channel <name>` (đi kèm `--pack-dir`, tùy chọn `--url-base <url>` mặc định `https://github.com/vifast-oss/ViScript/releases/download/v<version>`): sinh `<pack-dir>/channel-<name>.json` theo schema chuẩn `visup-channel1`:
     ```json
     {
       "format": "visup-channel1",
       "channel": "stable",
       "version": "1.1.0",
       "date": "2026-12-01",
       "targets": {
         "x86_64-unknown-linux-gnu": {
           "url": "https://github.com/vifast-oss/ViScript/releases/download/v1.1.0/vis-1.1.0-x86_64-unknown-linux-gnu.tar.gz",
           "archive": "vis-1.1.0-x86_64-unknown-linux-gnu.tar.gz",
           "sha256": "<64-hex>",
           "size": 123456
         }
       }
     }
     ```
     (Nếu `channel-<name>.json` đã tồn tại trong `--pack-dir` cho target khác cùng `version`, gộp thêm entry target mới vào `targets` để dễ gom build đa nền!).
  3. Bảo vệ an toàn `--pack-dir`: áp dụng đúng `vis_release_canon` (từ chối `/`, gốc repo/tổ tiên, `$HOME`/tổ tiên).
- Mở rộng `test/release/run.sh`: thêm ca kiểm `--pack-dir` + `--channel stable` (với cargo giả đã có), xác minh archive giải nén hợp lệ, tái lập SHA-256 2 lần đóng gói giống hệt nhau, và `channel-stable.json` đủ khoá `format`/`version`/`targets.<triple>.{url,sha256,size}`.

**Commit 2**: `[ST-404a] mở rộng bin/vis-release xuất archive tái lập (.tar.gz/.zip) và chỉ mục kênh channel-<name>.json (ADR-011 Pha 2)`

---

## 3. Commit 3 — `ST-404b`: Giải nén An toàn (`.tar.gz`/`.zip`), Xác thực Ed25519 (`visup-sig1`) & Tải HTTP/HTTPS (`net-sig`)

### Tệp tạo/sửa trong `crates/vis-up`
1. `crates/vis-up/Cargo.toml`: thêm `flate2 = { version = "1", default-features = false, features = ["rust_backend"] }`, và feature `net-sig = ["dep:ring", "dep:rustls", "dep:webpki-roots"]` (`default = []`).
2. `crates/vis-up/src/archive.rs` (`#![forbid(unsafe_code)]`, < 350 dòng):
   - Hỗ trợ giải nén an toàn 2 định dạng bằng thuần Rust (`flate2` `rust_backend`):
     - **`.tar.gz`** (`GzDecoder` + bộ đọc ustar 512-byte blocks): kiểm checksum header ustar, **CHỈ** chấp nhận regular file (`0` / `\0`) và directory (`5`), **TỪ CHỐI NGAY** symlink (`2`), hardlink (`1`), device/fifo; chặn mọi đường dẫn tuyệt đối, `\`, `:`, `..`, rỗng; trần tổng dung lượng giải nén `MAX_ARCHIVE_BYTES = 64 * 1024 * 1024` và trần số tệp `MAX_ARCHIVE_FILES = 256` (chống zip-bomb!).
     - **`.zip`** (bộ đọc ZIP thuần Rust theo End-Of-Central-Directory + Central Directory + Local File Header, hỗ trợ method `0` Stored & `8` Deflate qua `flate2::read::DeflateDecoder`): kiểm CRC-32 (hoặc chiều dài + chữ ký header), **TỪ CHỐI** symlink Unix mode `0o120000`, path traversal, và trần `64 MiB` / `256` tệp!
   - Nối `store::install_from_archive(home, spec, archive_path, expected_sha256, force)` giải nén vào `<home>/tmp/unpack-<pid>/` rồi chuyển tiếp qua cùng quy trình xác thực `SHA256SUMS` + swap nguyên tử có rollback của `install_from_dir`!
   - Nối cờ `--from-archive <file>` trong `cli::cmd_toolchain_install`.
3. `crates/vis-up/src/sig.rs` (< 180 dòng):
   - Hợp đồng chữ ký tất định **`visup-sig1`**: thông điệp ký = nội dung UTF-8 rút gọn (hoặc chuẩn hoá) của `channel-<name>.json` (hoặc byte nguyên bản tệp channel/checksum đi kèm tệp `.sig` chứa 128 ký tự hex = 64 byte chữ ký Ed25519).
   - Hỗ trợ **nhiều khoá công khai tin cậy** (`--key <64-hex>` lặp lại / `VISUP_DIST_KEY` phân tách phẩy hoặc khoảng trắng — hỗ trợ key rotation giống `vis-pkg/pkg_sig.rs`!).
   - Under `#[cfg(feature = "net-sig")]`: xác minh bằng `ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, pubkey)`.
   - Under `#[cfg(not(feature = "net-sig"))]`: **fail-closed**, trả `Err("visup: bản build này chưa bật feature `net-sig` nên không thể xác minh chữ ký Ed25519")`!
4. `crates/vis-up/src/net.rs` (< 320 dòng):
   - Hằng số mặc định: `DEFAULT_DIST_SERVER = "https://github.com/vifast-oss/ViScript/releases/download"`, ghi đè qua biến môi trường `VISUP_DIST_SERVER` hoặc `settings.dist_server`.
   - Bộ tải HTTP/1.1 streaming gọn:
     - Phân tích URL `http://` và `https://` (chặn scheme lạ, hỗ trợ IPv4/IPv6/hostname + port).
     - Kết nối `TcpStream` với timeout đọc/ghi 30s; với `https://` dùng `rustls::ClientConfig` + `webpki_roots::TLS_SERVER_ROOTS` (under `#[cfg(feature = "net-sig")]`, cùng tuỳ chọn `VISUP_TEST_CA_PEM` / helper cấu hình root cert riêng cho unit/integration test TLS cục bộ không gọi mạng ngoài!). Khi tắt `net-sig` và gặp `https://` ⇒ fail-closed báo lỗi rõ!
     - Theo dõi redirect `301`/`302`/`303`/`307`/`308` tối đa 5 bước (cần cho GitHub Releases!), xử lý cả `Content-Length` và `Transfer-Encoding: chunked`, áp trần cứng `MAX_DOWNLOAD_BYTES = 64 * 1024 * 1024`.
   - Bộ parser JSON tối giản (không kéo crate mới) đọc `channel-<name>.json` (`format == "visup-channel1"`, `version`, `targets.<triple>.{url, archive, sha256, size}`).

**Commit 3**: `[ST-404b] bổ sung giải nén an toàn .tar.gz/.zip, xác thực Ed25519 (visup-sig1) và bộ tải HTTP/HTTPS (feature net-sig, ADR-011 Pha 2)`

---

## 4. Commit 4 — `ST-404c`: Lệnh `visup update`, `self update`/`self uninstall`, `cache clean` & Kiểm thử Mock HTTP/HTTPS/Ed25519

### Tệp tạo/sửa
1. `crates/vis-up/src/self_cmd.rs` (< 200 dòng):
   - `self_update(home, from_file_or_url, expected_sha256, keys)`:
     - Xác thực SHA-256 (+ Ed25519 nếu có khoá) trước khi đụng binary hiện tại.
     - Ghi bản mới vào `<home>/bin/visup.new(.exe)` + `chmod 0o755` (`#[cfg(unix)]`).
     - Thay thế an toàn: trên Unix `rename(new, cur_visup)`; trên Windows đổi tên `cur_visup` → `cur_visup.old` rồi `rename(new, cur_visup)` (chiến lược chuẩn chống file-lock Windows!). Sau đó gọi `store::sync_shim(home)` đồng bộ lại `vis(.exe)`.
   - `self_uninstall(home, yes)`: yêu cầu `--yes` (nếu thiếu ⇒ in cảnh báo danh sách sẽ xoá và thoát `2`, không xoá nhầm!). Xoá sạch `toolchains/`, `channels/`, `downloads/`, `tmp/`, `settings.toml`, `bin/vis(.exe)`, và cố gắng dọn `bin/visup(.exe)` (Windows: đổi tên `.old` nếu đang chạy).
   - `cache_clean(home)`: dọn toàn bộ tệp trong `<home>/downloads/` và `<home>/tmp/`, in số tệp & số byte đã giải phóng.
2. Nối vào `crates/vis-up/src/cli.rs`:
   - `visup toolchain install <spec> [--from-dir <dir> | --from-archive <file> | --dist-server <url>] [--key <64-hex>]… [--force]`
   - `visup update [<spec>] [--dist-server <url>] [--key <64-hex>]…`: tải `channel-<spec>.json` (mặc định cập nhật kênh `stable` hoặc danh sách kênh đã cài trong `<home>/channels/`), nếu có khoá `--key`/`VISUP_DIST_KEY` tải kèm `channel-<spec>.json.sig` và **xác minh Ed25519 bắt buộc trước khi tải archive**; tải archive vào `<home>/downloads/` (tái dùng nếu SHA-256 đã khớp!), đối chiếu `sha256` khớp 100%, cài vào `toolchains/<version>-<target>`, cập nhật `<home>/channels/<spec> = <version>`!
   - `visup self update [--from-file <path> | --url <url>] [--sha256 <64-hex>] [--key <64-hex>]…`
   - `visup self uninstall --yes`
   - `visup cache clean`
3. Thêm `crates/vis-up/tests/visup_it/net_update.rs` và đăng ký `#[path = "visup_it/net_update.rs"] mod net_update;` trong `crates/vis-up/tests/visup_it.rs` (**R8 giữ ĐÚNG `40/40`**!):
   - ≥ 8 ca E2E hoàn toàn cục bộ (0 gọi mạng thật!):
     1. Cài thành công từ `.tar.gz` & `.zip` (`--from-archive`), `visup verify` PASS.
     2. Archive `.tar.gz` và `.zip` chứa path traversal (`../evil`), symlink, hoặc vượt trần ⇒ bị từ chối sạch, không để lại rác trong `toolchains/`.
     3. Mock HTTP server cục bộ (`127.0.0.1:0`): kiểm redirect `302` + `visup update stable` tải `channel-stable.json` → tải archive → kiểm SHA-256 → cài `1.4.0` → ghi `channels/stable` → `visup run stable -- --version` chạy thật!
     4. Mock HTTP trả archive bị sửa 1 byte ⇒ `visup update` từ chối vì sai SHA-256, giữ nguyên bản cũ!
     5. `#[cfg(feature = "net-sig")]`: sinh cặp khoá Ed25519 thật bằng `ring::signature::Ed25519KeyPair`, ký `channel-stable.json` → kiểm **key rotation** (truyền 2 khoá, khoá cũ + khoá mới đều verify PASS), sửa 1 byte JSON ⇒ từ chối TRƯỚC khi tải archive!
     6. `#[cfg(not(feature = "net-sig"))]`: truyền `--key <64-hex>` hoặc `https://` ⇒ fail-closed báo lỗi rõ!
     7. `visup cache clean` dọn sạch `downloads/` và `tmp/`.
     8. `visup self update --from-file ...` (trong `VISUP_HOME` tạm) & `visup self uninstall` (chặn khi thiếu `--yes`, dọn sạch khi có `--yes`).

**Commit 4**: `[ST-404c] hoàn thiện lệnh visup update, self update/uninstall, cache clean và bộ kiểm thử mock HTTP/Ed25519 (ADR-011 Pha 2, R8 40/40)`

---

## 5. Cổng Nghiệm thu Cuối Sóng 95 (Bắt buộc xanh 100% trên `ps` + `net-sig` + `vis-targets --wasm` + `psvn` Windows)

Chạy tuần tự sau khi hoàn tất đủ 4 commit trên **`track/v1.4`**:
1. `df -h /` (≥ 12 GB trống)
2. `cargo test -p vis-up -- --nocapture` (chế độ mặc định thuần Rust)
3. **`cargo test -p vis-up --features net-sig -- --nocapture`** (bật HTTPS + Ed25519 thật!)
4. `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-up --features net-sig --no-deps`
5. `cargo clippy --workspace --all-targets -- -D warnings && cargo clippy -p vis-up --features net-sig --all-targets -- -D warnings`
6. `./test/release/run.sh` (PASS gồm cả `--pack-dir` + `--channel`)
7. `./bin/vis-dag-check && bash test/gate/dag-check-self-test.sh && ./vis-dev rules` (**24 crate / 5 tầng**, **R8 = 40/40**, **0 `unsafe`**)
8. **`./vis-dev gate --fast`** (PASS trọn vẹn!)
9. **`./bin/vis-targets --wasm`** (PASS cả ma trận `24 crate × 2 target` `windows-msvc` + `wasm32-unknown-unknown` lẫn WASI runtime `390/390`, `28/28`, `400×2`!)
10. Push **CHỈ `origin/track/v1.4`** và xác nhận 4 nhánh cách ly (`origin/main = 176926ba`, `origin/track/v1.2 = 0f920703`, `origin/track/v1.3 = 2602cfb5` nguyên vẹn!).
11. **Kiểm chứng chéo Windows trên `psvn`**:
    - Sync `psvn` sang HEAD mới của `origin/track/v1.4`.
    - Chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st404-psvn-gate.log -- ./vis-dev gate --fast` (exit **0** trọn vẹn!).
    - Chạy riêng `cargo test -p vis-up --features net-sig -- --nocapture` trên `psvn` (xác nhận `.zip` + `.tar.gz` + mock HTTP + Ed25519 `ring` + `self update` `.old` xanh 100% trên Windows!).
    - **Restore `psvn` về đúng `0dc9207a` (`DIRTY=0`)**.

Hoàn tất thì gửi **1 báo cáo tổng hợp** cho A0 (4 SHA commit + bảng bằng chứng `ps`/`net-sig`/`vis-targets --wasm`/`psvn` + `df -h /`), rồi **DỪNG** để A0 kiểm toán Pha 2 trước khi mở Pha 3 (`Sóng 96: ST-405a..c`)!
