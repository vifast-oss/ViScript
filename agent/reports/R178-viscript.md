<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R178: `ST-880` Hệ sinh thái v2 — `vis.toml` duy nhất, `$VIS_HOME` Atomic Store, `vis.lock` v4, Strict Loader đa major & `vis bundle` v2

- **Round:** R178 (nối R177)
- **HEAD nghiệm thu:** mã `[ST-880]` `fcf2a6ce` (docs `[ST-00]` chốt `VD-906`/`R178` kế sau)
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-880` **DONE**; `VD-906`; `API-STD = 457/29`, `API-CODES = 59`; `ST-880b..880c` READY theo `ADR-026`/`VD-903`; `ST-881..882` BLOCKED chờ chốt phát hành `v0.7.0`; `v0.6.0` Latest giữ nguyên (không retag)

## 1. Tóm tắt `ST-880`

| Hạng mục | Trạng thái | Kết quả chính |
|---|---|---|
| `vis.toml` v2 duy nhất | DONE | Parser TOML thuần dùng chung `vis_loader::toml` (chuỗi có `,`/escape, comment cuối dòng, inline table, mảng nhiều dòng, `[[...]]`); `vis_pkg::pkg::vis_toml` đọc `[package]` (`name`/`version`/`entry`/`license`/`description`/`include`/`exclude`), `[toolchain]`, `[dependencies]` (`version`/`path`/`registry`/`url`/`package`/`workspace=true`), `[dev-dependencies]`, `[caps]`, `[trust]`, `[diagnostics].lang` 5 ngữ (`vi|en|ja|zh|ko`), `[workspace]` + `[workspace.dependencies]`; bỏ hoàn toàn `manifest.json`. |
| `$VIS_HOME` Atomic Store | DONE | `crates/vis-loader/src/home.rs` gốc duy nhất `$VIS_HOME`/`~/.vis`; `crates/vis-pkg/src/pkg/store.rs` kho `store/pkg/<name>@<ver>-<tree_sha16>/` ghi vào `store/tmp` cùng FS → kiểm an toàn path/symlink → tính Merkle `tree_sha256 = SHA256("vispkg2\n" + Σ sorted(relpath + "\0" + file_sha256 + "\n"))` → ghi `.vis-tree.sha256` → set read-only (`0555`/`0444`) → `rename` nguyên tử; đích đã tồn tại thì bỏ tmp dùng đích; bỏ `.vis/store`/`.vis/pkg` trong repo. |
| `vis.lock` v4 TOML | DONE | `crates/vis-loader/src/lock_meta.rs` v4 nhiều dòng: `lock_version = 4`, `manifest_hash`, `checksum_db`, `[root]` (`deps`/`dev_deps` dạng `"alias = name@ver"`), `[[package]]` (`name`/`version`/`source`/`entry`/`archive_sha256`/`tree_sha256`/`sig`/`deps`), `[workspace_member.<name>]`; không `files[]`, không JSON/v1–v3/`migrate`; ghi tất định byte-identical 2 lần; lock cũ/JSON bị từ chối `VS0706` (trừ `vis sync` thường được ghi đè v4). |
| Loader Strict Isolation + Multi-Major | DONE | `crates/vis-loader/src/modules/{nap.rs,nap/goi.rs,duong_dan.rs}`: chủ sở hữu `Goc`/`ThanhVien`/`Goi`; phantom dep ⇒ `VS0706` kèm gợi ý `vis add`; `[dev-dependencies]` xanh trong `test fn`/`vis test` nhưng bị `VS0301` ở mã sản phẩm; đa major `web@1.x` và `web@2.x` cùng tồn tại tách theo `mod_id` `pkg/<name>@<ver>/...` parity interp≡VM; đọc live `path`, `./vendor/<name>@<ver>/` khi bundle/vendored hoặc thiếu path, và Global Store; kiểm `tree_sha256` ⇒ `VS0707`. |
| Resolver đa major | DONE | `crates/vis-pkg/src/pkg/resolver.rs` khoá `(name, compat_major)` (`(major,0)` với major ≥1, `(0,minor)` với `0.x`), MVS chọn bản nhỏ nhất không yanked, quay lui khi ngõ cụt, nâng bản cùng compat khi ràng buộc sau cần cao hơn, cạnh `dev-dependencies` tách riêng; nguồn `path`/registry thư mục/`workspace=true`; 4 unit test xanh. |
| `vis bundle` v2 | DONE | `crates/vis-cli/src/cli/{bundle.rs,bundle_goi.rs}`: whitelist `vis.toml`, gọi `vis bundle` không tham số trong dự án, gom mọi gói lock (và path dep) vào `vendor/<name>@<ver>/...` kiểm `tree_sha256`, chặn symlink/path-traversal; `vis run app.visb` đọc thẳng `vis.toml` + `vis.lock` + `vendor/` chạy offline trong thư mục sạch không có `$VIS_HOME`. |
| `init`/`new`/CLI không tham số | DONE | `vis init [--lib|--bin]` tạo `vis.toml` + `.gitignore` không ghi đè mã; `vis new <dir> [--template bin|lib|cli|http|etl]` sinh `vis.toml` v2; `crates/vis-cli/src/cli/du_an.rs` tìm `vis.toml` parent-walk biên, tách `-p <member>` và `--offline/--locked/--frozen`; `vis run/check/fmt/test/bench/doc` chạy không tham số, tự nạp `[caps]` (CLI `--grant` thắng) và `[diagnostics].lang`. |
| Bộ lệnh pkg v4 nền | DONE | `crates/vis-pkg/src/pkg/{lenh.rs,nguon.rs,sua_toml.rs,gc.rs,mod.rs}`: `add/remove/sync/install/update/list/tree/verify/gc/pkg *` trên `vis.toml` + lock v4 + Global Store; `add` rollback `vis.toml` khi giải/ghi lỗi; `gc --root` từ chối khi không có lock nào, không theo symlink; registry thư mục hỗ trợ `.yanked`; chuyển tiếp mỏng `vis pkg add|remove|...`; `sparse.rs`/`url_pkg.rs` tạm stub báo `ST-880b`. |

## 2. Cổng & bằng chứng

- `./vis-dev gate --fast </dev/null`: **PASS** (`/tmp/opencode/gate5.out`, `rc=0`), gồm fmt, clippy `--workspace --all-targets -D warnings`, rustdoc, luật R1..R11 (R1-mềm **0 mục**, tách `nap/goi.rs` khi `nap.rs` vượt 1.000 dòng), fixtures 57/57, L0 test, build, doc-examples, examples-smoke, web-lessons 145/145.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (sạch cảnh báo).
- `cargo test --workspace -- --test-threads=4`: **PASS** (log `/tmp/opencode/ws_test.out`): `vis-cli` `cli_it` 775 passed/0 failed, `net_pkg_it` 163 passed/0 failed (gồm 8 ca `st880_pkg_v2`), `vis-lsp` `lsp_it` 204, `vis-loader`/`vis-pkg` unit + `sig_it`, conformance/WASI 380/29/… đều xanh.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=82.6 seed=3523158054` (log `/tmp/opencode/visdiff.out`), dải 2000 seed 20261115 `lech=0`.
- `bin/vis-docs-check`: **PASS** (sửa liên kết ADR-013 trỏ tệp đã gỡ → `lenh.rs`/`vis_toml.rs`); `bin/vis-state-check`: **PASS**; `gen_decisions_index.py --check`: **OK (895 mục)**; `report-check`: **PASS** (174+1 báo cáo, 1420 hàng QUEUE phủ đủ).

## 3. Lỗi phát hiện & sửa trong sóng

- **R1-mềm `nap.rs` 1121 dòng**: tách phần chủ sở hữu/tập phụ thuộc/giải `use pkg` sang `crates/vis-loader/src/modules/nap/goi.rs`; `nap.rs` còn 858 dòng, max `src/` hiện 998 dòng (`crates/vis-pkg/src/pkg/lenh.rs`).
- **Clippy/fmt**: gộp nhánh `if` trùng trong `lenh_add`, khử `format!` thừa, xóa field/method chết (`BoiCanh`, `nguon_goi_khoa`, `doc_khoa`, dummy `_dung_loi_giai`), sửa `doc_lazy_continuation` ở `pkg_lock.rs`, thay `sort_by` bằng `sort_by_key`.
- **Liên kết tài liệu gãy**: `ADR-013` trỏ `pkg/khoa.rs`/`pkg/manifest.rs` đã bị xoá theo v4 — cập nhật link sang tệp thay thế để `vis-docs-check` xanh.
- **Fixture test cũ**: chuyển toàn bộ `test/pkg/registry/**` từ `manifest.json` sang `vis.toml`, xoá `.license` cũ; viết lại suite pkg/lock/resolver/gc/registry theo v4, bật lại `vis-host-native/tests/http2_it/vs3_http2.rs` sang `#[ignore]` chờ Sparse Index ở `ST-880b`.
- **`[caps]` từ `vis.toml`**: trước đây chỉ parse chưa nối vào `vis run`; đã nối `ap_caps_tu_vis_toml` (CLI `--grant` cùng tên thắng) + ca `caps_tu_vis_toml_ap_cho_cap_khong_khai_at`.
- **MVS cùng compat major**: bổ sung unit test `cung_compat_nang_ban_khi_rang_buoc_sau_can_cao_hon` xác nhận nâng bản 1.0.0→1.2.0 khi ràng buộc sau `>=1.2.0` và chỉ 1 bản cùng compat.

## 4. Số đo & bất biến

- Không mở tối ưu hiệu năng mới (`VD-892` tạm hoãn); không chạy benchmark 12 bài. `vis-diff 100k` `lech=0` giữ parity compiler/VM.
- Bất biến: **0 `unsafe`**, **0 dependency Cargo mới**, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `FastOp ≤ 32 B`, `API-STD = 457/29`, `API-CODES = 59`, **R8 = 37/40**, R1-mềm **0 mục**, max `src/` **998** dòng (`crates/vis-pkg/src/pkg/lenh.rs`).

## 5. Golden / fixture / tài liệu đã thêm

- `crates/vis-loader/src/{toml.rs,home.rs,lock_meta.rs}` + `modules/{nap.rs,nap/goi.rs,duong_dan.rs}`; `crates/vis-pkg/src/pkg/{vis_toml.rs,store.rs,sua_toml.rs,lenh.rs,nguon.rs,resolver.rs,gc.rs,sparse.rs,url_pkg.rs}`; `crates/vis-cli/src/cli/{du_an.rs,init.rs,bundle_goi.rs,bundle.rs,check.rs,fmt.rs,doc.rs,run_cmd.rs,new.rs}`.
- `crates/vis-cli/tests/net_pkg_it/st880_pkg_v2.rs` (8 ca mới) + cập nhật `pkg*.rs`, `lock_parent_walk.rs`, `siet_caps_pkg.rs`, `vs3_pkg_gc*.rs`, `vs3_registry.rs`, `cli_it/{bundle,modules,st303_cli_dev,st869_pub_test,v12_e2e,v20_e2e}.rs`; `crates/vis-pkg/tests/sig_it/{vs3_registry_sig,vs3_registry_https}.rs`; fixture `test/pkg/registry/{http,util}/**/vis.toml`.
- Tài liệu: `agent/DECISIONS.md` `VD-906`, `agent/DECISIONS-INDEX.md` (895 mục); `docs/adr/ADR-013` sửa liên kết; báo cáo `agent/reports/R178-viscript.{md,json,json.license}`.

## 6. Chặn & bước kế

- Không có blocker kỹ thuật cho `ST-880`. `ST-881`/`ST-882` giữ **BLOCKED** chờ chủ dự án duyệt mở Pha Phát hành **`v0.7.0`** (`VD-288`/`VD-902`/`VD-903`); không tự tạo tag/Release.
- Bước kế: mở nhánh `plan/st880b-pkg-v2` từ `main` sau merge `--ff-only`, thi công **`ST-880b`** theo `ADR-026`/`VD-903`: triển khai thật `sparse.rs` (`vispkg-sparse2`, ETag 304, `.tar.gz`, Ed25519, sparse cục bộ), `url_pkg.rs` (`url`/`github:` + `flate2`), hoàn thiện `vis add/remove/sync/update` cấp 1 + auto-sync + gỡ `--vm`, `vis pkg pack` (0 `manifest.json`)/`publish`/`vendor`/`outdated`/`verify`/`keygen`, test `web/server/lib/*.vis`; tiếp **`ST-880c`**, dừng trước `ST-881..882`.
