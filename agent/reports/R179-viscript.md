<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R179: `ST-880b` CLI gói cấp 1, Sparse Index `vispkg-sparse2`, 4 nguồn, auto-sync & gỡ `--vm`

- **Round:** R179 (nối R178)
- **HEAD nghiệm thu:** mã `[ST-880b]` `ebfa1175` (docs `[ST-00]` chốt `VD-907`/`R179` kế sau)
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-880b` **DONE**; `VD-907`; `API-STD = 457/29`, `API-CODES = 59`; `ST-880c` READY; `ST-881..882` BLOCKED chờ chốt phát hành `v0.7.0`; `v0.6.0` Latest giữ nguyên (không retag)

## 1. Tóm tắt `ST-880b`

| Hạng mục | Trạng thái | Kết quả chính |
|---|---|---|
| Lệnh gói cấp 1 | DONE | `vis add`, `vis remove`, `vis sync` (alias `vis install`), `vis update` trong `crates/vis-pkg/src/pkg/lenh.rs` + `crates/vis-cli/src/main.rs`; giữ chuyển tiếp mỏng `vis pkg add|remove|install|sync|update`. `add`/`remove` cập nhật nguyên tử `vis.toml` + `vis.lock`; `add` và `remove` rollback `vis.toml` khi giải/ghi lỗi; `add`/`remove`/`update` từ chối `--locked`/`--frozen` (dùng `vis sync`). |
| MVS Multi-Major | DONE | Khoá `(name, compat_major)` (`major >= 1` → `(major,0)`, `0.x` tách theo minor), cùng compat chọn một bản nhỏ nhất không yanked, khác major cùng tồn tại; `outdated` chỉ so bản mới trong cùng compat major. Test `sparse_da_major_a_c1_va_b_c2_dong_thoi`, `multi_major_web1_web2_parity_interp_vm`, unit resolver. |
| 4 nguồn gói | DONE | `path` live-read 0 copy; `url` `.tar.gz` + `github:owner/repo@tag` (strip một thư mục gốc, ghim `archive_sha256` + `tree_sha256`); Sparse Index `vispkg-sparse2` HTTPS/cục bộ + `.tar.gz` (`index/<c0c1>/<c2c3>/<name>.json`), ETag `If-None-Match`/304 cache `$VIS_HOME/cache/index`, archive cache `$VIS_HOME/cache/downloads`; từ chối registry `http://` không hạ cấp. |
| Chữ ký Ed25519 | DONE | `vispkg-sig2:<name>@<version>:<archive_sha256>:<tree_sha256>`; `--registry-key`/`VIS_PKG_KEYS`/`[trust].keys` + xoay khoá; `--allow-unsigned-local` **chỉ** miễn cho registry thư mục cục bộ/loopback (`localhost`/`127.0.0.1`/`[::1]`); sai/thiếu chữ ký khi đã có khoá ⇒ `VS0708`; `vis pkg verify` kiểm `manifest_hash`, `tree_sha256`, chữ ký theo cùng chính sách. |
| Auto-sync | DONE | `vis run`/`check`/`test`/`bench` tự đồng bộ `vis.toml` + `vis.lock` vào Global Store; fail-closed `--offline`/`--locked`/`--frozen`; hỗ trợ workspace `-p <member>`; bỏ qua an toàn khi `current_dir()` lỗi. |
| Bộ lệnh kho | DONE | `vis pkg pack` đọc thẳng `vis.toml` (0 `manifest.json`), archive ustar/pax/GNU longname; `publish` cục bộ kiểm dữ liệu trước khi ghi, cập nhật Sparse Index nguyên tử, không ghi đè index hỏng; `vendor` kiểm `archive_sha256`/`tree_sha256` + `.vis-tree.sha256`; `keygen` khoá bí mật `0600`, không ghi đè; `gc` dọn gói mồ côi; `list`/`tree`/`outdated`/`verify` có JSON. |
| An toàn đường dẫn/archive | DONE | `kiem_path` chỉ nhận component thường, cấm rỗng/`.`/`..`/`//`/`\`/NUL/tuyệt đối; `GoiNoiDung::tu_tar` kiểm lại path, cấm thư mục dành riêng; tar từ chối symlink/hardlink/device/fifo/path-traversal; Store/vendor bắt buộc marker; `duong_index` cắt theo ký tự (không panic tên đa byte). |
| Gỡ cờ legacy `--vm` | DONE | VM là mặc định, `--interp` giữ nguyên; `vis run`/`test`/`bench` từ chối `--vm` như cờ lạ (exit 2), help không còn `--vm`; toàn bộ test/script chuyển sang `--interp` hoặc mặc định; giữ token `--vm` sau `--` khi là đối số chương trình. |
| Test `web/server` | DONE | `web/server/vis.toml` + `test fn` trong `web/server/lib/{content,headers,i18n,markdown}.vis`; `vis test web/server/lib` xanh 12 ca. |

## 2. Cổng & bằng chứng

- `cargo test --workspace --no-fail-fast`: **PASS** (`/tmp/opencode/ws_test_880b_final2.log`), gồm `vis-cli` `cli_it` **668**, `net_pkg_it` **173** (10 ca `st880b_pkg_v2`), `stdlib_it` **437**, `vis-host-native` `http2_it` **24**, `vis-lsp` `lsp_it` **204**, conformance **380/29**, toàn bộ unit test + doc-test.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**; `cargo fmt --all -- --check`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=82.3 toc_do=1215/s seed=3523158054`; dải 2000 seed `20261115` `lech=0` (log `/tmp/opencode/visdiff_880b.log`).
- `vis-state-check`: **OK**; `gen_decisions_index.py --check`: **OK (896 mục)**; `vis-docs-check`: chạy lại sau commit `[ST-00]`.

## 3. Lỗi phát hiện & sửa trong sóng

- **Gỡ `--vm` gây hỏng test/helper**: sửa thủ công các helper còn truyền `--vm` trực tiếp (`st878_assert_bench`, `stream_v20`, `vd_223`, `vd270_fs_current_dir`), thêm lọc `engine == "--vm"` hoặc chuyển sang `--interp`; sửa collapsible-if và vòng lặp một phần tử do chuyển đổi cơ học; thêm `st880b_go_vm` (reject + help). Giữ `--vm` sau `--` trong `vd270_run_time` và `bin/vis-wasm-conformance`.
- **Chữ ký bị bỏ qua với mọi HTTPS**: `--allow-unsigned-local` từng tắt kiểm chữ ký cả host từ xa; nay chỉ miễn local/loopback, thêm `la_loopback` + unit test.
- **`verify` bỏ qua gói thiếu `sig`/không có khoá**: dùng chung `kiem_chu_ky_goi`, báo `VS0708`; `manifest_hash` lệch báo `VS0706`.
- **`remove` không rollback `vis.toml`**: thêm rollback khi giải/cài/ghi lock lỗi + test `remove_rollback...`.
- **`keygen` ghi đè khoá và cửa sổ quyền**: `OpenOptions::create_new` + mode `0600`, từ chối ghi đè, test.
- **`publish` ghi archive trước khi validate deps / reset index hỏng**: validate trước, ghi archive tạm + rename, index hỏng ⇒ `VS0706` không ghi đè.
- **Store/vendor nhận thiếu marker hoặc bỏ qua thư mục lồng**: bắt buộc `.vis-tree.sha256`, chỉ bỏ qua thư mục dành riêng ở cấp gốc, `tu_tar` kiểm path.
- **`duong_index` panic tên đa byte**: cắt theo ký tự, thêm test.
- **Auto-sync trong `test`/`bench`**: giữ `--no-cache`, truyền `--interp` khi chọn interp; child process không còn cờ `--vm`.
- **`current_dir()` lỗi**: auto-sync bỏ qua an toàn (test `vd270_fs_current_dir`).

## 4. Số đo & bất biến

- Không mở tối ưu hiệu năng mới (`VD-892` tạm hoãn). `vis-diff 100k` `lech=0` giữ parity compiler/VM.
- Bất biến: **0 `unsafe`**, **0 dependency Cargo mới**, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `FastOp ≤ 32 B`, `API-STD = 457/29`, `API-CODES = 59`, **R8 = 37/40**, R1-mềm **0 mục**, max `src/` **995** dòng (`crates/vis-types/src/tyck/expr/goi.rs`), `QUEUE = 1420`.

## 5. Golden / fixture / tài liệu đã thêm

- `crates/vis-pkg/src/pkg/{archive.rs,sparse.rs,url_pkg.rs,nguon.rs,lenh.rs,lenh_kho.rs,sua_toml.rs,store.rs,mod.rs}`, `crates/vis-http/src/{client.rs,lib.rs,request.rs}`, `crates/vis-loader/src/lock_meta.rs`.
- `crates/vis-cli/tests/net_pkg_it/st880b_pkg_v2.rs` (10 ca), `cli_it/st880b_go_vm.rs` (3 ca), `crates/vis-pkg/tests/sig_it/vs3_registry_https.rs` (2 ca HTTPS/ETag/Ed25519/url), `crates/vis-host-native/tests/http2_it/vs3_http2.rs` (`registry_https_thuong_luong_h2` dùng Sparse Index mới), `web/server/vis.toml` + `web/server/lib/*.vis` test.
- Test/script cập nhật gỡ `--vm`: `test/{examples-smoke,csv-join-smoke,vd241-152,vd220-147}.sh`, `test/wasm/st300-sem-native-baseline.sh`, `bin/{vis-parity-sem,vis-bench,vis-bench-compare}`, cùng toàn bộ suite Rust liên quan.
- Sổ: `agent/DECISIONS.md` `VD-907`, `agent/DECISIONS-INDEX.md` (896 mục), `agent/reports/R179-viscript.{md,json,json.license}`.

## 6. Chặn & bước kế

- Không có blocker kỹ thuật cho `ST-880b`. `ST-881`/`ST-882` giữ **BLOCKED** chờ chủ dự án duyệt mở Pha Phát hành **`v0.7.0`** (`VD-288`/`VD-902`/`VD-903`); không tự tạo tag/Release.
- Bước kế: `ST-880c` — `visup` v2 thuần `$VIS_HOME` & `vis.toml [toolchain]`, `visup-channel2` (`vis`+`visup`), `bin/vis-release --with-visup` (`net-sig`), `install.sh`/`install.ps1`, VS Code `extension.js`, viết lại `docs/SPEC.md` §8–§9, `docs/VISUP.md`, README 5 ngữ + web 5 ngữ; dừng trước `ST-881..882`.
