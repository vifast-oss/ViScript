<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hồ sơ tiền đóng băng tag `v1.4.1` (ST-407d / VD-472 / Sóng 98)

- **Mốc mã (H_code 1.4.1, đóng băng trước Pha 2):** `d5dfd6af8d8ea67fd581a418f8d0b243ed26d5df`
- **Nhánh:** `main` (origin/main)
- **Chuỗi commit Pha 1:** `dcb5f0bf` (ST-407a), `0c1c29cf` (ST-407b), `d5dfd6af` (ST-407c)
- **Commit báo cáo (Pha 2):** xem commit `[ST-407d]` chứa tệp này
- **Phạm vi:** bản vá đồng bộ phiên bản/cache/packaging `1.4.1` + gia cố `D1` install scripts + tài liệu + kiểm chứng 3-OS (theo runbook `agent/JOURNAL/huong-dan-song98-v141-hau-kiem-vd471.md`)
- **Bất biến:** 0 đổi hợp đồng `1.x` §1; `API-STD=176`, `API-CODES=56`, `VBC1 53+2`, `VIS_PLUGIN_ABI_V1=1`, `LOCK_PHIEN_BAN=2`; 0 dep Cargo mới; 0 `unsafe`; 24 crate/5 tầng; R8 `40/40`; `BLOCK_COUNT=31`.

## Bảng bằng chứng

| Hạng mục | Kết quả | Bằng chứng |
|---|---|---|
| `ps` git H_code | PASS | `d5dfd6af` (`main`, đã push origin/main) |
| `ps` `./vis-dev gate --fast` | PASS (exit 0) | `/home/ps/vislogs/st407-ps-gate-fast-d5dfd6af.log` (+`.sha256`) |
| `ps` `cargo test -p vis-up --features net-sig` 3× | PASS 3/3 | `/home/ps/vislogs/st407-ps-net-sig-3x.log` (+`.sha256`) |
| `ps` `cargo clippy --workspace --all-targets -D warnings` + `-p vis-up --features net-sig` | PASS (exit 0) | `/home/ps/vislogs/st407-ps-clippy.log` (+`.sha256`) |
| `ps` `bash test/visup/install_test.sh` | PASS | bao gồm ca D1 `../../evil`, `1.4.1/bad`, reinstall nguyên tử, static ps1 |
| `ps` `./test/release/run.sh` | PASS | `/home/ps/vislogs/st407-ps-release-run.log` (+`.sha256`) |
| `ps` `vis-vscode-check` + `vis-vscode-pack --verify` | PASS (`viscript v1.4.1`) | `/tmp/vis-141.vsix` (đã xoá sau verify) |
| `ps` staging `vis-release --out-dir ... --pack-dir ... --channel stable` | PASS | `vis 1.4.1`; `channel-stable.json` `format=visup-channel1 channel=stable version=1.4.1`; `SHA256SUMS` out-dir verify OK (log `/home/ps/vislogs/st407-ps-vis-release-stage.log`; lệnh pack-dir `sha256sum -c` không áp dụng vì pack-dir không chứa SHA256SUMS) |
| `ps` `vis-targets --wasm` | PASS (exit 0) | 24 crate ×2; WASI sem `390/390` pass, fail=0; conformance `400 ca x 2 engine`, 0 hỏng (`/home/ps/vislogs/st407-ps-targets-wasm-d5dfd6af.log`) |
| `ps` `VIS_DIFF_N=100000 ./bin/vis-diff` | PASS (`lech=0`) | `/home/ps/vislogs/st407-ps-vis-diff-100k.log` (+`.sha256`) |
| `ps` `./test/csv-join-smoke.sh` | PASS (`22/22`) | `/home/ps/vislogs/st407-ps-csv-join.log` (+`.sha256`) |
| `psvn` sync `H_code 1.4.1` | PASS | `/c/Users/ps/viscript-moi` tại `d5dfd6af` |
| `psvn` `gate --fast` lần 1 | FAIL (flake) | `http148_timeout_mot_deadline_qua_moi_hop_redirect` 1.304s>700ms (`/home/ps/vislogs/st407-psvn-gate-firstfail.log`) |
| `psvn` `gate --fast` rerun | FAIL (cùng flake) | cùng test 1.249s>700ms (`/home/ps/vislogs/st407-psvn-gate.log`) |
| `psvn` kiểm tra lại đơn lẻ | BLOCKED môi trường | `rustc-LLVM` / `os error 112` (no space on device) trên psvn; chưa chạy được net-sig/PowerShell install.ps1 thực chiến |
| `mps` `gate --fast` | CHỜ (máy bận) | `Darwin`, load `4.99/7.45/6.73`, up 47d; không chạy theo runbook ("nếu bận ghi rõ chờ, không chặn nộp ps+psvn") |
| Dọn nhánh origin | XONG | đã xoá `origin/track/v1.2`, `origin/track/v1.3`, `origin/track/v1.4` (đều là tổ tiên origin/main); giữ `origin/plan/st309-qa@623f3ba5` |
| `check_report.py --n 44` / `--all` | PASS | 42 báo cáo, 726 hàng QUEUE phủ đủ |

## Lệnh tái kiểm (đề xuất cho A0/đợt sau)

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd /home/ps/ViScript
./vis-dev gate --fast
for i in 1 2 3; do cargo test -p vis-up --features net-sig || exit 1; done
VIS_DIFF_N=100000 ./bin/vis-diff
./test/csv-join-smoke.sh
python3 test/report/check_report.py --n 44
python3 test/report/check_report.py --all
```

## Phiếu ký GO Q1–Q6 (Agent 0 — Kiểm toán `VD-473`, 2026-12-06)

- Q1 (Hợp đồng 1.x §1 không đổi): **[x] GO**  [ ] NO-GO  — ghi chú: `API-STD=176`, `API-CODES=56`, `VBC1 53+2`, `VIS_PLUGIN_ABI_V1=1`, `LOCK_PHIEN_BAN=2`, 0 dep mới, 0 `unsafe`, R8 `40/40`, `BLOCK_COUNT=31`.
- Q2 (Phiên bản/cache/packaging 1.4.1 đồng bộ): **[x] GO**  [ ] NO-GO  — ghi chú: `ST-407a` (`dcb5f0bf`) sạch 100% (0 sót `1.1.0` ở 2 `Cargo.lock`, `cache::PHIEN_BAN` re-pin `c6081cdc…` + `assert_ne!` `1.1.0`); A0 đã trực tiếp hiệu đính 3 tệp docs `ST-407c` (`CHANGELOG`/`CHEAT-SHEET`/`vscode/README`) trong `[ST-00]` `VD-473` (0 byte mã đổi).
- Q3 (D1 install.sh/install.ps1 đã khép): **[x] GO**  [ ] NO-GO  — ghi chú: `ST-407b` (`0c1c29cf`) sạch 100%, A0 chạy độc lập `bash test/visup/install_test.sh` PASS 100% (`visup 1.4.1`).
- Q4 (Bằng chứng cổng ps/psvn/mps đủ): [ ] GO  **[x] NO-GO TẠM**  — ghi chú: `ps` PASS 100% + dọn nhánh `origin/track/v1.{2,3,4}` XONG + `R44` PASS `42/726`; còn chặn hạ tầng ở **`psvn`** (`C:` đầy 100% `476G/476G, Avail 0`, `target` ~`62G` gây `os error 112`/flake `http148`) và **`mps`** (máy bận `4.99/7.45/6.73`). Giao `ST-407e` (0 đổi mã) dọn `target` `psvn` + chạy lại `psvn` & `mps`.
- Q5 (Staging vis-release + channel-stable 1.4.1 đúng): **[x] GO**  [ ] NO-GO  — ghi chú: staging thật `ps` xác nhận `vis 1.4.1`, `channel-stable.json` `"version": "1.4.1"`, `SHA256SUMS` OK.
- Q6 (Sẵn sàng cắt tag annotated `v1.4.1` + GitHub Release): [ ] GO  [ ] NO-GO  — ghi chú: **CHỜ Q4 (`ST-407e`)**.

**Quyết định (`VD-473`):** **NO-GO TẠM** — mở `ST-407e` (dọn đĩa `psvn` ≥ 20G + chạy trọn `psvn` & `mps` trên `H_code 1.4.1`, cập nhật bảng bằng chứng ở tệp này, không sửa `R44`). Xong `ST-407e` ⇒ A0 ký GO Q4/Q6 & cắt tag **`v1.4.1`**.
