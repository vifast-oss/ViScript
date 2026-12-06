<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Sóng 98 — Bản vá Đồng bộ Phiên bản, Cache & Phòng thủ `v1.4.1` (Hậu kiểm `VD-471`, `ST-407a..d`, `VD-472`)

> **Bối cảnh & Lệnh A0 (`VD-472`, 2026-12-06)**:
> Sau khi hậu kiểm quyết định `VD-471` (`ba09ef41`), Agent 0 giữ nguyên bất biến 4 tag `v1.1.0@176926ba`,
> `v1.2.0@0f920703`, `v1.3.0@2602cfb5`, `v1.4.0@517b2fde` đã đẩy lên `origin` (**KHÔNG rewrite lịch sử / KHÔNG re-tag**),
> đồng thời mở **Sóng 98 (`ST-407a..d` · 2 Pha theo `VD-444` §2)** trên **`main`** để khép dứt điểm **4 khoảng hở kỹ thuật thật (`F1..F4`)**
> do cắt tắt Sóng Pre-Freeze Pha 1 ở `VD-471`:
> 1. **`F1` (P1 — Lỗi phiên bản, cache & packaging)**: `Cargo.toml:46` vẫn là `"1.1.0"`, `editors/vscode/package.json:5` vẫn `"1.1.0"`,
>    `cache::PHIEN_BAN` (`crates/vis-loader/src/cache.rs:62`) vẫn là `1.1.0+...+v110-2026-12-01` (trùng khoá cache với `v1.1.0` dù
>    `v1.2.0` đã thêm `#114` `source_hash` và `v1.3.0` đã tăng `API-STD 167 → 176`), khiến `vis --version == vis 1.1.0`,
>    `visup --version == visup 1.1.0`, và `bin/vis-release` sinh gói/channel `1.1.0`!
> 2. **`F2` (P2 — Phòng thủ chiều sâu `D1` của `VD-470`)**: `install.sh` và `install.ps1` chưa kiểm chặt `VER` chỉ gồm
>    `[0-9A-Za-z._-]` (cấm `/`, `\`, `..`), chưa tải về tên tệp tạm cố định, và trên Unix chưa cài nguyên tử (`mv -f`).
> 3. **`F3` (P2 — Tài liệu phát hành & báo cáo `1.x`)**: `CHANGELOG.md` thiếu hoàn toàn mục `v1.2.0`/`v1.3.0`/`v1.4.0`,
>    `README.md`/`CHEAT-SHEET-ViScript.md`/`editors/vscode/README.md` vẫn kẹt ở `1.1.0` (`23 crate`), thiếu báo cáo `R44`.
> 4. **`F4` (P3 — Vệ sinh nhánh `VD-288`)**: 3 nhánh `origin/track/v1.{2,3,4}` đã FF-merge 100% vào `main` và đã gắn tag, cần dọn sạch
>    (**TUYỆT ĐỐI GIỮ `origin/plan/st309-qa` `623f3ba5`** vì là bằng chứng `#195` trong `R36`/`R37`).

---

## 0. Luật Cứng & Bất biến

1. **Nhánh làm việc: `main`** (pull sạch từ `origin/main` đã chứa `[ST-00] VD-472`).
   - **CẤM TUYỆT ĐỐI** force-push, rewrite hoặc re-tag `v1.1.0`, `v1.2.0`, `v1.3.0`, `v1.4.0`.
   - **CẤM** tự cắt tag `v1.4.1` — Pha 2 xong **DỪNG CỨNG** trình Agent 0 ký GO & cắt tag `v1.4.1` (+ GitHub Release).
2. **Bất biến tuyệt đối (`1.x` Patch Release — `ROADMAP-LONG-TERM.md` §4.3)**:
   - **0 đổi hợp đồng `1.x` §1**: `API-STD = 176`, `API-CODES = 56`, `VBC1 53+2`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`.
   - **0 phụ thuộc Cargo bên thứ ba mới** · **0 `unsafe`** (R2) · **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK).
   - **R8 giữ ĐÚNG `40/40`**: **CẤM** tạo tệp `.rs` cấp 1 mới trong `tests/`.
   - **Bảo toàn `BLOCK_COUNT = 31`**: KHÔNG thêm khối ` ```vis ` mới vào `README.md`, `CHANGELOG.md`, `docs/VISUP.md`, `CHEAT-SHEET-ViScript.md`.
   - **Commit tiếng Việt có dấu UTF-8 đầy đủ** (`VD-453`), tách sạch `[ST-407a]`, `[ST-407b]`, `[ST-407c]`, `[ST-407d]` (không sửa `agent/QUEUE.md` / `agent/DECISIONS.md` / `agent/ACTIVE.md` trong commit mã — A0 chốt khi nghiệm thu).
   - Giữ đĩa `ps` ≥ 12 GB (`df -h /`).

---

## 1. Pha 1 — Mã, Phòng thủ & Tài liệu (3 Commit Liên hoàn trên `main`)

### 1.1 Commit 1 — `ST-407a`: Bump phiên bản `1.1.0 → 1.4.1` & Re-pin Cache

1. **`Cargo.toml`**: đổi `[workspace.package]` `version = "1.1.0"` → **`version = "1.4.1"`** (cập nhật dòng chú thích ngay trên nó ghi rõ `ST-407a / VD-472`).
2. **Đồng bộ ĐỦ cả 2 tệp `Cargo.lock`** (không để sót crate nội bộ nào còn `"1.1.0"`!):
   - `Cargo.lock` gốc (24 crate workspace).
   - `vis-host-wasm/Cargo.lock` (kiểm bằng `cargo check --manifest-path vis-host-wasm/Cargo.toml` và xác nhận `grep -n '"1.1.0"' Cargo.lock vis-host-wasm/Cargo.lock` trả **0 dòng** cho các crate `vis-*` / `vish-*`!).
3. **`editors/vscode/package.json`**: đổi `"version": "1.1.0"` → **`"version": "1.4.1"`**.
4. **`crates/vis-loader/src/cache.rs`**:
   - Nối thêm `+v141-2026-12-06` vào cuối `PHIEN_BAN` (tự động nhận `1.4.1+...+v110-2026-12-01+v141-2026-12-06`), kèm chú thích `// **ST-407a (VD-472 / Sóng 98, 2026-12-06)**: ...`.
   - Chạy test `khoa_cache_ghim` để lấy hash SHA-256 mới và ghim vào `assert_eq!(k, "<hash-mới>", ...)`.
   - Thêm **`assert_ne!(k, "f9a2b2b206b33d700775467fc88c33a8579ca354a63aa8c5cc590f596cd4eed1", "v1.1.0: cache sinh trước bump 1.4.1 không được tái dùng");`**.
   - Cập nhật kiểm tra tiền tố: `PHIEN_BAN.starts_with("1.4.1+")` và `PHIEN_BAN.contains("v141-2026-12-06")`.
5. **Cập nhật 2 test ghim phiên bản**:
   - `crates/vis-cli/tests/cli_it/st289_version.rs`: `const BAN: &str = "1.4.1";`.
   - `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`: `const BAN: &str = "1.4.1";`.
   - Trong `crates/vis-up/tests/visup_it/store_cli.rs` (nếu ca `--version` mới kiểm tiền tố `visup `): xác nhận thêm đầu ra khớp `format!("visup {}", env!("CARGO_PKG_VERSION"))` (tức `visup 1.4.1`).
6. **Xác minh nhanh Commit 1**:
   - `cargo test -p vis-loader cache` PASS.
   - `cargo test -p vis-conformance --test misc_api_it version_workspace` PASS.
   - `cargo test -p vis-cli --test cli_it st289_version` PASS.
   - `cargo run -q -p vis-cli --bin vis -- --version` in đúng **`vis 1.4.1`**.
   - `cargo run -q -p vis-up --bin visup -- --version` in đúng **`visup 1.4.1`**.
   - `./bin/vis-release --dry-run` in rõ phiên bản **`1.4.1`** và URL `.../download/v1.4.1`.

**Thông điệp Commit 1**: `[ST-407a] nâng phiên bản workspace lên 1.4.1, đồng bộ hai Cargo.lock, vscode package.json và re-pin khoá cache PHIEN_BAN (VD-472)`

---

### 1.2 Commit 2 — `ST-407b`: Gia cố Phòng thủ Chiều sâu `D1` (`VD-470`) cho `install.sh` & `install.ps1`

1. **`install.sh`** (thuần POSIX `sh`, giữ 100% tương thích các cờ hiện có):
   - Thêm hàm `validate_version()`:
     ```sh
     validate_version() {
       v="$1"
       [ -n "$v" ] || { echo "install.sh: phiên bản rỗng không hợp lệ" >&2; exit 1; }
       case "$v" in
         *..*|*/*|*\\*) echo "install.sh: phiên bản chứa ký tự cấm: $v" >&2; exit 1 ;;
       esac
       # chỉ cho phép [0-9A-Za-z._-]
       bad="$(printf '%s' "$v" | tr -d '0-9A-Za-z._-')"
       if [ -n "$bad" ]; then
         echo "install.sh: phiên bản chứa ký tự không hợp lệ: $v" >&2
         exit 1
       fi
     }
     ```
   - Gọi `validate_version "$VER"` ngay sau khi gán `VER` ở **cả hai nhánh** (`is_channel "$VERSION"` đọc từ `channel-<ch>.json` VÀ nhánh `VER="${VERSION#v}"`).
   - Đổi đường dẫn tải tạm từ `VISUP_SRC="$TMP_DL/$NAME"` sang tên cố định **`VISUP_SRC="$TMP_DL/visup.dl"`** (vẫn đối chiếu `SHA256SUMS` theo tên `$NAME` như cũ!).
   - Cài đặt **nguyên tử** trên Unix (tránh `ETXTBSY` khi nâng cấp `visup` đang chạy):
     ```sh
     DEST="$HOME_DIR/bin/visup"
     TMP_DEST="${DEST}.tmp.$$"
     cp "$VISUP_SRC" "$TMP_DEST"
     chmod 755 "$TMP_DEST"
     mv -f "$TMP_DEST" "$DEST"
     TMP_DEST=""
     ```
     và trong `cleanup_tmp()` xóa thêm `[ -n "${TMP_DEST:-}" ] && rm -f "$TMP_DEST"`.
2. **`install.ps1`** (PowerShell Windows):
   - Thêm hàm `Assert-SafeVersion([string]$Ver)`: từ chối nếu rỗng, chứa `..`, hoặc không khớp regex `^[0-9A-Za-z._-]+$` (`throw "install.ps1: phiên bản không hợp lệ: $Ver"`).
   - Gọi `Assert-SafeVersion $ver` cho cả nhánh đọc `channel-$Version.json` và nhánh `$Version.TrimStart('v')`.
   - Tải binary về đường dẫn cố định **`$out = Join-Path $tmpDl "visup.dl.exe"`** (vẫn tìm SHA-256 trong `SHA256SUMS` theo `$name`).
3. **`test/visup/install_test.sh`**:
   - Giữ nguyên toàn bộ 34 kiểm tra hiện có + thêm **≥ 3 ca hồi quy**:
     1. Mock HTTP `channel-stable.json` trả `"version": "../../evil"` ⇒ `install.sh` thoát ≠ 0 và **KHÔNG** tạo tệp nào trong `<home>/bin/` hay ngoài `$TMP_DL`.
     2. Mock HTTP `--version "1.4.1/bad"` ⇒ `install.sh` thoát ≠ 0.
     3. Cài đè nguyên tử khi `<home>/bin/visup` đã tồn tại (không để sót tệp `visup.tmp.*` sau khi hoàn tất).
     4. Kiểm tĩnh `install.ps1` chứa `Assert-SafeVersion` và `visup.dl.exe`.
   - Chạy `bash test/visup/install_test.sh` xác nhận **PASS 100%**.

**Thông điệp Commit 2**: `[ST-407b] gia cố xác thực chuỗi phiên bản, tệp tải tạm cố định và thay thế nguyên tử cho install.sh và install.ps1 (VD-470 D1, VD-472)`

---

### 1.3 Commit 3 — `ST-407c`: Đồng bộ Tài liệu Phát hành `v1.1.0–v1.4.1`

1. **`CHANGELOG.md`**:
   - Đổi tiêu đề mục `v1.1.0` từ `(Pre-Freeze, chờ Pha 2...)` sang **`ĐÃ TAG v1.1.0 @176926ba`**.
   - Bổ sung đầy đủ các mục theo thứ tự mới nhất lên đầu:
     - **`## v1.4.1 — 2026-12-06`** (Sóng 98 · `VD-472` · Bản vá đồng bộ phiên bản workspace/VS Code/cache `1.4.1`, packaging `bin/vis-release`, gia cố `D1` `install.sh`/`install.ps1`, `R44`).
     - **`## v1.4.0 — 2026-12-03`** (`ĐÃ TAG v1.4.0 @517b2fde` · Sóng 94–97 · `ADR-011` `visup` multi-call proxy, Ed25519 `visup-sig1`, HTTPS `net-sig` + `VISUP_CA_CERT`, `install.sh`/`install.ps1`, VS Code `resolveVisCommand`, `components`, `show/list --json`, `24 crate / 5 tầng`, `R8 = 40/40`; ghi chú minh bạch bản tag mang version `1.1.0` được khắc phục tại `v1.4.1`).
     - **`## v1.3.0 — 2026-12-03`** (`ĐÃ TAG v1.3.0 @2602cfb5` · Sóng 89–92 · `ADR-007` LSP v2, `ADR-008` `std.time` UTC + `std.crypto` `API-STD 167 → 176`, `ADR-009` `vis fmt --normalize-space` & `vis doc`, `ADR-010` `vis check --v2-compat` & `.vsix` tái lập).
     - **`## v1.2.0 — 2026-12-03`** (`ĐÃ TAG v1.2.0 @0f920703` · Sóng 84–87 · `ADR-004` `#83` HTTP gzip + async keep-alive / `#127` Landlock `ABI::V5`, `ADR-005` `#43`/`#120`/`#33` `--audit-caps`, `ADR-006` `#114` cache `source_hash` / `#118` `yanked`/`tree`/`verify`; đóng 6 mục VS3 → `SO-NO 202/9`).
2. **`README.md`**:
   - Cập nhật dòng 657 & 668: `23 crate` → **`24 crate`** (thêm `vis-up` / `visup`), `1.1.0` → **`1.4.1`**; bổ sung 1 đoạn ngắn giới thiệu cài nhanh bằng `visup` (`install.sh`/`install.ps1` dẫn sang [`docs/VISUP.md`](docs/VISUP.md)) **không thêm khối ` ```vis `**.
3. **`CHEAT-SHEET-ViScript.md`** & **`editors/vscode/README.md`**:
   - Đồng bộ mốc `1.1.0` → **`1.4.1`**, bổ sung ghi chú gọn về `std.crypto`/`std.time` UTC, `vis fmt --normalize-space`, `vis doc`, `vis check --v2-compat`, `visup`, và `resolveVisCommand` trong VS Code extension.
4. **Kiểm tra tài liệu**:
   - `./vis-dev rules` PASS (`BLOCK_COUNT = 31` không đổi!).
   - `./vis-dev doc-examples` PASS.
   - `./bin/vis-vscode-check` PASS.

**Thông điệp Commit 3**: `[ST-407c] đồng bộ CHANGELOG, README, CHEAT-SHEET và editors/vscode/README cho chuỗi v1.1.0 đến v1.4.1 (VD-472)`

> **Cổng chuyển pha (`VD-444` §2)**: Sau khi đẩy đủ 3 commit Pha 1 (`ST-407a`, `ST-407b`, `ST-407c`) lên `origin/main`, ghi lại **`H_code 1.4.1 = $(git rev-parse --short HEAD)`** và **ĐÓNG BĂNG TUYỆT ĐỐI** mã nguồn trước khi chạy Pha 2!

---

## 2. Pha 2 — Kiểm chứng 3-OS Lượt 1, Staging `vis-release`, Dọn Nhánh & Nộp `R44` (`ST-407d`)

Chạy tuần tự trên đúng **`H_code 1.4.1`** (mọi log dài lưu ngoài repo `/home/ps/vislogs/st407-*` kèm `sha256sum`):

1. **Linux `ps`**:
   - `df -h /` (≥ 12 GB trống).
   - `./vis-dev gate --fast` (PASS exit `0`, gồm `rustdoc -D warnings`, `rules`, `doc-examples` `BLOCK_COUNT = 31`, `report-check`, L0).
   - `for i in 1 2 3; do cargo test -p vis-up --features net-sig || exit 1; done` (3/3 song song, 0 `ETXTBSY`).
   - `cargo clippy --workspace --all-targets -- -D warnings && cargo clippy -p vis-up --features net-sig --all-targets -- -D warnings`.
   - `bash test/visup/install_test.sh` (PASS trọn vẹn gồm các ca âm `VER` mới).
   - `./test/release/run.sh` (PASS).
   - `./bin/vis-vscode-check && ./bin/vis-vscode-pack --out /tmp/vis-141.vsix --verify && rm -f /tmp/vis-141.vsix`.
   - **Staging thật `bin/vis-release`**:
     ```bash
     rm -rf /tmp/vis-rel-141 /tmp/vis-pack-141
     ./bin/vis-release --out /tmp/vis-rel-141 --pack-dir /tmp/vis-pack-141 --channel stable
     /tmp/vis-rel-141/vis --version   # BẮT BUỘC: vis 1.4.1
     cat /tmp/vis-pack-141/channel-stable.json  # BẮT BUỘC: "version": "1.4.1"
     (cd /tmp/vis-rel-141 && sha256sum -c SHA256SUMS)
     (cd /tmp/vis-pack-141 && sha256sum -c SHA256SUMS)
     rm -rf /tmp/vis-rel-141 /tmp/vis-pack-141
     ```
   - `./bin/vis-targets --wasm` (PASS ma trận `24 crate × 2` + WASI `390/390`, `28/28`, `400×2`).
   - `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech = 0`) & `./test/csv-join-smoke.sh` (`22/22`).

2. **Windows `psvn`**:
   - Sync `psvn` sang `H_code 1.4.1` trên `origin/main`.
   - `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st407-psvn-gate.log -- ./vis-dev gate --fast` (exit `0`).
   - Chạy `cargo test -p vis-up --features net-sig` trên `psvn` (PASS).
   - Chạy PowerShell thực chiến `install.ps1` vào thư mục tạm (`-DryRun` exit 0 + `-FromDir` xác nhận `visup.exe --version == visup 1.4.1` + kiểm `install.ps1 -Version "../../evil"` bị từ chối exit ≠ 0), dọn sạch thư mục tạm.
   - Restore `psvn` về mốc sạch (`DIRTY=0`).

3. **macOS `mps`** *(chạy nếu `mps` rảnh; nếu đang bận thì ghi rõ trạng thái chờ và vẫn nộp đủ phần `ps`+`psvn` để A0 duyệt theo dõi)*:
   - Sync `mps` sang `H_code 1.4.1` trên `origin/main`.
   - `./bin/vis-remote mps --require-clean --log /home/ps/vislogs/st407-mps-gate.log -- ./vis-dev gate --fast` (exit `0`).
   - Restore `mps` về mốc sạch (`DIRTY=0`).

4. **Dọn 3 nhánh đã FF-merge & có tag trên `origin` (`VD-288`)**:
   - Xác nhận tổ tiên & tag trước khi xóa:
     ```bash
     for b in track/v1.2 track/v1.3 track/v1.4; do
       git merge-base --is-ancestor "origin/$b" origin/main || { echo "KHÔNG PHẢI TỔ TIÊN: $b"; exit 1; }
     done
     git push origin --delete track/v1.2 track/v1.3 track/v1.4
     git fetch --prune
     ```
   - **TUYỆT ĐỐI GIỮ `origin/plan/st309-qa`** (`623f3ba5`, bằng chứng `#195` trong `R36`/`R37`).

5. **Nộp Báo cáo `R44` & Hồ sơ Tag `tag-v141.md` (Commit 4 — `[ST-407d]`)**:
   - Tạo **`agent/reports/R44-viscript.json`**, **`agent/reports/R44-viscript.json.license`**, **`agent/reports/R44-viscript.md`** tổng kết trọn chuỗi `v1.1.0–v1.4.1` (`head` = `H_code 1.4.1`, phủ đủ **726 hàng QUEUE**; `ST-407a..c` ghi `status: "DONE", queue: "READY"` nếu A0 chưa lật QUEUE, `ST-407d` ghi `queue: "READY"` — đúng khuôn `check_report.py`!).
   - Xác nhận `python3 test/report/check_report.py --n 44 && python3 test/report/check_report.py --all` **PASS (42 báo cáo, 726 hàng QUEUE phủ đủ)**.
   - Tạo **`agent/JOURNAL/tag-v141.md`** ghi đủ bảng bằng chứng thật (`ps`, `psvn`, `mps`, staging `vis 1.4.1`/`visup 1.4.1`, `channel-stable.json`, `SHA256SUMS`, WASI `400×2`, `vis-diff 100k lech=0`) và khối **Phiếu ký GO Q1–Q6 của Agent 0** để trống.

**Thông điệp Commit 4**: `[ST-407d] nộp báo cáo R44 tổng kết dòng 1.x và hồ sơ tiền đóng băng tag-v141 trên main (VD-472)`

---

## 3. Điểm Dừng Cứng Trình Agent 0

Sau khi đẩy đủ 4 commit `[ST-407a..d]` lên `origin/main` và dọn 3 nhánh `track/v1.{2,3,4}`, gửi **1 báo cáo tổng hợp** cho Agent 0 gồm:
1. 4 SHA commit (`ST-407a..d`) và `H_code 1.4.1`.
2. Bảng kết quả cổng `ps` / WASI / staging `vis-release` (`vis 1.4.1` + `visup 1.4.1` + `channel-stable.json`) / `psvn` Windows (+ PowerShell `install.ps1`) / `mps` macOS / `check_report.py --all` (42/726).
3. Kết quả dọn 3 nhánh `track/v1.{2,3,4}` (còn đúng `main` + `plan/st309-qa`) và `df -h /`.

**DỪNG CỨNG — KHÔNG tự cắt tag `v1.4.1` và KHÔNG mở mã `v2.0.0` (VS4)**; chờ Agent 0 kiểm toán mã, ký GO Q1–Q6, cắt tag annotated **`v1.4.1`** (kèm GitHub Release) và phát lệnh mở Pha Thiết kế **`v2.0.0` (VS4 — `ADR-012..014`)**.
