<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R63 — Báo cáo ViScript (Sóng 129 · bump `v0.2.0`)

- **Round:** R63
- **HEAD:** `d2f92103`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-443a..b` trên `plan/release-v020` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 129 đóng mốc **`v0.2.0`**: workspace + `vis-host-wasm` + VS Code + `Cargo.lock`
(24 crate) lên `0.2.0`; nhãn cache `0.2.0+v020-2026-12-09` và ghim lại khoá cache
(`42f748a5…`) để cache `0.1.x` tự vô hiệu. `CHANGELOG.md` ghi mốc thư viện thực dụng
`API-STD 176 → 258`; `SPEC`/`COMPATIBILITY`/`README`/`VISUP`/`CHEAT-SHEET`/thiết kế
đồng bộ `v0.2.0`. Chưa tag/Release — việc đó ở Sóng 130.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; `vis --version` = `vis 0.2.0`,
`visup --version` = `visup 0.2.0`.

## 3. Thay đổi

- **Phiên bản**: `Cargo.toml` (workspace) + `vis-host-wasm/Cargo.toml` + 24 crate trong
  `Cargo.lock` + `editors/vscode/package.json`/`README.md` → `0.2.0`.
- **Cache**: `PHIEN_BAN = concat!(CARGO_PKG_VERSION, "+v020-2026-12-09")`; test
  `khoa_cache_ghim` ghim `42f748a5908ae8a16036916ed114acd5776b9de63cda0eabf22e29f2e61bd77c`
  và `assert_ne` khoá `v0.1.1` (`e8937de8…`).
- **Tài liệu**: `CHANGELOG.md` mục `v0.2.0` (11 nhóm API mới, 176 → 258 hàm);
  `docs/SPEC.md` §8.3 + §12 + §6.4; `docs/COMPATIBILITY.md` §1/§3.1; `README.md`;
  `docs/VISUP.md`; `CHEAT-SHEET-ViScript.md`; `docs/ViScript-thiet-ke.md`.
- **Test phiên bản**: `st289_version` (`0.2.0`), `version_workspace` (`0.2.0`),
  `lat257_b_compat` (`v020-2026-12-09`), `vis-vscode-check` (`viscript v0.2.0`).

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps` và `psvn`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS** (`REMOTE_EXIT=0`).

## 5. Ghi chú

- Lượt cổng đầu đỏ vì `/home` hết đĩa (target ~19 GB + build sóng trước); đã dọn
  `target/debug/incremental`, `target/wasm32-unknown-unknown`, build cũ > 30 phút
  (còn ~20 GB) rồi chạy lại.
- Lượt `psvn` đầu đỏ `v13_e2e::vscode_pack_tai_lap_sha256` vì thiếu commit
  `editors/vscode/package.json` + `vis-host-wasm/Cargo.lock`; đã bổ sung ở `0497cbd0`
  và rerun PASS.
- `visup` binary tại `target/debug` cũ (`0.1.1`) chỉ là artifact stale; rebuild
  `cargo build -p vis-up --bin visup` cho `visup 0.2.0`.

## 6. Việc tiếp theo

- **Sóng 130 (`plan/release-v020`)**: tag annotated `v0.2.0`, build 9 asset
  (Linux/Windows `vis` + `visup`, VSIX, `install.sh`, `install.ps1`,
  `channel-stable.json`, `SHA256SUMS`), GitHub Release draft → upload → publish,
  E2E cài thật trên `ps` và `psvn`.
- Sau release: Chặng 2 (`std.bytes`, `std.toml`, helper `std.json`) hướng `v0.3.0`.
