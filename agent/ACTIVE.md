<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-466` · **Sóng 94 Pha 1 `visup` `DONE` 3/3**, mở **Hành lang Tự trị Sóng 95 `ST-403d` + Pha 2 `ST-404a..c`** trên **`track/v1.4`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Bốn Nhánh Cách ly An toàn (`VD-457` → `VD-466`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba` / `H_code 1.1.0 = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA (`VD-446`); workspace `main`: **`1.1.0`**. Đợt 2A (`ps` + `psvn`) PASS 9/9. Đợi `mps` rảnh → Đợt 2B → A0 cắt tag **`v1.1.0`**.
- **Trục B — `track/v1.2` (HOÀN TẤT 100% & ĐÓNG BĂNG tại `0f920703`)**:
  - **Sóng 84–87 `DONE` 100%**: `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` (`0/202/9/3/1 = 215`). Chờ ghép sau tag `v1.1.0`.
- **Trục C — `track/v1.3` (HOÀN TẤT 100% & ĐÓNG BĂNG tại `2602cfb5`)**:
  - **Sóng 89–92 `DONE` 100%**: `ADR-007`/`008`/`009`/`010`, `API-STD` 176, `SPEC.md`, `MIGRATION-v1-to-v13.md`, `psvn` Windows `gate --fast` exit `0`. Chờ ghép sau tag `v1.2.0`.
- **Trục D — `track/v1.4` (HÀNH LANG TỰ TRỊ SÓNG 95 · `ADR-011` `visup` Gia cố + Pha 2 — CẤM chạm `main`, `track/v1.2`, `track/v1.3`)**:
  - **Sóng 94 Pha 1 (`ST-403a..c`) = `DONE` 3/3**: `crates/vis-up` Tầng 4 DAG (`24 crate / 5 tầng`), `13/13` `visup_it` xanh cả `ps` + `psvn`, `vis-targets --wasm` PASS `windows-msvc` + `wasm32-unknown-unknown`, `R8 = 40/40`, 0 `unsafe`, 0 crate ngoài mới.
  - **Sóng 95 (`ST-403d` + `ST-404a..c`)**: vá 6 điểm kiểm toán `A1..A6` + Pha 2 (`bin/vis-release` `.tar.gz`/`.zip` + `channel-<name>.json`, giải nén an toàn `flate2` `rust_backend`, Ed25519 `visup-sig1` + HTTP/HTTPS qua feature `net-sig` fail-closed, `update`/`self update`/`self uninstall`/`cache clean`).
- **Kiến trúc & Chất lượng**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40** (`vis-cli/tests` 8/15, `vis-up` 1 aggregator `visup_it.rs`), `BLOCK_COUNT = 31`, đĩa `ps` 16 GB trống, báo cáo mới nhất **`R43`** (QUEUE: **718 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-466`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** phá vỡ `API-STD` (176), `API-CODES` (56), `API-VBC1`, `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8).
4. **Cách ly 4 nhánh tuyệt đối**: `main` (`176926ba`), `track/v1.2` (`0f920703`), `track/v1.3` (`2602cfb5`) đều **ĐÓNG BĂNG**; mọi mã Sóng 95 **CHỈ đẩy lên `origin/track/v1.4`**.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); giữ đĩa `ps` ≥ 12 GB (`AGENTS.md` §6).
6. **CẤM tự cắt `git tag`** (chỉ A0 cắt tag phát hành).

## 3. Hành lang Tự trị Đang Mở — Sóng 95 (`ST-403d` + `ST-404a..c`, `ADR-011` Pha 2) trên `track/v1.4`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.4`** *(tự trị 1/4)* | **W0 · `ST-403d`** *(`READY`)* | `crates/vis-up/src/{store,settings,sha,resolve,proxy,cli}.rs`, `visup_it/*.rs` | Vá 6 điểm kiểm toán Sóng 94 `A1..A6` (swap `--force` có rollback `.old`, Unix-first `rename`, `SHA256SUMS` phủ `vis` + chặn `:`, cắt inline `#`, chống đệ quy `chay_vis`, dùng chung `giai_kenh`) + test hồi quy. Xem [`JOURNAL/huong-dan-hanh-lang-v14-visup-pha2.md`](JOURNAL/huong-dan-hanh-lang-v14-visup-pha2.md) §1. |
| **`track/v1.4`** *(tự trị 2/4)* | **W1 · `ST-404a`** *(`READY`)* | `bin/vis-release`, `test/release/run.sh` | Bổ sung cờ opt-in `--pack-dir` (`.tar.gz`/`.zip` tái lập SHA-256) & `--channel <name>` (`channel-<name>.json` schema `visup-channel1`), giữ 100% tương thích ngược. Xem §2. |
| **`track/v1.4`** *(tự trị 3/4)* | **W2 · `ST-404b`** *(`READY`)* | `crates/vis-up/{Cargo.toml,src/{archive,sig,net,store,cli}.rs}` | Giải nén an toàn `.tar.gz`/`.zip` (`flate2` `rust_backend`, chống zip-slip/symlink), Ed25519 `visup-sig1` đa khoá & tải HTTP/HTTPS (feature `net-sig` `default = []` fail-closed giữ `vis-targets` 24/24 xanh, 0 crate ngoài mới). Xem §3. |
| **`track/v1.4`** *(tự trị 4/4)* | **W3 · `ST-404c`** *(`READY`)* | `crates/vis-up/src/{self_cmd,cli}.rs`, `visup_it/{visup_it.rs,net_update.rs}` | `visup update`, `self update` (`.old` Windows), `self uninstall --yes`, `cache clean` + ≥ 8 ca mock HTTP/Ed25519 (R8 = `40/40`) + PASS `ps` (default + `--features net-sig` + `gate --fast` + `vis-targets --wasm`) & `psvn` Windows exit `0`. Xem §4–5. |
| **`track/v1.4`** *(sau Sóng 95)* | **Sóng 96 · `ST-405a..c`** *(`READY`)* | `install.{sh,ps1}`, `editors/vscode`, `docs/VISUP.md` | Pha 3: trình cài đặt 1 dòng, tích hợp VS Code `vis lsp`, thành phần `components`, tài liệu `docs/VISUP.md`. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `R44`, `tag-v110.md` | Đợi `mps` rảnh chạy Đợt 2B → cắt tag `v1.1.0` rồi ghép tuần tự `v1.2` → `v1.3` → `v1.4`. |

## 4. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (`rustdoc -D warnings`); với `vis-up` kiểm thêm `cargo test -p vis-up --features net-sig` & `./bin/vis-targets --wasm`.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500, R5 (`SO-NO = 0/202/9/3/1`), R7 (log ≤ 50 KB trong repo), **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10, `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa ≥ 12 GB.
