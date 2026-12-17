<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R188: Sóng 0.9-C — Pre-Freeze & phát hành `v0.9.0` (đóng băng bề mặt tiền-1.0)

- **Round:** R188 (nối R187)
- **Mốc mã `H_code`:** `4e577ff7` (`[ST-1246]` bump `0.9.0` + nhãn cache + test phiên bản)
- **Ngày:** 2026-12-18
- **Trạng thái:** `0.9-C` DONE; `v0.9.0` phát hành (tag annotated local `v0.9.0`, không push);
  `0.9-0` → `0.9-A` → `0.9-B` → `0.9-C` đóng, `blocked: []`.

## 1. Phạm vi 0.9-C

- **Phiên bản & cache:** bump workspace/wasm/VS Code/web `0.8.0` → `0.9.0`; `crates/vis-loader`
  `PHIEN_BAN = 0.9.0+v090-2026-12-18-0.9-arch-freeze-msgid-catalog-error-model`; khoá cache mới ghim
  `c54a53a44a54b323ab3c61427f08922ef922d20cbbc63270761009123e655cad`, giữ `assert_ne` khoá `0.8.0`
  (`d11ebfe4…`) để cache cũ tự vô hiệu.
- **Tài liệu nâng cấp & phát hành:** viết tay `docs/nang-cap-0.8-len-0.9.md` (không `vis migrate`);
  cập nhật `CHANGELOG.md`, `docs/COMPATIBILITY.md` (bất biến + §4.2 thay đổi hành vi đáng chú ý),
  `docs/README.md` + `docs/{en,ja,zh,ko}/README.md`, `docs/{getting-started,tour,cli,stdlib-overview}`
  5 ngữ, `README*.md` (banner/tải/phiên bản/liên kết), web static `index.html` +
  `guide/reference.html` 5 ngữ, `docs/SPEC.md` mốc hiện hành `v0.9.0`.
- **Đóng băng:** `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2` (55 thẻ),
  `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `size_of::<Value>() == 32`, mã thoát CLI; không thay đổi
  phá vỡ API/format so với `v0.8.0`; không `vis migrate`.

## 2. Bằng chứng cổng Pre-Freeze (local)

- `./vis-dev gate --fast`: **PASS** (`/home/ps/vislogs/gate-v090-final.log`) — gồm fmt, clippy
  workspace `-D warnings`, rustdoc, luật R1..R11, DAG 5 tầng, fixtures âm, L0 test, doc-examples,
  doc-python, readme-examples, `vis-docs-check`/`vis-state-check`, report-check, web-sync (reference
  461/461), web-lessons 145/145.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** seed `3523158054`
  (`/home/ps/vislogs/visdiff-v090-final.log`).
- `cargo clippy --workspace --all-targets -- -D warnings`: Linux **PASS**
  (`/home/ps/vislogs/clippy-v090-final.log`); cross-target clippy `vis-runtime`
  (`--no-default-features --lib`) macOS arm64 + Windows msvc **PASS**
  (`/home/ps/vislogs/clippy-v090-mac-final.log`, `clippy-v090-win-final.log`; allow một lint nền
  `permissions_set_readonly_false` của `vis-core`; full cross-clippy bị chặn bởi thiếu C toolchain
  `lib.exe`/`cc -arch`, không phải lỗi mã ViScript).
- `bin/vis-targets`: **PASS** cả hai cấu hình core/sqlite (47+47 ô; `/home/ps/vislogs/targets-v090-final.log`).
- WASI: `bin/vis-wasm-suite --build --runtime node` **30/30**
  (`/home/ps/vislogs/wasi-suite-v090-final.log`); `bin/vis-wasm-sem --runtime node` **390/390,
  coverage 100%** (`/home/ps/vislogs/wasi-sem-v090-final.log`).
- `bin/vis-vscode-check`: **OK** (`viscript v0.9.0`). `bin/vis-vscode-pack --verify`: **BLOCKED-ENV**
  do thiếu `editors/vscode/node_modules/vscode-languageclient` (cần `npm install`, không có mạng
  đóng gói trong phiên này) — không phải lỗi mã extension; chưa có tệp `.vsix` mới.
- `bin/vis-web-build --apply`: **PASS** (`/home/ps/vislogs/web-build-apply-v090.log`, sha256
  `6d9bda07…`): `vis-host-wasm` 0.9.0, wasm `59efba1e…` 6.773.608 B, gzip-9 2.012.550 B ≤ 2 MiB,
  examples 29, 5 ngữ × 108 khóa, node --check + SHA256SUMS ok.
- `bin/vis-state-check`, `bin/vis-docs-check`, `test/report/check_report.py --all`,
  `test/web-sync-check.py`: **OK**.
- **Soak:** `bin/vis-soak --log /home/ps/vislogs/soak-v090-final.log` **10/10 vòng OK**, exit 0,
  865 s, load sau 2.08; log sha256 `c9277efb…`.
- **Fuzz:** `vis-parse-fuzz --seconds 300 --seed 20261218`: **37.878.558 ca / 855.754.962 token /
  0 vi phạm** (`/home/ps/vislogs/fuzz-v090-parse.log`, sha256 `7b35d963…`); `vis-lex-fuzz
  --seconds 60 --seed 20261218`: **6.082.304 ca / 109.505.453 token**, phủ kind 25/25, 0 hỏng
  (`/home/ps/vislogs/fuzz-v090-lex.log`, sha256 `1f02ac71…`).
- **Giới hạn môi trường:** không push repo/tag nên `mps`/`psvn` chưa đồng bộ `H_code`; 3-OS native
  gates/soak remote không chạy trong phiên này (bằng chứng thay thế: `vis-targets` core/sqlite 47+47
  ô + cross-target clippy `vis-runtime` macOS/Windows + WASI runtime 390/390 + 30/30). Ghi trung thực
  để vòng sau chạy 3-OS native khi được phép push/đồng bộ.

## 3. Tag & trạng thái phát hành

- Tag annotated **`v0.9.0`** tạo local trên commit phát hành; **không retag**
  `v0.1.0..v0.8.0`, không push. `vis --version` = `vis 0.9.0`; `visup --version` = `visup 0.9.0`.
- `CHANGELOG.md` mục đầu `v0.9.0 — 2026-12-18`; `docs/COMPATIBILITY.md` hiện hành `v0.9.0`
  (`VD-929`); `docs/nang-cap-0.8-len-0.9.md` là hướng dẫn nâng cấp duy nhất (sửa tay).

## 4. Thay đổi hành vi thấy được

Không đổi `API-STD`, `API-CODES`, `VBC1`, ABI, `vis.lock`, `Value` so với `v0.8.0`; chỉ bump phiên
bản `0.9.0` và nhãn cache `PHIEN_BAN` (cache 0.8.0 tự vô hiệu). Tài liệu nâng cấp mới
`docs/nang-cap-0.8-len-0.9.md` ghi rõ các thay đổi hành vi nhỏ đã land ở 0.9-B (error model stdlib,
tag `proc.spawn`, `vis doc --std --lang`, `vis completion powershell`); web/README/COMPAT/CHANGELOG
đồng bộ 5 ngữ `v0.9.0`.

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo ngoài mới, `Value 32B`, `VBC1 VERSION = 2`, `API-STD 461/29`,
`API-CODES 59`, `R8 37/40`, max `src/` 848 (`crates/vis-host-native/src/async_net/mod.rs`),
`1644` hàng QUEUE (`ST-1245` cuối cùng DONE). Sổ đã cập nhật: `ACTIVE.md`, `STATE.md`, `ROADMAP.md`,
`CHANGELOG.md`, `docs/COMPATIBILITY.md`, `docs/nang-cap-0.8-len-0.9.md`,
`agent/JOURNAL/2026-12-18-v0.9.0-release.md`, báo cáo `R188-viscript.{md,json}`.

## 6. Bước kế

Phân tích/thi công `0.10.0` tiến tới `1.0.0` nếu còn thời gian; không mở lại phá vỡ hợp đồng đã
đóng băng nếu chưa có `VD`; chạy 3-OS native gates/soak khi được phép push/đồng bộ `mps`/`psvn`.
