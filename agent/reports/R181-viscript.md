<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R181: `ST-880d` — `pub(pkg)` 3 mức tầm nhìn, `pub(pkg) use/from` & khoá cổng `entry` (Phương án A)

- **Round:** R181 (nối R180)
- **HEAD nghiệm thu:** mã `[ST-880d]` `15f08a52` (docs `[ST-00]` chốt `VD-910`/`R181` kế sau)
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-880d` **DONE** (`ADR-033`/`VD-909`); `API-STD = 457/29`, `API-CODES = 59`; `ST-881` → `ST-882` **READY** phát hành `v0.7.0`; `v0.6.0` Latest giữ nguyên tới khi Pre-Freeze `v0.7.0` xanh.

## 1. Tóm tắt `ST-880d`

| Hạng mục | Trạng thái | Kết quả chính |
|---|---|---|
| Hệ 3 mức tầm nhìn | DONE | `Visibility::{Private,Package,Public}` dùng chung từ `vis_syntax::use_spec` (tái xuất `vis_hir::symbols`), xoá `TestOnly`/nhánh `test chỉ` khỏi lower/LSP; `Visibility::Package` chỉ thấy khi `!from_pkg && importer_owner == target_owner` theo `ChuSoHuu` (`Goc`/`ThanhVien`/`Goi`). |
| Parser `pub(pkg)` | DONE | `pub_test_opt` → `pub_pkg_opt`: `pkg` là định danh theo ngữ cảnh (giữ 40 `KEYWORDS`); mọi `pub(...)` khác — kể cả `pub(test)` — bị từ chối bằng `VS0201` với thông điệp hướng dẫn `test fn` cùng tệp hoặc `pub(pkg)`. Hỗ trợ đoạn đường dẫn trùng từ khoá (`./impl/router`) sau tiền tố tương đối. |
| `pub(pkg) use/from` | DONE | `UseBinding.vis` thay `is_pub`; `pub from` chỉ re-export `Public` (Private/`Package` ⇒ `VS0301`); `pub(pkg) from` cho phép `Public` hoặc `Package` cùng gói, mang tầm nhìn `Package`, chặn Private/gói khác không Public; `pub(pkg) use` tạo namespace nội bộ gói, ẩn xuyên gói. |
| Phương án A khoá cổng `entry` | DONE | `nap/goi.rs::giai_pkg`: `use pkg/<alias>` giải thẳng `goi.entry`; `use pkg/<alias>/<s1>[/...]` chỉ đi theo binding `UseMode::Namespace` mức `Public` (`pub use ... as ...`) từ `entry`, chống chu trình ≤16 bước (`VS0702`), bỏ `chon_tep_pkg`; trượt cổng ⇒ `VS0301` `"module ... là nội bộ của gói ... — chỉ nhập qua cổng công khai entry hoặc khai pub use ở entry"`. |
| Biên workspace & dev-deps | DONE | `ChuSoHuu::ThanhVien` siết `use ../` trong chính thư mục thành viên (`VS0701`); `cho_pub_test` → `cho_dev_deps` giữ nguyên `[dev-dependencies]` mở trong `vis test`/tệp có `test fn`/`bench fn`, chặn sản phẩm `VS0301`. |
| Công cụ & tài liệu | DONE | `vis fmt` chuẩn hoá `pub ( pkg )`→`pub(pkg)` mặc định; `--normalize-use` gom/sắp/khử trùng `pub(pkg) use/from` giữ ranh giới 3 mức tầm nhìn; `vis doc --public-only` ẩn `pub(pkg)` kể cả `pub (pkg)` và `pub(pkg) use/from`; LSP bỏ `trong_test_fn`/`items_test`/`ns_goi_y_test`/`test_only`, lọc `pub(pkg)` theo `FileUnit.owner`, giải `pkg/` theo cổng `entry` (có fallback đọc đĩa khi buffer chính lỗi), semantic token `pkg` keyword; grammar VS Code + `bin/vis-vscode-check` kiểm có `pub(pkg)` và không còn `pub(test)`; cập nhật `SPEC.md`, `cli.md`, `ADR-032`, `CHEAT-SHEET`. |
| Test đỏ-trước | DONE | `cli_it/st880d_pub_pkg.rs` 4 ca: mọi loại item `pub(pkg)` cùng gói (có/không `vis.toml`) + facade `pub(pkg) use/from` + `test fn`/`bench fn` + parity interp≡VM; cổng `entry` gói `web` (`use pkg/web[/router[/trie]]` xanh, deep-import/`util`/`pub(pkg)` ngoài gói kể cả `vis test`/`vis bench` ⇒ `VS0301`); biên workspace `use ../other_member` ⇒ `VS0701`; doc ẩn `pub (pkg)`. Chuyển sạch `st869_pub_test`, `st872_nhat_quan`, `st872b_module_v21`, `fmt_it`, `lsp_it` sang `pub(pkg)`. |

## 2. Cổng & bằng chứng

- `./vis-dev gate --fast`: **PASS** (`/tmp/opencode/gate880d-2.log`), gồm fmt/clippy/R1..R11/self-test/build/doc-examples/readme-examples/web-sync/L0/cli_it/web-lessons 145/145.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**; `cargo fmt --all -- --check`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=84.5 toc_do=1184/s seed=3523158054`; dải 2000 seed `20261115` `lech=0` (log `/tmp/opencode/visdiff880d.log`).
- `./bin/vis-targets --wasm`: **PASS** (sem total=566 eligible=390 chay=390 pass=390; suite 30; conformance 404×2); `./bin/vis-vscode-check`: **OK**; `./bin/vis-docs-check`: **OK** (979 liên kết/166 tệp); `./bin/vis-state-check`: **OK**.
- Test cục bộ: `cargo test -p vis-lsp` **204/204**; `cargo test -p vis-fmt` **38/38**; `cli_it` **671/671** (gồm 4 ca `st880d_pub_pkg` và toàn bộ ca chuyển đổi).

## 3. Lỗi phát hiện & sửa trong sóng

- **`vis-vscode-check` bắt nhầm pattern `pub(test)`**: phép kiểm theo chuỗi thô thấy cả token `pub` lẫn `test` trong pattern keyword gộp; đổi sang so khớp regex đã chuẩn hoá `pub\(pkg\)`/`pub\(test\)`, kiểm đúng chiều.
- **`scan_mod_path` chưa nhận đoạn từ khoá**: sau khi `use_path` cho phép `./impl/router`, `looks_like_from_use`/`looks_like_from_import` vẫn trả `false` khiến `from pkg/web/impl/router use ...` báo nhầm lỗi `from ... import`; đồng bộ chấp nhận `Kind::Kw` sau tiền tố tương đối/`/`.
- **LSP completion mất `pub(pkg)` cùng gói khi buffer chính đang gõ dở**: loader dừng trước khi ghi `files` nên `FileUnit.owner` chưa có; thêm fallback coi `./`/`../` cùng gói khi `l.files` rỗng, còn `pkg/` resolve qua `vis.lock` + đọc đĩa theo đúng cổng `entry` để không rò `pub(pkg)`.
- **`vis-lsp/src/analysis/module.rs` vượt 1.000 dòng** sau khi thêm bộ giải `pkg/`/lọc theo gói: tách phần cây facade/giải gói sang `analysis/module/cay.rs` (583 dòng), `module.rs` còn 501 dòng — giữ R1-mềm **0 mục**.
- **Trait `pub(pkg)` qua ràng buộc generic**: bổ sung `kiem_bounds_an` trong `lower/khai_bao.rs` để `[T: web.DacBiet]` ngoài gói cũng báo `VS0301` `pub(pkg)` (cùng nhánh `impl`/`dyn`).

## 4. Số đo & bất biến

- Không mở tối ưu hiệu năng mới; `ST-880d` chạm parser/loader/lower/LSP/doc/fmt, không đổi codegen VM/interp ngoài tầm nhìn; `vis-diff 100k` xác nhận `lech=0`.
- Bất biến: **0 `unsafe`**, **0 dependency Cargo mới**, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `FastOp ≤ 32 B`, `API-STD = 457/29`, `API-CODES = 59`, **R8 = 37/40**, R1-mềm **0 mục**, max `src/` **955** dòng (`crates/vis-cli/src/cli/doc.rs`), `QUEUE = 1421`.

## 5. Test / tài liệu đã thêm hoặc viết lại

- Mã: `vis-syntax/src/{use_spec.rs,parse/khai_bao.rs,parse/khai_bao_use.rs}`, `vis-hir/src/{symbols.rs,hir/item.rs}`, `vis-types/src/lower/{options.rs,khai_bao.rs,namespace.rs,co_so.rs,kieu.rs,trait_impl/kiem.rs,trait_impl/mod.rs}`, `vis-loader/src/modules/{nap.rs,nap/goi.rs,duong_dan.rs,kieu.rs,mod.rs}`, `vis-fmt/src/{lib.rs,chuan_use.rs}`, `vis-cli/src/cli/{doc.rs,fmt.rs,run_cmd.rs}` + `visbench.rs`, `vis-lsp/src/{analysis/module.rs,analysis/module/cay.rs,analysis/phan_tich.rs,features/*}`, `editors/vscode/syntaxes/viscript.tmLanguage.json`, `bin/vis-vscode-check`.
- Test: `crates/vis-cli/tests/cli_it/st880d_pub_pkg.rs` (mới), `st869_pub_test.rs`, `st872_nhat_quan.rs`, `st872b_module_v21.rs`, `fmt_moi.rs`, `modules.rs`, `vis-fmt/tests/fmt_it/moi.rs`, `vis-lsp/tests/lsp_it/{lsp_v2.rs,lsp_semantic_tokens.rs,lsp/lsp_part2.rs}`.
- Tài liệu: `docs/SPEC.md`, `docs/cli.md`, `docs/adr/ADR-032-assert-bench-time-ns.md`, `CHEAT-SHEET-ViScript.md`.
- Sổ: `agent/DECISIONS.md` `VD-910`, `agent/DECISIONS-INDEX.md`, `agent/reports/R181-viscript.{md,json,json.license}`, cập nhật `QUEUE/ACTIVE/STATE/ROADMAP/KE-HOACH`.

## 6. Chặn & bước kế

- Không còn blocker kỹ thuật cho `ST-880d`.
- **Bước kế**: `ST-881` (Pre-Freeze `v0.7.0`: bump `0.6.0→0.7.0` đồng bộ + `PHIEN_BAN` + `COMPATIBILITY.md`/`CHANGELOG.md` + Pre-Freeze 3-OS `ps`/`mps`/`psvn` + soak 24h + fuzz 8h + `vis-diff 100k`), rồi `ST-882` (đóng gói 3-OS `vis-release --with-visup`/VSIX/`vis-release-assets` + smoke 3 máy + `vis-web-build` + tag annotated `v0.7.0` + GitHub Release Latest + báo cáo `R182+`). Dừng ngay nếu bất kỳ cổng 3-OS, chữ ký Ed25519 hay smoke thật nào đỏ.
