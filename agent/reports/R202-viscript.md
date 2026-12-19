<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R202: Sóng 0.12-4 — Phát hành `v0.12.0` (Pre-Freeze, 50 sóng bổ sung, sửa flake macOS + tương thích Windows)

- **Round:** R202 (nối R201)
- **Mốc mã:** `ef1696f30` (`[ST-1361]` bump 0.12.0 + cache key), `143b373b4` + `8809d049c` (`[ST-00]` tài liệu/web 0.12.0), `54fad90ef` (`[ST-1367]` ổn định timeout cây cháu macOS), `e450062c9` (`[ST-1368]` tương thích Windows `path.join_all`/`join` + `sua_lien`); commit docs/sổ hiện tại `[ST-00]` sau khi chạy lại cổng.
- **Ngày:** 2026-12-19
- **Trạng thái:** `v0.12.0` **Pre-Freeze** theo `VD-1000`; toàn bộ `0.12-0..0.12-50` DONE; local Pre-Freeze PASS, macOS full lần 2 PASS trên `54fad90ef`, Windows targeted PASS trên `e450062c9`; full gate cuối 3-OS + đóng gói/ký/tag/push/GitHub Release/deploy web đang hoàn tất. `v0.11.0` vẫn là bản phát hành công khai hiện hành cho tới khi phát hành thật.

## 1. Bối cảnh & phạm vi

Theo `VD-1000`, `0.12.0` được đánh giá ổn và đủ để phát hành sau 50 sóng (`VD-950..999`, `ST-1287`, `ST-1290..1360`, 14 sóng gần nhất `0.12-36..0.12-50` đã merge): kiểu `path`/`PathLike`, website render toàn bộ `docs/` + tìm kiếm 5 ngữ, mở rộng LSP/REPL/CLI, tối ưu hiệu năng có đo, giữ nguyên bất biến công khai. Sóng `0.12-4` gồm bump `0.11.0 → 0.12.0`, tài liệu phát hành 5 ngữ, Pre-Freeze đầy đủ và chuẩn bị phát hành; kế hoạch `v0.13.0` (trọng tâm `ref[T]`/`weak[T]` sau ADR) đã lập ở `agent/KE-HOACH-0.13.0.md` (`VD-1001`). Đồng thời `antigravity-planner` đổi mặc định sang `gemini-helium-xhigh` (`VD-1002`).

## 2. Kết quả

- **Bump & nhãn phiên bản (`ST-1361`)**: workspace/lock, `vis-host-wasm`, VS Code, `web/server/vis.toml` = `0.12.0`; `PHIEN_BAN = 0.12.0+v012-2026-12-19-0.12-pathlike-docs-lsp-repl`; khoá cache ghim `e0303eda0e6b5fd38df15c259c7d3943f63c0159924b56795bd62025b100b47a`; test version/cache đồng bộ.
- **Tài liệu phát hành (`ST-1362`)**: `docs/vi/nang-cap-0.11-len-0.12.md`, `CHANGELOG.md`, `docs/COMPATIBILITY.md`, `docs/SPEC.md`, `README.{md,en,ja,zh,ko}.md`, `docs/README.md` + bản dịch, homepage cards 0.12, `docs/vi/thu-vien-chuan.md`; liên kết kế hoạch 0.13 (`VD-1001`) và đồng bộ `VD-1002`/`VD-1003`/`VD-1004`.
- **Ổn định macOS (`ST-1367`, `VD-1003`)**: macOS full lần 1 trên `8809d049c` đỏ oan ở `vd270_test_jobs::timeout_giet_cay_chau_giu_ong` (fixture timeout 300ms quá sát khi tiến trình cháu khởi động chậm trên macOS); nới timeout `300→1500ms`, bound `5s`, cập nhật TAP/JSON; test lẻ PASS, macOS full lần 2 trên `54fad90ef` **PASS** (`gate-macos-full2.log`, sha256 `27cd2aa4…`, 10:37:59 JST).
- **Tương thích Windows (`ST-1368`, `VD-1004`)**: Windows full trên `8809d049c` đỏ ở 2 test `path.join`/`join_all` (kỳ vọng separator `/` trên Windows) và `test_web_server_lib_xanh` (`sua_lien` dùng `path.join` Windows sinh `\` trước `path.normalize` POSIX). Sửa kỳ vọng test theo `cfg!(windows)` và chuẩn hoá `\` → `/` trong `web/server/lib/content.vis::sua_lien`; `vis test web/server/lib` 16/16 PASS; Windows targeted 3 test PASS (`win-targeted.log`, sha256 `8afe9082…`).

## 3. Bằng chứng cổng (Pre-Freeze local)

- `./vis-dev gate --fast`: **PASS** (`gate.log`, sha256 `2dc21853…`; 145/145 web-lessons, doc-examples/readme/web-sync/fixtures PASS).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **PASS** `lech=0` (`vis-diff.log`, sha256 `e475e96c…`; `tong=100000`, `chay=94611`, 85.3s, seed `3523158054`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`clippy.log`, sha256 `159e529c…`).
- `bin/vis-targets` + `bin/vis-targets --wasm`: **PASS** (`targets.log` `a78c20d5…`, `targets-wasm.log` `d9a13080…`; WASI sem `390/390` coverage 100%, suite `30/30`, conformance `404×2` 0 hỏng).
- `bin/vis-web-build --apply`: **PASS** (`web-build.log`, sha256 `e40f6fc6…`; wasm sha256 `ec953d0f…`, gzip-9 đóng gói `2.018.200 B`/ngân sách `2.097.152 B`, search-index 152 tài liệu/5 ngôn ngữ `2.283.368 B`, 5 ngữ × 122 khóa).
- `bin/vis-soak`: **10/10 vòng OK** (`soak.log`, sha256 `e3710f47…`, `853s`, HEAD `8809d049c`; log `soak-stdout.log`).
- Fuzz ngắn: parser 300s seed `20261219` **37.662.577 ca / 851.086.393 token, 0 vi phạm** (`fuzz-parse.log` `8957d117…`); lex 60s seed `20261219` **5.987.584 ca / 107.801.679 token, 25/25 kind, 0 hỏng** (`fuzz-lex.log` `42506547…`).
- Browser QA `agent-browser`: **PASS** (`browser-web.log`, sha256 `cad2706e…`; redirect server, SSR 5 ngữ, tour chạy `Xin chào, ViScript!`, playground `Hello, ViScript!`, `/docs` 5 ngữ, search `PathLike` 8 kết quả, admin timezone auto/server/auto, locale smoke, 0 lỗi console).
- `bin/vis-vscode-check`: **OK v0.12.0** (`ae20581c…`); `bin/vis-release-assets --self-test`: **PASS** (`release-assets-selftest.log`, sha256 `0631c547…`, 4 host/13 asset/ký ephemeral/net-sig gate); `target/release/vis --version` = `vis 0.12.0` (`vis-release-build.log`, sha256 `bbc4ce92…`).
- **Chưa chạy soak 24h / fuzz 8h** — chỉ có soak 10/10 853s + fuzz 300s/60s + các cổng trên; không tuyên bố hoàn tất bộ cổng phát hành đầy đủ.

## 4. Phát hành, tag & ràng buộc

- `VD-1000`: chỉ tạo tag annotated `v0.12.0` trên commit cuối đã qua cổng Pre-Freeze; push thường `main` + `v0.12.0` (không `--force`), không retag/mutate `v0.1.0..v0.11.0`; tạo GitHub Release `Latest` 14 asset ký Ed25519 + deploy web 0.12.0 theo uỷ quyền `AGENTS.md` §5.
- Trạng thái phát hành thực tế (tag/sha, asset sha256, URL release, web build, E2E live) được ghi bổ sung vào báo cáo này và journal `agent/JOURNAL/2026-12-19-v0.12.0-release.md` sau khi hoàn tất; nếu phát hiện lỗi Pre-Freeze không sửa an toàn được, giữ `v0.11.0` là bản công khai và ghi rõ lý do, không tag/push/release `0.12.0`.

## 5. Tệp thay đổi chính

- Mã/test: `crates/vis-cli/tests/lang_it/st1292_path.rs`, `st1297_pathlike.rs`, `crates/vis-cli/tests/cli_it/vd270_test_jobs.rs`, `web/server/lib/content.vis`; bump `Cargo.toml`/`Cargo.lock`/`vis-host-wasm`/`editors/vscode/package.json`/`web/server/vis.toml`, test version/cache.
- Tài liệu/sổ: `docs/vi/nang-cap-0.11-len-0.12.md`, `CHANGELOG.md`, `docs/COMPATIBILITY.md`, `docs/SPEC.md`, `README*.md`, `docs/README.md` + docs 5 ngữ, `agent/DECISIONS.md` (`VD-1000..1004`), `agent/DECISIONS-INDEX.md`, `agent/QUEUE.md` (`ST-1361..1368`, 1766 hàng), `agent/KE-HOACH-0.12.0.md`, `agent/KE-HOACH-0.13.0.md`, `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md`, `agent/BOI-CANH-NHANH.md`, `agent/reports/R202-viscript.{md,json}`.

## 6. Việc tiếp theo

1. Hoàn tất full gate cuối trên commit chốt (Linux `ps`, macOS `mps`, Windows `psvn`) sau `ST-1368`; build/ký 14 asset + VSIX, tạo tag `v0.12.0`, push, GitHub Release `Latest`, tải lại verify + E2E cài live, deploy web và kiểm live 5 ngữ/wasm/healthz; cập nhật `VD-1005`/journal/báo cáo/ACTIVE/STATE/ROADMAP/BOI.
2. Sau `v0.12.0`, triển khai kế hoạch `v0.13.0` (`agent/KE-HOACH-0.13.0.md`, `VD-1001`): trước tiên `0.13-0` viết `ADR-034` so sánh A/B/C cho `ref[T]`/`weak[T]` và chờ Agent 0 trả lời Q1–Q5; chưa code sản phẩm trước ADR.
3. Giữ bất biến công khai và quy trình Agent 0 + Agent 2; không retag `v0.1.0..v0.12.0`; không tuyên bố soak 24h/fuzz 8h nếu chưa chạy thật.
