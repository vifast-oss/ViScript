<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R195: Sóng 0.10-6 — Vá BLOCKER review 0.10-5 & lỗi an toàn tooling

- **Round:** R195 (nối R194)
- **Mốc mã:** `ea43125d` (`ST-1257` fix BLOCKER review), `2a42f393` (`ST-1263` pkg/loader), `b27beb30` + `0272b3bd` + `4bc4d636` (`ST-1264` vis-up/release-assets), `ec829f8e` (`ST-1265` CLI `--lang`); **sổ:** `c620b44f` (`[ST-00]` 0.10-6, VD-936, QUEUE 1663)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1263`..`ST-1265` **DONE**; `0.10-6` DONE; `blocked: []`. Không đổi API/ABI/VBC1/SPEC; không thêm dep; 0 unsafe; mặc định `vi` byte-identical; không bump/tag/push.

## 1. Bối cảnh

Review độc lập `0.10-5` (`ses_d7a28ab5bffeAy9nMDw2SbrEeF`) tìm thấy BLOCKER: `la_truy_cap_thanh_vien`
dùng `trim_end()` toàn văn bản nên comment kết thúc bằng `.` ở dòng trước làm biến trần dòng sau bị lọc
nhầm khỏi rename/references/highlight; thêm NIT `vis test/bench --lang en` coi `en` là đường dẫn. Audit
tooling `ses_d7a435aa4ffeOGETt6yh0eEnjX` tìm thấy 18 lỗi an toàn/đúng đắn; sóng này vá nhóm đã xác minh.

## 2. Kết quả

- **`ST-1257` fix (`ea43125d`)**: `la_truy_cap_thanh_vien` chỉ lấy phần sau newline cuối, bỏ space/tab/CR;
  thêm test `st1257_comment_cham_dong_truoc_khong_loc_bien_cuc_bo`; `lsp_it` chạy lại PASS.
- **`ST-1263` (`2a42f393`)**:
  - registry thư mục cũ gọi `super::sparse::kiem_ky` khi liệt kê + đọc nội dung (tuân thủ `--require-sig`/
    khoá tin cậy);
  - `kiem_path` từ chối `:` (ổ đĩa/ADS Windows) + test `C:/evil.txt`, `src/a:b`;
  - `kiem_goi_trong_kho` nhánh `path+` gọi `GoiNoiDung::kiem_entry`;
  - `pkg publish` validate `format`/`name`/`versions` và từng version, fail-closed không ghi đè index hỏng;
  - `pkg keygen` preflight `symlink_metadata` + xoá secret nếu ghi public lỗi;
  - `la_loopback` yêu cầu port/đuôi bracket hợp lệ (`[::1].evil`, `localhost:abc` false);
  - test `st1263_registry_thu_muc_ton_trong_require_sig`, `st1263_path_dep_entry_lock_tamper_bi_tu_choi`,
    `st1263_publish_index_hong_khong_ghi_de`, keygen dangling symlink, path colon, loopback PASS.
- **`ST-1264` (`b27beb30`, `0272b3bd`, `4bc4d636`)**:
  - `install_from_dir` chỉ chấp nhận SHA256SUMS phủ đúng binary được chọn (chặn decoy root `vis` vs `bin/vis`);
  - `so_sanh_version` so định danh prerelease số theo SemVer (`rc.2 < rc.10`, `alpha.2 < alpha.10`,
    số < alpha; alphanumeric giữ lexical đúng SemVer 2.0; test cập nhật);
  - cache archive/channel `visup` ghi qua `ghi_tep_atomic_voi_quyen(..., reject_symlink=true)`, không ghi
    xuyên symlink; test unit helper + integration `st1264_cache_symlink_khong_ghi_de_nan_nhan` ở `st880c`;
  - marker `VISUP_EMBEDDED_KEY_PRESENT_V1` chỉ nhúng khi có `VISUP_EMBEDDED_PUBKEY`; `bin/vis-release-assets`
    bỏ grep literal format `(+embedded-key`, kiểm marker + `--version` host runnable; self-test thêm ca
    Windows PE giả literal-only (phải PASS unsigned) và marker (phải FAIL unsigned);
  - chuyển test sang `st880c_visup_v2.rs` giữ `net_update.rs` 1476 dòng ≤ R1 1500; max `src/` 883 dòng
    (`crates/vis-up/src/self_cmd.rs`) đã đồng bộ ACTIVE/ROADMAP (`100f7965`).
- **`ST-1265` (`ec829f8e`)**: thêm `--lang` vào flags có giá trị của `chuan_bi_test`/`chuan_bi_bench`; test
  `new_bin_du_an_chay_check_test_run` kiểm `vis test --no-strict-caps --lang en` không path vẫn tìm `tests/`.
- **Sổ & báo cáo:** `VD-936` (925 mục), `DECISIONS-INDEX` regenerate, `QUEUE` 1663 hàng (cuối `ST-1265`),
  `ACTIVE`/`STATE`/`ROADMAP` cập nhật; journal `2026-12-18-0.10-6-pkg-up-cli.md`.

## 3. Bằng chứng cổng

- `./vis-dev gate --fast`: **PASS** (log `/home/ps/vislogs/gate-st1263-wave.log`, sha256 `92de4965…`;
  fmt/clippy/rustdoc/R1..R11/web-lessons PASS, `vis-state-check` OK).
- `./bin/vis-release-assets --self-test`: **PASS** (log `/home/ps/vislogs/release-assets-selftest-st1264.log`).
- Test đích: `st1263_*`, manifest prerelease, decoy SHA, symlink cache/victim, marker build có/không env,
  CLI `--lang en` default path PASS.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **PASS** `lech=0` (100000 chương trình, chạy 94611, 81.1s; log
  `/home/ps/vislogs/visdiff-st1263.log`, sha256 `e668bb70…`).

## 4. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`, `API-STD 461/29`,
`API-CODES 59`, R8 `37/40`, max `src/` **883** dòng (`crates/vis-up/src/self_cmd.rs`), `1663` hàng QUEUE
(cuối `ST-1265`), `VD-01..VD-936` (925 mục), tag `v0.9.0` giữ nguyên local (không retag, không bump/tag
`0.10.0`, không push). Báo cáo `R195-viscript.{md,json}` + license, journal
`2026-12-18-0.10-6-pkg-up-cli.md`.

## 5. Còn lại & bước kế

- **Audit tooling còn findings**: installer `--from-dir` chọn sai target (4), `vis-gc-targets` empty numeric
  bypass (10), `.vsix` nested node_modules fail-open (12), `doc_http_date` thiếu GMT/trailing (13), `--help`
  lộ code (15), `vis-bench-compare --self-test` bỏ qua `--bin` (16), deploy web `run_checks || true` (17),
  Windows atomic-write fallback mất nội dung cũ (18) — dự kiến sóng `0.10-7`.
- **Audit runtime/http** `ses_d7a23f3edffeubtRhddCVxkuQ6` chưa trả kết quả.
- **Chờ A0**: `docs/SPEC.md:1387`/`:1435`; bàn giao `agent/BAN-GIAO-A0-2026-12-18.md` kèm khuyến nghị agy.

## 6. Subagent & ghi chú

- Review `0.10-5` `ses_d7a28ab5bffeAy9nMDw2SbrEeF`: BLOCKER đã vá `ea43125d`; NIT `--lang` đã vá `ec829f8e`;
  NIT top-level HIR script bindings ghi nợ (pre-existing).
- Audit tooling `ses_d7a435aa4ffeOGETt6yh0eEnjX`: 10/18 findings đã xử lý (1,2,3,5,6,7,8,9,11,14); 8 còn lại
  ghi cho `0.10-7`.
- agy planner consult `9b7a7287-985a-46ad-ad45-75701a265bc4` (`.tmp/consult.md`, `.tmp/plan.md`) — dùng cho
  bàn giao A0 ngày 2026-12-18.
