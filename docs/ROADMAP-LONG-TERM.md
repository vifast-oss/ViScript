<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Lộ trình Phát triển Dài hạn ViScript (`v1.1.0` → `v1.2.0` → `v1.3.0` → `v2.0.0` / VS4)

> **Trạng thái**: Văn bản chiến lược dài hạn do **Agent 0 (Kiến trúc sư)** ban hành tại **`VD-449`** (2026-12-01), ngay sau cột mốc **`v1.0.0` GA** (`VD-446`) và hoàn tất Sóng 80 (`VD-448`).
> **Căn cứ bắt buộc**: [`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md) (Hợp đồng ổn định SemVer `1.x`), [`SPEC.md`](SPEC.md) §12 (Giới hạn đã biết), [`agent/SO-NO.md`](../agent/SO-NO.md) (16 mục VS3), [`agent/DECISIONS.md`](../agent/DECISIONS.md) (`VD-279`, `VD-287`, `VD-288`, `VD-289`, `VD-290`, `VD-419`, `VD-439`, `VD-444`, `VD-446`–`VD-449`).
> **Nguyên tắc nguồn sự thật**: văn bản này quy hoạch **phương hướng, thứ tự ưu tiên, cổng ADR và tiêu chí nghiệm thu** cho nhiều chu kỳ phát hành. Khi xung đột với đặc tả hoặc mã nguồn, thứ tự ưu tiên trong [`AGENTS.md`](../AGENTS.md) §1 luôn thắng.

---

## 1. Nền tảng Xuất phát (`v1.0.0` GA) & Tầm nhìn 4 Chân trời

Tại mốc **`v1.0.0` GA** (`VD-446`), ViScript đã chốt nền móng sản phẩm đầy đủ:

- **Kiến trúc sạch**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` 0 cạnh cấm) + runtime `vis-host-wasm`; **0 `unsafe`** (luật R2); R1..R10 PASS (0 tệp > 1.000 dòng); **R8 = 39/40** binary test cấp 1; **23/23 crate rustdoc sạch** khoá cứng trong `bin/vis-dev`.
- **Đa nền tảng Tier 1 + WASI**: Linux `x86_64`, macOS `arm64`, Windows `x86_64` (lượt 1 xanh, 0 flake) và `wasm32-wasip1` (`400×2`, `vis-wasm-sem` `390/390`), parity interp ↔ VM `VIS_DIFF_N=100000` đạt **`lech = 0`**.
- **Hợp đồng SemVer `1.x` đóng băng** ([`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md) §1): **167 hàm** `API-STD`, **56 mã** `API-CODES`, **53+2 thẻ** VBC1 + `Span.file_id`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`, mã thoát CLI `0/1/2/101/130`, mô hình quyền `cap[Dir/Net/Env/Proc/File/Term]`.
- **Sổ nợ sạch**: `0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng`.

**Tầm nhìn dài hạn**: phát triển ViScript theo **4 chân trời có kỷ luật**, giữ toàn bộ dòng **`1.x`** (`v1.1.0` → `v1.2.0` → `v1.3.0`) là **thuần cộng (additive-only)** không làm gãy bất kỳ chương trình hay script `v1.0.0` nào, đồng thời gom có chủ đích mọi thay đổi phá vỡ kiến trúc vào chân trời **`v2.0.0` (VS4)** có công cụ di trú tường minh.

```mermaid
flowchart LR
    V10["v1.0.0 GA<br/>(Nền đóng băng 1.x)"] --> V11["v1.1.0 (Sóng 80-83)<br/>Ergonomics, Lock Graph<br/>& Worker P2b-4b"]
    V11 --> V12["v1.2.0 (Sóng 84-88)<br/>HTTP/TLS, Landlock V5<br/>& Package Trust"]
    V12 --> V13["v1.3.0 (Sóng 89-93)<br/>LSP v2, Stdlib Additive<br/>& vis fmt/doc"]
    V13 --> V20["v2.0.0 / VS4 (Dài hạn)<br/>True Concurrency, GC,<br/>vis.toml/MVS & Breaking ABI"]
```

---

## 2. Chi tiết 4 Chân trời Phát triển

### Chân trời 1 — `v1.1.0`: Công thái học Lệnh, Đồ thị Khoá & Tốc độ Worker *(Sóng 80–83 · SemVer `1.x` Additive)*

**Mục tiêu**: giải quyết ngay các điểm ma sát hằng ngày rõ nhất của người dùng `v1.0.0` (tìm `vis.lock` từ thư mục con, `cmd --help`, đồ thị phụ thuộc gói trong `vis.lock`) và kiểm chứng dứt điểm đường nhanh `CpuPure` cho worker pool mà không đụng bất kỳ hợp đồng §1 nào.

| Sóng | Trạng thái | Hạng mục chính | ADR / Cổng |
|---|---|---|---|
| **Sóng 80** (`ST-391a..d`) | **`DONE`** (`VD-448`) | Mở nhánh `1.1.0-dev`; triển khai **`#31` `vis.lock` parent-walk** (+12 test); profile yên tĩnh & soạn `ADR-002` (`P2b-4b`) + `ADR-003` (`cmd --help`, `#119`, đánh giá `set[T]`). | `ADR-001` (`ACCEPTED`), `ADR-002`/`003` nộp A0 |
| **Sóng 81** (`ST-392a..c`) | **`DONE` 3/4** (`VD-450`) | **W1 (`ST-392a`)**: `ADR-002` Bước 1 `spawn_cpu_batch` đạt **`pool4_none 15,0 → 3,5 ms`** (`4f4e626a`, A0 tháo HOLD tại `VD-450`). **W2 (`ST-392b`)**: `cmdsig::help_text` + seam `ha_stage` đã lên `main` (`bfcde4b1`, 3 điểm tinh chỉnh giao `ST-393b`). **W3 (`ST-392c`)**: **`#119`** `GoiKhoa.deps` per-package (ẩn khi rỗng, `LOCK_PHIEN_BAN = 2`, +3 test, `DONE` trên `main`). **W4 (`ST-392d`)**: chuyển chạy đồng bộ cùng Sóng 82. | `ADR-002` & `ADR-003` (`ACCEPTED` `VD-449`, tháo HOLD `VD-450`) |
| **Sóng 82** (`ST-393a..c` + `ST-392d`) | **Chốt 1/4 trọn vẹn (`ST-393b`), còn 4 khoảng hở sang Sóng 82b** (`VD-451`) | **`ST-393b` (`8afcd3f7`) DUYỆT SẠCH**: vá `cmdsig.rs:393`, `stage.rs` chỉ quét con trực tiếp, `hop.rs` ưu tiên `Type::Str`, +8 test E2E `cmd_help.rs`, xoá nhánh `st392b-fast`/`st392c-help`. `ST-393a` mới land Bước 1 (`pool.rs` 963 dòng + `OutcomeBoard`, chưa nối `exec.rs`/`vm/worker.rs`); `ST-393c` sửa nhầm dòng 375 `SO-NO.md` (chưa đóng dòng #119:207 & §8) và thiếu E2E `net_pkg_it`; `ST-392d` chưa cập nhật `SPEC.md`/`docs/README.md`; `ADR-004`/`005` bị bác viết lại. | `VD-451` kiểm toán mã nguồn trực tiếp |
| **Sóng 82b** (`ST-393d..g`) | **Đóng gọn tại `VD-452`** (A0 trực tiếp chốt `ADR-004`/`005` + `SPEC` §8.2/§12.1 + `SO-NO` §8) | Sóng 82b đóng `#119` ở `SO-NO.md` (`196/15`), đo corpus thật `vis test --strict-caps` (**`conformance` 573/573, `sem` 518/525**), cập nhật `SPEC` §12 & `docs/README.md`. Tại `VD-452`, A0 kiểm toán logic toàn bộ mã Sóng 81–82, **tự biên soạn & ký `ACCEPTED` `ADR-004`/`ADR-005`** (chỉ mở mã cho Track `v1.2.0` sau tag `v1.1.0`), và dời nối engine `ADR-002` Bước 2 (`exec.rs`/`vm/worker.rs`) sang `v1.2.0` để `v1.1.0` ổn định tuyệt đối. | `ADR-004`/`ADR-005` `ACCEPTED` (`VD-452`, áp cho `v1.2.0`) |
| **Sóng 83** (`ST-394a..d`) | **Pha 1 `DONE` 2/2 · Đợt 2A (`ps`+`psvn`) PASS 9/9 (`H_code 1.1.0 = f42c6c08` đóng băng); chờ `mps` rảnh chạy Đợt 2B** (`VD-457`) | **Pha 1 (`DONE` 2/2)**: `ST-394a` (`f42c6c08`) + `ST-394b` (`bab7c912`). **Pha 2A (`PASS 9/9` trên `ps`+`psvn`)**: gate `ps`, WASI `400×2`, `vis-diff 100k lech=0`, staging `vis 1.1.0` `SHA256SUMS` 3/3, `csv-join-smoke 22/22`, security (`landlock 20/20`, `security_it 79/79`), `psvn` Windows lượt 1 xanh, bench `loadavg 0,19` Q4 `0/10`. **Pha 2B (`READY` khi `mps` rảnh)**: `mps` lượt 1 + `st394c-prefreeze-v110.md` + `R44` + `tag-v110.md` → A0 cắt tag `v1.1.0`. | Luật 2 Pha `VD-444` §2 + A0 ký tag `v1.1.0` |

**Tiêu chí thoát `v1.1.0`**:
- `vis --version == vis 1.1.0`, 3-OS lượt 1 xanh 100%, 0 flake, `vis-diff 100k lech=0`.
- Hợp đồng `1.x` §1 nguyên vẹn 100% (`API-STD = 167`, `API-CODES = 56`, VBC1 `53+2`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`).
- Lock `v1.0.0` đọc và chạy trơn tru trên `v1.1.0`; lock `v1.1.0` có `deps` đọc được không lỗi trên `v1.0.0`.
- `ADR-002` đạt `≤ 1,8×` hoặc đã ghi HOLD minh bạch không đụng `unsafe`/`Box::leak`.

---

### Chân trời 2 — `v1.2.0`: Mạng Production, Siết Bảo mật & Độ tin cậy Gói *(Sóng 84–88 · SemVer `1.x` Additive · **Hoàn tất trọn tính năng + SPEC + SO-NO trên `track/v1.2`**, `VD-461`)*

**Mục tiêu**: đưa lớp mạng, sandbox Linux và quản trị gói lên chuẩn vận hành sản xuất lâu dài, đóng thêm **6 mục VS3 (`#43`, `#83`, `#114`, `#118`, `#120`, `#127`)** (và thu hẹp `#33` bằng `--audit-caps`) mà vẫn bảo toàn 100% hành vi mặc định của `v1.0.0`. *(Nhánh `track/v1.2` giữ sạch chờ merge vào `main` sau khi tag `v1.1.0` được A0 cắt.)*

| Khối công việc | ADR | Mục tiêu kỹ thuật & Ràng buộc tương thích |
|---|---|---|
| **Mạng HTTP/TLS production (`#83` — `DONE`)** | `ADR-004` | HTTP/1.1 keep-alive pool theo phiên cả sync lẫn async (`ST-397b`/`d`, tự đóng sạch khi kết thúc phiên, retry stale 1 lần); `Content-Encoding: gzip` có trần chống zip-bomb `8 MiB` trên sync H1 + async H1 + H2 (`ST-397a`, `flate2` `rust_backend`); `http_v12` 7/7 + `vis-http` 12/12 PASS `ps`+`psvn`. |
| **Landlock kernel hiện đại (`#127` — `DONE`)** | `ADR-004` | Đàm phán mềm `[ABI::V5, ABI::V3]` (`IOCTL_DEV` + `Truncate`/`Refer`) trên Linux (`ST-395c`/`d`), báo `ABI=V<n>` ở `--sandbox-check`, đo thật `ABI=V5` trên `ps` kernel `7.0` (`landlock` 21/21 PASS). |
| **Kiểm toán quyền opt-in (`#43`/`#120` `DONE`, `#33` pha 1)** | `ADR-005` | Giữ mặc định `1.0` cho `vis run`; `--sandbox-check`/`--dry` nhận `--strict-caps`/`--no-strict-caps`, `vis test --strict-caps`, và cờ opt-in `--audit-caps` ghi nhận thiếu quyền không chặn (`ST-395a`/`b`/`d`, `security_it` 85/85 PASS `ps`+`psvn`). |
| **Toàn vẹn Cache & Gói (`#114`/`#118` — `DONE`)** | `ADR-006` | Đối chiếu `m.source_hash` VBC1 khi nạp cache (`ST-396a`); trường `"yanked": bool` trong manifest/resolver, lệnh ngoại tuyến `vis pkg tree [--json]` & `vis pkg verify` kiểm toàn vẹn 3 phía (`ST-396b`/`c`, giữ `LOCK_PHIEN_BAN = 2`). |

**Nhịp sóng thực tế**:
- **Sóng 84 (`ST-395a..d` — `DONE` 4/4, `VD-459`)**: trọn `ADR-005` + `ADR-004 #127` Landlock `ABI::V5`.
- **Sóng 85 (`ST-396a..c` — `DONE` 3/3, `VD-459`)**: trọn `ADR-006` (`#114` cache `source_hash` + `#118` `yanked`/`vis pkg tree`/`verify`).
- **Sóng 86 (`ST-397a..d` — `DONE` 4/4, `VD-460`/`VD-461`)**: trọn `ADR-004 #83` (`gzip` zip-bomb cap + async HTTP/1.1 keep-alive) + `ADR-002` tách `worker/pool.rs = 687 ≤ 700` + dọn 2 nit Sóng 85.
- **Sóng 87 (`ST-398a`/`b` — `DONE` 2/2, `VD-461`)**: E2E liên chuỗi `v12_e2e` 3/3 + WASI `400×2` + `csv-join-smoke 22/22` + `psvn` Windows PASS; A0 trực tiếp đồng bộ `docs/SPEC.md`, đóng 6 mục VS3 trong `agent/SO-NO.md` (`202/9`) và ký `ACCEPTED` `ADR-007`.
- **Sóng 88** *(chờ sau tag `v1.1.0` & `mps` rảnh)*: rebase/merge `track/v1.2` vào `main` + Pre-Freeze 2 Pha 3-OS + **`R45`** → A0 cắt tag `v1.2.0`.

---

### Chân trời 3 — `v1.3.0`: Trải nghiệm Lập trình viên, LSP v2 & Mở rộng Thư viện Chuẩn *(Sóng 89–93 · SemVer `1.x` Additive · **HOÀN TẤT 100% TÍNH NĂNG + ĐẶC TẢ & ĐÓNG BĂNG trên `track/v1.3`**, `VD-465`)*

**Mục tiêu**: hoàn thiện hệ công cụ cho lập trình viên sử dụng ViScript hằng ngày ở quy mô dự án nhiều module, mở rộng thư viện chuẩn theo đúng quy trình VD đích danh của `COMPATIBILITY-v1.md` §1.8.

| Khối công việc | ADR | Mục tiêu kỹ thuật & Ràng buộc tương thích |
|---|---|---|
| **LSP v2 & Kiểm định VS Code** | `ADR-007` *(`ACCEPTED`, `VD-461` · `DONE`)* | Xây dựng trên `AnalysisHost` sẵn có (0 phụ thuộc mới, 0 `unsafe`): `references` tôn trọng phạm vi hàm & xuyên workspace (`ST-399a`), `rename` tôn trọng phạm vi hàm & đổi tên đa tệp (`ST-399b`), `codeAction` `quickfix` cho `use std.*` & script kiểm định ngoại tuyến `bin/vis-vscode-check` (`ST-399c`), vá kiểm toán A0 (`ST-399d`, `VD-462`). |
| **Mở rộng `API-STD` thuần cộng** | `ADR-008` *(`ACCEPTED`, `VD-462` · `DONE`)* | Phê duyệt đích danh **9 hàm thuần cộng (`167 → 176`, `MODULES` `10 → 11`, 0 crate ngoài mới, 0 `unsafe`)**: `std.time` (+3: `format_utc`, `parse_utc`, `from_utc`) & `std.crypto` (+6: `sha256`, `sha256_bytes`, `hmac_sha256`, `ct_eq`, `hex_encode`, `hex_decode`), đồng bộ `API-STD.txt` + WASI parity (`ST-400a..d`). |
| **Công cụ `vis fmt` & `vis doc` thế hệ mới** | `ADR-009` *(`ACCEPTED`, `VD-463` · `DONE`)* | `vis fmt --normalize-space` opt-in (0 đổi hành vi mặc định, lossless token + idempotent); `vis doc <dir>` hỗ trợ thư mục đa module, `--public-only`, trích tài liệu `cmd` theo CST `Suite` & liên kết chéo `use ./` (`ST-401a..d`, 0 crate mới, 0 `unsafe`). |
| **Di trú `v2`, `.vsix` tái lập & Dogfooding** | `ADR-010` *(`ACCEPTED`, `VD-464` · `DONE`)* | `vis check --v2-compat` (4 quy tắc `V2-CAPS`/`V2-CHAN0`/`V2-ERRSPAN`/`V2-SET`, 0 đổi mặc định/exit), `bin/vis-vscode-pack` đóng gói `.vsix` ngoại tuyến tái lập SHA-256, E2E dự án đa module `cli_it/v13_e2e.rs`, `docs/MIGRATION-v1-to-v13.md` (`ST-402a..d`). |

**Nhịp sóng thực tế & dự kiến**:
- **Sóng 89 (`ST-399a..d` — `DONE` 4/4, `VD-464`)**: trọn `ADR-007` LSP v2 (`179/179` xanh cả `ps` + `psvn`, `lsp_v2` 11/11) + `bin/vis-vscode-check`.
- **Sóng 90 (`ST-400a..d` — `DONE` 4/4, `VD-464`)**: trọn `ADR-008` (`std.time` UTC + `std.crypto`, `API-STD.txt` `176`, `HOST_69`, `stdlib_v13` 9/9 xanh cả `ps` + `psvn`, WASI `400×2`, `vis-diff 100k lech=0`, `ps` `gate --fast` PASS).
- **Sóng 91 (`ST-401a..d` — `DONE` 4/4, `VD-464`/`VD-465`)**: trọn `ADR-009` (`vis fmt --normalize-space` `25/25`, `vis doc` đa tệp + vá CST `chu_ky_cmd`, `fmt_doc_v13` 7/7) & vá `bin/vis-release` Windows mở xanh 100% `psvn` `gate --fast`.
- **Sóng 92 (`ST-402a..d` — `DONE` 4/4, `VD-465`)**: trọn `ADR-010` (`vis check --v2-compat`, dogfooding đa module `v13_e2e` 8/8, `bin/vis-vscode-pack` `.vsix` tái lập SHA-256, `MIGRATION-v1-to-v13.md`), PASS trọn vẹn `ps` + WASI `400×2` + `csv-join-smoke 22/22` + `diff 100k lech=0` + **`psvn` Windows `gate --fast` exit `0` trọn vẹn**; A0 đã đồng bộ `docs/SPEC.md` khép trọn Track `v1.3.0`.
- **Sóng 93** *(chờ sau tag `v1.2.0` & `mps` rảnh)*: ghép `track/v1.3` lên `main` + Pre-Freeze 2 Pha 3-OS + **`R46`** → A0 cắt tag `v1.3.0`.

---

### Chân trời 3.5 — `v1.4.0`: `visup` Trình Quản lý Đa Phiên bản & Chuỗi cung ứng *(Sóng 94–98 · SemVer `1.x` Additive · **HOÀN TẤT 100% + ĐÁNH BÓNG THỰC CHIẾN & TÁI ĐÓNG BĂNG trên `track/v1.4`**, `VD-470`)*

**Mục tiêu**: xây dựng trình quản lý nhiều phiên bản **`visup`** (tương đương `rustup` của Rust) làm **hạ tầng cầu nối chiến lược ngay trước `v2.0.0` (VS4)** — cho phép cài song song `1.x` và `2.0.0-alpha`, ghim phiên bản theo dự án (`vis-toolchain.toml`/`.vis-version`), phân phối qua GitHub Releases (+ `VISUP_DIST_SERVER`) kèm xác thực SHA-256 & Ed25519 đa khoá.

| Khối công việc | ADR | Mục tiêu kỹ thuật & Ràng buộc tương thích |
|---|---|---|
| **Pha 1 · Lõi Ngoại tuyến + Multi-Call Proxy (`Sóng 94`)** | `ADR-011` *(`ACCEPTED`, `VD-465` · `DONE`)* | Crate `crates/vis-up` ở Tầng 4 DAG (`24 crate / 5 tầng`, `#![forbid(unsafe_code)]`, 0 crate ngoài mới — chỉ `std` + `sha2`), `$VISUP_HOME`, cài `--from-dir` xác thực `SHA256SUMS` + rename nguyên tử có rollback, multi-call proxy 5 bậc (`+spec`, `VIS_TOOLCHAIN`, `override`, `vis-toolchain.toml`/`.vis-version` parent-walk có biên, `default`), Unix `exec()` / Windows hardlink+spawn, `crates/vis-up/tests/visup_it.rs` (`R8 = 40/40`) (`ST-403a..d`). |
| **Pha 2 · Archive Phát hành, HTTPS & Ed25519 (`Sóng 95`)** | `ADR-011` *(`ACCEPTED`, `VD-465` · `DONE`)* | Nâng `bin/vis-release` xuất `.tar.gz`/`.zip` tái lập + `SHA256SUMS` archive + `channel-<name>.json`; giải nén an toàn chống zip-bomb/PAX-DoS/path-traversal/symlink (`flate2` `rust_backend`), Ed25519 `visup-sig1` đa khoá & tải HTTP/HTTPS (feature `net-sig` fail-closed, cấm redirect downgrade/CRLF/JSON sâu); `visup update`, `self update`, `self uninstall --yes`, `cache clean` (`ST-404a..d`). |
| **Pha 3 · Bootstrap 1 dòng, VS Code & CI (`Sóng 96`)** | `ADR-011` *(`ACCEPTED`, `VD-465` · `DONE`)* | `install.sh` (POSIX sh) & `install.ps1` (Windows) có `--dry-run`/`--no-modify-path`/`--from-dir` + `test/visup/install_test.sh`; `editors/vscode/extension.js` ưu tiên shim `visup` theo workspace (`resolveVisCommand`); `visup component list|add|remove` (`wasm-runtime`, `vscode-ext`), `docs/VISUP.md` + mẫu CI (`ST-405a..c`). |
| **Đánh bóng Thực chiến (`Sóng 97`)** | `ADR-011` *(`VD-470` · `DONE`)* | Chế độ tải mạng thật + mock HTTP cho `install.sh`/`install.ps1` (+ chạy `install.ps1` thật trên `psvn` Windows); triệt tiêu `ETXTBSY` đa luồng trong `visup_it` bằng `RwLock` (10/10 `ps` + 6/6 A0 + 3/3 `psvn`); hỗ trợ `VISUP_CA_CERT` & test HTTPS TLS `rustls` cục bộ; `visup show --json` & `visup list --json` (`ST-406a..c`). |

**Nhịp sóng thực tế & dự kiến**:
- **Sóng 94 (`ST-403a..d` — `DONE` 4/4, `VD-466`/`VD-467`)**: Pha 1 lõi ngoại tuyến + proxy 5 bậc + CLI + trọn 6 điểm gia cố `A1..A6` (`crates/vis-up`, `24 crate / 5 tầng`, `R8 = 40/40`, `vis-targets --wasm` PASS `windows-msvc` + `wasm32-unknown-unknown`).
- **Sóng 95 (`ST-404a..d` — `DONE` 4/4, `VD-468`)**: Pha 2 archive `bin/vis-release` (liên thông `visup --from-archive`), giải nén `.tar.gz`/`.zip`, Ed25519 `visup-sig1`, HTTP/HTTPS `net-sig`, `update`/`self update`/`cache clean` + vá sạch toàn bộ 7 điểm bảo mật `S1..S7`.
- **Sóng 96 (`ST-405a..c` — `DONE` 3/3, `VD-468`)**: Pha 3 `install.sh`/`install.ps1` + `test/visup/install_test.sh` + VS Code `resolveVisCommand` + `visup component` + `docs/VISUP.md`, `39/39` test xanh default & `net-sig` trên cả `ps` + `psvn` Windows (`gate --fast` exit `0`), `vis-targets --wasm` PASS; A0 đã đồng bộ `docs/SPEC.md` §9.11 & §12.1.
- **Sóng 97 (`ST-406a..c` — `DONE` 3/3, `VD-470`)**: đánh bóng thực chiến (tải mạng SHA-256 `install.sh`/`install.ps1` + mock HTTP `34/34`, triệt tiêu 100% `ETXTBSY` đa luồng, `VISUP_CA_CERT` + 2 ca HTTPS TLS `rustls` thật, `visup show/list --json`, chạy thực chiến PowerShell `install.ps1` trên `psvn` Windows, `43/43` `net-sig` xanh); A0 đồng bộ `docs/SPEC.md` tái đóng băng `track/v1.4`.
- **Chốt tag chuỗi `1.1.0–1.4.0` (`VD-471`) & Sóng 98 Bản vá Đồng bộ **`v1.4.1`** (`ST-407a..e` — `DONE` 5/5, **ĐÃ TAG `v1.4.1`**, `VD-472`–`VD-474`)**: `VD-471` cắt 4 tag `v1.1.0`–`v1.4.0` và FF-merge lên `main`; Sóng 98 (`ST-407a..e`) khép trọn `F1..F4` (bump `1.4.1` + 2×`Cargo.lock` + VS Code + re-pin cache `assert_ne!` `1.1.0`, phòng thủ `D1` `install.sh`/`install.ps1`, đồng bộ & hiệu đính `CHANGELOG`/`README`/`CHEAT-SHEET`/`vscode`, dọn 3 nhánh `origin/track/v1.{2,3,4}`, `ps` PASS 100% + staging `vis 1.4.1`/`channel-stable.json` `"1.4.1"`, `psvn` `64G` trống + `vis-up net-sig` 43/43 + PowerShell `install.ps1` 3/3 PASS, nộp `R44` `42/727` & `tag-v141.md`) → A0 ký GO có phạm vi Q1–Q6 và cắt tag annotated **`v1.4.1`**, khép trọn toàn bộ dòng **`1.x`**.

---

### Chân trời 4 — `v2.0.0` / VS4: Runtime Thế hệ Mới, Đồng thời Thật & Hệ sinh thái Manifest *(ĐANG MỞ trên nhánh cách ly `track/v2.0` · `ADR-012..014` `ACCEPTED` tại `VD-475`)*

**Trạng thái kích hoạt (`VD-475`, 2026-12-06)**: sau khi chốt tag **`v1.4.1`** khép trọn dòng `1.x` và được chủ dự án uỷ quyền toàn phần, Agent 0 đã biên soạn & ký **`ACCEPTED`** trọn bộ 3 Major ADR nền móng: [`ADR-012`](adr/ADR-012-vs4-concurrency-gc-chan0.md) (M:N work-stealing + cycle collector 0 `unsafe` + `chan(0)`/`#12`/`#71`/`#72`), [`ADR-013`](adr/ADR-013-vs4-vis-toml-mvs-lock-v3.md) (`vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118`), và [`ADR-014`](adr/ADR-014-vs4-language-security-migrate.md) (`--strict-caps` mặc định/`#33`/`#109a`/`#113`/`#116`/`#143`/`#155`/`set[T]`/`Error.span`/`dyn Trait`/`stream`/`VIS_PLUGIN_ABI_V2` + `vis migrate`). Mọi mã `v2.0.0-alpha.1` chạy **cách ly tuyệt đối trên `track/v2.0`** (KHÔNG đụng `main` `1.4.x`), khởi động tại **Sóng 100 (`ST-409a..d`)** ngay sau **Sóng 99 (`ST-408a..c` trên `main` — sửa flake `http148` + xuất bản GitHub Release `v1.4.1`)**.

4 trụ cột kiến trúc của **`v2.0.0` (VS4)**:

1. **Runtime đồng thời thật & bộ nhớ an toàn chu trình (`#12`, `#71`, `#72`)**:
   - Bộ lập lịch đa luồng thật (work-stealing / M:N) vượt giới hạn run-to-completion hiện tại, giữ bất biến **0 `unsafe`** và ngân sách thực thi tất định.
   - Xử lý chu trình tham chiếu (`ref[T]` / `weak[T]` hoặc bộ thu gom chu trình) thay mô hình `Rc` thuần của `1.x`.
   - Kênh rendezvous `chan(0)` (`#71`) và wait-set drain tác vụ (`#72`).
2. **Hệ sinh thái Gói Thế hệ 2 (`vis.toml`, MVS, `LOCK_PHIEN_BAN = 3`, `#115`, `#118` mạng)**:
   - Tệp khai báo dự án chuẩn `vis.toml`, bộ giải phụ thuộc MVS, định dạng **`LOCK_PHIEN_BAN = 3`**.
   - Quy ước SemVer chặt bỏ "điền 0" cho thành phần thiếu (`#115`), registry mạng chính thức + checksum database (`sum.vifast.org`) + xác thực chữ ký bắt buộc (`#118` đầy đủ).
3. **Tiến hoá Ngôn ngữ, Hệ kiểu & Bảo mật Mặc định**:
   - `dyn Trait` (đa hình động), `stream` / `Future` lười.
   - Kiểu `set[T]` tách biệt khỏi `list[T]` (hoặc quyết định giữ mô hình tường minh, bảo toàn đường di trú từ `set{…}` của `1.x`).
   - `Error.span: Span` có cấu trúc thay chuỗi (`VD-231`).
   - Siết `--strict-caps` làm mặc định toàn cục (`#33` đầy đủ) và `NamePolicy::Strict` nhất quán trên toàn bộ chương trình (`#143`).
4. **Hạ tầng Compiler, Chẩn đoán & ABI v2**:
   - Cấp phát khối mã `next_block()` phủ sạch khối `07xx` không phải chọn tay (`#109a`, `#116`).
   - Ràng buộc `TEN_THE` tại thời điểm biên dịch (`#113`), `VIS_PLUGIN_ABI_V2` (song song hoặc kế nhiệm `V1`), VBC2 (nếu cần opcode cho `dyn`/`stream`/`set`).

---

## 3. Bảng Phân bổ Toàn bộ 16 Mục VS3 & Hạng mục Hoãn *(0 Mục Mồ côi)*

Mọi mục trong danh sách 16 mục VS3 của [`agent/SO-NO.md`](../agent/SO-NO.md) và [`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md) §3 đều được gán đích rõ ràng:

| Mã / Mục | Mô tả ngắn | Đích phát hành | ADR | Phân loại SemVer |
|---|---|---|---|---|
| **`#119`** | `vis.lock` ghi quan hệ phụ thuộc giữa các gói (`GoiKhoa.deps`) | **`v1.1.0`** | `ADR-003` B (`ACCEPTED`) | `1.x` Additive (`LOCK_PHIEN_BAN = 2`) |
| **`#83`** | HTTP/1.1 keep-alive + `Content-Encoding: gzip` + tối ưu TLS | **`v1.2.0`** | `ADR-004` | `1.x` Additive |
| **`#127`** | Landlock `ABI::V5` (`IOCTL_DEV`) đàm phán mềm Linux ≥ 6.10 | **`v1.2.0`** | `ADR-004` | `1.x` Additive |
| **`#43`** | `--sandbox-check`/`--dry` hỗ trợ `--strict-caps` tường minh | **`v1.2.0`** | `ADR-005` | `1.x` Additive |
| **`#120`** | `vis test` / host suite hỗ trợ `--strict-caps` opt-in | **`v1.2.0`** | `ADR-005` | `1.x` Additive |
| **`#114`** | Đối chiếu `source_hash` VBC1 với khoá cache khi nạp `.visc` | **`v1.2.0`** | `ADR-006` | `1.x` Nội bộ (§2) |
| **`#118`** | Yanked, chữ ký cục bộ (`v1.2.0`) → registry mạng đầy đủ (`v2.0.0`) | **`v1.2.0`** / **`v2.0.0`** | `ADR-006` / VS4 | Pha 1 Additive / Pha 2 Major |
| **`#33`** | Audit `--strict-caps` opt-in (`v1.2.0`) → mặc định toàn cục (`v2.0.0`) | **`v1.2.0`** / **`v2.0.0`** | `ADR-005` / VS4 | Pha 1 Additive / Pha 2 Breaking |
| **`#12`** | Async đa luồng thật + GC xử lý chu trình `Rc` | **`v2.0.0` / VS4** | Major ADR | Breaking runtime |
| **`#71`** | Rendezvous `chan(0)` + wait-set | **`v2.0.0` / VS4** | Major ADR | Breaking semantics |
| **`#72`** | Wait-set cho drain tác vụ | **`v2.0.0` / VS4** | Major ADR | Breaking runtime |
| **`#109a`** | Bộ cấp khối mã `next_block()` phủ `07xx` | **`v2.0.0` / VS4** | Major ADR | Nội bộ / Diagnostics v2 |
| **`#116`** | Hệ quả `#109a` ở khối `07xx` | **`v2.0.0` / VS4** | Major ADR | Nội bộ / Diagnostics v2 |
| **`#113`** | Ràng buộc `TEN_THE` tại thời điểm biên dịch | **`v2.0.0` / VS4** | Major ADR | Nội bộ / VBC2 |
| **`#115`** | Bỏ quy ước "điền 0" khi so sánh phiên bản thiếu thành phần | **`v2.0.0` / VS4** | Major ADR | Breaking SemVer parser |
| **`#143`** | `NamePolicy::Strict` đồng nhất toàn bộ tệp nguồn | **`v2.0.0` / VS4** | Major ADR | Breaking module naming |

Các tính năng mở rộng ngoài danh sách 16 mục VS3 (`COMPATIBILITY-v1.md` §3.2):

| Tính năng | Đích phát hành | ADR / Trạng thái |
|---|---|---|
| `#31` `vis.lock` parent-walk an toàn có biên | **`v1.1.0`** | **`DONE`** tại Sóng 80 (`ADR-001`, `ST-391b`) |
| Worker envelope `P2b-4b` (`CpuPure` chunk-local fast path) | **`v1.1.0`** | **`ACCEPTED`** tại `VD-449` (`ADR-002`, Sóng 81–82) |
| `cmd` tự sinh `--help` / `-h` | **`v1.1.0`** | **`ACCEPTED`** tại `VD-449` (`ADR-003` A, Sóng 81) |
| `datetime` / `instant`, `std.crypto`, LSP v2, `vis fmt`/`doc` | **`v1.3.0`** | `ADR-007`..`ADR-009` (`1.x` Additive) |
| `set[T]` tách khỏi `list[T]` | **`v2.0.0` / VS4** | Giữ `set{…} = list[T]` suốt `1.x` (`ADR-003` C, `VD-449`) |
| `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười, `vis.toml`/MVS/`sum.vifast.org`, `Error.span: Span`, `VIS_PLUGIN_ABI_V2` | **`v2.0.0` / VS4** | Major ADR riêng sau dòng `1.3.x` |

---

## 4. Mô hình Vận hành Tự trị, Nhịp Phát hành & Cổng Chất lượng

### 4.1 Chu kỳ chuẩn của một bản Minor `1.x` (4–5 Sóng)

1. **Sóng Thiết kế & Mở nhánh `-dev`**: bump `1.x.0-dev` + re-pin cache `PHIEN_BAN`; soạn ADR đối chiếu mã thật (có đo yên tĩnh `loadavg < 2,0` nếu liên quan hiệu năng) → **Agent 0 phê duyệt ADR**.
2. **Sóng Triển khai Song song (1–2 Sóng, 4 luồng W1..W4 disjoint 100%)**: tối thiểu **3/4 luồng mã/test thật**; mọi lát vượt `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech = 0` khi đụng compiler/runtime/VM/cache).
3. **Sóng Gia cố & Chuẩn bị ADR kế tiếp**: kiểm thử E2E liên phiên bản, đồng bộ `SPEC.md` §12 và `SO-NO.md`, đồng thời soạn sẵn ADR cho bản minor kế tiếp để loại bỏ thời gian chờ giữa các chu kỳ.
4. **Sóng Pre-Freeze 2 Pha (`VD-444` §2)**:
   - **Pha 1**: bump `1.x.0-dev → 1.x.0`, re-pin cache, cập nhật `CHANGELOG`/`README`/`CHEAT-SHEET`/`editors/vscode`, vá script harness nếu có → **merge lên `main` trước**.
   - **Pha 2 (tuần tự sau Pha 1)**: 3-OS full gate lượt 1 (`ps`/`mps`/`psvn`), WASI `400×2`, staging `bin/vis-release` + `SHA256SUMS`, bench yên tĩnh tuần tự (`loadavg < 2,0`), nộp báo cáo `R<n>` + `JOURNAL/tag-v1x0.md` → **DỪNG trình Agent 0 ký cắt tag**.

### 4.2 Phân quyền Tự trị Builder ↔ Agent 0

- **Builder chạy tự trị liên hoàn** qua toàn bộ các sóng thuộc một track minor đã có ADR được A0 phê duyệt (không cần dừng xin phép từng lát).
- **3 điểm dừng bắt buộc trình Agent 0**:
  1. Trước khi viết mã cho bất kỳ mục nào cần ADR chưa được A0 đổi trạng thái sang `ACCEPTED`.
  2. Khi chạm ngưỡng **`HOLD`** (ví dụ `ADR-002` không đạt `≤ 1,8×`) hoặc phát sinh lỗi **P0/P1** vượt phạm vi lát.
  3. Trước khi gắn & đẩy bất kỳ **tag phát hành** nào (`v1.1.0`, `v1.1.1`, `v1.2.0`, …).

### 4.3 Chính sách Bản vá `1.x.z` (Patch Releases)

- Chỉ mở khi có lỗi P0/P1 bảo mật, rò tài nguyên, hoặc hồi quy hành vi `1.x`.
- Giữ 100% hợp đồng §1 (không thêm API, không đổi mã/opcode/lock); chỉ cần 1 sóng 2 Pha gọn (Pha 1 vá + test hồi quy → Pha 2 3-OS + `vis-diff 100k` + báo cáo `R<n>`) → A0 cắt tag `v1.x.z`.

### 4.4 6 Bất biến Vận hành & Ngưỡng Sức khoẻ Vĩnh viễn

| Bất biến / Chỉ số | Nguồn luật | Ngưỡng cứng |
|---|---|---|
| Tách vai `[ST-00]` (docs/quản trị) ↔ `[ST-###]` (mã) | `VD-279` | Tuyệt đối 100% commit |
| Điều độ khung giờ DeepSeek Cao/Thấp điểm (tải nặng 0-LLM vào giờ cao điểm) | `VD-287` | Theo `AGENTS.md` §5 |
| Vòng đời nhánh/worktree & chống phình test binary | `VD-288`, `VD-290` | ≤ 8 worktree, dọn 24h, **R8 ≤ 40** (`vis-cli/tests ≤ 15`), đĩa > 10 GB |
| Cấm VS3-HOLD lặp, cấm rustdoc tay, cấm đuổi hash `HEAD` | `VD-419` §2 | ≥ 3/4 luồng giá trị thật mỗi sóng; 23/23 crate rustdoc khoá ở `bin/vis-dev` |
| Cấm chạy bench song song gate/fuzz | `VD-439` Q4 | Bench/profile luôn chạy tuần tự khi `loadavg < 2,0`, 0 ca hồi quy > +2,0% |
| Luật 2 Pha Pre-Freeze & Chất lượng mã lõi | `VD-444` §2, R1..R10 | **0 `unsafe`**, **5 tầng DAG / 0 cạnh cấm**, `vis-diff 100k lech = 0`, `R1 ≤ 1.500` (mềm < 1.000), `BLOCK_COUNT = 31` (chỉ tăng có chủ đích) |
