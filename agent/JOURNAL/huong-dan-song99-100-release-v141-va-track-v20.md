<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hành lang Tự trị Sóng 99 → Sóng 100 — Xuất bản GitHub Release `v1.4.1` & Mở Nhánh `track/v2.0` (`2.0.0-alpha.1`) (`ST-408a..c`, `ST-409a..d`, `VD-475`)

> **Ủy quyền tự trị (`VD-475`, 2026-12-06)**: Chủ dự án đã uỷ quyền toàn phần cho Agent 0.
> Sau khi chốt tag annotated **`v1.4.1`** (`5c57c8b4`, `VD-474`) và ký **`ACCEPTED`** trọn bộ 3 Major ADR nền móng
> ([`ADR-012`](../../docs/adr/ADR-012-vs4-concurrency-gc-chan0.md), [`ADR-013`](../../docs/adr/ADR-013-vs4-vis-toml-mvs-lock-v3.md),
> [`ADR-014`](../../docs/adr/ADR-014-vs4-language-security-migrate.md)), Agent 0 mở **2 Sóng liên hoàn tách nhánh sạch sẽ**:
> - **Sóng 99 (`ST-408a..c` trên `main` · 100% tương thích `1.x`)**: triệt tiêu tận gốc flake timing `http148` trên Windows, đóng gói đa nền tảng từ đúng tag `v1.4.1` và **xuất bản GitHub Release `v1.4.1`** (kiểm chứng E2E tải thật qua `install.sh`/`install.ps1`).
> - **Sóng 100 (`ST-409a..d` trên nhánh cách ly `track/v2.0` rẽ từ `main` sau `ST-408a`)**: khởi động **`v2.0.0-alpha.1` (VS4)** — triển khai Pha 1 của cả 3 ADR (`ADR-014`, `ADR-013`, `ADR-012`).

---

## 0. Luật Cứng & Cách ly Nhánh Tuyệt đối

1. **Cách ly nhánh sắt đá (`VD-475`)**:
   - **`origin/main`** giữ ổn định tuyệt đối cho dòng **`1.4.x`** (CHỈ nhận `ST-408a..c`, 0 thay đổi phá vỡ `COMPATIBILITY-v1.md` §1).
   - **`origin/track/v2.0`** là nhánh cách ly duy nhất cho mã **`v2.0.0` (VS4)** (`ST-409a..d`). **CẤM TUYỆT ĐỐI** push hoặc merge `track/v2.0` vào `main`!
   - **CẤM** force-push/re-tag `v1.0.0`–`v1.4.1`, **GIỮ** `origin/plan/st309-qa@623f3ba5`.
2. **Bất biến kỹ thuật**:
   - **0 phụ thuộc Cargo bên thứ ba mới** · **0 `unsafe`** (`#![forbid(unsafe_code)]`, R2) · **R8 giữ ĐÚNG `40/40`** (**CẤM** tạo tệp `.rs` cấp 1 mới trong `tests/`) · **`BLOCK_COUNT = 31`** (0 thêm khối ` ```vis ` mới vào tài liệu).
   - **Commit tiếng Việt có dấu UTF-8 đầy đủ** (`VD-453`), tách sạch từng task `[ST-408a]`..`[ST-409d]`, không sửa `agent/QUEUE.md`/`DECISIONS.md`/`ACTIVE.md` trong commit mã (A0 chốt khi nghiệm thu).
   - Giữ đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB (dọn `target` trên `psvn` sau khi dùng xong).

---

## 1. Sóng 99 — Hoàn tất Phát hành Thực chiến `v1.4.1` trên `main` (`ST-408a..c`)

### 1.1 `ST-408a` (trên `main`): Triệt tiêu Flake Timing `http148` trên Windows (0 đổi mã sản phẩm)

- **Tệp**: `crates/vis-cli/tests/net_pkg_it/http.rs` (hàm `http148_timeout_mot_deadline_qua_moi_hop_redirect`, dòng 759–796).
- **Lỗi cũ đã chẩn đoán (`VD-474`)**: `Instant::now()` bọc bên ngoài `chay(&p, ...)` đo cả thời gian `CreateProcess` `vis.exe` Windows (~350–900 ms) cộng 300 ms timeout HTTP ⇒ trượt trần `700 ms` dù `http.get_timeout` cắt đúng ~300 ms.
- **Cách sửa chuẩn kỹ thuật**:
  - Đưa phép đo thời gian vào **bên trong chính chương trình ViScript** bằng `use std.time`:
    ```text
    use std.http
    use std.time
    let t0 = time.monotonic_ms()
    match http.get_timeout("http://{addr}/a", 300):
        Ok(s): print(s)
        Err(e): print(e)
    print(time.monotonic_ms() - t0)
    ```
  - Tách 2 dòng stdout: dòng 1 phải chứa `"quá thời gian"`; dòng 2 parse `u128` là `dt_ms` thực của chính lời gọi `http.get_timeout` ⇒ khẳng định `dt_ms < 700` (tách biệt tuyệt đối 300 ms với hành vi hỏng 4×250 = 1000 ms, loại bỏ 100% nhiễu spawn process Windows!), đồng thời giữ trần an toàn ngoài process rộng (vd `wall.as_millis() < 15_000` chống treo thật).
- **Xác minh**:
  - `ps`: `./vis-dev gate --fast` PASS + chạy 5× `cargo test -p vis-cli --test net_pkg_it http148` PASS.
  - `psvn` Windows: sync `main` → `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st408a-psvn-gate.log -- ./vis-dev gate --fast` (**MỤC TIÊU: EXIT 0 SẠCH LƯỢT 1!**), restore `DIRTY=0`.
- **Commit**: `[ST-408a] sửa bài kiểm thử http148 đo time.monotonic_ms nội bộ để loại nhiễu CreateProcess trên Windows (VD-475)` → push `origin/main`.

### 1.2 `ST-408b`: Đóng gói Bộ Artifact Phát hành Đa Nền tảng cho Tag **`v1.4.1`** (`5c57c8b4`)

Build release sạch tại đúng mốc tag **`v1.4.1`** (`5c57c8b4` — hoặc `git archive`/checkout detached tag `v1.4.1` để binary khớp chính xác tag `v1.4.1`!) vào thư mục staging ngoài repo `/home/ps/vislogs/release-v141/`:

1. **Linux `x86_64-unknown-linux-gnu` (`ps`)**:
   - `./bin/vis-release --out-dir /home/ps/vislogs/release-v141/out-linux --pack-dir /home/ps/vislogs/release-v141/assets --channel stable --url-base https://github.com/vifast-oss/ViScript/releases/download/v1.4.1` → sinh `vis-1.4.1-x86_64-unknown-linux-gnu.tar.gz` + cập nhật `channel-stable.json`.
   - Build `visup` release có TLS/Ed25519: `cargo build --release -p vis-up --features net-sig --bin visup` → chép thành `assets/visup-1.4.1-x86_64-unknown-linux-gnu` (xác nhận `./visup-... --version == visup 1.4.1`).
   - Đóng gói VS Code extension tái lập: `./bin/vis-vscode-pack --out /home/ps/vislogs/release-v141/assets/viscript-1.4.1.vsix --verify`.
2. **Windows `x86_64-pc-windows-msvc` (`psvn`)**:
   - Sync `psvn` sang `v1.4.1`, chạy `./bin/vis-release --out-dir ... --pack-dir ... --channel stable --url-base https://github.com/vifast-oss/ViScript/releases/download/v1.4.1` và `cargo build --release -p vis-up --features net-sig --bin visup`.
   - Kéo `vis-1.4.1-x86_64-pc-windows-msvc.zip` và `visup-1.4.1-x86_64-pc-windows-msvc.exe` về `assets/`, gộp target `x86_64-pc-windows-msvc` vào `assets/channel-stable.json` (đặt `"date": "2026-12-06"`).
   - Dọn `target` trên `psvn` và restore `DIRTY=0` (`C:` ≥ 20G trống).
3. **macOS `aarch64-apple-darwin` (`mps`, nếu rảnh `load < 3.0`)**:
   - Chạy 1× hậu kiểm `./vis-dev gate --fast` (khép nốt Caveat 2 của `VD-474`!), build `vis-1.4.1-aarch64-apple-darwin.tar.gz` + `visup-1.4.1-aarch64-apple-darwin`, gộp vào `assets/channel-stable.json`, restore `DIRTY=0`.
   - *(Nếu `mps` tiếp tục bận kéo dài: KHÔNG polling `VD-287`, xuất bản ngay với Linux + Windows và ghi rõ mục macOS bổ sung sau trong ghi chú Release!)*
4. **Hoàn thiện `assets/`**:
   - Chép nguyên văn `install.sh` và `install.ps1` từ tag `v1.4.1` vào `assets/`.
   - Sinh `assets/SHA256SUMS` cho **mọi** tệp trong `assets/` (đặc biệt bảo đảm có đủ dòng cho `visup-1.4.1-<target>(.exe)` và `vis-1.4.1-<target>.{tar.gz,zip}` để `install.sh`/`install.ps1` xác thực SHA-256 thành công!) và tự kiểm `(cd assets && sha256sum -c SHA256SUMS)`.

### 1.3 `ST-408c`: Xuất bản GitHub Release **`v1.4.1`** & Kiểm chứng E2E Tải Thật

1. Đăng tải lên GitHub Release bằng `gh release create v1.4.1`:
   - Tiêu đề: `ViScript v1.4.1`, ghi chú trích gọn chính xác từ `CHANGELOG.md` (gồm bảng checksum & hướng dẫn cài 1 dòng).
   - Đính kèm toàn bộ tệp trong `/home/ps/vislogs/release-v141/assets/` (`vis-*.tar.gz`, `vis-*.zip`, `visup-*`, `viscript-1.4.1.vsix`, `channel-stable.json`, `install.sh`, `install.ps1`, `SHA256SUMS`).
2. **Smoke E2E thật từ GitHub Releases (vào thư mục tạm, KHÔNG đụng `$HOME`/`%USERPROFILE%`)**:
   - Trên `ps` (Linux):
     ```bash
     TMP_E2E="$(mktemp -d)"
     curl -fsSL https://github.com/vifast-oss/ViScript/releases/download/v1.4.1/install.sh | sh -s -- --version 1.4.1 --home "$TMP_E2E" --no-modify-path
     "$TMP_E2E/bin/visup" --version   # PHẢI in: visup 1.4.1
     VISUP_HOME="$TMP_E2E" "$TMP_E2E/bin/visup" update stable --dist-server https://github.com/vifast-oss/ViScript/releases/download/v1.4.1
     VISUP_HOME="$TMP_E2E" "$TMP_E2E/bin/visup" default stable
     VISUP_HOME="$TMP_E2E" "$TMP_E2E/bin/vis" --version   # PHẢI in: vis 1.4.1
     rm -rf "$TMP_E2E"
     ```
   - Trên `psvn` (Windows): tải `install.ps1` từ GitHub Release `v1.4.1` chạy với `-Version 1.4.1 -HomeDir <tmp> -NoModifyPath` → xác nhận `visup.exe --version == visup 1.4.1`, chạy `VISUP_HOME=<tmp> <tmp>\bin\visup.exe update stable --dist-server https://github.com/vifast-oss/ViScript/releases/download/v1.4.1` & `default stable` → `vis.exe --version == vis 1.4.1`, rồi dọn sạch `<tmp>`.
3. Ghi nhật ký xác minh Release vào 1 commit docs nhỏ trên `main`: `agent/JOURNAL/release-v141-e2e.md` (commit `[ST-408c] ghi nhận xuất bản GitHub Release v1.4.1 và kiểm chứng tải thật install.sh/install.ps1 (VD-475)`), push `origin/main`.

---

## 2. Sóng 100 — Khởi động Track `v2.0.0` (VS4 · `2.0.0-alpha.1`) trên Nhánh Cách ly `track/v2.0` (`ST-409a..d`)

Tạo nhánh cách ly từ `origin/main` (sau khi `ST-408a` đã land để Windows xanh lượt 1!):
```bash
git checkout -b track/v2.0 origin/main
```
**TUYỆT ĐỐI CHỈ PUSH LÊN `origin/track/v2.0`, CẤM ĐỤNG `origin/main`!**

### 2.1 Commit 1 — `ST-409a`: Mở Nhánh `2.0.0-alpha.1` & Re-pin Cache

- `Cargo.toml`: `version = "2.0.0-alpha.1"`, đồng bộ đủ cả 2 `Cargo.lock` (`Cargo.lock` + `vis-host-wasm/Cargo.lock`, 0 crate nội bộ sót `"1.4.1"`).
- `editors/vscode/package.json`: `"version": "2.0.0-alpha.1"`.
- `crates/vis-loader/src/cache.rs`: nối `+v200-alpha1-2026-12-06` vào `PHIEN_BAN`, re-pin `khoa_cache_ghim` và thêm **`assert_ne!` với khoá `1.4.1` (`c6081cdca0be5557eabb93d0091cb706fa8b51d78bbeee7b2efc558e0115f3cd`)**.
- Cập nhật `st289_version.rs` & `version_workspace.rs` sang `"2.0.0-alpha.1"`.
- **Commit**: `[ST-409a] mở nhánh cách ly track/v2.0 ở phiên bản 2.0.0-alpha.1, đồng bộ hai Cargo.lock và re-pin khoá cache (VD-475)`

### 2.2 Commit 2 — `ST-409b` (`ADR-014` Pha 1): Khép `#109a`/`#116`, `#113`, `#143` & Bật `--strict-caps` Mặc định (`#33`)

Thực thi đúng [`docs/adr/ADR-014-vs4-language-security-migrate.md`](../../docs/adr/ADR-014-vs4-language-security-migrate.md) §2.1:
1. **`#109a`/`#116`** (`crates/vis-diag/src/tra_cuu.rs` + `lib.rs`): thêm `pub fn next_code_in_block(block: u16) -> Option<u16>` trả mã kế tiếp còn trống trong khối `block` (vd `next_code_in_block(7) == Some(709)`), giữ nguyên `next_block() == 801`, +unit test phủ `1..=7`.
2. **`#113`** (`crates/vis-bytecode/src/format.rs`): thêm `Instr::ten_the(&self) -> &'static str` (match toàn diện **0 wildcard `_`**) + `const _: () = assert!(TEN_THE.len() == ...)` khoá cứng compile-time + unit test đối chiếu 1–1 `tag()` ↔ `TEN_THE`.
3. **`#143`** (`crates/vis-loader/src/modules/nap.rs:330-335`): bật `NamePolicy::Strict` đồng nhất cho mọi tệp nguồn; cập nhật có ghi chú rõ các test cũ nào cố ý dựa vào `Permissive` tên tự do ⇒ `VS0501` runtime (nay bắt tĩnh `VS0301` đúng thiết kế `v2.0`).
4. **`#33`** (`crates/vis-cli/src/cli/run_cmd.rs:336` & `run.rs`): lật mặc định `vis run` sang **`let siet = !no_strict_caps;`** (`--strict-caps` mặc định toàn cục, `--no-strict-caps` làm cờ thoát hiểm trong `alpha` có cảnh báo stderr); cập nhật các ca test `strict_caps_v12.rs` / `cli_it` phản ánh mặc định mới `v2.0` + kiểm nghiệm `test/conformance` & `test/sem` xanh 100%.
- **Commit**: `[ST-409b] triển khai ADR-014 Pha 1 trên track/v2.0: next_code_in_block (#109a/#116), TEN_THE compile-time (#113), NamePolicy::Strict (#143) và bật --strict-caps mặc định (#33)`

### 2.3 Commit 3 — `ST-409c` (`ADR-013` Pha 1): SemVer Chặt (`#115`), Parser `vis.toml` & `LOCK_PHIEN_BAN = 3`

Thực thi đúng [`docs/adr/ADR-013-vs4-vis-toml-mvs-lock-v3.md`](../../docs/adr/ADR-013-vs4-vis-toml-mvs-lock-v3.md) §2.1–2.3:
1. **`#115`** (`crates/vis-loader/src/semver.rs`): bổ sung `Version::parse_strict` / `VersionReq::parse_strict` **bắt buộc đủ 3 thành phần `MAJOR.MINOR.PATCH`** (từ chối `"1"`, `"1.2"`, `"^1.2"` với thông điệp gợi ý viết đủ 3 thành phần; đồng thời hỗ trợ prerelease `-alpha.N`/`-rc.N` hợp lệ), nối vào đường chuẩn `vis-pkg` `v2.0` (chỉ giữ hàm đọc lỏng cho bộ nâng cấp `migrate` lock v2 cũ).
2. **Parser `vis.toml` thuần Rust** (`crates/vis-pkg/src/pkg/toml.rs`, 0 dep mới, 0 `unsafe`): đọc `[package]` (`name`, `version`, `edition`, `vis`), `[dependencies]` (chuỗi hoặc inline table `{ version = "...", source = "..." }`), `[caps]`, + parent-walk biên an toàn 8 bậc như `#31`.
3. **`LOCK_PHIEN_BAN = 3`** (`crates/vis-loader/src/lock_meta.rs:121`, `crates/vis-pkg/src/pkg/khoa.rs`, `lenh.rs`): thêm `manifest_hash` & `checksum_db` vào schema lock v3; đọc `vis.lock` v2 báo hướng dẫn chạy `vis pkg migrate`; nâng cấp `vis pkg migrate` chuyển đổi an toàn `vis.lock` v2 → `vis.toml` (nếu chưa có) + `vis.lock` v3.
4. Thêm test unit & tích hợp trong aggregator `crates/vis-cli/tests/net_pkg_it/` (**R8 giữ ĐÚNG `40/40`**).
- **Commit**: `[ST-409c] triển khai ADR-013 Pha 1 trên track/v2.0: SemVer chặt (#115), parser vis.toml thuần Rust và nâng vis.lock lên LOCK_PHIEN_BAN = 3`

### 2.4 Commit 4 — `ST-409d` (`ADR-012` Pha 1): Mở Mặc định `chan(0)` Rendezvous & Wait-Set Drain (`#71`, `#72`)

Thực thi đúng [`docs/adr/ADR-012-vs4-concurrency-gc-chan0.md`](../../docs/adr/ADR-012-vs4-concurrency-gc-chan0.md) §2.1:
1. Nối nền frame + wait-set sẵn có trong `crates/vis-runtime/src/rt/chan.rs` (`send_rendezvous`/`recv_rendezvous`/`close_rendezvous`) & `crates/vis-runtime/src/rt/sched/` làm đường thực thi mặc định cho cả `vis-interp` và `vis-vm`:
   - `chan(0)` **không** còn bị từ chối `VS0505` lúc tạo; `send`/`recv` ghép đôi rendezvous trực tiếp; `close()` đánh thức receiver nhận `None` & sender nhận `VS0504`.
   - `drain` dùng wait-set (`#72`), deadlock thật ⇒ trap tất định `VS0505` (không treo).
2. Bổ sung bộ test E2E interp ≡ VM trong aggregator `crates/vis-cli/tests/lang_it/` (ping-pong `chan(0)`, nhiều sender/receiver, `close()` khi đang chờ, deadlock `VS0505` không treo — **R8 giữ ĐÚNG `40/40`**).
3. Chạy trọn cổng trên `track/v2.0`:
   - `./vis-dev gate --fast` PASS (cả `ps` và `psvn` Windows exit 0!), `cargo clippy --workspace --all-targets -- -D warnings` PASS, `./bin/vis-dag-check` OK (`24 crate / 5 tầng`), `./vis-dev rules` OK (`0 unsafe`, `R8 = 40/40`, `BLOCK_COUNT = 31`).
   - `./bin/vis-targets --wasm` PASS (`24×2` + WASI `390/390` + `400×2`).
   - `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech = 0`).
   - Push **CHỈ `origin/track/v2.0`** (xác nhận `origin/main` nguyên vẹn, không lẫn 1 commit `2.0` nào!).
- **Commit**: `[ST-409d] triển khai ADR-012 Pha 1 trên track/v2.0: mở mặc định kênh rendezvous chan(0) và wait-set drain trên interp và VM (#71, #72)`

---

## 3. Điểm Dừng Cứng Trình Agent 0

Hoàn tất Sóng 99 (`ST-408a..c` trên `main` + GitHub Release `v1.4.1`) và Sóng 100 (`ST-409a..d` trên `track/v2.0`), gửi **1 báo cáo tổng hợp** cho Agent 0 gồm:
1. URL GitHub Release `v1.4.1`, danh sách asset + SHA-256, kết quả kiểm chứng E2E tải thật `install.sh` (`ps`) & `install.ps1` (`psvn`), kết quả `psvn` `gate --fast` lượt 1 sau `ST-408a` (và `mps` nếu đã rảnh).
2. 4 SHA commit `[ST-409a..d]` trên `origin/track/v2.0` + bảng bằng chứng cổng `ps` / WASI / `vis-diff 100k` / `psvn` Windows + `df -h /` (`ps` & `psvn`).

**DỪNG CỨNG** — chờ Agent 0 kiểm toán mã nguồn Sóng 99–100 và mở Sóng 101 (M:N Work-Stealing + MVS Resolver + `Error.span`/`set[T]`/`#155` trên `track/v2.0`).
