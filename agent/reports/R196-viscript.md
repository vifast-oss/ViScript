<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R196: Sóng 0.10-7 — Vá nốt lỗi tooling theo `VD-937` Q3-A

- **Round:** R196 (nối R195)
- **Mốc mã:** `14357a75` (`ST-1266`), `dd054f76` (`ST-1267`), `ab8559de` (`ST-1268`), `77413a24` (`ST-1269`), `f5bbf659` (`ST-1270`); **sổ:** `1e5283bb` (`[ST-00]` 0.10-7, VD-938, QUEUE 1668)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1266`..`ST-1270` **DONE**; `0.10-7` DONE. Không đổi API/ABI/VBC1/SPEC; không thêm dep; 0 unsafe; không bump/tag/push.

## 1. Bối cảnh

Sau khi A0 phiên chính tự phê duyệt `VD-937` (chủ dự án uỷ quyền; Q3-A), mở `0.10-7` vá nốt nhóm lỗi
tooling còn lại từ audit `ses_d7a435aa4ffeOGETt6yh0eEnjX` (finding #4,#10,#12,#13,#15,#16,#17,#18).

## 2. Kết quả

- **`ST-1266` (`14357a75`)**: `install.sh`/`install.ps1 --from-dir` ưu tiên `visup-*-$TARGET` (kèm `.exe`),
  fallback `visup`/`visup.exe`, từ chối nhiều bản khớp hoặc chỉ có target lạ; test `test/visup/install_test.sh`
  thêm ca nhiều target/wrong-target (PASS, log `/home/ps/vislogs/install-test-st1266.log`).
- **`ST-1267` (`dd054f76`)**: `bin/vis-gc-targets` validate từng biến `--min-free-gb/--target-free-gb/--age-days`
  (rỗng/thiếu/ký tự lạ/âm ⇒ exit 2 trước khi làm gì); 5 script `vis-remote`/`vis-targets`/`vis-gc-targets`/
  `vis-jobs`/`vis-gate-windows` `--help` dừng trước `set -euo pipefail`, không lộ code; `bin/vis-bench-compare
  --self-test` truyền `--bin` vào self-test (đã thử `--bin /bin/false` fail, mặc định PASS 12 case); deploy web
  `--apply` bỏ `run_checks || true` fail-closed (thử stub healthcheck 500 ⇒ rc=1). Fixture #57b PASS.
- **`ST-1268` (`ab8559de`)**: `doc_http_date` yêu cầu weekday 3 chữ + dấu phẩy, đúng token `GMT` (không phân
  biệt hoa thường) và hết chuỗi; từ chối thiếu GMT/`UTC`/trailing junk/thiếu dấu phẩy; test `ngay_http` +
  `cookie` thêm 5 ca xấu PASS.
- **`ST-1269` (`77413a24`)**: nhánh Windows của `ghi_tep_atomic_voi_quyen` dời đích cũ sang `.bak-<pid>-<nano>-<i>`
  trước, cài tmp bằng rename/copy, chỉ xoá backup khi thành công; nếu cả hai lỗi thì khôi phục backup để không
  mất dữ liệu cũ; `cargo check -p vis-core --target x86_64-pc-windows-msvc` PASS.
- **`ST-1270` (`f5bbf659`)**: `.vsix` closure từ chối package lồng `node_modules` ở `bin/vis-release-assets` và
  `bin/vis-vscode-pack`; self-test `vis-release-assets` thêm `.vsix` nested phải FAIL (PASS, log
  `/home/ps/vislogs/release-assets-selftest-st1266.log`, sha256 `c893a170…`).
- **Sổ & báo cáo:** `VD-938` (927 mục), `DECISIONS-INDEX` regenerate, `QUEUE` 1668 hàng (cuối `ST-1270`),
  `ACTIVE`/`STATE`/`ROADMAP` cập nhật; journal `2026-12-18-0.10-7-tooling-conformance.md`.

## 3. Bằng chứng cổng

- `./vis-dev gate --fast`: **PASS** (log `/home/ps/vislogs/gate-st1266-wave.log`, sha256 `7616389a…`).
- `bash test/visup/install_test.sh`: **PASS** (`/home/ps/vislogs/install-test-st1266.log`).
- `bash test/fixtures/run_fixtures.sh`: **PASS** (`/home/ps/vislogs/fixtures-st1266.log`).
- `./bin/vis-release-assets --self-test`: **PASS** (`/home/ps/vislogs/release-assets-selftest-st1266.log`,
  sha256 `c893a170…`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **PASS** `lech=0` (100000 chương trình, chạy 94611, 81.0s;
  log `/home/ps/vislogs/visdiff-st1266.log`, sha256 `ce4c7d1d…`).

## 4. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`, `API-STD 461/29`,
`API-CODES 59`, R8 `37/40`, max `src/` 883 dòng (`crates/vis-up/src/self_cmd.rs`), `1668` hàng QUEUE (cuối
`ST-1270`), `VD-01..VD-938` (927 mục), tag `v0.9.0` giữ nguyên local (không retag, không bump/tag `0.10.0`,
không push). Báo cáo `R196-viscript.{md,json}` + license, journal `2026-12-18-0.10-7-tooling-conformance.md`.

## 5. Còn lại & bước kế

- **Audit runtime/http** `ses_d7a23f3edffeubtRhddCVxkuQ6` chưa trả kết quả tại lúc chốt R196 — cần đọc/vá
  BLOCKER trước khi bump `0.10.0` theo điều kiện Q0-B.
- **Q0-B đủ điều kiện chỉ khi**: đọc/vá audit runtime/http; 0.10-7 gate/diff/xanh (đang chờ diff bổ sung);
  Pre-Freeze 0.10-8 xanh; tài liệu/version/cache 5 ngữ đồng bộ; không push/không retag cũ.
- **Tiếp theo:** chuẩn bị `0.10-8` Pre-Freeze `v0.10.0` theo `KE-HOACH §4d` khi đủ điều kiện.

## 6. Subagent & ghi chú

- Audit tooling `ses_d7a435aa4ffeOGETt6yh0eEnjX`: toàn bộ 18 finding đã được xử lý qua các sóng `0.10-6`/`0.10-7`.
- Audit runtime/http `ses_d7a23f3edffeubtRhddCVxkuQ6`: chưa có kết quả tại thời điểm ghi báo cáo.
- `agy planner` consult `9b7a7287-985a-46ad-ad45-75701a265bc4` đã dùng cho bàn giao A0 `2026-12-18`.
