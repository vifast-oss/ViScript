<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R202: Sóng 0.12-4 — Phát hành `v0.12.0` (Pre-Freeze, 50 sóng bổ sung, sửa flake macOS + tương thích Windows)

- **Round:** R202 (nối R201)
- **Mốc mã:** `ef1696f30` (`[ST-1361]` bump 0.12.0 + cache key), `143b373b4` + `8809d049c` (`[ST-00]` tài liệu/web 0.12.0), `54fad90ef` (`[ST-1367]` ổn định timeout cây cháu macOS), `e450062c9` (`[ST-1368]` tương thích Windows `path.join_all`/`join` + `sua_lien`), `9079e4735` (`[ST-00]` RC chốt Pre-Freeze + tag `v0.12.0`), `99eef8220` (`[ST-00]` ghi nhận phát hành `VD-1005`).
- **Ngày:** 2026-12-19
- **Trạng thái:** **`v0.12.0` ĐÃ PHÁT HÀNH** (`VD-1000`/`VD-1005`): toàn bộ `0.12-0..0.12-50` DONE; Pre-Freeze PASS trên `9079e4735` (local + macOS `mps` + Windows `psvn` + Linux `ps`); tag annotated `v0.12.0` (object `a6e361d5…`) đã push cùng `main`; GitHub Release `Latest` 14 asset ký Ed25519; tải lại verify 13/13 + E2E cài live PASS (`visup 0.12.0 …`, `vis 0.12.0`, `visup verify 0.12.0` 3 tệp, `release e2e ok`); deploy web `build-20261219110823` healthy + live check 5 ngữ/reference 461/wasm khớp local/`/healthz` PASS. `v0.11.0` giữ lịch sử, không retag.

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
- **Chạy lại trên RC `9079e4735`**: `gate --fast` PASS (`gate-rc.log` `15cf2263…`); `vis-diff 100k lech=0` (80.8s, `vis-diff-rc.log` `4f18a05e…`); `clippy` PASS (`e4a53f28…`); `vis-targets`/`--wasm` PASS (`targets-rc.log` `a78c20d5…`, `targets-wasm-rc.log` `d9a13080…`); `vis-web-build --apply` PASS (`web-build-rc.log` `802a7b0e…`, wasm `ec953d0f…`, gzip-9 `2.018.200 B`, search-index 152 tài liệu/5 ngữ `2.283.374 B`); `bin/vis-soak` **10/10 vòng OK** (`soak-rc.log`, 858s, HEAD `9079e4735`); `web-sync-check`/`docs-check`/`state-check`/`report-check --all`/`gen_decisions_index --check`/`vis-dag-check` PASS.
- **3-OS native full trên `9079e4735`**: macOS `mps` full **PASS** (`gate-macos-full3.log`, sha256 `a15611df…`, 10:53:02 JST; WASI suite 30/30); Windows `psvn` full **PASS** (`gate-windows-full2.log`, sha256 `0b1172e7…`, 10:56:12 JST; clippy workspace + `cargo test --workspace` + `host_conformance` + `vis-targets`); Linux `ps` local PASS.
- **Chưa chạy soak 24h / fuzz 8h** — chỉ có soak 10/10 858s + fuzz 300s/60s + các cổng trên; không tuyên bố hoàn tất bộ cổng phát hành đầy đủ.

## 4. Phát hành, tag & ràng buộc

- **Tag & push**: tag annotated `v0.12.0` object `a6e361d55acc80180b82e2919dabb4be19ad2850` trỏ commit `9079e47350014840aad22a30a4bbabe0467cf81d`; push thường `git push origin main v0.12.0` (không `--force`), không retag/mutate `v0.1.0..v0.11.0`; `origin/main` = `9079e4735`, tag remote = `a6e361d5…`.
- **Asset 14 file** (`VD-1005`): build `bin/vis-release --with-visup --channel stable --url-base https://github.com/vifast-oss/ViScript/releases/download/v0.12.0` với pubkey nhúng `6b8cd006…` trên Linux (`ps`), macOS arm64 + cross x86_64 (`mps`), Windows x86_64 (`psvn`); VSIX `viscript-0.12.0.vsix` sha256 `cc1ecfd74607157f6df02fd9d017de62aa5314c4d12519dc7b4774cd5c5a89b4`; `bin/vis-release-assets --sign --require-sign` với `VISUP_SIGN_KEY_FILE=~/.vis-signing/release.seed` → 14 asset; `SHA256SUMS` sha256 `04a527cf…`, `channel-stable.json` sha256 `3a4ca5f2…`, `.sig` sha256 `2941d4af…`; `sha256sum -c` 13/13 PASS (`release-assets.log`).
- **GitHub Release**: `gh release create v0.12.0 --latest --title "ViScript v0.12.0" -F notes.md out/*` → https://github.com/vifast-oss/ViScript/releases/tag/v0.12.0, `Latest`, `draft=false`, `prerelease=false`, 14 asset; `releases/latest` = `v0.12.0` (`latest-release.json` sha256 `d664e252…`). Tải lại 14 asset, `SHA256SUMS` trùng local + `sha256sum -c` PASS 13/13 (`release-verify.log`); E2E cài live bằng `install.sh` mới nhất: `visup 0.12.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.12.0`, `visup verify 0.12.0` ok 3 tệp, chạy thử in `release e2e ok` (`live-release-e2e.log`, sha256 `88463b3b…`).
- **Deploy web**: `VIS_BIN=target/release/vis web/server/deploy/vis-web-deploy.sh --apply` PASS (`web-deploy.log`, sha256 `2fd2a280…`) áp `build-20261219110823`, container healthy. Live check (`web-live-check-0120.log`, sha256 `f048625d…`): `/`, `/en/`, `/ja/`, `/zh/`, `/ko/` 200 (22 chỗ `0.12.0` mỗi trang), guide SSR 5 ngữ 200, reference `ViScript 0.12.0` + `461`, redirects server `Accept-Language: en`→`/en/`, `CF-IPCountry: KR`→`/ko/`, `/healthz` `{"ok":true}`, wasm live 6.801.882 B sha256 `ec953d0f…` khớp local, `/search-index.json` 2.283.374 B.
- **Giới hạn**: chưa chạy soak 24h / fuzz 8h; không tuyên bố hoàn tất bộ cổng đóng băng đầy đủ. `v0.12.0` là bản phát hành công khai hiện hành; `v0.11.0` giữ lịch sử, không retag.

## 5. Tệp thay đổi chính

- Mã/test: `crates/vis-cli/tests/lang_it/st1292_path.rs`, `st1297_pathlike.rs`, `crates/vis-cli/tests/cli_it/vd270_test_jobs.rs`, `web/server/lib/content.vis`; bump `Cargo.toml`/`Cargo.lock`/`vis-host-wasm`/`editors/vscode/package.json`/`web/server/vis.toml`, test version/cache.
- Tài liệu/sổ: `docs/vi/nang-cap-0.11-len-0.12.md`, `CHANGELOG.md`, `docs/COMPATIBILITY.md`, `docs/SPEC.md`, `README*.md`, `docs/README.md` + docs 5 ngữ, `agent/DECISIONS.md` (`VD-1000..1004`), `agent/DECISIONS-INDEX.md`, `agent/QUEUE.md` (`ST-1361..1368`, 1766 hàng), `agent/KE-HOACH-0.12.0.md`, `agent/KE-HOACH-0.13.0.md`, `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md`, `agent/BOI-CANH-NHANH.md`, `agent/reports/R202-viscript.{md,json}`.

## 6. Việc tiếp theo

1. **`v0.12.0` đã phát hành xong** (`VD-1005`): Pre-Freeze 3-OS PASS trên `9079e4735`, tag annotated `v0.12.0` + push, GitHub Release `Latest` 14 asset ký Ed25519 tải lại verify 13/13 + E2E cài live PASS, deploy web `build-20261219110823` + live check PASS; `v0.11.0` giữ lịch sử, không retag.
2. Triển khai kế hoạch `v0.13.0` (`agent/KE-HOACH-0.13.0.md`, `VD-1001`): trước tiên `0.13-0` viết `ADR-034` so sánh A/B/C cho `ref[T]`/`weak[T]` và chờ Agent 0 trả lời Q1–Q5; chưa code sản phẩm trước ADR.
3. Giữ bất biến công khai và quy trình Agent 0 + Agent 2; không retag `v0.1.0..v0.12.0`; không tuyên bố soak 24h/fuzz 8h nếu chưa chạy thật.
