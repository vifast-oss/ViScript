<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R44 — Báo cáo Sóng 98 / bản vá đồng bộ `v1.4.1` (VD-472, ST-407a..d)

## 1. Phạm vi
- Runbook: `agent/JOURNAL/huong-dan-song98-v141-hau-kiem-vd471.md` (VD-472).
- Nhánh: `main` (`origin/main`).
- H_code (đóng băng trước Pha 2): `d5dfd6af8d8ea67fd581a418f8d0b243ed26d5df`.
- Mục tiêu: khép `F1..F4` (đồng bộ phiên bản/cache/packaging 1.4.1, gia cố D1 install scripts, đồng bộ tài liệu phát hành 1.1.0–1.4.1, dọn nhánh track đã merge, nộp R44 + tag-v141).

## 2. Commit (Pha 1 + Pha 2)
| ST | Commit | Nội dung |
|---|---|---|
| ST-407a | `dcb5f0bf6d3c734a31820c5c293d93341f6a7f60` | Bump workspace `1.1.0 -> 1.4.1`, đồng bộ 2 Cargo.lock, `editors/vscode/package.json`, re-pin `cache::PHIEN_BAN` (+`v141-2026-12-06`, `assert_ne!` khoá `1.1.0`), cập nhật `st289_version.rs`/`version_workspace.rs`. |
| ST-407b | `0c1c29cf94e3346fced3b0e73059be7fd774c5c4` | Gia cố D1 (VD-470): lọc `VER` `[0-9A-Za-z._-]` (cấm `/` `\` `..`), tải tạm cố định `visup.dl`/`visup.dl.exe`, thay thế nguyên tử `mv -f` Unix; +ca hồi quy `test/visup/install_test.sh`. |
| ST-407c | `d5dfd6af8d8ea67fd581a418f8d0b243ed26d5df` | Đồng bộ `CHANGELOG.md` (v1.1.0–v1.4.1), `README.md` (24 crate, 1.4.1, visup), `CHEAT-SHEET-ViScript.md`, `editors/vscode/README.md`; giữ `BLOCK_COUNT=31`. |
| ST-407d | (commit này) | Nộp `R44-viscript.{md,json,.json.license}` + `agent/JOURNAL/tag-v141.md`; dọn `origin/track/v1.2,v1.3,v1.4`. |

## 3. Kết quả cổng / bằng chứng

### ps (Linux) — PASS
- `./vis-dev gate --fast`: EXIT=0 (`/home/ps/vislogs/st407-ps-gate-fast-d5dfd6af.log`).
- `cargo test -p vis-up --features net-sig` 3/3: PASS (`/home/ps/vislogs/st407-ps-net-sig-3x.log`).
- `cargo clippy --workspace --all-targets -- -D warnings` + `-p vis-up --features net-sig`: PASS (`/home/ps/vislogs/st407-ps-clippy.log`).
- `bash test/visup/install_test.sh`: PASS (gồm D1 `../../evil`, `1.4.1/bad`, reinstall nguyên tử, static ps1).
- `./test/release/run.sh`: PASS (`/home/ps/vislogs/st407-ps-release-run.log`).
- `./bin/vis-vscode-check && ./bin/vis-vscode-pack --out /tmp/vis-141.vsix --verify`: PASS (`viscript v1.4.1`).
- Staging thật `./bin/vis-release --out-dir /tmp/vis-rel-141 --pack-dir /tmp/vis-pack-141 --channel stable`: PASS; `/tmp/vis-rel-141/vis --version` = `vis 1.4.1`; `channel-stable.json` = `visup-channel1/stable/1.4.1`; `SHA256SUMS` out-dir verify OK (`/home/ps/vislogs/st407-ps-vis-release-stage.log`).
- `./bin/vis-targets --wasm`: EXIT=0; 24 crate ×2; WASI sem `390/390` pass, fail=0; conformance `400 ca x 2 engine`, 0 hỏng (`/home/ps/vislogs/st407-ps-targets-wasm-d5dfd6af.log`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: `lech=0` (`/home/ps/vislogs/st407-ps-vis-diff-100k.log`).
- `./test/csv-join-smoke.sh`: `22/22` PASS (`/home/ps/vislogs/st407-ps-csv-join.log`).

### psvn (Windows) — BLOCKED MỘT PHẦN (môi trường)
- Sync `origin/main` H_code `d5dfd6af`: PASS (`/c/Users/ps/viscript-moi`).
- `vis-dev gate --fast` lần 1: FAIL (flake) — `http::http148_timeout_mot_deadline_qua_moi_hop_redirect` 1.304s > ~700ms (`/home/ps/vislogs/st407-psvn-gate-firstfail.log`).
- `vis-dev gate --fast` rerun: FAIL (cùng flake) — 1.249s > ~700ms (`/home/ps/vislogs/st407-psvn-gate.log`).
- Kiểm tra đơn lẻ + bước tiếp theo (net-sig/PowerShell `install.ps1` thực chiến): BLOCKED do psvn hết đĩa (`rustc-LLVM IO failure ... no space on device`, `os error 112`).

### mps (macOS) — CHỜ (máy bận)
- Probe: `Darwin`, load average `4.99 7.45 6.73`, up 47 days. Không chạy gate --fast theo runbook (cho phép nộp ps+psvn khi mps bận).

## 4. Dọn nhánh
- Đã xác nhận ancestor và xóa: `origin/track/v1.2`, `origin/track/v1.3`, `origin/track/v1.4`.
- Giữ nguyên: `origin/plan/st309-qa` @ `623f3ba5`.

## 5. Trạng thái / rủi ro
- Pha 1 ST-407a..c: DONE, đã push `origin/main`.
- Pha 2 ST-407d: hoàn tất phần ps + dọn nhánh + R44/tag-v141; psvn bị chặn bởi đĩa đầy sau khi gặp flake timeout test `http148_timeout_mot_deadline_qua_moi_hop_redirect`; mps bận.
- Bất biến giữ nguyên: 0 đổi hợp đồng 1.x §1; 0 dep Cargo mới; 0 `unsafe`; R8 40/40; BLOCK_COUNT 31.

## Khuyến nghị A0
- Chờ psvn có đĩa trống, rerun `gate --fast` + `cargo test -p vis-up --features net-sig` + PowerShell `install.ps1` thực chiến trên H_code 1.4.1 (hoặc commit ST-407d).
- Chờ mps rảnh chạy `gate --fast`.
- Sau khi đủ bằng chứng 3-OS, A0 ký GO Q1–Q6 và cắt tag annotated `v1.4.1`.

## 6. Checklist chốt R44 (Sóng 98 / v1.4.1)

- [x] ST-407a: bump workspace `1.4.1` + 2 Cargo.lock + cache re-pin + version tests; `vis --version`/`visup --version` = `1.4.1`.
- [x] ST-407b: D1 install.sh/install.ps1 (lọc VER, tạm cố định, `mv -f` nguyên tử) + hồi quy `test/visup/install_test.sh` PASS.
- [x] ST-407c: đồng bộ CHANGELOG/README/CHEAT-SHEET/editors/vscode/README; `BLOCK_COUNT=31`; `vis-dev rules` + `doc-examples` + `vis-vscode-check` PASS.
- [x] Pha 1 push `origin/main` (H_code `d5dfd6af`).
- [x] ps: gate --fast, net-sig 3×, clippy, install_test, release/run, vscode-pack, staging vis-release 1.4.1, vis-targets --wasm, vis-diff 100k lech=0, csv-join-smoke 22/22.
- [ ] psvn: gate --fast exit 0 sạch (2 lần fail cùng flake http148 timeout; rerun bị chặn đĩa đầy os error 112) + net-sig + PowerShell install.ps1 thực chiến.
- [ ] mps: gate --fast (máy bận, load 4.99/7.45/6.73).
- [x] Dọn `origin/track/v1.2,v1.3,v1.4`; giữ `origin/plan/st309-qa@623f3ba5`.
- [x] `python3 test/report/check_report.py --n 44` và `--all` PASS.
- [ ] A0 ký GO Q1–Q6 và cắt tag annotated `v1.4.1` (KHÔNG tự cắt).
