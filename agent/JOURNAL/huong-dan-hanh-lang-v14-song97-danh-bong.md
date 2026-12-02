<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hành lang Tự trị Sóng 97 — Đánh bóng & Hoàn thiện Thực chiến Track `v1.4.0` (`ST-406a..c`, `VD-469`)

> **Ủy quyền tự trị (`VD-469`)**: Người dùng đã duyệt mở **Sóng 97 (`ST-406a..c` · 3 commit liên hoàn)** trên **`origin/track/v1.4`** để đánh bóng độ hoàn thiện thực chiến cho `visup` (`v1.4.0`):
> 1. Hoàn thiện chế độ **tải mạng thật** cho `install.sh` & `install.ps1` + kiểm thử mock HTTP cục bộ (0 gọi mạng ngoài).
> 2. Dứt điểm 100% race **`ETXTBSY`** trong `visup_it` khi chạy song song + bổ sung **`VISUP_CA_CERT`** & test **HTTPS TLS `rustls` thật cục bộ** (gồm chống redirect hạ cấp `https→http` thật!).
> 3. Bổ sung **`visup show --json`** & **`visup list --json`** (opt-in, khớp hệ CLI ViScript) + chạy kiểm chứng **PowerShell `install.ps1` thật trên Windows `psvn`**!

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
   - **R8 giữ ĐÚNG `40/40`**: **CẤM** tạo tệp `.rs` cấp 1 mới trong `tests/`! Mọi test Rust mới đặt vào `crates/vis-up/tests/visup_it/{net_update,store_cli,proxy_resolve}.rs`.
   - **Bảo toàn `BLOCK_COUNT = 31`**: trong `docs/VISUP.md` chỉ dùng ` ```text ` / ` ```toml ` / ` ```bash ` / ` ```powershell ` / ` ```yaml `, **TUYỆT ĐỐI KHÔNG** dùng khối ` ```vis `.
   - **KHÔNG sửa** `docs/SPEC.md` (A0 đồng bộ sau nghiệm thu), `agent/QUEUE.md`, `agent/SO-NO.md`, `agent/API-STD.txt`, `agent/API-CODES.txt`, `CHANGELOG.md`.
   - **3 commit tiếng Việt có dấu UTF-8 đầy đủ** (`[ST-406a]`, `[ST-406b]`, `[ST-406c]`); giữ đĩa `ps` ≥ 12 GB.

---

## 1. Commit 1 — `ST-406a`: Hoàn thiện Tải Mạng Thật cho `install.sh` & `install.ps1` + Mock HTTP Test

### 1.1 Hoàn thiện `install.sh` (thuần POSIX `sh`)
- Thêm 2 cờ tùy chọn: `--url <direct_url>` và `--sha256 <64-hex>` (bên cạnh các cờ đã có `--version`, `--dist-server`, `--home`, `--key`, `--from-dir`, `--dry-run`, `--no-modify-path`, `-h|--help`).
- Bổ sung hàm tải HTTP/HTTPS thuần POSIX (`download_file <url> <out>`): dò `curl -fsSL -o <out> <url>` hoặc `wget -qO <out> <url>` (thiếu cả hai ⇒ báo lỗi rõ và thoát `1`).
- Tạo thư mục tạm tải về `TMP_DL="$(mktemp -d)"` + `trap 'rm -rf "$TMP_DL"' EXIT` (luôn dọn sạch khi thoát!).
- Luồng tải mạng (khi KHÔNG truyền `--from-dir`):
  - Nếu có `--url <u1>`: tải trực tiếp `<u1>` về `$TMP_DL/visup`; nếu có `--sha256 <hex>` ⇒ bắt buộc kiểm `sha256_check`, ngược lại tải `<u1>.sha256` hoặc `SHA256SUMS` cùng thư mục URL để kiểm (nếu không có hash nào khi tải mạng ⇒ báo lỗi từ chối cài để bảo đảm an toàn, hoặc chỉ cho phép khi có hash!).
  - Nếu không có `--url`:
    - Nếu `--version` là kênh (`stable`|`beta`|`nightly`): tải `${DIST_SERVER%/}/channel-${VERSION}.json` về `$TMP_DL/channel.json`, trích trường `"version"` bằng `sed`/`awk` thuần POSIX (không đòi `jq`!) → gán `VER`.
    - Nếu `--version` là số phiên bản (vd `1.4.0`, tự tước tiền tố `v` nếu có): `VER="${VERSION#v}"`.
    - Tải binary `${DIST_SERVER%/}/v${VER}/visup-${VER}-${TARGET}` (về `$TMP_DL/visup-${VER}-${TARGET}`) VÀ `${DIST_SERVER%/}/v${VER}/SHA256SUMS` (về `$TMP_DL/SHA256SUMS`).
    - **BẮT BUỘC** đối chiếu SHA-256 của `visup-${VER}-${TARGET}` với `SHA256SUMS` (hoặc `--sha256` nếu truyền) TRƯỚC khi chép sang `$HOME_DIR/bin/visup` (lệch hash ⇒ thoát `1`, không tạo `$HOME_DIR/bin/visup`).
- Cập nhật `--dry-run` in thêm `url` dự kiến khi chạy chế độ mạng.

### 1.2 Hoàn thiện `install.ps1` (PowerShell Windows)
- Thêm tham số `-Url` và `-Sha256` (bên cạnh `-Version`, `-DistServer`, `-HomeDir`, `-Key`, `-FromDir`, `-DryRun`, `-NoModifyPath`, `-Help`).
- Bật TLS 1.2 cho Windows PowerShell 5.1: `[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12`.
- Khi KHÔNG có `-FromDir`: tạo thư mục tạm `$tmpDl` (dọn trong `finally`), tải bằng `Invoke-WebRequest -UseBasicParsing`:
  - Hỗ trợ `-Url` + `-Sha256` hoặc tải theo `-DistServer` + `-Version` (`channel-<ch>.json` → `ConvertFrom-Json` lấy `.version`, rồi tải `v<ver>/visup-<ver>-<target>.exe` + `v<ver>/SHA256SUMS`).
  - **BẮT BUỘC** xác thực `Get-FileHash -Algorithm SHA256` trước khi `Copy-Item` sang `<HomeDir>\bin\visup.exe`!

### 1.3 Mở rộng `test/visup/install_test.sh` & cập nhật `docs/VISUP.md`
- Trong `test/visup/install_test.sh`:
  - Giữ toàn bộ 6 kiểm tra ngoại tuyến hiện có + thêm **mock HTTP server Python cục bộ (`127.0.0.1:0`, dọn sạch trong `trap`)**:
    1. Tải bản cụ thể `--version 1.4.0 --dist-server http://127.0.0.1:$PORT --home "$TMP/net-v" --no-modify-path` → PASS, chạy được `visup --version` và có shim `bin/vis`.
    2. Tải theo kênh `--version stable --dist-server http://127.0.0.1:$PORT --home "$TMP/net-ch" --no-modify-path` (đọc `channel-stable.json` → `1.4.0`) → PASS.
    3. Tải bản hỏng có `SHA256SUMS` bị sửa 1 byte → **bị từ chối (exit ≠ 0)** và **KHÔNG** tạo `<home>/bin/visup`!
  - Kiểm `install.ps1` có đủ `Invoke-WebRequest`, `Tls12`, `-Url`, `-Sha256`, `Get-FileHash`.
- Cập nhật `docs/VISUP.md` thêm mục cài trực tuyến (`curl`/`irm`) & giải thích `VISUP_CA_CERT` (không dùng khối ` ```vis `!).

**Commit 1**: `[ST-406a] hoàn thiện chế độ tải mạng kèm xác thực SHA-256 cho install.sh và install.ps1 kèm kiểm thử mock HTTP (ADR-011)`

---

## 2. Commit 2 — `ST-406b`: Dứt điểm Race `ETXTBSY` trong `visup_it` & Kiểm thử HTTPS TLS (`rustls` + `VISUP_CA_CERT`)

### 2.1 Triệt tiêu 100% `ETXTBSY` khi chạy `cargo test -p vis-up` song song đa luồng trên Linux
- **Nguyên nhân gốc**: trên Linux, khi thread A gọi `std::fs::copy(visup_bin(), &tmp_bin)` mở fd ghi vào tệp thực thi, đồng thời thread B gọi `Command::new(...).output()` (`fork()`), tiến trình con của thread B tạm kế thừa fd ghi kia trong vài µs trước khi `exec()`, khiến lời gọi `exec` của thread A ngay sau đó nhận `ETXTBSY` (errno 26).
- **Giải pháp triệt để (0 sleep lãng phí, vẫn chạy song song tối đa)**:
  - Trong `crates/vis-up/tests/visup_it.rs` (dùng chung cho cả 3 module con `store_cli`, `proxy_resolve`, `net_update`!):
    - Khai `pub(crate) static EXEC_COPY_LOCK: std::sync::RwLock<()> = std::sync::RwLock::new(());`
    - Cung cấp 2 helper sạch:
      1. `pub(crate) fn copy_exec(src: &Path, dst: &Path)`: giữ **`EXEC_COPY_LOCK.write()`** trong đúng lúc `std::fs::copy(src, dst)` + `chmod 0o755` rồi thả lock ngay (bảo đảm KHÔNG có thread nào đang `fork()` trong khi fd ghi tệp thực thi đang mở!).
      2. `pub(crate) fn run_cmd(cmd: &mut Command) -> std::process::Output`: giữ **`EXEC_COPY_LOCK.read()`** quanh `cmd.spawn()` (hoặc `cmd.output()`? **LƯU Ý**: chỉ giữ read-lock quanh `cmd.spawn()`, rồi drop lock trước `wait_with_output()` để các tiến trình con chạy song song hoàn toàn!), kèm retry an toàn tối đa 3 lần nếu vẫn chạm `raw_os_error() == Some(26)` từ tác nhân ngoài!
  - Áp dụng `crate::copy_exec` & `crate::run_cmd` cho tất cả các chỗ copy/chạy binary trong `net_update.rs`, `proxy_resolve.rs`, `store_cli.rs`.
  - **Tiêu chuẩn kiểm chứng bắt buộc**: chạy `for i in 1 2 3 4 5; do cargo test -p vis-up || exit 1; done` và `for i in 1 2 3 4 5; do cargo test -p vis-up --features net-sig || exit 1; done` **KHÔNG truyền `--test-threads=1`** — 10/10 lượt **0 lỗi `ETXTBSY`**!

### 2.2 Bổ sung `VISUP_CA_CERT` & Kiểm thử HTTPS TLS Thật (`rustls` Loopback)
- Trong `crates/vis-up/src/net.rs` (chỉ dưới `#[cfg(feature = "net-sig")]`):
  - Viết hàm nhỏ `doc_pem_certs(pem: &str) -> Result<Vec<rustls::pki_types::CertificateDer<'static>>, String>` (~35 dòng thuần Rust: tìm block `-----BEGIN CERTIFICATE-----` .. `-----END CERTIFICATE-----` và giải base64 chuẩn — 0 crate mới, 0 `unsafe`!).
  - Trong `get_https`: sau khi nạp `webpki_roots::TLS_SERVER_ROOTS`, nếu biến môi trường `VISUP_CA_CERT` được đặt (khác rỗng) ⇒ đọc tệp PEM đó và nạp thêm vào `roots` (lỗi đọc/PEM sai ⇒ trả `Err` rõ ràng, không im lặng bỏ qua!).
  - Hỗ trợ `ServerName` cho địa chỉ IP (`IpAddr::from_str(&host_clean)` → `ServerName::IpAddress(...)`) bên cạnh tên miền (`ServerName::try_from(...)`) — cần cho TLS loopback `https://127.0.0.1:<port>` và IPv6 `[::1]`!
- Trong `crates/vis-up/tests/visup_it/net_update.rs` (dưới `#[cfg(feature = "net-sig")]`, giữ **R8 = `40/40`**):
  - Dựng 1 chứng chỉ tự ký DER/PEM cố định cho `127.0.0.1` (hoặc sinh tĩnh bằng 1 test fixture ngắn — lưu ý giữ khoá thử nghiệm chỉ dùng trong unit test với ghi chú rõ `TEST-ONLY-KEY` và không đụng luật R6/secret scanner, hoặc tái dùng mẫu cert giống `crates/vis-host-native/tests/tls_it.rs` đã có sẵn trong repo!).
  - **MẸO CỰC SẠCH**: kiểm tra `crates/vis-host-native/tests/tls_it.rs` hoặc `crates/vis-pkg/tests/sig_it.rs` xem repo đang dùng fixture chứng chỉ TLS loopback thế nào để theo đúng chuẩn đã qua R1..R10 của repo!
  - Thêm ≥ 2 ca test `#[cfg(feature = "net-sig")]`:
    1. **`https_tls_that_voi_ca_tin_cay_va_tu_choi_ca_la`**: dựng `rustls::ServerConfig` trên `127.0.0.1:0` phục vụ `/channel-stable.json` → gọi `vis_up::net::get` KHÔNG đặt `VISUP_CA_CERT` ⇒ **bị từ chối TLS**; đặt `VISUP_CA_CERT=<ca.pem>` ⇒ **HTTP 200 thành công** và đọc đúng manifest!
    2. **`https_redirect_ha_cap_sang_http_bi_chan_tren_tls_that`**: server TLS trả `302 Location: http://127.0.0.1:1/evil` ⇒ `net::get` **từ chối ngay** vì hạ cấp `https → http`!

**Commit 2**: `[ST-406b] triệt tiêu race ETXTBSY trong visup_it bằng RwLock, bổ sung VISUP_CA_CERT và test HTTPS TLS rustls cục bộ (ADR-011)`

---

## 3. Commit 3 — `ST-406c`: `visup show --json` & `visup list --json` + Kiểm chứng Thực chiến `install.ps1` trên Windows `psvn`

### 3.1 Thêm cờ opt-in `--json` cho `visup show` và `visup list` (`crates/vis-up/src/cli.rs`)
- **0 đổi đầu ra mặc định** khi không truyền `--json`!
- **`visup list --json`** (và `visup toolchain list --json`): in 1 dòng JSON hợp lệ ra stdout:
  ```json
  {"default":"1.4.0","active":"1.4.0","toolchains":[{"dir_name":"1.4.0-...","spec":"1.4.0","target":"...","default":true,"active":true}]}
  ```
- **`visup show --json`**: in 1 dòng JSON hợp lệ ra stdout:
  ```json
  {"visup_home":"...","default_toolchain":"1.4.0","installed_toolchains":["..."],"active":{"spec":"1.4.0","source":"default","vis_bin":"...","installed":true}}
  ```
  (Nếu chưa có `active` thì `"active":null`.)
- Cập nhật `in_tro_giup()` & `docs/VISUP.md` ghi chú `[--json]` cho `list` và `show`.
- Thêm ≥ 2 ca test trong `crates/vis-up/tests/visup_it/store_cli.rs` kiểm `visup list --json` & `visup show --json` parse được bằng `vis_up::net::parse_json` và giữ nguyên output text mặc định (R8 giữ ĐÚNG **`40/40`**).

---

## 4. Cổng Nghiệm thu Cuối Sóng 97 (Bắt buộc xanh 100% trên `ps` + WASI + `psvn` Windows gồm `install.ps1` thật!)

Chạy tuần tự sau khi hoàn tất đủ 3 commit trên **`track/v1.4`**:
1. `df -h /` (≥ 12 GB trống)
2. **Chứng minh 0% `ETXTBSY` đa luồng**:
   ```bash
   for i in 1 2 3 4 5; do cargo test -p vis-up || exit 1; done
   for i in 1 2 3 4 5; do cargo test -p vis-up --features net-sig || exit 1; done
   ```
   *(BẮT BUỘC không dùng `--test-threads=1`, xanh cả 10/10 lượt!)*
3. `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-up --features net-sig --no-deps`
4. `cargo clippy --workspace --all-targets -- -D warnings && cargo clippy -p vis-up --features net-sig --all-targets -- -D warnings`
5. `./test/release/run.sh` (PASS)
6. `bash test/visup/install_test.sh` (PASS cả ngoại tuyến lẫn mock HTTP cục bộ!)
7. `./bin/vis-vscode-check` và `./bin/vis-vscode-pack --out /tmp/vis-v14-polish.vsix --verify && rm -f /tmp/vis-v14-polish.vsix`
8. `./bin/vis-dag-check && bash test/gate/dag-check-self-test.sh && ./vis-dev rules` (**24 crate / 5 tầng**, **R8 = 40/40**, **0 `unsafe`**)
9. **`./vis-dev gate --fast`** (PASS trọn vẹn gồm `doc-examples` `BLOCK_COUNT = 31` + L0)
10. **`./bin/vis-targets --wasm`** (PASS ma trận `24 crate × 2 target` + WASI `390/390`, `28/28`, `400×2`)
11. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) & `./test/csv-join-smoke.sh` (`22/22`)
12. Push **CHỈ `origin/track/v1.4`** và xác nhận `origin/main = 176926ba`, `origin/track/v1.2 = 0f920703`, `origin/track/v1.3 = 2602cfb5` nguyên vẹn.
13. **Kiểm chứng chéo Windows trên `psvn` (BAO GỒM CHẠY `install.ps1` THẬT BẰNG POWERSHELL!)**:
    - Sync `psvn` sang HEAD mới của `origin/track/v1.4`.
    - Chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st406-psvn-gate.log -- ./vis-dev gate --fast` (exit **0**!).
    - Chạy 3 lần liên tiếp `cargo test -p vis-up --features net-sig` song song trên `psvn` (PASS 3/3!).
    - **Chạy thực chiến `install.ps1` bằng PowerShell trên `psvn`** vào thư mục tạm (KHÔNG đụng `%USERPROFILE%`!):
      - `powershell -NoProfile -ExecutionPolicy Bypass -File install.ps1 -DryRun` (exit 0)
      - Tạo thư mục tạm chứa `target/debug/visup.exe` + `SHA256SUMS`, chạy `powershell -NoProfile -ExecutionPolicy Bypass -File install.ps1 -FromDir <tmp-src> -HomeDir <tmp-home> -NoModifyPath` → kiểm `<tmp-home>\bin\visup.exe --version` & `<tmp-home>\bin\vis.exe` tồn tại → xoá sạch thư mục tạm!
    - **Restore `psvn` về đúng `0dc9207a` (`DIRTY=0`)**.

Hoàn tất thì gửi **1 báo cáo tổng hợp** cho A0 (3 SHA commit + bảng bằng chứng `ps` 10/10 song song / TLS thật / `install_test.sh` / `vis-targets --wasm` / `psvn` gồm kết quả chạy `install.ps1` thật + `df -h /`), rồi **DỪNG** chờ A0 nghiệm thu đóng băng lại `track/v1.4`!
