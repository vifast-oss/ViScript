<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-467` · **Sóng 94 `ST-403a..d` `DONE` 4/4**, mở **Hành lang Tự trị Sóng 96 `ST-404d` + Pha 3 `ST-405a..c`** khép trọn **Track `v1.4.0`** trên **`track/v1.4`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Bốn Nhánh Cách ly An toàn (`VD-457` → `VD-467`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba` / `H_code 1.1.0 = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA; workspace `main`: **`1.1.0`**. Đợt 2A (`ps` + `psvn`) PASS 9/9. Đợi `mps` rảnh → Đợt 2B → A0 cắt tag **`v1.1.0`**.
- **Trục B — `track/v1.2` (HOÀN TẤT 100% & ĐÓNG BĂNG tại `0f920703`)**: `ADR-004`/`005`/`006`, `SPEC.md`, `SO-NO.md` (`202/9`).
- **Trục C — `track/v1.3` (HOÀN TẤT 100% & ĐÓNG BĂNG tại `2602cfb5`)**: `ADR-007`/`008`/`009`/`010`, `API-STD` 176, `SPEC.md`, `MIGRATION-v1-to-v13.md`.
- **Trục D — `track/v1.4` (HÀNH LANG TỰ TRỊ SÓNG 96 · KHÉP TRỌN TRACK `v1.4.0` `visup` — CẤM chạm `main`, `track/v1.2`, `track/v1.3`)**:
  - **Sóng 94 (`ST-403a..d`) = `DONE` 4/4** (`crates/vis-up`, `24 crate / 5 tầng`, `R8 = 40/40`, 0 `unsafe`).
  - **Sóng 95 (`ST-404a..c`)**: xanh `26/26` cả default + `net-sig` trên `ps` & `psvn`; kiểm toán bảo mật A0 phát hiện 7 điểm `S1..S7` ⇒ gom vào Commit 1 **`ST-404d`**.
  - **Sóng 96 (`ST-404d` + `ST-405a..c`)**: vá trọn `S1..S7` + `install.sh`/`install.ps1` + VS Code `visup` shim + `visup component` + `docs/VISUP.md` → sau đó A0 đồng bộ `SPEC.md` đóng băng Track `v1.4.0`.
- **Kiến trúc & Chất lượng**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, đĩa `ps` 15 GB trống, báo cáo mới nhất **`R43`** (QUEUE: **719 hàng**).

## 2. Hành lang Tự trị Đang Mở — Sóng 96 (`ST-404d` + `ST-405a..c`, `ADR-011`) trên `track/v1.4`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.4`** *(tự trị 1/4)* | **W0 · `ST-404d`** *(`READY`)* | `crates/vis-up/src/{archive,net,self_cmd}.rs`, `bin/vis-release`, `test/release/run.sh`, `visup_it/net_update.rs` | Vá trọn 7 lỗi bảo mật & liên thông `S1..S7` (zip-bomb bounded deflate, path traversal `t.archive`, `--from-file`+`--key` & `self uninstall` an toàn, `SHA256SUMS` `bin/vis` trong `bin/vis-release`, PAX cap, redirect downgrade/CRLF/JSON depth, cache reuse) + test liên thông thật. Xem [`JOURNAL/huong-dan-hanh-lang-v14-visup-pha3.md`](JOURNAL/huong-dan-hanh-lang-v14-visup-pha3.md) §1. |
| **`track/v1.4`** *(tự trị 2/4)* | **W1 · `ST-405a`** *(`READY`)* | `install.sh`, `install.ps1`, `test/visup/install_test.sh` | Trình cài đặt 1 dòng Linux/macOS/Windows (`--dry-run`, `--no-modify-path`, `--from-dir`, kiểm SHA-256) + test ngoại tuyến không đụng `$HOME`. Xem §2. |
| **`track/v1.4`** *(tự trị 3/4)* | **W2 · `ST-405b`** *(`READY`)* | `editors/vscode/extension.js`, `bin/vis-vscode-check` | Tích hợp VS Code ưu tiên shim `visup` theo workspace (`resolveVisCommand`) + fallback `PATH`; `vis-vscode-check` & `vis-vscode-pack --verify` PASS. Xem §3. |
| **`track/v1.4`** *(tự trị 4/4)* | **W3 · `ST-405c`** *(`READY`)* | `crates/vis-up/src/{components,cli,lib}.rs`, `docs/VISUP.md`, `docs/README.md`, `visup_it/net_update.rs` | `visup component list|add|remove`, `docs/VISUP.md` (0 ` ```vis `, `BLOCK_COUNT = 31`), E2E trọn chuỗi (R8 = `40/40`) + PASS `ps` (default + `net-sig` + `vis-targets --wasm`) & `psvn` Windows exit `0`. Xem §4–5. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `R44`, `tag-v110.md` | Đợi `mps` rảnh chạy Đợt 2B → cắt tag `v1.1.0` rồi ghép tuần tự `v1.2` → `v1.3` → `v1.4`. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly 4 nhánh**: `main` (`176926ba`), `track/v1.2` (`0f920703`), `track/v1.3` (`2602cfb5`) **ĐÓNG BĂNG**; chỉ push lên `origin/track/v1.4`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, đĩa `ps` ≥ 12 GB, **CẤM tự cắt `git tag`**.
