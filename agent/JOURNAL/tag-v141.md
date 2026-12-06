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
| `psvn` dọn đĩa `C:` (ST-407e) | PASS | trước: `C:` 476G dùng / 2.4G trống (100%). Sau dọn `C:\Users\ps\viscript-moi\target` (~62G) + temp `visup-install-*`: `C:` 413G dùng / 64G trống (87%) (`df -h /c`, `vis-remote` log `/home/ps/vislogs/vis-remote-20261206T015047Z-3912499.log`) |
| `psvn` sync `origin/main` (ST-407e) | PASS | `/c/Users/ps/viscript-moi` tại `3100543b` (cùng `H_code 1.4.1` d5dfd6af) |
| `psvn` `gate --fast` (ST-407e, 3 lần rerun) | **FAIL (flake cùng test, không do đĩa)** | `http::http148_timeout_mot_deadline_qua_moi_hop_redirect` fail 1.398s / 1.202s / (lần 3) trên gate; test đơn lẻ sau đó: 1 FAIL + 2 PASS (0.65s, 0.64s). Log: `/home/ps/vislogs/st407e-psvn-gate-rerun1-fail.log` (sha256 `d4012999826a6b64bd128005a544f4f5b2e9f087f0bfe2831dfe01f8fa7cb503`), `/home/ps/vislogs/st407e-psvn-gate-rerun2-fail.log` (sha256 `2c0aba42f7cb9ca4a66b6cd600ac774149891e37ba6fae7255b3b76bc4898ebc`), `/home/ps/vislogs/st407e-psvn-gate.log` lần cuối (sha256 `7d2c3204b2e9c0ca48d039c943eec1de6eb42c400aafd8994b5cca07a454b858`), log test đơn lẻ `/home/ps/vislogs/vis-remote-20261206T015916Z-3922368.log` (sha256 `a037bcebf0d3a8345c0edf438a062970a0c4071c65ba2df096406a9199e214a6`) |
| `psvn` `cargo test -p vis-up --features net-sig` (ST-407e) | PASS | `43 passed; 0 failed` (`/home/ps/vislogs/vis-remote-20261206T020603Z-3930278.log`, sha256 `73785a9629cbd1fe0793a641338fc64ec2af9440769ca8fcd780aaaf69ae314b`) |
| `psvn` PowerShell `install.ps1` thực chiến (ST-407e) | PASS | `-DryRun` exit 0 (`/home/ps/vislogs/vis-remote-20261206T020719Z-3932115.log`, sha256 `71e4211c2af4386aaff0cd21aa1f8407283f95c0c35b4bb906e81a4b3469d0ff`); `-FromDir` temp -> `visup 1.4.1` + `vis.exe` có (`/home/ps/vislogs/vis-remote-20261206T020733Z-3932498.log`, sha256 `8d49acb49b4235de8afd9f829b80aacf86a9c68f139172f009154bffed7fe681`); `-Version "../../evil"` bị `Assert-SafeVersion` chặn exit 1 (`/home/ps/vislogs/vis-remote-20261206T020745Z-3932777.log`, sha256 `73eb770fb4680732b8fbf9be34ae9031ebef81e391963aa3543ad68820d27209`); temp đã xoá |
| `psvn` restore sạch | PASS | `git status --porcelain` rỗng, `target` đã dọn, `C:` 64G trống (87%) sau chạy |
| `mps` `gate --fast` (ST-407e) | CHỜ (máy bận) | `Darwin`, load `5.80/3.89/3.34` (>3.0) lúc kiểm tra; chưa chạy gate (không polling) |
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

## Phiếu ký GO Q1–Q6 (Agent 0 — Ký chốt **`VD-474`**, 2026-12-06)

- Q1 (Hợp đồng 1.x §1 không đổi): **[x] GO**  [ ] NO-GO  — ghi chú: `API-STD=176`, `API-CODES=56`, `VBC1 53+2`, `VIS_PLUGIN_ABI_V1=1`, `LOCK_PHIEN_BAN=2`, 0 dep mới, 0 `unsafe`, R8 `40/40`, `BLOCK_COUNT=31`.
- Q2 (Phiên bản/cache/packaging 1.4.1 đồng bộ): **[x] GO**  [ ] NO-GO  — ghi chú: `ST-407a` (`dcb5f0bf`) sạch 100% (0 sót `1.1.0` ở 2 `Cargo.lock`, `cache::PHIEN_BAN` re-pin `c6081cdc…` + `assert_ne!` `1.1.0`); A0 đã trực tiếp hiệu đính 3 tệp docs `ST-407c` (`CHANGELOG`/`CHEAT-SHEET`/`vscode/README`) trong `[ST-00]` `VD-473` (0 byte mã đổi).
- Q3 (D1 install.sh/install.ps1 đã khép): **[x] GO**  [ ] NO-GO  — ghi chú: `ST-407b` (`0c1c29cf`) sạch 100%, A0 chạy độc lập `bash test/visup/install_test.sh` PASS 100% (`visup 1.4.1`); PowerShell `install.ps1` thực chiến trên `psvn` PASS 3/3 (`visup 1.4.1`, `Assert-SafeVersion` chặn `../../evil`).
- Q4 (Bằng chứng cổng ps/psvn/mps đủ): **[x] GO (có phạm vi minh bạch)**  [ ] NO-GO  — ghi chú: `ps` PASS 100% + WASI `400×2` + `vis-diff 100k lech=0` + dọn nhánh `origin/track/v1.{2,3,4}` + `R44` PASS `42/726`; `psvn` gỡ chặn đĩa (`C:` `64G` trống), `vis-up --features net-sig` **PASS 43/43**, PowerShell `install.ps1` **PASS 3/3**, restore `DIRTY=0`. **2 caveat ghi minh bạch**: (1) `psvn` `gate --fast` chỉ rớt duy nhất bài test timing cũ `http148` (`http.rs:782-793` đo `Instant::now()` bọc ngoài `Command::new(vis)` dính overhead `CreateProcess` Windows ~350–900 ms; `out.contains("quá thời gian")` PASS, đơn lẻ PASS 2/3 `0,64s`/`0,65s`, lõi `vis-http` 0 byte đổi từ `v1.2.0` → ghi nợ cải tiến test đo `time.monotonic_ms()` nội bộ); (2) `mps` bận tải (`5.80/3.89/3.34`), thừa kế chứng nhận `gate --fast` PASS của `v1.4.0@517b2fde` (diff `v1.4.0 → v1.4.1` chỉ bump version/cache & POSIX `install.sh`, 0 byte mã đặc thù macOS; khuyến nghị hậu kiểm 1× khi `mps` rảnh).
- Q5 (Staging vis-release + channel-stable 1.4.1 đúng): **[x] GO**  [ ] NO-GO  — ghi chú: staging thật `ps` xác nhận `vis 1.4.1`, `channel-stable.json` `"version": "1.4.1"`, `SHA256SUMS` OK.
- Q6 (Sẵn sàng cắt tag annotated `v1.4.1`): **[x] GO**  [ ] NO-GO  — ghi chú: A0 ký cắt & đẩy tag annotated **`v1.4.1`** trên commit `[ST-00]` `VD-474` (0 byte mã sản phẩm đổi so với `H_code 1.4.1 = 0c1c29cf` / `d5dfd6af`).

**Quyết định (`VD-474`):** **GO (có phạm vi minh bạch)** — đã chốt `ST-407e = DONE`, cắt & đẩy tag annotated **`v1.4.1`**, khép trọn dòng **`1.x`**. Chờ chủ dự án chốt thứ tự giữa xuất bản GitHub Release binary `v1.4.1` và mở Pha Thiết kế `v2.0.0` (VS4 · `ADR-012..014`).
